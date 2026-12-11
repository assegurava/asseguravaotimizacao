//! Sessão "Jogos" da aba Ajustes.

use windows_sys::Win32::UI::WindowsAndMessaging::{
    SPI_GETMOUSE, SPI_SETMOUSE, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SystemParametersInfoW,
};

use crate::otimizacao::{Controle, Dado, Linha, Opcao, Raiz, Secao, Sessao, par, valor};
use Dado::{Ausente, Numero, Texto};
use Raiz::{Maquina, Usuario};

pub const SESSAO: Sessao = Sessao {
    titulo: "Jogos",
    secoes: &[GERAL, SENSOR, PROCESSADOR, GRAFICOS, NVIDIA, SEGURANCA, XBOX, SERVICOS, TAREFAS, EFEITOS, ACESSIBILIDADE],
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

// ---------- Sensor de Armazenamento ----------
// Valores gravados pelo app Configurações em StorageSense\Parameters\StoragePolicy.

const SENSOR_CHAVE: &str = r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy";

/// Opção de "apagar depois de N dias": liga ("08"/"32") e grava os dias ("256"/"512").
macro_rules! dias {
    ($nome:literal, $liga:literal, $dias_chave:literal, $dias:literal) => {
        Opcao {
            nome: $nome,
            valores: &[valor(Usuario, SENSOR_CHAVE, $liga, Numero(1)), valor(Usuario, SENSOR_CHAVE, $dias_chave, Numero($dias))],
            confirmar: None,
        }
    };
}

const SENSOR: Secao = Secao {
    titulo: "Sensor de Armazenamento",
    filhas: &[
        ("sensor-temporarios", "sensor"),
        ("sensor-frequencia", "sensor"),
        ("sensor-lixeira", "sensor"),
        ("sensor-downloads", "sensor"),
    ],
    requisito: None,
    destravam: &["sensor"],
    linhas: &[
        Linha {
            id: "sensor",
            nome: "Ativar o Sensor de Armazenamento",
            descricao: "O Windows apaga sozinho arquivos que não servem mais para liberar espaço.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Usuario, SENSOR_CHAVE, "01", Numero(1), Numero(0))],
                ausente_ligado: false,
                aplicar_liga: true,
                confirmar: None,
            },
        },
        Linha {
            id: "sensor-temporarios",
            nome: "Apagar os arquivos temporários dos apps",
            descricao: "Arquivos temporários que os apps deixaram para trás.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Usuario, SENSOR_CHAVE, "04", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: true,
                confirmar: None,
            },
        },
        Linha {
            id: "sensor-frequencia",
            nome: "Quando rodar",
            descricao: "De quanto em quanto tempo o Sensor faz a limpeza.",
            aviso: None,
            controle: Controle::Lista {
                opcoes: &[
                    Opcao { nome: "Com pouco espaço (padrão)", valores: &[valor(Usuario, SENSOR_CHAVE, "2048", Numero(0))], confirmar: None },
                    Opcao { nome: "Todo dia", valores: &[valor(Usuario, SENSOR_CHAVE, "2048", Numero(1))], confirmar: None },
                    Opcao { nome: "Toda semana", valores: &[valor(Usuario, SENSOR_CHAVE, "2048", Numero(7))], confirmar: None },
                    Opcao { nome: "Todo mês", valores: &[valor(Usuario, SENSOR_CHAVE, "2048", Numero(30))], confirmar: None },
                ],
                padrao: 0,
                sem_volta: None,
            },
        },
        Linha {
            id: "sensor-lixeira",
            nome: "Esvaziar a Lixeira",
            descricao: "Apaga da Lixeira o que está lá há mais tempo que o escolhido.",
            aviso: None,
            controle: Controle::Lista {
                opcoes: &[
                    Opcao { nome: "Nunca", valores: &[valor(Usuario, SENSOR_CHAVE, "08", Numero(0))], confirmar: None },
                    dias!("Depois de 1 dia", "08", "256", 1),
                    dias!("Depois de 14 dias", "08", "256", 14),
                    dias!("Depois de 30 dias (padrão)", "08", "256", 30),
                    dias!("Depois de 60 dias", "08", "256", 60),
                ],
                padrao: 3,
                sem_volta: None,
            },
        },
        Linha {
            id: "sensor-downloads",
            nome: "Limpar a pasta Downloads",
            descricao: "Apaga da pasta Downloads o que não é aberto há mais tempo que o escolhido.",
            aviso: Some("Cuidado: apaga de verdade arquivos baixados que você não abriu."),
            controle: Controle::Lista {
                opcoes: &[
                    Opcao { nome: "Nunca (padrão)", valores: &[valor(Usuario, SENSOR_CHAVE, "32", Numero(0))], confirmar: None },
                    dias!("Depois de 1 dia", "32", "512", 1),
                    dias!("Depois de 14 dias", "32", "512", 14),
                    dias!("Depois de 30 dias", "32", "512", 30),
                    dias!("Depois de 60 dias", "32", "512", 60),
                ],
                padrao: 0,
                sem_volta: None,
            },
        },
    ],
};

