//! Sessão "Privacidade e Segurança" da aba Ajustes.
//!
//! Cada linha diz quais valores do registro grava. Nos pares, "ligado" é o
//! recurso do Windows funcionando. Na tela, o interruptor ligado quer dizer
//! que a mudança do nome da linha foi aplicada.

use crate::otimizacao::{
    Controle, Dado, Linha, Opcao, Raiz, Secao, Sessao, par, valor,
};
use Dado::{Ausente, Numero, Texto};
use Raiz::{Maquina, Usuario};

pub const SESSAO: Sessao = Sessao {
    titulo: "Privacidade e Segurança",
    secoes: &[SEGURANCA, CONTEUDO, TELA_BLOQUEIO, GERAL, FALA, ESCRITA, DIAGNOSTICO, PESQUISA, PERMISSOES, IA_WINDOWS, IA_EDGE, IA_OFFICE],
};

// ---------- Segurança ----------

const SISTEMA: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System";
const UAC_SEMPRE: &[crate::otimizacao::Valor] = &[
    valor(Maquina, SISTEMA, "ConsentPromptBehaviorAdmin", Numero(2)),
    valor(Maquina, SISTEMA, "PromptOnSecureDesktop", Numero(1)),
];
const UAC_PADRAO: &[crate::otimizacao::Valor] = &[
    valor(Maquina, SISTEMA, "ConsentPromptBehaviorAdmin", Numero(5)),
    valor(Maquina, SISTEMA, "PromptOnSecureDesktop", Numero(1)),
];
const UAC_SEM_ESCURECER: &[crate::otimizacao::Valor] = &[
    valor(Maquina, SISTEMA, "ConsentPromptBehaviorAdmin", Numero(5)),
    valor(Maquina, SISTEMA, "PromptOnSecureDesktop", Numero(0)),
];
const UAC_NUNCA: &[crate::otimizacao::Valor] = &[
    valor(Maquina, SISTEMA, "ConsentPromptBehaviorAdmin", Numero(0)),
    valor(Maquina, SISTEMA, "PromptOnSecureDesktop", Numero(0)),
];

const CI: &str = r"SYSTEM\CurrentControlSet\Control\CI\Policy";
const POWERSHELL: &str = r"SOFTWARE\Microsoft\PowerShell\1\ShellIds\Microsoft.PowerShell";
const EXPLORER_MAQUINA: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer";

