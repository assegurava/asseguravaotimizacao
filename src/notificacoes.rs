//! Sessão "Notificações" da aba Ajustes. Os valores são os que o app
//! Configurações grava; as políticas da Segurança do Windows seguem
//! PolicyDefinitions\WindowsDefenderSecurityCenter.admx.

use crate::otimizacao::{Controle, Dado, Linha, Opcao, Raiz, Secao, Sessao, par, valor};
use Dado::{Ausente, Numero};
use Raiz::{Maquina, Usuario};

pub const SESSAO: Sessao = Sessao {
    titulo: "Notificações",
    secoes: &[GERAL, ADICIONAIS, SISTEMA, SEGURANCA],
};

const PUSH: &str = r"Software\Microsoft\Windows\CurrentVersion\PushNotifications";
const NOTIFICACOES: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
const CDM: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";

/// Interruptor simples: `$ligado` é o valor do Windows, `$desligado` o da mudança.
macro_rules! desligar {
    ($id:literal, $nome:literal, $descricao:literal, $aviso:expr, $raiz:expr, $chave:expr, $valor:literal, $ligado:expr, $desligado:expr) => {
        Linha {
            id: $id,
            nome: $nome,
            descricao: $descricao,
            aviso: $aviso,
            controle: Controle::Interruptor {
                pares: &[par($raiz, $chave, $valor, $ligado, $desligado)],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        }
    };
}

/// Notificações de um remetente do sistema: o Windows grava "Enabled" = 0 na
/// chave dele quando você as desliga em Configurações > Notificações.
macro_rules! remetente {
    ($id:literal, $nome:literal, $descricao:literal, $aviso:expr, $chave:literal) => {
        desligar!(
            $id,
            $nome,
            $descricao,
            $aviso,
            Usuario,
            concat!(r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\", $chave),
            "Enabled",
            Ausente,
            Numero(0)
        )
    };
}

const GERAL: Secao = Secao {
    titulo: "Geral",
    filhas: &[("sons-notificacoes", "notificacoes"), ("notificacoes-bloqueio", "notificacoes"), ("lembretes-bloqueio", "notificacoes")],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "notificacoes",
            nome: "Desativar as notificações",
            descricao: "Os apps e o Windows param de mostrar avisos no canto da tela.",
            aviso: Some("Discord, WhatsApp e outros apps também param de avisar."),
            controle: Controle::Interruptor {
                pares: &[par(Usuario, PUSH, "ToastEnabled", Numero(1), Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        desligar!("sons-notificacoes", "Desativar os sons das notificações", "As notificações aparecem sem tocar som.", None, Usuario, NOTIFICACOES, "NOC_GLOBAL_SETTING_ALLOW_NOTIFICATION_SOUND", Ausente, Numero(0)),
        Linha {
            id: "notificacoes-bloqueio",
            nome: "Esconder as notificações na tela de bloqueio",
            descricao: "Ninguém vê suas notificações com o PC bloqueado.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[
                    par(Usuario, PUSH, "LockScreenToastEnabled", Ausente, Numero(0)),
                    par(Usuario, NOTIFICACOES, "NOC_GLOBAL_SETTING_ALLOW_TOASTS_ABOVE_LOCK", Ausente, Numero(0)),
                ],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        desligar!("lembretes-bloqueio", "Esconder lembretes e chamadas na tela de bloqueio", "Lembretes e chamadas recebidas não aparecem com o PC bloqueado.", None, Usuario, NOTIFICACOES, "NOC_GLOBAL_SETTING_ALLOW_CRITICAL_TOASTS_ABOVE_LOCK", Ausente, Numero(0)),
        desligar!("sino", "Esconder o ícone do sino", "Tira o sino do relógio na barra de tarefas.", Some("Clicar no relógio continua abrindo as notificações."), Usuario, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "ShowNotificationIcon", Ausente, Numero(0)),
    ],
};

const ADICIONAIS: Secao = Secao {
    titulo: "Configurações adicionais",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "adicionais-todos",
            nome: "Desativar todos os itens abaixo",
            descricao: "Aplica ou desfaz de uma vez todos os itens desta seção.",
            aviso: None,
            controle: Controle::Todos,
        },
        desligar!("boas-vindas", "Desativar as boas-vindas depois das atualizações", "O Windows para de mostrar a tela de novidades depois de atualizar.", None, Usuario, CDM, "SubscribedContent-310093Enabled", Ausente, Numero(0)),
        desligar!("concluir-configuracao", "Desativar as sugestões para concluir a configuração", "O Windows para de pedir para terminar de configurar o PC (conta, OneDrive, Game Pass...).", None, Usuario, r"Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement", "ScoobeSystemSettingEnabled", Ausente, Numero(0)),
        desligar!("dicas-uso", "Desativar as dicas ao usar o Windows", "Para as dicas e sugestões que aparecem enquanto você usa o PC.", None, Usuario, CDM, "SubscribedContent-338389Enabled", Ausente, Numero(0)),
        remetente!("sugestoes-central", "Desativar as sugestões nas notificações", "O Windows para de mandar sugestões como notificação.", None, "Windows.SystemToast.Suggested"),
    ],
};

const SISTEMA: Secao = Secao {
    titulo: "Notificações do sistema",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "tempo-notificacao",
            nome: "Tempo das notificações na tela",
            descricao: "Quanto tempo cada notificação fica aparecendo antes de sumir.",
            aviso: Some("Vale depois de sair e entrar na conta."),
            controle: Controle::Lista {
                opcoes: &[
                    Opcao { nome: "5 segundos (padrão)", valores: &[valor(Usuario, r"Control Panel\Accessibility", "MessageDuration", Numero(5))], confirmar: None },
                    Opcao { nome: "7 segundos", valores: &[valor(Usuario, r"Control Panel\Accessibility", "MessageDuration", Numero(7))], confirmar: None },
                    Opcao { nome: "15 segundos", valores: &[valor(Usuario, r"Control Panel\Accessibility", "MessageDuration", Numero(15))], confirmar: None },
                    Opcao { nome: "30 segundos", valores: &[valor(Usuario, r"Control Panel\Accessibility", "MessageDuration", Numero(30))], confirmar: None },
                    Opcao { nome: "1 minuto", valores: &[valor(Usuario, r"Control Panel\Accessibility", "MessageDuration", Numero(60))], confirmar: None },
                    Opcao { nome: "5 minutos", valores: &[valor(Usuario, r"Control Panel\Accessibility", "MessageDuration", Numero(300))], confirmar: None },
                ],
                padrao: 0,
                sem_volta: None,
            },
        },
        remetente!("aviso-usb", "Desativar os avisos de USB", "Para os avisos de problema ao conectar aparelhos USB.", Some("Você não é avisado se um aparelho USB der problema ou consumir energia demais."), "Windows.SystemToast.Usb.Notification"),
        remetente!("aviso-acesso", "Desativar os avisos de acesso a recursos", "Para os avisos quando um app usa a câmera, o microfone ou a localização.", None, "Windows.SystemToast.CapabilityAccess"),
        remetente!("aviso-inicializacao", "Desativar os avisos de apps de inicialização", "Para o aviso quando um app passa a abrir junto com o Windows.", None, "Windows.SystemToast.StartupApp"),
        remetente!("aviso-horario", "Desativar o aviso de mudança de horário", "Para o aviso quando o relógio muda por causa do fuso ou do horário de verão.", None, "Windows.SystemToast.TimeZoneChange"),
    ],
};