// ---------- elementos gráficos ----------

const DIRECTX: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";

/// Lê uma opção do texto "Nome=1;Outro=0;" das preferências gráficas do Windows.
fn opcao_directx(nome: &str) -> Option<u32> {
    let texto: String = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(DIRECTX)
        .and_then(|k| k.get_value("DirectXUserGlobalSettings"))
        .ok()?;
    texto.split(';').find_map(|par| par.trim().strip_prefix(nome)?.strip_prefix('=')?.parse().ok())
}

/// Troca (ou acrescenta) uma opção no texto, sem mexer nas outras.
fn gravar_directx(nome: &str, valor: u32) -> std::io::Result<()> {
    let (chave, _) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).create_subkey(DIRECTX)?;
    let atual: String = chave.get_value("DirectXUserGlobalSettings").unwrap_or_default();
    let mut partes: Vec<String> = atual
        .split(';')
        .map(str::trim)
        .filter(|p| !p.is_empty() && p.split('=').next() != Some(nome))
        .map(str::to_owned)
        .collect();
    partes.push(format!("{nome}={valor}"));
    chave.set_value("DirectXUserGlobalSettings", &(partes.join(";") + ";"))
}

/// Interruptor de uma opção do DirectX: `$aplicado` é o valor da mudança.
macro_rules! directx {
    ($ler:ident, $gravar:ident, $nome:literal, $aplicado:literal) => {
        fn $ler() -> bool {
            opcao_directx($nome) == Some($aplicado)
        }
        fn $gravar(aplicar: bool) -> std::io::Result<()> {
            gravar_directx($nome, if aplicar { $aplicado } else { 1 - $aplicado })
        }
    };
}

directx!(ler_janela, gravar_janela, "SwapEffectUpgradeEnable", 1);
directx!(ler_vrr, gravar_vrr, "VRROptimizeEnable", 1);
directx!(ler_hdr, gravar_hdr, "AutoHDREnable", 0);

const GAME_CONFIG: &str = r"System\GameConfigStore";

