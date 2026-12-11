//! Aba "Limpeza": mede e apaga arquivos que só ocupam espaço.
//!
//! Regras de segurança:
//! - só apaga o que está DENTRO das pastas da lista; a pasta em si fica;
//! - arquivos em uso são pulados, sem erro;
//! - atalhos de pasta (junções e links) não são seguidos nem apagados;
//! - dos navegadores, só o cache: senhas, histórico e favoritos ficam.

use std::collections::HashMap;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use eframe::egui;

const ATALHO_DE_PASTA: u32 = 0x400; // FILE_ATTRIBUTE_REPARSE_POINT

/// Situação de um item da lista.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Medida {
    Medindo,
    Tamanho(u64),
    Limpando,
    /// Quanto foi liberado.
    Limpo(u64),
}

/// Onde ficam os arquivos de um item.
enum Alvo {
    /// Tudo dentro da pasta.
    Pasta(PathBuf),
    /// Só os arquivos da pasta (sem entrar em subpastas) que começam com o prefixo.
    Arquivos(PathBuf, &'static str),
}

fn variavel(nome: &str) -> PathBuf {
    std::env::var_os(nome).map(PathBuf::from).unwrap_or_default()
}

fn alvos(id: &str) -> Vec<Alvo> {
    let local = variavel("LOCALAPPDATA");
    let windows = variavel("SystemRoot");
    let dados = variavel("ProgramData");
    let local_baixo = local.parent().map(|p| p.join("LocalLow")).unwrap_or_default();
    match id {
        "temp-usuario" => vec![Alvo::Pasta(variavel("TEMP"))],
        "temp-windows" => vec![Alvo::Pasta(windows.join("Temp"))],
        "cache-windows-update" => vec![Alvo::Pasta(windows.join(r"SoftwareDistribution\Download"))],
        "cache-navegadores" => caches_navegadores(&local),
        "cache-miniaturas" => vec![Alvo::Arquivos(local.join(r"Microsoft\Windows\Explorer"), "thumbcache_")],
        "cache-shaders" => vec![
            Alvo::Pasta(local.join("D3DSCache")),
            Alvo::Pasta(local.join(r"NVIDIA\DXCache")),
            Alvo::Pasta(local.join(r"NVIDIA\GLCache")),
            Alvo::Pasta(local_baixo.join(r"NVIDIA\PerDriverVersion\DXCache")),
            Alvo::Pasta(local.join(r"AMD\DxCache")),
            Alvo::Pasta(local.join(r"AMD\GLCache")),
        ],
        "relatorios-erro" => vec![
            Alvo::Pasta(dados.join(r"Microsoft\Windows\WER\ReportArchive")),
            Alvo::Pasta(dados.join(r"Microsoft\Windows\WER\ReportQueue")),
            Alvo::Pasta(local.join(r"Microsoft\Windows\WER")),
            Alvo::Pasta(local.join("CrashDumps")),
        ],
        "logs-windows" => vec![Alvo::Pasta(windows.join(r"Logs\CBS")), Alvo::Pasta(windows.join(r"Logs\DISM"))],
        _ => Vec::new(),
    }
}

/// Pastas de cache de cada perfil do Chrome, Edge, Brave e Firefox.
fn caches_navegadores(local: &Path) -> Vec<Alvo> {
    let mut lista = Vec::new();
    for base in [r"Google\Chrome\User Data", r"Microsoft\Edge\User Data", r"BraveSoftware\Brave-Browser\User Data"] {
        for perfil in subpastas(&local.join(base)) {
            for cache in ["Cache", "Code Cache", "GPUCache"] {
                lista.push(Alvo::Pasta(perfil.join(cache)));
            }
        }
    }
    for perfil in subpastas(&local.join(r"Mozilla\Firefox\Profiles")) {
        lista.push(Alvo::Pasta(perfil.join("cache2")));
    }
    lista
}

fn subpastas(pasta: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(pasta)
        .map(|itens| itens.flatten().filter(|i| i.file_type().is_ok_and(|t| t.is_dir())).map(|i| i.path()).collect())
        .unwrap_or_default()
}

/// Tamanho de um item, em bytes.
fn medir(id: &str) -> u64 {
    if id == "lixeira" {
        return lixeira().0;
    }
    alvos(id).iter().map(|alvo| percorrer(alvo, false)).sum()
}

/// Apaga um item. Devolve quanto foi liberado.
fn limpar(id: &str) -> u64 {
    match id {
        "lixeira" => {
            let antes = lixeira().0;
            esvaziar_lixeira();
            antes.saturating_sub(lixeira().0)
        }
        // O serviço do Windows Update segura esses arquivos: para, limpa e
        // liga de novo só o que estava rodando.
        "cache-windows-update" if medir(id) > 0 => {
            let parados = parar_servicos(&["wuauserv", "bits"]);
            let liberado = alvos(id).iter().map(|alvo| percorrer(alvo, true)).sum();
            iniciar_servicos(&parados);
            liberado
        }
        _ => alvos(id).iter().map(|alvo| percorrer(alvo, true)).sum(),
    }
}

/// Soma (e, se `apagar`, apaga) os arquivos de um alvo.
fn percorrer(alvo: &Alvo, apagar: bool) -> u64 {
    // Sem a variável do Windows, o caminho viraria relativo à pasta atual: nunca mexer.
    let (Alvo::Pasta(pasta) | Alvo::Arquivos(pasta, _)) = alvo;
    if !pasta.is_absolute() {
        return 0;
    }
    match alvo {
        Alvo::Pasta(pasta) => conteudo(pasta, apagar),
        Alvo::Arquivos(pasta, prefixo) => {
            let Ok(itens) = std::fs::read_dir(pasta) else { return 0 };
            itens
                .flatten()
                .filter(|i| i.file_name().to_string_lossy().to_lowercase().starts_with(prefixo))
                .filter_map(|i| {
                    let dados = std::fs::symlink_metadata(i.path()).ok()?;
                    dados.is_file().then(|| arquivo(&i.path(), dados.len(), apagar))
                })
                .sum()
        }
    }
}

/// Tudo dentro de `pasta`, sem apagar a própria pasta.
fn conteudo(pasta: &Path, apagar: bool) -> u64 {
    let Ok(itens) = std::fs::read_dir(pasta) else { return 0 };
    let mut total = 0;
    for item in itens.flatten() {
        let caminho = item.path();
        let Ok(dados) = std::fs::symlink_metadata(&caminho) else { continue };
        if dados.file_attributes() & ATALHO_DE_PASTA != 0 {
            continue; // junção ou link: nunca seguir
        }
        if dados.is_dir() {
            total += conteudo(&caminho, apagar);
            if apagar {
                let _ = std::fs::remove_dir(&caminho); // só sai se ficou vazia
            }
        } else {
            total += arquivo(&caminho, dados.len(), apagar);
        }
    }
    total
}

/// Conta (e apaga) um arquivo. Arquivos em uso ficam e não contam.
fn arquivo(caminho: &Path, tamanho: u64, apagar: bool) -> u64 {
    if !apagar {
        return tamanho;
    }
    if std::fs::remove_file(caminho).is_ok() {
        return tamanho;
    }
    // Arquivo "somente leitura": tira a marca e tenta de novo.
    if let Ok(dados) = std::fs::metadata(caminho) {
        let mut permissoes = dados.permissions();
        if permissoes.readonly() {
            #[allow(clippy::permissions_set_readonly_false)]
            permissoes.set_readonly(false);
            if std::fs::set_permissions(caminho, permissoes).is_ok() && std::fs::remove_file(caminho).is_ok() {
                return tamanho;
            }
        }
    }
    0
}

/// Tamanho e quantidade de itens na Lixeira de todos os discos.
fn lixeira() -> (u64, u64) {
    use windows_sys::Win32::UI::Shell::{SHQUERYRBINFO, SHQueryRecycleBinW};
    let mut info = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, i64Size: 0, i64NumItems: 0 };
    // SAFETY: raiz nula = todos os discos; estrutura local com o tamanho preenchido.
    if unsafe { SHQueryRecycleBinW(std::ptr::null(), &mut info) } < 0 {
        return (0, 0);
    }
    (info.i64Size.max(0) as u64, info.i64NumItems.max(0) as u64)
}

