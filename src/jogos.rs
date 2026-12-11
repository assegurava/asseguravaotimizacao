//! Sessão "Jogos" da aba Ajustes.

use windows_sys::Win32::UI::WindowsAndMessaging::{
    SPI_GETMOUSE, SPI_SETMOUSE, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SystemParametersInfoW,
};

use crate::otimizacao::{Controle, Dado, Linha, Opcao, Raiz, Secao, Sessao, par, valor};
use Dado::{Ausente, Numero, Texto};
use Raiz::{Maquina, Usuario};

pub const SESSAO: Sessao = Sessao {
    titulo: "Jogos",
    secoes: &[GERAL, PROCESSADOR, XBOX],
};

// ---------- geral ----------

/// A aceleração do mouse ("Aumentar a precisão do ponteiro") está desligada?
fn aceleracao_desligada() -> bool {
    let mut mouse = [0i32; 3];
    // SAFETY: o Windows escreve três inteiros no vetor.
    unsafe { SystemParametersInfoW(SPI_GETMOUSE, 0, mouse.as_mut_ptr().cast(), 0) != 0 && mouse[2] == 0 }
}

/// Muda pelo próprio Windows, que grava no registro e já vale na hora.
fn mudar_aceleracao(desligar: bool) -> std::io::Result<()> {
    // Limites 6 e 10 são os do Windows; o terceiro número liga (1) ou desliga (0).
    let mut mouse = [6i32, 10, if desligar { 0 } else { 1 }];
    // SAFETY: vetor local de três inteiros, como o Windows espera.
    let ok = unsafe { SystemParametersInfoW(SPI_SETMOUSE, 0, mouse.as_mut_ptr().cast(), SPIF_UPDATEINIFILE | SPIF_SENDCHANGE) };
    if ok != 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
}

const GAME_BAR: &str = r"Software\Microsoft\GameBar";
const MOUSE: &str = r"Control Panel\Mouse";
const AREA_DE_TRABALHO: &str = r"Control Panel\Desktop";
const APP_PRIVACY: &str = r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy";