const GRAFICOS: Secao = Secao {
    titulo: "Elementos gráficos",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "hags",
            nome: "Agendamento de GPU acelerado por hardware",
            descricao: "A placa de vídeo organiza a própria memória, em vez do processador. Pode reduzir a latência.",
            aviso: Some("Vale depois de reiniciar. Precisa de placa e driver compatíveis."),
            controle: Controle::Lista {
                opcoes: &[
                    Opcao { nome: "Padrão do driver", valores: &[valor(Maquina, r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", Ausente)], confirmar: None },
                    Opcao { nome: "Ligado", valores: &[valor(Maquina, r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", Numero(2))], confirmar: None },
                    Opcao { nome: "Desligado", valores: &[valor(Maquina, r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", Numero(1))], confirmar: None },
                ],
                padrao: 0,
                sem_volta: None,
            },
        },
        Linha {
            id: "otimizacoes-janela",
            nome: "Ativar as otimizações para jogos em janela",
            descricao: "Jogos em janela ou sem borda passam a ter latência parecida com a de tela cheia.",
            aviso: None,
            controle: Controle::Funcao { ler: ler_janela, aplicar: gravar_janela, confirmar: None },
        },
        Linha {
            id: "vrr",
            nome: "Ativar o VRR para jogos antigos",
            descricao: "Usa a taxa variável do monitor (G-Sync, FreeSync) também em jogos antigos com DirectX 10 e 11.",
            aviso: Some("Só faz diferença com monitor com taxa variável."),
            controle: Controle::Funcao { ler: ler_vrr, aplicar: gravar_vrr, confirmar: None },
        },
        Linha {
            id: "hdr-automatico",
            nome: "Desativar o HDR automático",
            descricao: "O Windows para de converter jogos antigos para HDR.",
            aviso: Some("Só faz diferença com monitor HDR."),
            controle: Controle::Funcao { ler: ler_hdr, aplicar: gravar_hdr, confirmar: None },
        },
        Linha {
            id: "tela-cheia",
            nome: "Desativar as otimizações de tela cheia",
            descricao: "Jogos em tela cheia usam o modo exclusivo antigo, em vez do modo híbrido do Windows.",
            aviso: Some("Em alguns jogos melhora a latência; em outros, a troca de janela (Alt+Tab) fica mais lenta."),
            controle: Controle::Interruptor {
                pares: &[
                    par(Usuario, GAME_CONFIG, "GameDVR_FSEBehaviorMode", Numero(0), Numero(2)),
                    par(Usuario, GAME_CONFIG, "GameDVR_HonorUserFSEBehaviorMode", Numero(0), Numero(1)),
                    par(Usuario, GAME_CONFIG, "GameDVR_FSEBehavior", Ausente, Numero(2)),
                    par(Usuario, GAME_CONFIG, "GameDVR_DXGIHonorFSEWindowsCompatible", Numero(0), Numero(1)),
                ],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "mpo",
            nome: "Desativar o MPO",
            descricao: "Desliga as camadas de imagem múltiplas (Multiplane Overlay), causa comum de tela piscando e travadinhas com dois monitores.",
            aviso: Some("Use só se tiver esses problemas. Vale depois de reiniciar."),
            controle: Controle::Interruptor {
                pares: &[par(Maquina, r"SOFTWARE\Microsoft\Windows\Dwm", "OverlayTestMode", Ausente, Numero(5))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
    ],
};

fn nvidia_instalada() -> bool {
    winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
        .open_subkey(r"SYSTEM\CurrentControlSet\Services\nvlddmkm")
        .is_ok()
}

const NVIDIA: Secao = Secao {
    titulo: "NVIDIA",
    filhas: &[],
    requisito: Some((nvidia_instalada, "Sem driver da NVIDIA: estas opções não fazem diferença neste PC.")),
    destravam: &[],
    linhas: &[Linha {
        id: "nitidez-nvidia",
        nome: "Usar a nitidez antiga da NVIDIA",
        descricao: "Traz de volta a opção \"Nitidez de imagem\" antiga no Painel de Controle da NVIDIA.",
        aviso: Some("Vale depois de reiniciar."),
        controle: Controle::Interruptor {
            pares: &[par(Maquina, r"SYSTEM\CurrentControlSet\Services\nvlddmkm\FTS", "EnableGR535", Numero(1), Numero(0))],
            ausente_ligado: true,
            aplicar_liga: false,
            confirmar: None,
        },
    }],
};

// ---------- segurança ----------

const DEVICE_GUARD: &str = r"SYSTEM\CurrentControlSet\Control\DeviceGuard";

const SEGURANCA: Secao = Secao {
    titulo: "Segurança",
    filhas: &[("hvci", "vbs")],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "vbs",
            nome: "Desativar a segurança baseada em virtualização (VBS)",
            descricao: "Desliga a camada de proteção que roda o Windows dentro de uma máquina virtual. Pode aumentar o FPS.",
            aviso: Some("Deixa o PC menos protegido. Vale depois de reiniciar."),
            controle: Controle::Interruptor {
                pares: &[par(Maquina, DEVICE_GUARD, "EnableVirtualizationBasedSecurity", Ausente, Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: Some(
                    "Sem a VBS, o Windows perde uma proteção contra vírus que atacam o núcleo do sistema. Alguns anti-cheats podem exigir que ela esteja ligada. Tem certeza?",
                ),
            },
        },
        Linha {
            id: "hvci",
            nome: "Desativar a Integridade da memória",
            descricao: "Desliga a checagem dos drivers feita pela VBS (HVCI).",
            aviso: Some("Deixa o PC menos protegido. Vale depois de reiniciar."),
            controle: Controle::Interruptor {
                pares: &[par(Maquina, r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity", "Enabled", Ausente, Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: Some(
                    "Sem a Integridade da memória, drivers maliciosos ficam mais fáceis de carregar. Alguns anti-cheats podem exigir que ela esteja ligada. Tem certeza?",
                ),
            },
        },
    ],
};

// ---------- serviços ----------

/// Linha de serviço. `$padrao`: 2 Automático, 3 Manual, 4 Desativado.
macro_rules! servico {
    ($id:literal, $nome:literal, $descricao:literal, $aviso:expr, $servico:literal, $padrao:literal) => {
        Linha {
            id: $id,
            nome: $nome,
            descricao: $descricao,
            aviso: $aviso,
            controle: Controle::Servico { servico: $servico, padrao: $padrao },
        }
    };
}

const SERVICOS: Secao = Secao {
    titulo: "Serviços do sistema",
    filhas: &[("prefetch", "sysmain")],
    requisito: None,
    destravam: &[],
    linhas: &[
        servico!("sysmain", "SysMain", "Deixa na memória os programas que você mais usa, para abrirem mais rápido.", Some("Em HD comum (não SSD), desativar pode deixar a abertura dos programas mais lenta."), "SysMain", 2),
        Linha {
            id: "prefetch",
            nome: "Desativar a pré-busca (Prefetch)",
            descricao: "O Windows para de anotar quais arquivos cada programa usa ao abrir.",
            aviso: Some("Em HD comum, a abertura dos programas pode ficar mais lenta."),
            controle: Controle::Interruptor {
                pares: &[par(Maquina, r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters", "EnablePrefetcher", Numero(3), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        servico!("wsearch", "Windows Search", "Indexa os arquivos para a pesquisa do Iniciar e do Explorador.", Some("Desativado, a pesquisa de arquivos fica bem mais lenta."), "WSearch", 2),
        servico!("spooler", "Spooler de impressão", "Fila de impressão.", Some("Desativado, não dá para imprimir nem salvar em PDF pela impressora."), "Spooler", 2),
        servico!("diagtrack", "Telemetria (DiagTrack)", "Envia dados de uso e diagnóstico para a Microsoft.", None, "DiagTrack", 2),
        servico!("cdpsvc", "Plataforma de Dispositivos Conectados", "Liga o PC a celulares e outros dispositivos.", Some("Desativado, a Luz noturna e o compartilhamento por proximidade podem parar."), "CDPSvc", 2),
        servico!("pcasvc", "Assistente de Compatibilidade de Programas", "Avisa quando um programa antigo tem problemas de compatibilidade.", None, "PcaSvc", 2),
        servico!("wersvc", "Relatório de Erros do Windows", "Envia para a Microsoft os relatórios quando um programa trava.", None, "WerSvc", 3),
        servico!("lfsvc", "Localização geográfica", "Informa a localização do PC aos apps.", Some("Desativado, o fuso horário automático e o clima local param."), "lfsvc", 3),
        servico!("retaildemo", "Modo de demonstração de loja", "Usado só em PCs de demonstração em lojas.", None, "RetailDemo", 3),
        servico!("wisvc", "Windows Insider", "Necessário só para participar do programa Windows Insider.", None, "wisvc", 3),
        servico!("tapisrv", "Telefonia", "Suporte a modems e telefonia antiga.", None, "TapiSrv", 3),
        servico!("wallet", "Carteira", "Usado pela carteira de pagamentos do Windows.", None, "WalletService", 3),
        servico!("scardsvr", "Cartão inteligente", "Leitores de cartão inteligente (smart card).", Some("Precisa ficar ligado se você usa certificado digital em cartão ou token."), "SCardSvr", 3),
        servico!("mapsbroker", "Mapas baixados", "Atualiza os mapas offline do app Mapas.", None, "MapsBroker", 2),
        servico!("fax", "Fax", "Envio e recebimento de fax.", None, "Fax", 3),
        servico!("wmpnetwork", "Compartilhamento do Windows Media Player", "Compartilha as bibliotecas do Windows Media Player na rede.", None, "WMPNetworkSvc", 3),
        servico!("openxr", "Realidade Misturada (OpenXR)", "Suporte a óculos de realidade misturada.", None, "MixedRealityOpenXRSvc", 3),
        servico!("icssvc", "Hotspot móvel", "Compartilha a internet do PC por Wi-Fi.", None, "icssvc", 3),
        servico!("smsrouter", "Roteador de SMS", "Encaminha mensagens SMS de celulares ligados ao PC.", None, "SmsRouter", 3),
        servico!("wpcmonsvc", "Controles parentais", "Aplica os limites da Família Microsoft.", Some("Precisa ficar ligado se a conta usa controle parental."), "WpcMonSvc", 3),
        servico!("semgrsvc", "Pagamentos e NFC", "Pagamentos por aproximação e elementos seguros (NFC/SE).", None, "SEMgrSvc", 3),
    ],
};

// ---------- tarefas agendadas ----------

macro_rules! tarefa {
    ($id:literal, $nome:literal, $descricao:literal, $caminho:literal) => {
        Linha {
            id: $id,
            nome: $nome,
            descricao: $descricao,
            aviso: None,
            controle: Controle::Tarefa { caminho: $caminho, confirmar: None },
        }
    };
}

const TAREFAS: Secao = Secao {
    titulo: "Tarefas agendadas",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        tarefa!("tarefa-consolidator", "Desativar a coleta do Programa de Experiência do Cliente", "Junta dados de uso e manda para a Microsoft.", r"\Microsoft\Windows\Customer Experience Improvement Program\Consolidator"),
        tarefa!("tarefa-usbceip", "Desativar a coleta de dados de USB", "Coleta dados de uso dos aparelhos USB para a Microsoft.", r"\Microsoft\Windows\Customer Experience Improvement Program\UsbCeip"),
        tarefa!("tarefa-disco", "Desativar o coletor de diagnóstico de disco", "Envia para a Microsoft informações de problemas do disco.", r"\Microsoft\Windows\DiskDiagnostic\Microsoft-Windows-DiskDiagnosticDataCollector"),
        tarefa!("tarefa-dmclient", "Desativar o envio de opiniões", "Tarefa do app Hub de Comentários.", r"\Microsoft\Windows\Feedback\Siuf\DmClient"),
        tarefa!("tarefa-dmclient-cenarios", "Desativar o download de cenários de opinião", "Baixa pesquisas do Hub de Comentários.", r"\Microsoft\Windows\Feedback\Siuf\DmClientOnScenarioDownload"),
        tarefa!("tarefa-wer", "Desativar a fila de relatórios de erro", "Envia os relatórios de erro guardados para a Microsoft.", r"\Microsoft\Windows\Windows Error Reporting\QueueReporting"),
        tarefa!("tarefa-appraiser", "Desativar o avaliador de compatibilidade", "Analisa os programas instalados e envia dados de compatibilidade para a Microsoft.", r"\Microsoft\Windows\Application Experience\Microsoft Compatibility Appraiser Exp"),
        tarefa!("tarefa-marebackup", "Desativar o backup de dados de compatibilidade", "Copia dados de compatibilidade de apps (MareBackup).", r"\Microsoft\Windows\Application Experience\MareBackup"),
        tarefa!("tarefa-startupapp", "Desativar a análise dos apps de inicialização", "Mede quanto cada app atrasa a inicialização.", r"\Microsoft\Windows\Application Experience\StartupAppTask"),
        tarefa!("tarefa-mapas", "Desativar a atualização de mapas", "Atualiza os mapas offline.", r"\Microsoft\Windows\Maps\MapsUpdateTask"),
        Linha {
            id: "tarefa-autochk",
            nome: "Desativar o Proxy do AutoChk",
            descricao: "Envia dados da checagem de disco (chkdsk) para a Microsoft.",
            aviso: Some("É melhor manter: ajuda a diagnosticar o disco depois de quedas de energia."),
            controle: Controle::Tarefa {
                caminho: r"\Microsoft\Windows\Autochk\Proxy",
                confirmar: Some("Esta tarefa ajuda a diagnosticar o disco depois de quedas de energia. Tem certeza?"),
            },
        },
        tarefa!("tarefa-familia", "Desativar o monitor de segurança da família", "Usado pelos controles da Família Microsoft.", r"\Microsoft\Windows\Shell\FamilySafetyMonitor"),
        tarefa!("tarefa-energia", "Desativar o diagnóstico de eficiência de energia", "Analisa o consumo de energia do PC de tempos em tempos.", r"\Microsoft\Windows\Power Efficiency Diagnostics\AnalyzeSystem"),
    ],
};

// ---------- efeitos visuais ----------
// A maioria muda pelo próprio Windows (SystemParametersInfo), que grava no
// registro e já vale na hora, como na janela "Opções de desempenho".

const GRAVAR_E_AVISAR: u32 = SPIF_UPDATEINIFILE | SPIF_SENDCHANGE;

fn resultado(ok: i32) -> std::io::Result<()> {
    if ok != 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
}

/// Efeito lido por ponteiro e gravado no próprio ponteiro (a maioria).
macro_rules! efeito {
    ($ler:ident, $gravar:ident, $pegar:literal, $mudar:literal) => {
        fn $ler() -> bool {
            let mut ligado = 0i32;
            // SAFETY: o Windows escreve um BOOL na variável local.
            unsafe { SystemParametersInfoW($pegar, 0, (&raw mut ligado).cast(), 0) != 0 && ligado == 0 }
        }
        fn $gravar(desligar: bool) -> std::io::Result<()> {
            // SAFETY: nestes ajustes o valor vai no lugar do ponteiro.
            resultado(unsafe { SystemParametersInfoW($mudar, 0, usize::from(!desligar) as *mut _, GRAVAR_E_AVISAR) })
        }
    };
}

/// Efeito gravado pelo primeiro número (arrastar janelas, suavizar fontes).
macro_rules! efeito_numero {
    ($ler:ident, $gravar:ident, $pegar:literal, $mudar:literal) => {
        fn $ler() -> bool {
            let mut ligado = 0i32;
            // SAFETY: o Windows escreve um BOOL na variável local.
            unsafe { SystemParametersInfoW($pegar, 0, (&raw mut ligado).cast(), 0) != 0 && ligado == 0 }
        }
        fn $gravar(desligar: bool) -> std::io::Result<()> {
            // SAFETY: o valor vai no primeiro número; o ponteiro fica vazio.
            resultado(unsafe { SystemParametersInfoW($mudar, u32::from(!desligar), std::ptr::null_mut(), GRAVAR_E_AVISAR) })
        }
    };
}

efeito!(ler_animar_controles, gravar_animar_controles, 0x1042, 0x1043);
efeito!(ler_menus, gravar_menus, 0x1002, 0x1003);
efeito!(ler_dicas, gravar_dicas, 0x1016, 0x1017);
efeito!(ler_selecao, gravar_selecao, 0x1014, 0x1015);
efeito!(ler_caixas, gravar_caixas, 0x1004, 0x1005);
efeito!(ler_rolagem, gravar_rolagem, 0x1006, 0x1007);
efeito!(ler_sombra_ponteiro, gravar_sombra_ponteiro, 0x101A, 0x101B);
efeito!(ler_sombra_janelas, gravar_sombra_janelas, 0x1024, 0x1025);
efeito_numero!(ler_arrastar, gravar_arrastar, 0x0026, 0x0025);
efeito_numero!(ler_fontes, gravar_fontes, 0x004A, 0x004B);

/// Animação ao minimizar e maximizar janelas.
fn ler_minimizar() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::ANIMATIONINFO;
    let mut info = ANIMATIONINFO { cbSize: size_of::<ANIMATIONINFO>() as u32, iMinAnimate: 0 };
    // SAFETY: estrutura local com o tamanho preenchido.
    unsafe { SystemParametersInfoW(0x0048, info.cbSize, (&raw mut info).cast(), 0) != 0 && info.iMinAnimate == 0 }
}

fn gravar_minimizar(desligar: bool) -> std::io::Result<()> {
    use windows_sys::Win32::UI::WindowsAndMessaging::ANIMATIONINFO;
    let mut info = ANIMATIONINFO { cbSize: size_of::<ANIMATIONINFO>() as u32, iMinAnimate: i32::from(!desligar) };
    // SAFETY: estrutura local com o tamanho preenchido.
    resultado(unsafe { SystemParametersInfoW(0x0049, info.cbSize, (&raw mut info).cast(), GRAVAR_E_AVISAR) })
}

/// Linha de efeito visual mudado pelo Windows.
macro_rules! linha_efeito {
    ($id:literal, $nome:literal, $descricao:literal, $ler:ident, $gravar:ident) => {
        Linha {
            id: $id,
            nome: $nome,
            descricao: $descricao,
            aviso: None,
            controle: Controle::Funcao { ler: $ler, aplicar: $gravar, confirmar: None },
        }
    };
}

/// Linha de efeito visual guardado só no registro do Explorador.
macro_rules! efeito_registro {
    ($id:literal, $nome:literal, $descricao:literal, $chave:expr, $valor:literal, $ligado:literal, $desligado:literal) => {
        Linha {
            id: $id,
            nome: $nome,
            descricao: $descricao,
            aviso: Some("Vale depois de sair e entrar na conta."),
            controle: Controle::Interruptor {
                pares: &[par(Usuario, $chave, $valor, Numero($ligado), Numero($desligado))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        }
    };
}

const AVANCADO: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";

const EFEITOS: Secao = Secao {
    titulo: "Efeitos visuais",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "efeitos-todos",
            nome: "Desativar todos os efeitos abaixo",
            descricao: "Aplica ou desfaz de uma vez todos os efeitos desta seção.",
            aviso: Some("A suavização das fontes fica de fora: sem ela, o texto fica serrilhado."),
            controle: Controle::Todos,
        },
        linha_efeito!("animar-controles", "Desativar a animação de controles", "Animações de botões e outros elementos dentro das janelas.", ler_animar_controles, gravar_animar_controles),
        linha_efeito!("animar-janelas", "Desativar a animação ao minimizar e maximizar", "As janelas abrem e fecham sem animação.", ler_minimizar, gravar_minimizar),
        efeito_registro!("animar-barra", "Desativar as animações da barra de tarefas", "Animações dos ícones da barra de tarefas.", AVANCADO, "TaskbarAnimations", 1, 0),
        efeito_registro!("peek", "Desativar o Peek", "Espiar a área de trabalho ao passar o mouse no canto da barra de tarefas.", r"Software\Microsoft\Windows\DWM", "EnableAeroPeek", 1, 0),
        linha_efeito!("animar-menus", "Desativar o efeito ao abrir menus", "Os menus aparecem na hora, sem esmaecer nem deslizar.", ler_menus, gravar_menus),
        linha_efeito!("animar-dicas", "Desativar o efeito das dicas", "As dicas aparecem na hora, sem esmaecer nem deslizar.", ler_dicas, gravar_dicas),
        linha_efeito!("esmaecer-selecao", "Desativar o esmaecer depois do clique", "Os itens de menu somem na hora depois de clicados.", ler_selecao, gravar_selecao),
        linha_efeito!("animar-caixas", "Desativar o deslizar das caixas de seleção", "As listas suspensas abrem na hora.", ler_caixas, gravar_caixas),
        linha_efeito!("rolagem-suave", "Desativar a rolagem suave das listas", "As listas rolam em saltos, sem animação.", ler_rolagem, gravar_rolagem),
        linha_efeito!("sombra-ponteiro", "Desativar a sombra do ponteiro", "Tira a sombra embaixo do ponteiro do mouse.", ler_sombra_ponteiro, gravar_sombra_ponteiro),
        linha_efeito!("sombra-janelas", "Desativar as sombras das janelas", "Tira a sombra em volta das janelas.", ler_sombra_janelas, gravar_sombra_janelas),
        efeito_registro!("sombra-icones", "Desativar a sombra nos nomes dos ícones", "Tira a sombra do texto dos ícones da área de trabalho.", AVANCADO, "ListviewShadow", 1, 0),
        efeito_registro!("selecao-translucida", "Desativar o retângulo de seleção translúcido", "A seleção com o mouse vira só um contorno.", AVANCADO, "ListviewAlphaSelect", 1, 0),
        efeito_registro!("miniaturas", "Mostrar ícones em vez de miniaturas", "O Explorador para de gerar miniaturas de fotos e vídeos.", AVANCADO, "IconsOnly", 0, 1),
        linha_efeito!("arrastar-janelas", "Desativar o conteúdo ao arrastar janelas", "Ao arrastar, só o contorno da janela se move.", ler_arrastar, gravar_arrastar),
        Linha {
            id: "suavizar-fontes",
            nome: "Desativar a suavização das fontes",
            descricao: "Desliga o ClearType e a suavização das bordas do texto.",
            aviso: Some("O texto fica serrilhado e mais difícil de ler."),
            controle: Controle::Funcao {
                ler: ler_fontes,
                aplicar: gravar_fontes,
                confirmar: Some("Sem a suavização, todo o texto do Windows fica serrilhado. Tem certeza?"),
            },
        },
    ],
};

// ---------- acessibilidade ----------

/// Atalho de teclado de um recurso de acessibilidade: o bit 4 de "Flags"
/// liga o atalho. Mexe só nesse bit e deixa os outros como estão.
fn ler_atalho(recurso: &str) -> bool {
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(format!(r"Control Panel\Accessibility\{recurso}"))
        .and_then(|k| k.get_value::<String, _>("Flags"))
        .ok()
        .and_then(|f| f.trim().parse::<u32>().ok())
        .is_some_and(|f| f & 4 == 0)
}

fn gravar_atalho(recurso: &str, desativar: bool) -> std::io::Result<()> {
    let (chave, _) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .create_subkey(format!(r"Control Panel\Accessibility\{recurso}"))?;
    let atual: u32 = chave.get_value::<String, _>("Flags").ok().and_then(|f| f.trim().parse().ok()).unwrap_or(0);
    let novo = if desativar { atual & !4 } else { atual | 4 };
    chave.set_value("Flags", &novo.to_string())
}

macro_rules! atalho {
    ($ler:ident, $gravar:ident, $recurso:literal) => {
        fn $ler() -> bool {
            ler_atalho($recurso)
        }
        fn $gravar(desativar: bool) -> std::io::Result<()> {
            gravar_atalho($recurso, desativar)
        }
    };
}

atalho!(ler_aderencia, gravar_aderencia, "StickyKeys");
atalho!(ler_filtragem, gravar_filtragem, "Keyboard Response");
atalho!(ler_alternancia, gravar_alternancia, "ToggleKeys");
atalho!(ler_teclas_mouse, gravar_teclas_mouse, "MouseKeys");
atalho!(ler_contraste, gravar_contraste, "HighContrast");

macro_rules! linha_atalho {
    ($id:literal, $nome:literal, $descricao:literal, $ler:ident, $gravar:ident) => {
        Linha {
            id: $id,
            nome: $nome,
            descricao: $descricao,
            aviso: None,
            controle: Controle::Funcao { ler: $ler, aplicar: $gravar, confirmar: None },
        }
    };
}

const ACESSIBILIDADE: Secao = Secao {
    titulo: "Acessibilidade",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "barras-rolagem",
            nome: "Mostrar sempre as barras de rolagem",
            descricao: "As barras de rolagem não somem quando o mouse sai de cima.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Usuario, r"Control Panel\Accessibility", "DynamicScrollbars", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "atalho-narrador",
            nome: "Desativar o atalho do Narrador",
            descricao: "Win + Ctrl + Enter deixa de abrir o Narrador sem querer.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Usuario, r"Software\Microsoft\Narrator\NoRoam", "WinEnterLaunchEnabled", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        linha_atalho!("atalho-aderencia", "Desativar o atalho das Teclas de Aderência", "Apertar Shift 5 vezes deixa de abrir a janela no meio do jogo.", ler_aderencia, gravar_aderencia),
        linha_atalho!("atalho-filtragem", "Desativar o atalho das Teclas de Filtragem", "Segurar o Shift direito por 8 segundos deixa de ligar a filtragem.", ler_filtragem, gravar_filtragem),
        linha_atalho!("atalho-alternancia", "Desativar o atalho das Teclas de Alternância", "Segurar o Num Lock por 5 segundos deixa de ligar o aviso sonoro.", ler_alternancia, gravar_alternancia),
        linha_atalho!("atalho-teclas-mouse", "Desativar o atalho das Teclas do Mouse", "Alt + Shift esquerdos + Num Lock deixam de ligar o mouse pelo teclado.", ler_teclas_mouse, gravar_teclas_mouse),
        linha_atalho!("atalho-contraste", "Desativar o atalho do Alto Contraste", "Alt + Shift esquerdos + Print Screen deixam de ligar o alto contraste.", ler_contraste, gravar_contraste),
    ],
};
