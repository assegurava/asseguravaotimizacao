//! Programas que abrem junto com o Windows, lidos dos mesmos lugares que o
//! Gerenciador de Tarefas usa, e ligados ou desligados do mesmo jeito: o
//! Windows guarda a situação em "Explorer\StartupApproved", sem apagar a
//! entrada original. Assim, religar devolve tudo como estava.

use std::path::{Path, PathBuf};

use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_ALL_ACCESS, KEY_READ, REG_BINARY};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
const APROVADOS: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";

/// Onde a entrada está guardada.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origem {
    /// Registro do usuário (só a sua conta).
    RegistroUsuario,
    /// Registro do computador (todas as contas).
    RegistroMaquina,
    /// Registro do computador, programas de 32 bits.
    RegistroMaquina32,
    /// Pasta Inicializar do usuário.
    PastaUsuario,
    /// Pasta Inicializar de todos os usuários.
    PastaTodos,
}

impl Origem {
    pub fn nome(self) -> &'static str {
        match self {
            Origem::RegistroUsuario => "Registro do usuário",
            Origem::RegistroMaquina | Origem::RegistroMaquina32 => "Registro do computador",
            Origem::PastaUsuario => "Pasta Inicializar",
            Origem::PastaTodos => "Pasta Inicializar (todos)",
        }
    }

    pub fn para_todos(self) -> bool {
        !matches!(self, Origem::RegistroUsuario | Origem::PastaUsuario)
    }

    /// Chave "StartupApproved" que guarda a situação desta origem.
    fn aprovados(self) -> (RegKey, String) {
        let (raiz, sub) = match self {
            Origem::RegistroUsuario => (HKEY_CURRENT_USER, "Run"),
            Origem::RegistroMaquina => (HKEY_LOCAL_MACHINE, "Run"),
            Origem::RegistroMaquina32 => (HKEY_LOCAL_MACHINE, "Run32"),
            Origem::PastaUsuario => (HKEY_CURRENT_USER, "StartupFolder"),
            Origem::PastaTodos => (HKEY_LOCAL_MACHINE, "StartupFolder"),
        };
        (RegKey::predef(raiz), format!(r"{APROVADOS}\{sub}"))
    }
}

#[derive(Clone, Debug)]
pub struct Programa {
    /// Nome da entrada (valor do registro ou nome do atalho). É a chave usada
    /// em "StartupApproved".
    pub entrada: String,
    /// Nome para mostrar: a descrição do arquivo, ou a entrada.
    pub nome: String,
    pub fabricante: Option<String>,
    pub comando: String,
    /// Arquivo que roda, quando dá para descobrir.
    pub arquivo: Option<PathBuf>,
    pub origem: Origem,
    pub ligado: bool,
}

/// Lê todos os programas de inicialização, em ordem alfabética.
pub fn listar() -> Vec<Programa> {
    let mut lista = Vec::new();
    let usuario = RegKey::predef(HKEY_CURRENT_USER);
    let maquina = RegKey::predef(HKEY_LOCAL_MACHINE);
    ler_registro(&mut lista, &usuario, RUN, Origem::RegistroUsuario);
    ler_registro(&mut lista, &maquina, RUN, Origem::RegistroMaquina);
    ler_registro(&mut lista, &maquina, RUN32, Origem::RegistroMaquina32);
    if let Some(pasta) = std::env::var_os("APPDATA") {
        ler_pasta(&mut lista, &Path::new(&pasta).join(r"Microsoft\Windows\Start Menu\Programs\Startup"), Origem::PastaUsuario);
    }
    if let Some(pasta) = std::env::var_os("ProgramData") {
        ler_pasta(&mut lista, &Path::new(&pasta).join(r"Microsoft\Windows\Start Menu\Programs\StartUp"), Origem::PastaTodos);
    }
    lista.sort_by_key(|p| p.nome.to_lowercase());
    lista
}

