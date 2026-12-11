//! Sessão "Energia" da aba Ajustes, e a base para ler e gravar os planos de
//! energia. Usa as funções de energia do Windows (as mesmas do `powercfg`),
//! que devolvem números exatos em qualquer idioma.

use std::os::windows::process::CommandExt;
use std::process::Command;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::System::Power::{
    ACCESS_SCHEME, PowerEnumerate, PowerGetActiveScheme, PowerReadACValueIndex, PowerReadFriendlyName,
    PowerSetActiveScheme, PowerWriteACValueIndex, PowerWriteDCValueIndex,
};
use windows_sys::core::GUID;

use crate::otimizacao::{Controle, Dado, Linha, Raiz, Secao, Sessao, par};
use Dado::Numero;
use Raiz::Maquina;

// ---------- planos de energia ----------

fn erro(codigo: u32) -> std::io::Error {
    std::io::Error::from_raw_os_error(codigo as i32)
}

/// GUID do plano ativo.
fn plano_ativo() -> Option<GUID> {
    let mut guid: *mut GUID = null_mut();
    // SAFETY: o Windows devolve um GUID alocado, que liberamos com LocalFree.
    unsafe {
        if PowerGetActiveScheme(null_mut(), &mut guid) != 0 || guid.is_null() {
            return None;
        }
        let ativo = *guid;
        LocalFree(guid.cast());
        Some(ativo)
    }
}

fn mesmo_guid(a: &GUID, b: &GUID) -> bool {
    (a.data1, a.data2, a.data3, a.data4) == (b.data1, b.data2, b.data3, b.data4)
}

/// Nome do plano, como aparece no Painel de Controle.
fn nome_plano(plano: &GUID) -> String {
    let mut tamanho = 0u32;
    // SAFETY: primeiro pede o tamanho, depois lê o texto (UTF-16) num buffer desse tamanho.
    unsafe {
        PowerReadFriendlyName(null_mut(), plano, null(), null(), null_mut(), &mut tamanho);
        let mut buffer = vec![0u16; (tamanho as usize).div_ceil(2)];
        if PowerReadFriendlyName(null_mut(), plano, null(), null(), buffer.as_mut_ptr().cast(), &mut tamanho) != 0 {
            return "Plano sem nome".into();
        }
        let fim = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
        String::from_utf16_lossy(&buffer[..fim])
    }
}

/// Todos os planos do PC: (GUID, nome).
fn planos() -> Vec<(GUID, String)> {
    let mut lista = Vec::new();
    for indice in 0.. {
        let mut guid: GUID = unsafe { std::mem::zeroed() };
        let mut tamanho = size_of::<GUID>() as u32;
        // SAFETY: o buffer tem o tamanho de um GUID, que é o que o Windows escreve.
        let r = unsafe {
            PowerEnumerate(null_mut(), null(), null(), ACCESS_SCHEME, indice, (&raw mut guid).cast(), &mut tamanho)
        };
        if r != 0 {
            break; // acabou a lista
        }
        lista.push((guid, nome_plano(&guid)));
    }
    lista
}

fn nomes_planos() -> Vec<String> {
    planos().into_iter().map(|(_, nome)| nome).collect()
}

fn plano_escolhido() -> Option<usize> {
    let ativo = plano_ativo()?;
    planos().iter().position(|(g, _)| mesmo_guid(g, &ativo))
}

fn escolher_plano(indice: usize) -> std::io::Result<()> {
    let (guid, _) = planos().into_iter().nth(indice).ok_or_else(|| erro(2))?;
    // SAFETY: GUID válido de um plano que existe.
    match unsafe { PowerSetActiveScheme(null_mut(), &guid) } {
        0 => Ok(()),
        e => Err(erro(e)),
    }
}

/// Valor de um ajuste no plano ativo, na tomada.
pub fn ler_ajuste(subgrupo: u128, ajuste: u128) -> Option<u32> {
    let plano = plano_ativo()?;
    let (sub, aj) = (GUID::from_u128(subgrupo), GUID::from_u128(ajuste));
    let mut valor = 0;
    // SAFETY: ponteiros para GUIDs e um u32 locais.
    (unsafe { PowerReadACValueIndex(null_mut(), &plano, &sub, &aj, &mut valor) } == 0).then_some(valor)
}

/// Grava o ajuste no plano ativo, na tomada e na bateria, e reaplica o plano
/// para a mudança valer na hora.
pub fn gravar_ajuste(subgrupo: u128, ajuste: u128, valor: u32) -> std::io::Result<()> {
    let plano = plano_ativo().ok_or_else(|| erro(2))?;
    let (sub, aj) = (GUID::from_u128(subgrupo), GUID::from_u128(ajuste));
    // SAFETY: ponteiros para GUIDs locais.
    unsafe {
        for r in [
            PowerWriteACValueIndex(null_mut(), &plano, &sub, &aj, valor),
            PowerWriteDCValueIndex(null_mut(), &plano, &sub, &aj, valor),
            PowerSetActiveScheme(null_mut(), &plano),
        ] {
            if r != 0 {
                return Err(erro(r));
            }
        }
    }
    Ok(())
}