const GERAL: Secao = Secao {
    titulo: "Geral",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "modo-jogo",
            nome: "Desativar o Modo de Jogo",
            descricao: "O Modo de Jogo dá prioridade ao jogo aberto e segura atualizações durante a partida.",
            aviso: Some("A Microsoft recomenda deixar ligado. Desligue só se notar travadinhas com ele."),
            controle: Controle::Interruptor {
                pares: &[par(Usuario, GAME_BAR, "AutoGameModeEnabled", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "aceleracao-mouse",
            nome: "Desativar a aceleração do mouse",
            descricao: "Desliga o \"Aumentar a precisão do ponteiro\": o ponteiro anda sempre o mesmo tanto que o mouse, bom para mirar.",
            aviso: None,
            controle: Controle::Funcao { ler: aceleracao_desligada, aplicar: mudar_aceleracao, confirmar: None },
        },
        Linha {
            id: "passagem-mouse",
            nome: "Tempo de passagem do mouse",
            descricao: "Tempo parado em cima de algo até aparecer a dica ou abrir a prévia.",
            aviso: Some("Vale depois de sair e entrar na conta."),
            controle: Controle::Lista {
                opcoes: &[
                    Opcao { nome: "400 ms (padrão)", valores: &[valor(Usuario, MOUSE, "MouseHoverTime", Texto("400"))], confirmar: None },
                    Opcao { nome: "100 ms", valores: &[valor(Usuario, MOUSE, "MouseHoverTime", Texto("100"))], confirmar: None },
                    Opcao { nome: "10 ms", valores: &[valor(Usuario, MOUSE, "MouseHoverTime", Texto("10"))], confirmar: None },
                    Opcao { nome: "1 ms", valores: &[valor(Usuario, MOUSE, "MouseHoverTime", Texto("1"))], confirmar: None },
                ],
                padrao: 0,
                sem_volta: None,
            },
        },
        Linha {
            id: "atraso-menus",
            nome: "Atraso para abrir menus",
            descricao: "Tempo até um submenu abrir quando o mouse passa por cima.",
            aviso: Some("Vale depois de sair e entrar na conta."),
            controle: Controle::Lista {
                opcoes: &[
                    Opcao { nome: "400 ms (padrão)", valores: &[valor(Usuario, AREA_DE_TRABALHO, "MenuShowDelay", Texto("400"))], confirmar: None },
                    Opcao { nome: "200 ms", valores: &[valor(Usuario, AREA_DE_TRABALHO, "MenuShowDelay", Texto("200"))], confirmar: None },
                    Opcao { nome: "100 ms", valores: &[valor(Usuario, AREA_DE_TRABALHO, "MenuShowDelay", Texto("100"))], confirmar: None },
                    Opcao { nome: "Sem atraso", valores: &[valor(Usuario, AREA_DE_TRABALHO, "MenuShowDelay", Texto("0"))], confirmar: None },
                ],
                padrao: 0,
                sem_volta: None,
            },
        },
        Linha {
            id: "apps-segundo-plano",
            nome: "Apps da Loja em segundo plano",
            descricao: "Se os apps da Microsoft Store podem continuar rodando depois de fechados.",
            aviso: Some("Bloqueando, alguns apps (como Correio e Agenda) só avisam de novidades quando abertos."),
            controle: Controle::Lista {
                opcoes: &[
                    Opcao { nome: "Cada app decide (padrão)", valores: &[valor(Maquina, APP_PRIVACY, "LetAppsRunInBackground", Ausente)], confirmar: None },
                    Opcao { nome: "Sempre permitir", valores: &[valor(Maquina, APP_PRIVACY, "LetAppsRunInBackground", Numero(1))], confirmar: None },
                    Opcao { nome: "Sempre bloquear", valores: &[valor(Maquina, APP_PRIVACY, "LetAppsRunInBackground", Numero(2))], confirmar: None },
                ],
                padrao: 0,
                sem_volta: None,
            },
        },
        Linha {
            id: "arquivar-apps",
            nome: "Desativar o arquivamento de apps",
            descricao: "O Windows para de \"arquivar\" sozinho os apps da Loja pouco usados para liberar espaço.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Maquina, r"SOFTWARE\Policies\Microsoft\Windows\Appx", "AllowAutomaticAppArchiving", Ausente, Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "compressao-papel-parede",
            nome: "Desativar a compressão do papel de parede",
            descricao: "O Windows usa a imagem do papel de parede na qualidade original, sem comprimir.",
            aviso: Some("Vale ao trocar o papel de parede de novo."),
            controle: Controle::Interruptor {
                pares: &[par(Usuario, AREA_DE_TRABALHO, "JPEGImportQuality", Ausente, Numero(100))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
    ],
};

// ---------- processador ----------

const PERFIL: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";
const TAREFA_JOGOS: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games";
const PRIORIDADE: &str = r"SYSTEM\CurrentControlSet\Control\PriorityControl";
const CONTROLE: &str = r"SYSTEM\CurrentControlSet\Control";

/// Opção do limite de divisão do svchost, em KB.
macro_rules! svchost {
    ($nome:literal, $kb:literal) => {
        Opcao { nome: $nome, valores: &[valor(Maquina, CONTROLE, "SvcHostSplitThresholdInKB", Numero($kb))], confirmar: None }
    };
}

const PROCESSADOR: Secao = Secao {
    titulo: "Processador",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "prioridade-programas",
            nome: "Ajustar o processador para",
            descricao: "Quem ganha mais tempo do processador: o programa em primeiro plano ou os serviços.",
            aviso: Some("Vale depois de reiniciar."),
            controle: Controle::Lista {
                opcoes: &[
                    Opcao { nome: "Programas (padrão)", valores: &[valor(Maquina, PRIORIDADE, "Win32PrioritySeparation", Numero(2))], confirmar: None },
                    Opcao { nome: "Programas, resposta rápida", valores: &[valor(Maquina, PRIORIDADE, "Win32PrioritySeparation", Numero(0x26))], confirmar: None },
                    Opcao { nome: "Serviços em segundo plano", valores: &[valor(Maquina, PRIORIDADE, "Win32PrioritySeparation", Numero(0x18))], confirmar: None },
                ],
                padrao: 0,
                sem_volta: None,
            },
        },
        Linha {
            id: "responsividade",
            nome: "Reservar menos processador para tarefas de fundo",
            descricao: "O Windows reserva 10% do processador para tarefas de fundo durante áudio e jogos, em vez de 20%.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Maquina, PERFIL, "SystemResponsiveness", Numero(20), Numero(10))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "prioridade-jogos",
            nome: "Aumentar a prioridade de processador dos jogos",
            descricao: "Os jogos ganham prioridade 6 em vez de 2 no agendador de multimídia do Windows.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Maquina, TAREFA_JOGOS, "Priority", Numero(2), Numero(6))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "categoria-jogos",
            nome: "Categoria de agendamento alta para jogos",
            descricao: "Os jogos passam da categoria Média para a Alta no agendador de multimídia.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Maquina, TAREFA_JOGOS, "Scheduling Category", Texto("Medium"), Texto("High"))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "svchost",
            nome: "Agrupar os serviços do Windows",
            descricao: "Com a RAM até o valor escolhido, o Windows junta os serviços em menos processos (svchost). Escolha o tamanho da sua RAM ou mais.",
            aviso: Some("Vale depois de reiniciar."),
            controle: Controle::Lista {
                opcoes: &[
                    svchost!("Padrão (3,5 GB)", 3_670_016),
                    svchost!("8 GB", 8_388_608),
                    svchost!("16 GB", 16_777_216),
                    svchost!("32 GB", 33_554_432),
                    svchost!("64 GB", 67_108_864),
                ],
                padrao: 0,
                sem_volta: None,
            },
        },
    ],
};

// ---------- Xbox ----------

const XBOX: Secao = Secao {
    titulo: "Xbox",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "game-dvr",
            nome: "Desativar a gravação de jogos (Game DVR)",
            descricao: "Para a gravação em segundo plano da Game Bar, que gasta processador e placa de vídeo.",
            aviso: Some("Os atalhos de gravar clipe (Win + Alt + G) param de funcionar."),
            controle: Controle::Interruptor {
                pares: &[
                    par(Usuario, r"System\GameConfigStore", "GameDVR_Enabled", Numero(1), Numero(0)),
                    par(Usuario, r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", Numero(1), Numero(0)),
                    par(Maquina, r"SOFTWARE\Policies\Microsoft\Windows\GameDVR", "AllowGameDVR", Ausente, Numero(0)),
                ],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "controle-game-bar",
            nome: "Impedir o controle de abrir a Game Bar",
            descricao: "O botão Xbox do controle deixa de abrir a Game Bar.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Usuario, GAME_BAR, "UseNexusForGameBarEnabled", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "dicas-game-bar",
            nome: "Desativar as dicas da Game Bar",
            descricao: "Some o painel de dicas que aparece ao abrir a Game Bar.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Usuario, GAME_BAR, "ShowStartupPanel", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
    ],
};