fn ler_registro(lista: &mut Vec<Programa>, raiz: &RegKey, caminho: &str, origem: Origem) {
    let Ok(chave) = raiz.open_subkey_with_flags(caminho, KEY_READ) else { return };
    for (entrada, _) in chave.enum_values().flatten() {
        let Ok(comando) = chave.get_value::<String, _>(&entrada) else { continue };
        if comando.trim().is_empty() {
            continue;
        }
        let arquivo = arquivo_do_comando(&comando);
        lista.push(montar(entrada, comando, arquivo, origem));
    }
}

fn ler_pasta(lista: &mut Vec<Programa>, pasta: &Path, origem: Origem) {
    let Ok(itens) = std::fs::read_dir(pasta) else { return };
    for item in itens.flatten() {
        let entrada = item.file_name().to_string_lossy().into_owned();
        if entrada.eq_ignore_ascii_case("desktop.ini") || !item.path().is_file() {
            continue;
        }
        let caminho = item.path();
        let eh_atalho = caminho.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk"));
        // O alvo de um atalho (.lnk) não é lido; o nome do atalho já basta.
        let arquivo = if eh_atalho { None } else { Some(caminho.clone()) };
        let mut programa = montar(entrada, caminho.display().to_string(), arquivo, origem);
        if eh_atalho {
            programa.nome = caminho.file_stem().map_or(programa.nome, |s| s.to_string_lossy().into_owned());
        }
        lista.push(programa);
    }
}

fn montar(entrada: String, comando: String, arquivo: Option<PathBuf>, origem: Origem) -> Programa {
    let info = arquivo.as_deref().map(informacoes_do_arquivo).unwrap_or_default();
    let ligado = situacao(origem, &entrada);
    Programa {
        nome: info.descricao.unwrap_or_else(|| entrada.clone()),
        fabricante: info.fabricante,
        entrada,
        comando,
        arquivo,
        origem,
        ligado,
    }
}

/// Ligado se não há marca em "StartupApproved" ou se o primeiro byte é par
/// (02, 06). Ímpar (03, 07) quer dizer desligado.
fn situacao(origem: Origem, entrada: &str) -> bool {
    let (raiz, caminho) = origem.aprovados();
    raiz.open_subkey_with_flags(caminho, KEY_READ)
        .and_then(|k| k.get_raw_value(entrada))
        .map_or(true, |v| v.bytes.first().is_none_or(|b| b & 1 == 0))
}

/// Liga ou desliga, como o Gerenciador de Tarefas: 02 seguido de zeros para
/// ligar; 03 seguido da data e hora em que foi desligado.
pub fn mudar(programa: &Programa, ligar: bool) -> std::io::Result<()> {
    let (raiz, caminho) = programa.origem.aprovados();
    let (chave, _) = raiz.create_subkey_with_flags(caminho, KEY_ALL_ACCESS)?;
    let mut bytes = vec![0u8; 12];
    if ligar {
        bytes[0] = 2;
    } else {
        bytes[0] = 3;
        bytes[4..].copy_from_slice(&agora_filetime().to_le_bytes());
    }
    chave.set_raw_value(&programa.entrada, &winreg::RegValue { bytes: bytes.into(), vtype: REG_BINARY })
}

/// Agora, em intervalos de 100 ns desde 1601 (o formato de data do Windows).
fn agora_filetime() -> u64 {
    const DE_1601_ATE_1970: u64 = 11_644_473_600;
    let desde_1970 = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    (desde_1970.as_secs() + DE_1601_ATE_1970) * 10_000_000 + u64::from(desde_1970.subsec_nanos() / 100)
}

/// Tira o arquivo .exe da linha de comando: o trecho entre aspas, ou até o
/// primeiro ".exe". Variáveis como %windir% são trocadas pelo valor.
fn arquivo_do_comando(comando: &str) -> Option<PathBuf> {
    let comando = expandir(comando.trim());
    let caminho = if let Some(resto) = comando.strip_prefix('"') {
        resto.split('"').next()?.to_owned()
    } else {
        let minusculo = comando.to_lowercase();
        match minusculo.find(".exe") {
            Some(fim) => comando[..fim + 4].to_owned(),
            None => comando.split_whitespace().next()?.to_owned(),
        }
    };
    let caminho = PathBuf::from(caminho);
    caminho.is_file().then_some(caminho)
}