fn esvaziar_lixeira() {
    use windows_sys::Win32::UI::Shell::{SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHEmptyRecycleBinW};
    if lixeira().1 == 0 {
        return; // vazia: o Windows devolveria erro
    }
    // SAFETY: sem janela e sem raiz (todos os discos).
    unsafe {
        SHEmptyRecycleBinW(std::ptr::null_mut(), std::ptr::null(), SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND);
    }
}

fn powershell(script: &str) -> String {
    use std::os::windows::process::CommandExt;
    const SEM_JANELA: u32 = 0x0800_0000;
    std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(SEM_JANELA)
        .output()
        .map(|s| String::from_utf8_lossy(&s.stdout).into_owned())
        .unwrap_or_default()
}

/// Para os serviços que estão rodando e devolve os nomes deles.
fn parar_servicos(nomes: &[&str]) -> Vec<String> {
    let lista = nomes.join(",");
    let saida = powershell(&format!(
        "$r = Get-Service {lista} -ErrorAction SilentlyContinue | Where-Object Status -eq 'Running'; \
         $r | Stop-Service -Force -ErrorAction SilentlyContinue; $r.Name"
    ));
    saida.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_owned).collect()
}

fn iniciar_servicos(nomes: &[String]) {
    if !nomes.is_empty() {
        powershell(&format!("Start-Service {} -ErrorAction SilentlyContinue", nomes.join(",")));
    }
}