const SEGURANCA: Secao = Secao {
    titulo: "Segurança",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "uac",
            nome: "Nível do Controle de Conta de Usuário",
            descricao: "Quando o Windows avisa antes de um programa fazer mudanças como administrador.",
            aviso: None,
            controle: Controle::Lista {
                opcoes: &[
                    Opcao { nome: "Sempre notificar", valores: UAC_SEMPRE, confirmar: None },
                    Opcao { nome: "Notificar (padrão)", valores: UAC_PADRAO, confirmar: None },
                    Opcao { nome: "Notificar sem escurecer a tela", valores: UAC_SEM_ESCURECER, confirmar: None },
                    Opcao {
                        nome: "Nunca notificar",
                        valores: UAC_NUNCA,
                        confirmar: Some(
                            "Com \"Nunca notificar\", qualquer programa pode virar administrador \
                             sem perguntar, inclusive um vírus. Tem certeza?",
                        ),
                    },
                ],
                padrao: 1,
                sem_volta: None,
            },
        },
        Linha {
            id: "ingresso-trabalho",
            nome: "Bloquear avisos de ingresso no local de trabalho",
            descricao: "Para os avisos \"Permitir que minha organização gerencie meu dispositivo\" em todo o Windows.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Maquina, r"SOFTWARE\Policies\Microsoft\Windows\WorkplaceJoin", "BlockAADWorkplaceJoin", Ausente, Numero(1))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "bitlocker-automatico",
            nome: "Impedir a criptografia automática do BitLocker",
            descricao: "O Windows não criptografa mais o disco sozinho. Não muda nada se o disco já estiver criptografado.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Maquina, r"SYSTEM\CurrentControlSet\Control\BitLocker", "PreventDeviceEncryption", Ausente, Numero(1))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "wpbt",
            nome: "Bloquear programas do firmware (WPBT)",
            descricao: "Impede o fabricante do PC de instalar programas e drivers próprios pela placa-mãe. Vale depois de reiniciar.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Maquina, r"SYSTEM\CurrentControlSet\Control\Session Manager", "DisableWpbtExecution", Ausente, Numero(1))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "sensor-wifi",
            nome: "Desativar o Sensor de Wi-Fi",
            descricao: "Não compartilha senhas de Wi-Fi com contatos nem conecta sozinho em redes abertas sugeridas.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[
                    par(Maquina, r"SOFTWARE\Microsoft\PolicyManager\default\WiFi\AllowAutoConnectToWiFiSenseHotspots", "value", Numero(1), Numero(0)),
                    par(Maquina, r"SOFTWARE\Microsoft\PolicyManager\default\WiFi\AllowWiFiHotSpotReporting", "value", Numero(1), Numero(0)),
                ],
                ausente_ligado: false,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "manutencao-automatica",
            nome: "Desativar a manutenção automática",
            descricao: "Para as tarefas que o Windows roda com o PC parado, como otimizar o disco e procurar problemas.",
            aviso: Some("Também para a otimização automática do disco."),
            controle: Controle::Interruptor {
                pares: &[par(Maquina, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Schedule\Maintenance", "MaintenanceDisabled", Ausente, Numero(1))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "relatorio-erros",
            nome: "Desativar o relatório de erros",
            descricao: "Não envia para a Microsoft informações sobre programas que travam ou fecham com erro.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[
                    par(Maquina, r"SOFTWARE\Policies\Microsoft\Windows\Windows Error Reporting", "Disabled", Ausente, Numero(1)),
                    par(Maquina, r"SOFTWARE\Microsoft\Windows\Windows Error Reporting", "Disabled", Numero(0), Numero(1)),
                ],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "assistencia-remota",
            nome: "Desativar a Assistência Remota",
            descricao: "Ninguém consegue se conectar ao seu PC pela Assistência Remota para dar suporte.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Maquina, r"SYSTEM\CurrentControlSet\Control\Remote Assistance", "fAllowToGetHelp", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "controle-inteligente",
            nome: "Controle inteligente de aplicativos",
            descricao: "Bloqueia programas desconhecidos ou potencialmente perigosos antes de abrirem.",
            aviso: Some("Depois de desligado, só volta reinstalando o Windows."),
            controle: Controle::Lista {
                opcoes: &[
                    Opcao { nome: "Ligado", valores: &[valor(Maquina, CI, "VerifiedAndReputablePolicyState", Numero(1))], confirmar: None },
                    Opcao { nome: "Avaliação", valores: &[valor(Maquina, CI, "VerifiedAndReputablePolicyState", Numero(2))], confirmar: None },
                    Opcao {
                        nome: "Desligado",
                        valores: &[valor(Maquina, CI, "VerifiedAndReputablePolicyState", Numero(0))],
                        confirmar: Some(
                            "Depois de desligado, o Controle inteligente de aplicativos não liga \
                             de novo, nem por aqui nem pelo Windows. Só volta reinstalando o \
                             Windows. Tem certeza?",
                        ),
                    },
                ],
                padrao: 2,
                sem_volta: Some(2),
            },
        },
        Linha {
            id: "modo-desenvolvedor",
            nome: "Ativar o modo de desenvolvedor",
            descricao: "Permite instalar aplicativos de qualquer origem, inclusive arquivos avulsos.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Maquina, r"SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock", "AllowDevelopmentWithoutDevLicense", Numero(1), Numero(0))],
                ausente_ligado: false,
                aplicar_liga: true,
                confirmar: None,
            },
        },
        Linha {
            id: "politica-powershell",
            nome: "Política de execução do PowerShell",
            descricao: "Quais scripts do PowerShell podem rodar neste PC.",
            aviso: None,
            controle: Controle::Lista {
                opcoes: &[
                    Opcao { nome: "Restrito (padrão)", valores: &[valor(Maquina, POWERSHELL, "ExecutionPolicy", Texto("Restricted"))], confirmar: None },
                    Opcao { nome: "Só assinados", valores: &[valor(Maquina, POWERSHELL, "ExecutionPolicy", Texto("AllSigned"))], confirmar: None },
                    Opcao { nome: "Assinado remotamente", valores: &[valor(Maquina, POWERSHELL, "ExecutionPolicy", Texto("RemoteSigned"))], confirmar: None },
                    Opcao {
                        nome: "Sem restrição",
                        valores: &[valor(Maquina, POWERSHELL, "ExecutionPolicy", Texto("Unrestricted"))],
                        confirmar: Some("Scripts baixados da internet vão poder rodar só com um aviso. Tem certeza?"),
                    },
                    Opcao {
                        nome: "Ignorar (Bypass)",
                        valores: &[valor(Maquina, POWERSHELL, "ExecutionPolicy", Texto("Bypass"))],
                        confirmar: Some("Qualquer script vai rodar sem nenhum aviso. Tem certeza?"),
                    },
                ],
                padrao: 0,
                sem_volta: None,
            },
        },
        Linha {
            id: "origem-apps",
            nome: "Escolher onde obter aplicativos",
            descricao: "Permitir apps de qualquer lugar ou limitar as instalações à Microsoft Store.",
            aviso: None,
            controle: Controle::Lista {
                opcoes: &[
                    Opcao { nome: "Qualquer lugar", valores: &[valor(Maquina, EXPLORER_MAQUINA, "AicEnabled", Texto("Anywhere"))], confirmar: None },
                    Opcao { nome: "Qualquer lugar, avisando se há na Store", valores: &[valor(Maquina, EXPLORER_MAQUINA, "AicEnabled", Texto("Recommendations"))], confirmar: None },
                    Opcao { nome: "Avisar antes de instalar fora da Store", valores: &[valor(Maquina, EXPLORER_MAQUINA, "AicEnabled", Texto("PreferStore"))], confirmar: None },
                    Opcao {
                        nome: "Só da Microsoft Store",
                        valores: &[valor(Maquina, EXPLORER_MAQUINA, "AicEnabled", Texto("StoreOnly"))],
                        confirmar: Some("Programas baixados de sites (Chrome, Discord, jogos...) não vão mais instalar. Tem certeza?"),
                    },
                ],
                padrao: 0,
                sem_volta: None,
            },
        },
    ],
};