fn expandir(texto: &str) -> String {
    let mut saida = String::new();
    let mut resto = texto;
    while let Some(inicio) = resto.find('%') {
        let Some(fim) = resto[inicio + 1..].find('%') else { break };
        let nome = &resto[inicio + 1..inicio + 1 + fim];
        saida.push_str(&resto[..inicio]);
        match std::env::var(nome) {
            Ok(valor) => saida.push_str(&valor),
            Err(_) => saida.push_str(&resto[inicio..inicio + fim + 2]),
        }
        resto = &resto[inicio + fim + 2..];
    }
    saida.push_str(resto);
    saida
}

#[derive(Default)]
struct Informacoes {
    descricao: Option<String>,
    fabricante: Option<String>,
}

/// Descrição e fabricante gravados no próprio arquivo (aba "Detalhes" das
/// Propriedades do arquivo).
fn informacoes_do_arquivo(arquivo: &Path) -> Informacoes {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};

    let largo: Vec<u16> = arquivo.as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: caminho terminado em zero.
    let tamanho = unsafe { GetFileVersionInfoSizeW(largo.as_ptr(), std::ptr::null_mut()) };
    if tamanho == 0 {
        return Informacoes::default();
    }
    let mut dados = vec![0u8; tamanho as usize];
    // SAFETY: o buffer tem o tamanho pedido pelo Windows.
    if unsafe { GetFileVersionInfoW(largo.as_ptr(), 0, tamanho, dados.as_mut_ptr().cast()) } == 0 {
        return Informacoes::default();
    }

    let consultar = |caminho: &str| -> Option<(*const u8, u32)> {
        let caminho: Vec<u16> = caminho.encode_utf16().chain([0]).collect();
        let mut ponteiro = std::ptr::null_mut();
        let mut tamanho = 0u32;
        // SAFETY: `dados` continua vivo; o Windows aponta para dentro dele.
        let ok = unsafe { VerQueryValueW(dados.as_ptr().cast(), caminho.as_ptr(), &mut ponteiro, &mut tamanho) };
        (ok != 0 && !ponteiro.is_null() && tamanho > 0).then_some((ponteiro as *const u8, tamanho))
    };

    // Idioma e página de código do texto; sem isso, tenta o inglês dos EUA.
    let idioma = consultar(r"\VarFileInfo\Translation")
        .filter(|(_, t)| *t >= 4)
        .map(|(p, _)| {
            // SAFETY: há pelo menos 4 bytes no ponteiro devolvido.
            let b = unsafe { std::slice::from_raw_parts(p, 4) };
            format!("{:04x}{:04x}", u16::from_le_bytes([b[0], b[1]]), u16::from_le_bytes([b[2], b[3]]))
        })
        .unwrap_or_else(|| "040904b0".to_owned());

    let texto = |campo: &str| -> Option<String> {
        let (p, t) = consultar(&format!(r"\StringFileInfo\{idioma}\{campo}"))?;
        // SAFETY: `t` caracteres de 16 bits dentro de `dados`.
        let largo = unsafe { std::slice::from_raw_parts(p.cast::<u16>(), t as usize) };
        let s = String::from_utf16_lossy(largo).trim_end_matches('\0').trim().to_owned();
        (!s.is_empty()).then_some(s)
    };

    Informacoes { descricao: texto("FileDescription"), fabricante: texto("CompanyName") }
}

/// Abre o Explorador com o arquivo selecionado.
pub fn mostrar_na_pasta(arquivo: &Path) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("explorer")
        .raw_arg(format!("/select,\"{}\"", arquivo.display()))
        .spawn();
}
