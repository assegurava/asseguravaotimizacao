//! Ponto de restauração do Windows e reinício do Explorer, usados pela aba
//! Ajustes. O app abre como administrador, então não precisa pedir de novo.

use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

use eframe::egui;

const SEM_JANELA: u32 = 0x0800_0000;

/// Resultado do ponto de restauração.
#[derive(Clone, Copy, PartialEq)]
pub enum Ponto {
    Criando,
    Criado,
    /// O Windows só cria um por dia; já existe um das últimas 24 horas.
    JaRecente,
    /// A proteção do sistema está desligada neste PC.
    Desligado,
    Falhou,
}

/// Cria o ponto em segundo plano e guarda o resultado para a tela mostrar.
#[derive(Default)]
pub struct Restauracao {
    situacao: Arc<Mutex<Option<Ponto>>>,
}

impl Restauracao {
    pub fn situacao(&self) -> Option<Ponto> {
        *self.situacao.lock().unwrap()
    }

    pub fn criar(&self, ctx: &egui::Context) {
        {
            let mut s = self.situacao.lock().unwrap();
            if *s == Some(Ponto::Criando) {
                return;
            }
            *s = Some(Ponto::Criando);
        }
        let situacao = self.situacao.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let resultado = criar_ponto_de_restauracao();
            *situacao.lock().unwrap() = Some(resultado);
            ctx.request_repaint();
        });
    }
}

/// Cria o ponto de restauração. Pode levar um minuto.
fn criar_ponto_de_restauracao() -> Ponto {
    // Códigos: 0 criado, 2 já existe um recente, 3 proteção do sistema desligada.
    const SCRIPT: &str = "$antes = @(Get-ComputerRestorePoint -ErrorAction SilentlyContinue).Count\n\
        try { Checkpoint-Computer -Description 'Assegurava Optimizer: antes dos ajustes' -RestorePointType MODIFY_SETTINGS -ErrorAction Stop } catch { exit 3 }\n\
        $depois = @(Get-ComputerRestorePoint -ErrorAction SilentlyContinue).Count\n\
        if ($depois -gt $antes) { exit 0 } else { exit 2 }";
    let codigo = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-EncodedCommand", &base64_utf16(SCRIPT)])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(SEM_JANELA)
        .status()
        .ok()
        .and_then(|s| s.code());
    match codigo {
        Some(0) => Ponto::Criado,
        Some(2) => Ponto::JaRecente,
        Some(3) => Ponto::Desligado,
        _ => Ponto::Falhou,
    }
}

/// Fecha e abre o Explorer, para ajustes da barra e do menu aparecerem.
/// A barra de tarefas some por um instante.
#[allow(dead_code)] // será usado pelas próximas sessões de ajustes
pub fn reiniciar_explorer() {
    let _ = Command::new("taskkill")
        .args(["/f", "/im", "explorer.exe"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(SEM_JANELA)
        .status();
    let _ = Command::new("explorer.exe").spawn();
}

/// O PowerShell recebe scripts em base64 de texto UTF-16 (-EncodedCommand).
fn base64_utf16(texto: &str) -> String {
    const LETRAS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes: Vec<u8> = texto.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut saida = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for grupo in bytes.chunks(3) {
        let b = [grupo[0], *grupo.get(1).unwrap_or(&0), *grupo.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        for i in 0..4 {
            if i <= grupo.len() {
                saida.push(LETRAS[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                saida.push('=');
            }
        }
    }
    saida
}

#[cfg(test)]
mod testes {
    #[test]
    fn base64_igual_ao_do_powershell() {
        // [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes('ab'))
        assert_eq!(super::base64_utf16("ab"), "YQBiAA==");
        assert_eq!(super::base64_utf16("exit 2"), "ZQB4AGkAdAAgADIA");
        assert_eq!(super::base64_utf16("é"), "6QA=");
    }
}