// ---------- Conteúdo e publicidade ----------

const CDM: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";

/// Interruptor de um valor do ContentDeliveryManager (1 ligado, 0 desligado).
macro_rules! cdm {
    ($id:literal, $nome:literal, $descricao:literal, $valor:literal) => {
        Linha {
            id: $id,
            nome: $nome,
            descricao: $descricao,
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Usuario, CDM, $valor, Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        }
    };
}

const CONTEUDO: Secao = Secao {
    titulo: "Conteúdo e publicidade",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "conteudo-todos",
            nome: "Bloquear anúncios, sugestões e conteúdo promocional",
            descricao: "Aplica ou desfaz de uma vez todas as opções abaixo.",
            aviso: None,
            controle: Controle::Todos,
        },
        cdm!("entrega-conteudo", "Bloquear a entrega de conteúdo", "O Windows não baixa conteúdo promocional nem instala sozinho apps sugeridos.", "ContentDeliveryAllowed"),
        cdm!("conteudo-assinado", "Bloquear conteúdo assinado", "Corta o conteúdo promocional da Microsoft e de parceiros em todo o Windows.", "SubscribedContentEnabled"),
        cdm!("gerenciamento-recursos", "Bloquear recursos promocionais", "Desativa recursos promocionais e instalações automáticas de apps.", "FeatureManagementEnabled"),
        cdm!("pouso-suave", "Desativar dicas do Windows", "Para as dicas e notificações sobre recursos do Windows enquanto você usa o PC.", "SoftLandingEnabled"),
        cdm!("apps-fabricante", "Bloquear apps do fabricante", "O fabricante do PC não instala mais programas extras sozinho.", "OemPreInstalledAppsEnabled"),
        cdm!("apps-sugeridos", "Bloquear apps sugeridos", "A Microsoft não instala mais sozinha apps sugeridos, como jogos no Iniciar.", "PreInstalledAppsEnabled"),
        cdm!("historico-apps", "Parar de rastrear apps pré-instalados", "Não registra mais se os apps pré-instalados já foram ativados.", "PreInstalledAppsEverEnabled"),
        cdm!("instalacao-silenciosa", "Bloquear instalação silenciosa de apps", "Apps não são mais instalados escondidos, em segundo plano.", "SilentInstalledAppsEnabled"),
    ],
};

// ---------- Fala ----------

const FALA: Secao = Secao {
    titulo: "Fala",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[Linha {
        id: "fala-online",
        nome: "Desativar o reconhecimento de fala online",
        descricao: "A voz não é mais enviada para a nuvem da Microsoft. Ditado e apps de voz usam só o reconhecimento do próprio PC.",
        aviso: Some("O ditado (Windows + H) pode ficar menos preciso ou indisponível em alguns idiomas."),
        controle: Controle::Interruptor {
            pares: &[par(Usuario, r"Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy", "HasAccepted", Numero(1), Numero(0))],
            ausente_ligado: false,
            aplicar_liga: false,
            confirmar: None,
        },
    },
    Linha {
        id: "narrador-online",
        nome: "Desativar os serviços online do Narrador",
        descricao: "O Narrador deixa de usar a nuvem para descrever imagens e ler títulos e links populares.",
        aviso: Some("Só faz diferença para quem usa o Narrador, o leitor de tela do Windows."),
        controle: Controle::Interruptor {
            pares: &[par(Usuario, NARRADOR, "OnlineServicesEnabled", Numero(1), Numero(0))],
            ausente_ligado: false,
            aplicar_liga: false,
            confirmar: None,
        },
    },
    Linha {
        id: "narrador-scripts",
        nome: "Desativar os scripts do Narrador",
        descricao: "O Narrador deixa de rodar scripts de automação.",
        aviso: Some("Só faz diferença para quem usa o Narrador, o leitor de tela do Windows."),
        controle: Controle::Interruptor {
            pares: &[par(Usuario, NARRADOR, "ScriptingEnabled", Numero(1), Numero(0))],
            ausente_ligado: false,
            aplicar_liga: false,
            confirmar: None,
        },
    }],
};

const NARRADOR: &str = r"Software\Microsoft\Narrator\NoRoam";

// ---------- Escrita e digitação ----------

const ENTRADA: &str = r"Software\Microsoft\InputPersonalization";

const ESCRITA: Secao = Secao {
    titulo: "Escrita e digitação",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[Linha {
        id: "dicionario-pessoal",
        nome: "Desativar o dicionário personalizado",
        descricao: "O Windows para de aprender palavras com o que você digita e escreve à mão, e de usar seus contatos para isso.",
        aviso: Some("O Windows pode apagar as palavras que já aprendeu. Ligar de novo não traz elas de volta."),
        controle: Controle::Interruptor {
            pares: &[
                par(Usuario, ENTRADA, "RestrictImplicitTextCollection", Numero(0), Numero(1)),
                par(Usuario, ENTRADA, "RestrictImplicitInkCollection", Numero(0), Numero(1)),
                par(Usuario, r"Software\Microsoft\InputPersonalization\TrainedDataStore", "HarvestContacts", Numero(1), Numero(0)),
                par(Usuario, r"Software\Microsoft\Personalization\Settings", "AcceptedPrivacyPolicy", Numero(1), Numero(0)),
            ],
            ausente_ligado: true,
            aplicar_liga: false,
            confirmar: None,
        },
    }],
};