// ---------- hibernação ----------

/// A hibernação está desligada? (é a mudança "aplicada" da linha)
fn hibernacao_desligada() -> bool {
    let maquina = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE);
    maquina
        .open_subkey(r"SYSTEM\CurrentControlSet\Control\Power")
        .and_then(|k| k.get_value::<u32, _>("HibernateEnabled"))
        .is_ok_and(|v| v == 0)
}

/// Liga ou desliga pelo `powercfg`, que também cria ou apaga o hiberfil.sys.
fn mudar_hibernacao(desligar: bool) -> std::io::Result<()> {
    const SEM_JANELA: u32 = 0x0800_0000;
    let saida = Command::new("powercfg")
        .args(["/hibernate", if desligar { "off" } else { "on" }])
        .creation_flags(SEM_JANELA)
        .output()?;
    if saida.status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other("o powercfg recusou a mudança"))
    }
}

// ---------- sessão ----------

const SUB_VIDEO: u128 = 0x7516b95f_f776_4464_8c53_06167f40cc99;
const SUB_DISCO: u128 = 0x0012ee47_9041_4b5d_9b77_535fba8b1442;
const SUB_SUSPENDER: u128 = 0x238c9fa8_0aad_41ed_83f4_97be242c8f20;

pub const SESSAO: Sessao = Sessao {
    titulo: "Energia",
    secoes: &[GERAL, TELA, DISCO, SUSPENDER],
};

const GERAL: Secao = Secao {
    titulo: "Geral",
    filhas: &[],
    requisito: None,
    linhas: &[Linha {
        id: "plano-energia",
        nome: "Plano de energia",
        descricao: "Escolhe o plano ativo. Os ajustes abaixo valem para o plano escolhido aqui.",
        aviso: None,
        controle: Controle::Escolha { nomes: nomes_planos, atual: plano_escolhido, escolher: escolher_plano },
    }],
};

const TELA: Secao = Secao {
    titulo: "Tela",
    filhas: &[],
    requisito: None,
    linhas: &[Linha {
        id: "desligar-video",
        nome: "Desligar o vídeo após",
        descricao: "Tempo parado até a tela apagar.",
        aviso: None,
        controle: Controle::Tempo { subgrupo: SUB_VIDEO, ajuste: 0x3c0bc021_c8a8_4e07_a973_6b14cbcb2b7e },
    }],
};

const DISCO: Secao = Secao {
    titulo: "Disco rígido",
    filhas: &[],
    requisito: None,
    linhas: &[Linha {
        id: "desligar-disco",
        nome: "Desligar o disco após",
        descricao: "Tempo parado até o disco rígido parar de girar. Não muda nada em SSD.",
        aviso: None,
        controle: Controle::Tempo { subgrupo: SUB_DISCO, ajuste: 0x6738e2c4_e8a5_4a42_b16a_e040e769756e },
    }],
};

const SUSPENDER: Secao = Secao {
    titulo: "Suspender",
    filhas: &[
        ("hibernar-apos", "hibernacao"),
        ("inicializacao-rapida", "hibernacao"),
        ("menu-hibernar", "hibernacao"),
    ],
    requisito: None,
    linhas: &[
        Linha {
            id: "suspender-apos",
            nome: "Suspender após",
            descricao: "Tempo parado até o PC entrar em suspensão.",
            aviso: None,
            controle: Controle::Tempo { subgrupo: SUB_SUSPENDER, ajuste: 0x29f6c1db_86da_48c5_9fdb_f2b67b1f44da },
        },
        Linha {
            id: "hibernacao",
            nome: "Desativar a hibernação",
            descricao: "Apaga o arquivo de hibernação (hiberfil.sys), que ocupa vários GB no disco.",
            aviso: Some("Também desliga a inicialização rápida."),
            controle: Controle::Funcao { ler: hibernacao_desligada, aplicar: mudar_hibernacao, confirmar: None },
        },
        Linha {
            id: "hibernar-apos",
            nome: "Hibernar após",
            descricao: "Tempo parado até o PC hibernar.",
            aviso: None,
            controle: Controle::Tempo { subgrupo: SUB_SUSPENDER, ajuste: 0x9d7815a6_7ee4_497e_8888_515a05f02364 },
        },
        Linha {
            id: "inicializacao-rapida",
            nome: "Desativar a inicialização rápida",
            descricao: "Ao desligar, o Windows fecha tudo de verdade, em vez de hibernar uma parte.",
            aviso: Some("O PC pode demorar um pouco mais para ligar."),
            controle: Controle::Interruptor {
                pares: &[par(Maquina, r"SYSTEM\CurrentControlSet\Control\Session Manager\Power", "HiberbootEnabled", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "menu-hibernar",
            nome: "Mostrar \"Hibernar\" no menu de energia",
            descricao: "Coloca a opção Hibernar no botão de energia do Iniciar.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(
                    Maquina,
                    r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\FlyoutMenuSettings",
                    "ShowHibernateOption",
                    Numero(1),
                    Numero(0),
                )],
                ausente_ligado: false,
                aplicar_liga: true,
                confirmar: None,
            },
        },
    ],
};

