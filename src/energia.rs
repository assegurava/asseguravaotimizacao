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

use crate::otimizacao::{Controle, Dado, Linha, Raiz, Secao, Sessao, Unidade, par};
use Unidade::{Milissegundos, Minutos};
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
    secoes: &[GERAL, TELA, DISCO, FUNDO, SEM_FIO, SUSPENDER, USB, BOTOES, PCIE],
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
        controle: Controle::Tempo { subgrupo: SUB_VIDEO, ajuste: 0x3c0bc021_c8a8_4e07_a973_6b14cbcb2b7e, unidade: Minutos },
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
        controle: Controle::Tempo { subgrupo: SUB_DISCO, ajuste: 0x6738e2c4_e8a5_4a42_b16a_e040e769756e, unidade: Minutos },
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
            controle: Controle::Tempo { subgrupo: SUB_SUSPENDER, ajuste: 0x29f6c1db_86da_48c5_9fdb_f2b67b1f44da, unidade: Minutos },
        },
        Linha {
            id: "despertadores",
            nome: "Permitir despertadores",
            descricao: "Deixa tarefas agendadas (como atualizações) acordarem o PC da suspensão.",
            aviso: None,
            controle: Controle::Indice {
                subgrupo: SUB_SUSPENDER,
                ajuste: 0xbd3b718a_0680_4d9d_8ab2_e1d2b4ac806d,
                opcoes: &["Desativar", "Ativar", "Só os importantes"],
            },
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
            controle: Controle::Tempo { subgrupo: SUB_SUSPENDER, ajuste: 0x9d7815a6_7ee4_497e_8888_515a05f02364, unidade: Minutos },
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


const SUB_USB: u128 = 0x2a737441_1930_4402_8d77_b2bebba308a3;
const SUB_BOTOES: u128 = 0x4f971e89_eebd_4455_a8de_9e59040e7347;
const ACOES_BOTAO: &[&str] = &["Nada a fazer", "Suspender", "Hibernar", "Desligar", "Desligar o vídeo"];

const FUNDO: Secao = Secao {
    titulo: "Fundo da área de trabalho",
    filhas: &[],
    requisito: None,
    linhas: &[Linha {
        id: "slides-papel-parede",
        nome: "Apresentação de slides do papel de parede",
        descricao: "Se o papel de parede for uma apresentação de slides, ela continua trocando ou fica pausada.",
        aviso: None,
        controle: Controle::Indice {
            subgrupo: 0x0d7dbae2_4294_402a_ba8e_26777e8488cd,
            ajuste: 0x309dce9b_bef4_4119_9921_a851fb12f0f4,
            opcoes: &["Disponível", "Pausada"],
        },
    }],
};

const SEM_FIO: Secao = Secao {
    titulo: "Adaptador sem fio",
    filhas: &[],
    requisito: None,
    linhas: &[Linha {
        id: "economia-wifi",
        nome: "Modo de economia de energia",
        descricao: "Quanto o Wi-Fi economiza energia. Economizar pode aumentar o ping.",
        aviso: None,
        controle: Controle::Indice {
            subgrupo: 0x19cbb8fa_5279_450e_9fac_8a3d5fedd0c1,
            ajuste: 0x12bbebe6_58d6_4636_95bb_3217ef867c1a,
            opcoes: &["Desempenho máximo", "Economia baixa", "Economia média", "Economia máxima"],
        },
    }],
};

const USB: Secao = Secao {
    titulo: "USB",
    filhas: &[],
    requisito: None,
    linhas: &[
        Linha {
            id: "usb-tempo-hub",
            nome: "Tempo limite da suspensão seletiva do hub",
            descricao: "Tempo parado até um hub USB poder entrar em economia.",
            aviso: None,
            controle: Controle::Tempo { subgrupo: SUB_USB, ajuste: 0x0853a681_27c8_4100_a2fd_82013e970683, unidade: Milissegundos },
        },
        Linha {
            id: "usb-suspensao-seletiva",
            nome: "Suspensão seletiva USB",
            descricao: "Desliga sozinho os aparelhos USB parados. Desativar evita mouse, teclado e headset \"dormindo\".",
            aviso: None,
            controle: Controle::Indice {
                subgrupo: SUB_USB,
                ajuste: 0x48e6b7a6_50f5_4782_a5d4_53bb8f07e226,
                opcoes: &["Desativada", "Ativada"],
            },
        },
        Linha {
            id: "usb3-link",
            nome: "Gerenciamento de energia de link do USB 3",
            descricao: "Economia de energia da conexão das portas USB 3.",
            aviso: None,
            controle: Controle::Indice {
                subgrupo: SUB_USB,
                ajuste: 0xd4e98f31_5ffe_4ce1_be31_1b38b384c009,
                opcoes: &["Desligado", "Economia mínima", "Economia moderada", "Economia máxima"],
            },
        },
    ],
};

const BOTOES: Secao = Secao {
    titulo: "Botões de energia",
    filhas: &[],
    requisito: None,
    linhas: &[
        Linha {
            id: "botao-energia",
            nome: "Ação do botão de energia",
            descricao: "O que acontece quando você aperta o botão de ligar do PC.",
            aviso: None,
            controle: Controle::Indice { subgrupo: SUB_BOTOES, ajuste: 0x7648efa3_dd9c_4e3e_b566_50f929386280, opcoes: ACOES_BOTAO },
        },
        Linha {
            id: "botao-suspensao",
            nome: "Ação do botão de suspensão",
            descricao: "O que acontece quando você aperta o botão de suspensão (do teclado ou do PC).",
            aviso: None,
            controle: Controle::Indice { subgrupo: SUB_BOTOES, ajuste: 0x96996bc0_ad50_47ec_923b_6f41874dd9eb, opcoes: ACOES_BOTAO },
        },
    ],
};

const PCIE: Secao = Secao {
    titulo: "PCI Express",
    filhas: &[],
    requisito: None,
    linhas: &[Linha {
        id: "pcie-aspm",
        nome: "Gerenciamento de energia do estado da conexão",
        descricao: "Economia de energia das placas PCI Express, como a de vídeo. Desligado evita atrasos ao acordar a placa.",
        aviso: None,
        controle: Controle::Indice {
            subgrupo: 0x501a4d13_42af_4429_9fd1_a8218c268e20,
            ajuste: 0xee12f906_d277_404b_b6da_e5fa1a576df5,
            opcoes: &["Desligado", "Economia moderada", "Economia máxima"],
        },
    }],
};
