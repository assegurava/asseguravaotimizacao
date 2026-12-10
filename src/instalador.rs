//! Instala programas com o `winget` do Windows, um de cada vez, em segundo
//! plano. A tela só lê a situação de cada programa; quem muda é a thread.

use std::collections::HashMap;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use eframe::egui;

use crate::dados;

/// Não abre a janela preta do console a cada comando.
const SEM_JANELA: u32 = 0x0800_0000;

/// Códigos de saída do winget que tratamos de forma especial.
const NADA_ENCONTRADO: u32 = 0x8A15_0014;
const SEM_ATUALIZACAO: u32 = 0x8A15_002B;
const JA_INSTALADO: u32 = 0x8A15_0061;

#[derive(Clone, PartialEq)]
pub enum Estado {
    Verificando,
    NaoInstalado,
    Instalado,
    NaFila,
    Instalando,
    /// Código de saída do winget, para mostrar na dica.
    Falhou(u32),
}

/// Se o winget existe no PC.
#[derive(Clone, Copy, PartialEq)]
pub enum Winget {
    Conferindo,
    Disponivel,
    Ausente,
}

struct Compartilhado {
    winget: Winget,
    estados: HashMap<&'static str, Estado>,
    /// Quantos programas entraram na fila atual e quantos já terminaram.
    total: usize,
    feitos: usize,
}

pub struct Instalador {
    dados: Arc<Mutex<Compartilhado>>,
    ocupado: Arc<AtomicBool>,
    verificando: Arc<AtomicBool>,
    cancelar: Arc<AtomicBool>,
    ctx: egui::Context,
}

impl Instalador {
    /// Cria o instalador e já começa a conferir o que está instalado.
    pub fn novo(ctx: &egui::Context) -> Self {
        let estados = programas().map(|(id, _)| (id, Estado::Verificando)).collect();
        let instalador = Self {
            dados: Arc::new(Mutex::new(Compartilhado {
                winget: Winget::Conferindo,
                estados,
                total: 0,
                feitos: 0,
            })),
            ocupado: Arc::new(AtomicBool::new(false)),
            verificando: Arc::new(AtomicBool::new(false)),
            cancelar: Arc::new(AtomicBool::new(false)),
            ctx: ctx.clone(),
        };
        instalador.verificar();
        instalador
    }

    pub fn winget(&self) -> Winget {
        self.dados.lock().unwrap().winget
    }

    pub fn estado(&self, id: &str) -> Option<Estado> {
        self.dados.lock().unwrap().estados.get(id).cloned()
    }

    pub fn ocupado(&self) -> bool {
        self.ocupado.load(Ordering::Relaxed)
    }

    /// Durante uma instalação: (quantos terminaram, total da fila).
    pub fn progresso(&self) -> (usize, usize) {
        let d = self.dados.lock().unwrap();
        (d.feitos, d.total)
    }

    /// Para a fila depois do programa que está sendo instalado agora.
    pub fn cancelar(&self) {
        self.cancelar.store(true, Ordering::Relaxed);
    }

    pub fn cancelando(&self) -> bool {
        self.cancelar.load(Ordering::Relaxed)
    }

    /// Confere de novo o que está instalado, por exemplo depois de a pessoa
    /// desinstalar algo por fora. Não faz nada durante uma instalação ou se
    /// já estiver conferindo.
    pub fn verificar(&self) {
        if self.ocupado() || self.verificando.swap(true, Ordering::Relaxed) {
            return;
        }
        {
            let mut d = self.dados.lock().unwrap();
            for estado in d.estados.values_mut() {
                *estado = Estado::Verificando;
            }
        }
        let dados = self.dados.clone();
        let verificando = self.verificando.clone();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let existe = winget(&["--version"]).is_some();
            dados.lock().unwrap().winget = if existe { Winget::Disponivel } else { Winget::Ausente };
            for (id, winget_id) in programas() {
                let estado = if !existe {
                    Estado::NaoInstalado
                } else {
                    let codigo = winget(&[
                        "list", "--id", winget_id, "--exact",
                        "--accept-source-agreements", "--disable-interactivity",
                    ]);
                    if codigo == Some(0) { Estado::Instalado } else { Estado::NaoInstalado }
                };
                let mut d = dados.lock().unwrap();
                // Se a pessoa começou a instalar no meio da conferência, a
                // situação da fila vale mais que o resultado daqui.
                if d.estados.get(id) == Some(&Estado::Verificando) {
                    d.estados.insert(id, estado);
                }
                drop(d);
                ctx.request_repaint();
            }
            verificando.store(false, Ordering::Relaxed);
        });
    }

    /// Coloca os programas na fila e começa a instalar, um de cada vez.
    pub fn instalar(&self, ids: Vec<&'static str>) {
        if ids.is_empty() || self.ocupado.swap(true, Ordering::Relaxed) {
            return;
        }
        self.cancelar.store(false, Ordering::Relaxed);
        {
            let mut d = self.dados.lock().unwrap();
            d.total = ids.len();
            d.feitos = 0;
            for id in &ids {
                d.estados.insert(id, Estado::NaFila);
            }
        }

        let dados = self.dados.clone();
        let ocupado = self.ocupado.clone();
        let cancelar = self.cancelar.clone();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            for id in ids {
                let Some(winget_id) = dados::programa(id).and_then(|p| p.winget) else { continue };
                if cancelar.load(Ordering::Relaxed) {
                    // Quem ainda estava na fila volta a ficar disponível.
                    dados.lock().unwrap().estados.insert(id, Estado::NaoInstalado);
                    continue;
                }
                dados.lock().unwrap().estados.insert(id, Estado::Instalando);
                ctx.request_repaint();

                let codigo = winget(&[
                    "install", "--id", winget_id, "--exact", "--source", "winget",
                    "--silent", "--accept-package-agreements", "--accept-source-agreements",
                    "--disable-interactivity",
                ]);
                let estado = match codigo {
                    Some(0 | SEM_ATUALIZACAO | JA_INSTALADO) => Estado::Instalado,
                    Some(outro) => Estado::Falhou(outro),
                    // NADA_ENCONTRADO aqui não deveria acontecer; o winget sumiu?
                    None => Estado::Falhou(NADA_ENCONTRADO),
                };
                let mut d = dados.lock().unwrap();
                d.estados.insert(id, estado);
                d.feitos += 1;
                drop(d);
                ctx.request_repaint();
            }
            ocupado.store(false, Ordering::Relaxed);
            ctx.request_repaint();
        });
    }
}

/// Programas da lista que têm ID do winget.
fn programas() -> impl Iterator<Item = (&'static str, &'static str)> {
    dados::PROGRAMAS
        .iter()
        .flat_map(|grupo| grupo.itens)
        .filter_map(|item| item.winget.map(|w| (item.id, w)))
}

/// Roda o winget sem janela e devolve o código de saída.
/// `None` se o winget não pôde ser executado.
fn winget(argumentos: &[&str]) -> Option<u32> {
    Command::new("winget")
        .args(argumentos)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(SEM_JANELA)
        .status()
        .ok()
        .and_then(|status| status.code())
        .map(|codigo| codigo as u32)
}
