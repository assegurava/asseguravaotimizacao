//! Sessão "Sons" da aba Ajustes. Valores gravados pelo app Configurações e
//! pelo Painel de Controle; a ativação por voz segue a política de
//! PolicyDefinitions\AppPrivacy.admx (2 = bloquear).

use crate::otimizacao::{Controle, Dado, Linha, Opcao, Raiz, Secao, Sessao, par, valor};
use Dado::{Ausente, Numero};
use Raiz::{Maquina, Usuario};

pub const SESSAO: Sessao = Sessao { titulo: "Sons", secoes: &[SISTEMA] };

const PRIVACIDADE_APPS: &str = r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy";
const ACESSIBILIDADE: &str = r"Control Panel\Accessibility";
const DUCKING: &str = r"Software\Microsoft\Multimedia\Audio";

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

const SISTEMA: Secao = Secao {
    titulo: "Sons do sistema",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        desligar!(
            "som-inicializacao",
            "Desativar o som de inicialização",
            "O Windows liga sem tocar o som de abertura.",
            None,
            Maquina,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Authentication\LogonUI\BootAnimation",
            "DisableStartupSound",
            Numero(0),
            Numero(1)
        ),
        Linha {
            id: "reducao-chamadas",
            nome: "Volume durante chamadas",
            descricao: "O que o Windows faz com os outros sons quando você está numa chamada (Discord, Teams...).",
            aviso: None,
            controle: Controle::Lista {
                opcoes: &[
                    Opcao { nome: "Silenciar os outros sons", valores: &[valor(Usuario, DUCKING, "UserDuckingPreference", Numero(0))], confirmar: None },
                    Opcao { nome: "Reduzir em 80% (padrão)", valores: &[valor(Usuario, DUCKING, "UserDuckingPreference", Ausente)], confirmar: None },
                    Opcao { nome: "Reduzir em 50%", valores: &[valor(Usuario, DUCKING, "UserDuckingPreference", Numero(2))], confirmar: None },
                    Opcao { nome: "Não fazer nada (Recomendado)", valores: &[valor(Usuario, DUCKING, "UserDuckingPreference", Numero(3))], confirmar: None },
                ],
                padrao: 1,
                sem_volta: None,
            },
        },
        desligar!(
            "reducao-narrador",
            "Desativar a redução de áudio do Narrador",
            "O volume dos outros sons não abaixa quando o Narrador fala.",
            None,
            Usuario,
            r"Software\Microsoft\Narrator\NoRoam",
            "DuckAudio",
            Ausente,
            Numero(0)
        ),
        desligar!(
            "ativacao-voz",
            "Bloquear a ativação por voz dos apps",
            "Assistentes como a Cortana e o Copilot não ficam ouvindo uma palavra para abrir.",
            None,
            Maquina,
            PRIVACIDADE_APPS,
            "LetAppsActivateWithVoice",
            Ausente,
            Numero(2)
        ),
        desligar!(
            "ativacao-voz-bloqueio",
            "Bloquear a ativação por voz com o PC bloqueado",
            "Nenhum app pode ser aberto pela voz enquanto o PC está bloqueado.",
            None,
            Maquina,
            PRIVACIDADE_APPS,
            "LetAppsActivateWithVoiceAboveLock",
            Ausente,
            Numero(2)
        ),
        desligar!(
            "som-ativacao-acessibilidade",
            "Desativar o som ao ligar recursos de acessibilidade",
            "Sem bipe quando um recurso como as Teclas de Aderência é ligado ou desligado.",
            None,
            Usuario,
            ACESSIBILIDADE,
            "Sound on Activation",
            Numero(1),
            Numero(0)
        ),
        desligar!(
            "som-aviso-acessibilidade",
            "Desativar os sons de aviso de acessibilidade",
            "Sem som de aviso quando um atalho de acessibilidade é usado.",
            None,
            Usuario,
            ACESSIBILIDADE,
            "Warning Sounds",
            Numero(1),
            Numero(0)
        ),
    ],
};