// ---------- Tela de bloqueio ----------

const POLITICAS_USUARIO: &str = r"Software\Microsoft\Windows\CurrentVersion\Policies\System";

const TELA_BLOQUEIO: Secao = Secao {
    titulo: "Tela de bloqueio",
    filhas: &[("destaques-bloqueio", "bloqueio-pc"), ("curiosidades-bloqueio", "bloqueio-pc")],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "bloqueio-pc",
            nome: "Desativar o bloqueio do PC",
            descricao: "Ninguém consegue bloquear o PC com Windows + L, pelo menu Iniciar ou pelo Ctrl + Alt + Del.",
            aviso: Some("Quem sair da frente do computador deixa tudo aberto."),
            controle: Controle::Interruptor {
                pares: &[par(Usuario, POLITICAS_USUARIO, "DisableLockWorkstation", Ausente, Numero(1))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: Some(
                    "Sem o bloqueio, ninguém consegue bloquear o PC, nem com Windows + L. \
                     Quem sair da frente do computador deixa tudo aberto. Tem certeza?",
                ),
            },
        },
        Linha {
            id: "destaques-bloqueio",
            nome: "Desativar os Destaques do Windows",
            descricao: "A tela de bloqueio deixa de trocar de foto sozinha com imagens baixadas da Microsoft.",
            aviso: Some("Para voltar os Destaques, a seção Recomendados do menu Iniciar precisa estar ligada."),
            controle: Controle::Interruptor {
                pares: &[par(Usuario, CDM, "RotatingLockScreenEnabled", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "curiosidades-bloqueio",
            nome: "Desativar curiosidades e dicas",
            descricao: "Some o texto de curiosidades, dicas e propagandas por cima da tela de bloqueio.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[
                    par(Usuario, CDM, "RotatingLockScreenOverlayEnabled", Numero(1), Numero(0)),
                    par(Usuario, CDM, "SubscribedContent-338387Enabled", Numero(1), Numero(0)),
                ],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
    ],
};

// ---------- Geral ----------

const AVANCADO: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const POLITICAS_EXPLORER: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer";

const GERAL: Secao = Secao {
    titulo: "Geral",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "id-publicidade",
            nome: "Desativar o ID de publicidade",
            descricao: "Os apps deixam de usar um número seu para mostrar propaganda baseada no que você faz.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Usuario, r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "idiomas-sites",
            nome: "Esconder seus idiomas dos sites",
            descricao: "Os sites deixam de ver a sua lista de idiomas para escolher o conteúdo.",
            aviso: Some("Alguns sites podem abrir em inglês em vez de português."),
            controle: Controle::Interruptor {
                pares: &[par(Usuario, r"Control Panel\International\User Profile", "HttpAcceptLanguageOptOut", Ausente, Numero(1))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "acompanhar-apps",
            nome: "Parar de acompanhar os apps abertos",
            descricao: "O Iniciar e a pesquisa deixam de destacar os apps que você mais usa.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Usuario, AVANCADO, "Start_TrackProgs", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "sugestoes-configuracoes",
            nome: "Desativar sugestões no app Configurações",
            descricao: "Somem as dicas e propagandas dentro do app Configurações.",
            aviso: Some("Para voltar as sugestões, a seção Recomendados do menu Iniciar precisa estar ligada."),
            controle: Controle::Interruptor {
                pares: &[
                    par(Usuario, CDM, "SubscribedContent-338393Enabled", Numero(1), Numero(0)),
                    par(Usuario, CDM, "SubscribedContent-353694Enabled", Numero(1), Numero(0)),
                    par(Usuario, CDM, "SubscribedContent-353696Enabled", Numero(1), Numero(0)),
                ],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "inicio-configuracoes",
            nome: "Esconder a página Início do Configurações",
            descricao: "O app Configurações passa a abrir direto em Sistema, sem a página de recomendações.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Maquina, POLITICAS_EXPLORER, "SettingsPageVisibility", Ausente, Texto("hide:home"))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "notificacoes-conta",
            nome: "Desativar avisos de conta no Configurações",
            descricao: "Somem os pedidos para entrar de novo na conta, fazer backup e assinar serviços.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(
                    Usuario,
                    r"Software\Microsoft\Windows\CurrentVersion\SystemSettings\AccountNotifications",
                    "EnableAccountNotifications",
                    Numero(1),
                    Numero(0),
                )],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
    ],
};

// ---------- Diagnóstico e comentários ----------

const COLETA: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection";
const COLETA_POLITICA: &str = r"SOFTWARE\Policies\Microsoft\Windows\DataCollection";

const DIAGNOSTICO: Secao = Secao {
    titulo: "Diagnóstico e comentários",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "dados-diagnostico",
            nome: "Reduzir os dados de diagnóstico ao mínimo",
            descricao: "O Windows para de enviar os dados opcionais sobre uso e falhas. No Home e no Pro, o mínimo obrigatório continua sendo enviado.",
            aviso: Some("Quem participa do Programa Windows Insider precisa dos dados opcionais."),
            controle: Controle::Interruptor {
                pares: &[
                    par(Maquina, COLETA, "AllowTelemetry", Numero(3), Numero(1)),
                    par(Maquina, COLETA, "MaxTelemetryAllowed", Numero(3), Numero(1)),
                ],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "aprimorar-escrita",
            nome: "Parar de enviar dados de digitação e escrita à mão",
            descricao: "A Microsoft deixa de receber dados do que você digita e escreve com caneta para melhorar o reconhecimento.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Usuario, r"Software\Microsoft\Input\TIPC", "Enabled", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "experiencias-personalizadas",
            nome: "Desativar experiências personalizadas",
            descricao: "A Microsoft para de usar seus dados de diagnóstico para mostrar dicas, anúncios e recomendações.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(
                    Usuario,
                    r"Software\Microsoft\Windows\CurrentVersion\Privacy",
                    "TailoredExperiencesWithDiagnosticDataEnabled",
                    Numero(1),
                    Numero(0),
                )],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "pedidos-opiniao",
            nome: "Parar os pedidos de opinião do Windows",
            descricao: "Somem as janelinhas pedindo nota ou comentário sobre o Windows.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[
                    par(Usuario, r"Software\Microsoft\Siuf\Rules", "NumberOfSIUFInPeriod", Ausente, Numero(0)),
                    par(Maquina, COLETA_POLITICA, "DoNotShowFeedbackNotifications", Ausente, Numero(1)),
                ],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
    ],
};