const DEFENDER: &str = r"SOFTWARE\Policies\Microsoft\Windows Defender Security Center\Notifications";

const SEGURANCA: Secao = Secao {
    titulo: "Segurança",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "avisos-defender",
            nome: "Notificações da Segurança do Windows",
            descricao: "Quais avisos o antivírus do Windows mostra.",
            aviso: Some("Esconder todas também esconde os avisos de vírus encontrado."),
            controle: Controle::Lista {
                opcoes: &[
                    Opcao {
                        nome: "Todas (padrão)",
                        valores: &[valor(Maquina, DEFENDER, "DisableEnhancedNotifications", Ausente), valor(Maquina, DEFENDER, "DisableNotifications", Ausente)],
                        confirmar: None,
                    },
                    Opcao {
                        nome: "Só as importantes (Recomendado)",
                        valores: &[valor(Maquina, DEFENDER, "DisableEnhancedNotifications", Numero(1)), valor(Maquina, DEFENDER, "DisableNotifications", Ausente)],
                        confirmar: None,
                    },
                    Opcao {
                        nome: "Nenhuma",
                        valores: &[valor(Maquina, DEFENDER, "DisableEnhancedNotifications", Numero(1)), valor(Maquina, DEFENDER, "DisableNotifications", Numero(1))],
                        confirmar: Some("Você não vai ser avisado nem quando o antivírus encontrar uma ameaça. Tem certeza?"),
                    },
                ],
                padrao: 0,
                sem_volta: None,
            },
        },
        Linha {
            id: "aviso-manutencao",
            nome: "Desativar os avisos de Segurança e Manutenção",
            descricao: "Para os avisos da Central de Ações sobre backup, firewall e problemas do sistema.",
            aviso: Some("Você pode não perceber se o firewall ou o backup pararem."),
            controle: Controle::Interruptor {
                pares: &[par(Usuario, r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\Windows.SystemToast.SecurityAndMaintenance", "Enabled", Ausente, Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: Some("Você pode não ser avisado se o firewall, o antivírus ou o backup pararem de funcionar. Tem certeza?"),
            },
        },
    ],
};