/// "1,2 GB", "350 MB", "0 KB".
pub fn tamanho_legivel(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    let b = bytes as f64;
    let (valor, unidade, casas) = if b >= KB * KB * KB {
        (b / (KB * KB * KB), "GB", 1)
    } else if b >= KB * KB {
        (b / (KB * KB), "MB", 0)
    } else {
        (b / KB, "KB", 0)
    };
    format!("{valor:.casas$} {unidade}").replace('.', ",")
}

/// Mede e limpa em segundo plano, um item de cada vez.
#[derive(Default)]
pub struct Limpador {
    medidas: HashMap<&'static str, Medida>,
    recebidos: Option<mpsc::Receiver<(&'static str, Medida)>>,
    /// Se a aba estava aberta no quadro anterior.
    ativa: bool,
}

impl Limpador {
    /// Mede tudo de novo sempre que a aba é aberta.
    pub fn ativar(&mut self, ativa: bool, ids: &[&'static str], ctx: &egui::Context) {
        if ativa && !self.ativa && !self.ocupado() {
            self.analisar(ids, ctx);
        }
        self.ativa = ativa;
        self.receber();
    }

    pub fn ocupado(&self) -> bool {
        self.recebidos.is_some()
    }

    pub fn medida(&self, id: &str) -> Option<Medida> {
        self.medidas.get(id).copied()
    }

    /// Soma do tamanho medido dos itens.
    pub fn total(&self, ids: impl IntoIterator<Item = &'static str>) -> u64 {
        ids.into_iter()
            .filter_map(|id| match self.medidas.get(id) {
                Some(Medida::Tamanho(n)) => Some(*n),
                _ => None,
            })
            .sum()
    }

    pub fn analisar(&mut self, ids: &[&'static str], ctx: &egui::Context) {
        self.trabalhar(ids.to_vec(), false, ctx);
    }

    pub fn limpar(&mut self, ids: Vec<&'static str>, ctx: &egui::Context) {
        self.trabalhar(ids, true, ctx);
    }

    fn trabalhar(&mut self, ids: Vec<&'static str>, apagar: bool, ctx: &egui::Context) {
        let (envio, recebidos) = mpsc::channel();
        for &id in &ids {
            self.medidas.insert(id, if apagar { Medida::Limpando } else { Medida::Medindo });
        }
        self.recebidos = Some(recebidos);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            for id in ids {
                let medida = if apagar { Medida::Limpo(limpar(id)) } else { Medida::Tamanho(medir(id)) };
                if envio.send((id, medida)).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
        });
    }

    fn receber(&mut self) {
        let Some(recebidos) = &self.recebidos else { return };
        loop {
            match recebidos.try_recv() {
                Ok((id, medida)) => {
                    self.medidas.insert(id, medida);
                }
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.recebidos = None;
                    return;
                }
            }
        }
    }
}