// ---------- Pesquisa ----------

const BUSCA: &str = r"Software\Microsoft\Windows\CurrentVersion\SearchSettings";

/// Interruptor de um valor de SearchSettings (1 ligado, 0 desligado).
macro_rules! busca {
    ($id:literal, $nome:literal, $descricao:literal, $aviso:expr, $valor:literal) => {
        Linha {
            id: $id,
            nome: $nome,
            descricao: $descricao,
            aviso: $aviso,
            controle: Controle::Interruptor {
                pares: &[par(Usuario, BUSCA, $valor, Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        }
    };
}

const PESQUISA: Secao = Secao {
    titulo: "Pesquisa",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "pesquisa-internet",
            nome: "Tirar a pesquisa na internet do Iniciar",
            descricao: "O Iniciar e a barra de tarefas param de mostrar resultados e sugestões do Bing.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[
                    par(Usuario, r"Software\Microsoft\Windows\CurrentVersion\Search", "BingSearchEnabled", Numero(1), Numero(0)),
                    par(Usuario, BUSCA, "IsWebSuggestionsEnabled", Numero(1), Numero(0)),
                    par(Usuario, r"Software\Policies\Microsoft\Windows\Explorer", "DisableSearchBoxSuggestions", Ausente, Numero(1)),
                    par(Maquina, r"SOFTWARE\Policies\Microsoft\Windows\Explorer", "DisableSearchBoxSuggestions", Ausente, Numero(1)),
                ],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        busca!(
            "historico-pesquisa",
            "Desativar o histórico de pesquisa",
            "O Windows para de guardar o que você pesquisa neste PC para melhorar os resultados.",
            Some("Não apaga o histórico que já foi guardado. Para isso, use a linha de baixo."),
            "IsDeviceSearchHistoryEnabled"
        ),
        Linha {
            id: "limpar-historico",
            nome: "Limpar o histórico de pesquisa",
            descricao: "Abre a página do Windows com o botão \"Limpar histórico de pesquisa do dispositivo\".",
            aviso: None,
            controle: Controle::Abrir { texto: "Limpar histórico", endereco: "ms-settings:search-permissions" },
        },
        busca!(
            "destaques-pesquisa",
            "Desativar os destaques da pesquisa",
            "Somem as imagens e os assuntos do dia na caixa de pesquisa.",
            None,
            "IsDynamicSearchBoxEnabled"
        ),
        busca!(
            "sugestoes-loja",
            "Desativar sugestões da Microsoft Store",
            "A pesquisa para de sugerir apps da Store.",
            None,
            "IsStoreSuggestionsEnabled"
        ),
        busca!(
            "nuvem-conta",
            "Não pesquisar na nuvem da conta Microsoft",
            "A pesquisa para de mostrar resultados do OneDrive, Outlook e outros serviços da sua conta.",
            Some("Arquivos que estão só no OneDrive deixam de aparecer na pesquisa do Iniciar."),
            "IsMSACloudSearchEnabled"
        ),
        busca!(
            "nuvem-trabalho",
            "Não pesquisar na nuvem da conta de trabalho ou escola",
            "O mesmo, para contas corporativas ou de estudante.",
            None,
            "IsAADCloudSearchEnabled"
        ),
        Linha {
            id: "cortana",
            nome: "Desativar a Cortana",
            descricao: "Desliga a assistente de voz da Microsoft.",
            aviso: Some("No Windows 11 atual a Cortana já foi descontinuada; a opção quase não muda nada."),
            controle: Controle::Interruptor {
                pares: &[par(Maquina, r"SOFTWARE\Policies\Microsoft\Windows\Windows Search", "AllowCortana", Ausente, Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
    ],
};

// ---------- Permissões dos apps ----------

/// Permissão do Windows: a chave do PC (vale para todos) e a da conta.
/// "Allow" libera, "Deny" bloqueia.
macro_rules! permissao {
    ($id:literal, $nome:literal, $descricao:literal, $aviso:expr, $chave:literal, $confirmar:expr) => {
        Linha {
            id: $id,
            nome: $nome,
            descricao: $descricao,
            aviso: $aviso,
            controle: Controle::Interruptor {
                pares: &[
                    par(Maquina, concat!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\", $chave), "Value", Texto("Allow"), Texto("Deny")),
                    par(Usuario, concat!(r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\", $chave), "Value", Texto("Allow"), Texto("Deny")),
                ],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: $confirmar,
            },
        }
    };
}

const PERMISSOES: Secao = Secao {
    titulo: "Permissões dos apps",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        permissao!(
            "localizacao",
            "Bloquear a localização",
            "Nenhum app nem o Windows consegue saber onde o PC está.",
            Some("Param o fuso horário automático, o clima local e o \"Localizar meu dispositivo\"."),
            "location",
            Some("Sem a localização, o fuso horário automático, o clima local e o \"Localizar meu dispositivo\" param de funcionar. Tem certeza?")
        ),
        permissao!(
            "camera",
            "Bloquear a câmera",
            "Nenhum app consegue usar a câmera.",
            Some("Para o vídeo no Discord, no navegador e em qualquer outro app."),
            "webcam",
            Some("A câmera vai parar no Discord, no navegador (Meet, por exemplo) e em qualquer outro app. Tem certeza?")
        ),
        permissao!(
            "microfone",
            "Bloquear o microfone",
            "Nenhum app consegue usar o microfone.",
            Some("Para a voz no Discord, nos jogos e nas chamadas."),
            "microphone",
            Some("O microfone vai parar no Discord, nos jogos e em qualquer chamada. Tem certeza?")
        ),
        permissao!(
            "informacoes-conta",
            "Bloquear as informações da conta",
            "Os apps deixam de ver seu nome e sua foto da conta Microsoft.",
            None,
            "userAccountInformation",
            None
        ),
        permissao!(
            "diagnostico-apps",
            "Bloquear o diagnóstico de outros apps",
            "Um app deixa de ver informações de diagnóstico dos outros.",
            None,
            "appDiagnostics",
            None
        ),
        Linha {
            id: "backup-onedrive",
            nome: "Impedir o backup automático do OneDrive",
            descricao: "O OneDrive não consegue mais começar a copiar sozinho Documentos, Imagens e Área de Trabalho para a nuvem.",
            aviso: Some("Se o backup já estiver ligado, ele continua; isto só impede de ligar."),
            controle: Controle::Interruptor {
                pares: &[par(Maquina, r"SOFTWARE\Policies\Microsoft\OneDrive", "KFMBlockOptIn", Ausente, Numero(1))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
    ],
};

// ---------- IA do Windows ----------
// Nomes conferidos na documentação da Microsoft (Policy CSP WindowsAI e
// "Manage Recall"). O Copilot antigo (TurnOffWindowsCopilot) está marcado como
// obsoleto, mas ainda funciona em versões que o têm.

const IA: &str = r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI";
const COPILOT_POLITICA: &str = r"Software\Policies\Microsoft\Windows\WindowsCopilot";

const IA_WINDOWS: Secao = Secao {
    titulo: "IA do Windows",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "ia-windows-todos",
            nome: "Desativar toda a IA do Windows",
            descricao: "Aplica ou desfaz de uma vez todas as opções abaixo.",
            aviso: None,
            controle: Controle::Todos,
        },
        Linha {
            id: "copilot",
            nome: "Desativar o Windows Copilot",
            descricao: "Desliga o Copilot do Windows pela política oficial.",
            aviso: Some("A Microsoft marcou esta política como antiga; nas versões novas, as linhas de baixo completam o bloqueio."),
            controle: Controle::Interruptor {
                pares: &[
                    par(Usuario, COPILOT_POLITICA, "TurnOffWindowsCopilot", Ausente, Numero(1)),
                    par(Maquina, r"SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot", "TurnOffWindowsCopilot", Ausente, Numero(1)),
                ],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "copilot-runtime",
            nome: "Desativar o runtime do Copilot",
            descricao: "Desliga a base que os recursos de IA do Windows usam para rodar.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Maquina, IA, "AllowCopilotRuntime", Ausente, Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "copilot-disponivel",
            nome: "Marcar o Copilot como indisponível",
            descricao: "O Windows passa a tratar o Copilot como não disponível nesta conta.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Usuario, r"Software\Microsoft\Windows\Shell\Copilot", "IsCopilotAvailable", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "bing-chat",
            nome: "Tirar a elegibilidade do Bing Chat",
            descricao: "A conta deixa de ser marcada como apta para o chat de IA do Bing.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Usuario, r"Software\Microsoft\Windows\Shell\Copilot\BingChat", "IsUserEligible", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "sugestoes-copilot",
            nome: "Desativar as sugestões do Copilot",
            descricao: "Param os convites do Copilot que aparecem na barra de tarefas.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Usuario, AVANCADO, "ShowCopilotNudges", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "recall",
            nome: "Remover o Recall",
            descricao: "Tira o Recall do Windows, o recurso que fotografa a tela para você pesquisar depois.",
            aviso: Some("Só existe em PCs Copilot+. As capturas já salvas pelo Recall são apagadas."),
            controle: Controle::Interruptor {
                pares: &[par(Maquina, IA, "AllowRecallEnablement", Ausente, Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "recall-capturas",
            nome: "Impedir o Recall de salvar capturas",
            descricao: "Mesmo se o Recall existir, ele não salva mais fotos da tela.",
            aviso: Some("Só existe em PCs Copilot+."),
            controle: Controle::Interruptor {
                pares: &[
                    par(Maquina, IA, "DisableAIDataAnalysis", Ausente, Numero(1)),
                    par(Maquina, IA, "TurnOffSavingSnapshots", Ausente, Numero(1)),
                ],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        politica_ia!(
            "clique-para-fazer",
            "Desativar a Ação com um clique",
            "Some o Click to Do, que analisa o que está na tela e sugere ações com IA.",
            None,
            IA,
            "DisableClickToDo"
        ),
        politica_ia!(
            "agente-configuracoes",
            "Desativar o agente do app Configurações",
            "A pesquisa do Configurações deixa de usar o agente de IA.",
            Some("Pela documentação, só vale nas edições Enterprise e Education."),
            IA,
            "DisableSettingsAgent"
        ),
        Linha {
            id: "insights-digitacao",
            nome: "Desativar os insights de digitação",
            descricao: "O Windows para de analisar sua digitação para mostrar estatísticas e sugestões.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Usuario, r"Software\Microsoft\Input\Settings", "InsightsEnabled", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        politica_ia!(
            "paint-criador",
            "Desativar o Criador de Imagens no Paint",
            "Some o botão que cria imagens com IA a partir de um texto.",
            None,
            PAINT,
            "DisableImageCreator"
        ),
        politica_ia!(
            "paint-cocriador",
            "Desativar o Cocriador no Paint",
            "Some o recurso que transforma o seu desenho com IA.",
            None,
            PAINT,
            "DisableCocreator"
        ),
        politica_ia!(
            "paint-preenchimento",
            "Desativar o preenchimento generativo no Paint",
            "Some o recurso que preenche uma área da imagem com IA.",
            None,
            PAINT,
            "DisableGenerativeFill"
        ),
        politica_ia!(
            "bloco-notas",
            "Desativar a IA do Bloco de Notas",
            "Somem os recursos de IA do Bloco de Notas, como reescrever e resumir texto.",
            None,
            r"SOFTWARE\Policies\WindowsNotepad",
            "DisableAIFeatures"
        ),
        permissao!(
            "ia-generativa",
            "Bloquear o acesso dos apps à IA generativa",
            "Os apps deixam de poder usar a geração de texto e imagens do Windows.",
            None,
            "generativeAI",
            None
        ),
        permissao!(
            "modelos-ia",
            "Bloquear o acesso aos modelos de IA do sistema",
            "Os apps deixam de poder usar os modelos de IA que vêm com o Windows.",
            Some("Para o \"Extrair texto\" da Ferramenta de Captura e outros recursos que leem texto de imagens."),
            "systemAIModels",
            None
        ),
        politica_ia!(
            "conteudo-conta",
            "Desativar o conteúdo da conta Microsoft",
            "O Windows para de mostrar sugestões da nuvem ligadas à sua conta, no Iniciar e no Explorador.",
            None,
            r"SOFTWARE\Policies\Microsoft\Windows\CloudContent",
            "DisableConsumerAccountStateContent"
        ),
    ],
};

const PAINT: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint";

/// Política do PC que desliga um recurso quando vale 1 (sem ela, fica ligado).
macro_rules! politica_ia {
    ($id:literal, $nome:literal, $descricao:literal, $aviso:expr, $chave:expr, $valor:literal) => {
        Linha {
            id: $id,
            nome: $nome,
            descricao: $descricao,
            aviso: $aviso,
            controle: Controle::Interruptor {
                pares: &[par(Maquina, $chave, $valor, Ausente, Numero(1))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        }
    };
}
use politica_ia;

// ---------- IA do Edge ----------
// Políticas do Edge, conferidas em learn.microsoft.com/deployedge. Qualquer
// política faz o Edge mostrar "gerenciado pela sua organização".

const EDGE: &str = r"SOFTWARE\Policies\Microsoft\Edge";

/// Política do Edge que desliga um recurso com o valor `$desligado`.
macro_rules! edge {
    ($id:literal, $nome:literal, $descricao:literal, $aviso:expr, $valor:literal, $desligado:literal) => {
        Linha {
            id: $id,
            nome: $nome,
            descricao: $descricao,
            aviso: $aviso,
            controle: Controle::Interruptor {
                pares: &[par(Maquina, EDGE, $valor, Ausente, Numero($desligado))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        }
    };
}

const IA_EDGE: Secao = Secao {
    titulo: "IA do Edge",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "ia-edge-todos",
            nome: "Desativar toda a IA do Edge",
            descricao: "Aplica ou desfaz de uma vez todas as opções abaixo. Só faz diferença para quem usa o Microsoft Edge.",
            aviso: Some("Com qualquer uma aplicada, o Edge mostra \"Seu navegador é gerenciado pela sua organização\". É só o aviso de que há regras; ninguém está controlando o navegador."),
            controle: Controle::Todos,
        },
        edge!("edge-barra-lateral", "Desativar a barra lateral do Copilot", "Some a barra lateral do Edge, onde fica o Copilot.", None, "HubsSidebarEnabled", 0),
        edge!("edge-icone-m365", "Esconder o ícone do Microsoft 365 Copilot", "Some o botão do Copilot Chat da barra de ferramentas.", Some("Vale para perfis de conta de trabalho ou escola."), "Microsoft365CopilotChatIconEnabled", 0),
        edge!("edge-contexto", "Impedir o Copilot de ler a página", "O Copilot deixa de usar o conteúdo da página aberta.", None, "CopilotPageContext", 0),
        edge!("edge-contexto-entra", "Impedir o Copilot de ler a página (conta de trabalho)", "O mesmo, para contas de trabalho ou escola, incluindo histórico e legendas de vídeos.", None, "EdgeEntraCopilotPageContext", 0),
        edge!("edge-contexto-cdp", "Impedir o Copilot de ler a página (versão antiga)", "A política antiga do mesmo bloqueio.", Some("Só vale até o Edge 132; nas versões novas, a linha de cima substitui esta."), "CopilotCDPPageContext", 0),
        edge!("edge-historico-copilot", "Não compartilhar o histórico com o Copilot", "O Copilot deixa de usar o seu histórico de navegação nas pesquisas.", None, "ShareBrowsingHistoryWithCopilotSearchAllowed", 0),
        edge!("edge-historico-ia", "Desativar a pesquisa do histórico por IA", "A pesquisa do histórico volta a achar só palavras exatas.", None, "EdgeHistoryAISearchEnabled", 0),
        edge!("edge-escrita", "Desativar a escrita com IA", "Some o \"escrever com IA\" nos campos de texto dos sites.", None, "ComposeInlineEnabled", 0),
        edge!("edge-modelo-local", "Bloquear o modelo de IA local", "O Edge não baixa o modelo de IA no PC e apaga o que já baixou.", Some("Libera espaço em disco."), "GenAILocalFoundationalModelSettings", 1),
        edge!("edge-apis", "Bloquear as APIs de IA para sites", "Os sites deixam de poder usar a IA embutida do Edge para resumir e escrever.", None, "BuiltInAIAPIsEnabled", 0),
        edge!("edge-temas", "Desativar os temas gerados por IA", "Some a opção de criar temas do Edge com IA.", None, "AIGenThemesEnabled", 0),
    ],
};

// ---------- IA do Office ----------
// Políticas de privacidade do Microsoft 365, conferidas em
// learn.microsoft.com/microsoft-365-apps/privacy/manage-privacy-controls
// (1 = liberado, 2 = desativado; sem o valor, fica liberado). A Microsoft não
// tem política própria para o Copilot de cada app: desligar as experiências
// que analisam o conteúdo é o que tira o Copilot do Word, Excel e OneNote.

const OFFICE_PRIVACIDADE: &str = r"Software\Policies\Microsoft\office\16.0\common\privacy";

/// O Office está instalado? Lido uma vez só, quando o app abre.
fn office_instalado() -> bool {
    static INSTALADO: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *INSTALADO.get_or_init(|| {
        let maquina = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE);
        maquina.open_subkey(r"SOFTWARE\Microsoft\Office\ClickToRun\Configuration").is_ok()
            || ["WINWORD.EXE", "EXCEL.EXE", "POWERPNT.EXE", "ONENOTE.EXE", "OUTLOOK.EXE"].iter().any(|exe| {
                maquina
                    .open_subkey(format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{exe}"))
                    .is_ok()
            })
    })
}

const IA_OFFICE: Secao = Secao {
    titulo: "IA do Office",
    filhas: &[],
    requisito: Some((office_instalado, "Office não instalado: estas opções não fazem diferença neste PC.")),
    destravam: &[],
    linhas: &[
        Linha {
            id: "office-analisar",
            nome: "Desativar o Copilot e a IA que analisam seus documentos",
            descricao: "Desliga as experiências conectadas que mandam o conteúdo para a nuvem: Copilot no Word, Excel, PowerPoint, OneNote e Outlook.",
            aviso: Some("Também param o Designer do PowerPoint, a tradução e o corretor avançado (Editor)."),
            controle: Controle::Interruptor {
                pares: &[par(Usuario, OFFICE_PRIVACIDADE, "usercontentdisabled", Ausente, Numero(2))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: Some("O Copilot, o Designer do PowerPoint, a tradução e o corretor avançado do Office vão parar de funcionar. Tem certeza?"),
            },
        },
        Linha {
            id: "office-baixar",
            nome: "Desativar o conteúdo baixado da internet",
            descricao: "O Office deixa de buscar online modelos, imagens, ícones e modelos 3D.",
            aviso: Some("Os modelos e as imagens online somem do Office."),
            controle: Controle::Interruptor {
                pares: &[par(Usuario, OFFICE_PRIVACIDADE, "downloadcontentdisabled", Ausente, Numero(2))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: Some("Os modelos, imagens e ícones online vão sumir do Office. Tem certeza?"),
            },
        },
        Linha {
            id: "office-opcionais",
            nome: "Desativar as experiências conectadas opcionais",
            descricao: "Desliga os recursos extras online do Office, incluindo os recursos opcionais do Copilot.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Usuario, OFFICE_PRIVACIDADE, "controllerconnectedservicesenabled", Ausente, Numero(2))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
    ],
};
