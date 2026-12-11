//! Sessão "Atualização" da aba Ajustes. As políticas seguem os modelos da
//! Microsoft (PolicyDefinitions\WindowsUpdate.admx, WindowsStore.admx e
//! DeliveryOptimization.admx).

use crate::otimizacao::{Controle, Dado, Linha, Opcao, Raiz, Secao, Sessao, par, valor};
use Dado::{Ausente, Numero};
use Raiz::Maquina;

pub const SESSAO: Sessao = Sessao { titulo: "Atualização", secoes: &[POLITICA, ENTREGA, COMPORTAMENTO] };

const WU: &str = r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate";
const AU: &str = r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU";

const POLITICA: Secao = Secao {
    titulo: "Política de atualização",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[Linha {
        id: "politica-atualizacao",
        nome: "Política do Windows Update",
        descricao: "Como o Windows baixa e instala as atualizações. \"Só segurança\" adia as versões novas do Windows por 1 ano e continua com as correções de segurança.",
        aviso: Some("Ficar sem atualizações por muito tempo deixa o PC vulnerável. Desativar também impede instalar e atualizar apps da Microsoft Store."),
        controle: Controle::Lista {
            opcoes: &[
                Opcao {
                    nome: "Padrão do Windows",
                    valores: &[
                        valor(Maquina, WU, "DeferFeatureUpdates", Ausente),
                        valor(Maquina, WU, "DeferFeatureUpdatesPeriodInDays", Ausente),
                        valor(Maquina, AU, "NoAutoUpdate", Ausente),
                        valor(Maquina, AU, "AUOptions", Ausente),
                    ],
                    confirmar: None,
                },
                Opcao {
                    nome: "Só segurança (Recomendado)",
                    valores: &[
                        valor(Maquina, WU, "DeferFeatureUpdates", Numero(1)),
                        valor(Maquina, WU, "DeferFeatureUpdatesPeriodInDays", Numero(365)),
                        valor(Maquina, AU, "NoAutoUpdate", Ausente),
                        valor(Maquina, AU, "AUOptions", Ausente),
                    ],
                    confirmar: None,
                },
                Opcao {
                    nome: "Só segurança, avisando antes de baixar",
                    valores: &[
                        valor(Maquina, WU, "DeferFeatureUpdates", Numero(1)),
                        valor(Maquina, WU, "DeferFeatureUpdatesPeriodInDays", Numero(365)),
                        valor(Maquina, AU, "NoAutoUpdate", Ausente),
                        valor(Maquina, AU, "AUOptions", Numero(2)),
                    ],
                    confirmar: None,
                },
                Opcao {
                    nome: "Avisar antes de baixar",
                    valores: &[
                        valor(Maquina, WU, "DeferFeatureUpdates", Ausente),
                        valor(Maquina, WU, "DeferFeatureUpdatesPeriodInDays", Ausente),
                        valor(Maquina, AU, "NoAutoUpdate", Ausente),
                        valor(Maquina, AU, "AUOptions", Numero(2)),
                    ],
                    confirmar: None,
                },
                Opcao {
                    nome: "Desativar as atualizações automáticas",
                    valores: &[
                        valor(Maquina, WU, "DeferFeatureUpdates", Ausente),
                        valor(Maquina, WU, "DeferFeatureUpdatesPeriodInDays", Ausente),
                        valor(Maquina, AU, "NoAutoUpdate", Numero(1)),
                        valor(Maquina, AU, "AUOptions", Ausente),
                    ],
                    confirmar: Some(
                        "O Windows para de baixar atualizações sozinho, inclusive as de segurança, e a Microsoft Store deixa de instalar e atualizar apps. Tem certeza?",
                    ),
                },
            ],
            padrao: 0,
            sem_volta: None,
        },
    }],
};

const ENTREGA: Secao = Secao {
    titulo: "Entrega e Loja",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "otimizacao-entrega",
            nome: "Otimização de entrega",
            descricao: "Se o Windows pode baixar atualizações de outros PCs e enviar partes delas para eles, usando a sua internet.",
            aviso: None,
            controle: Controle::Lista {
                opcoes: &[
                    Opcao { nome: "Padrão do Windows", valores: &[valor(Maquina, r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode", Ausente)], confirmar: None },
                    Opcao { nome: "Só PCs da minha rede", valores: &[valor(Maquina, r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode", Numero(1))], confirmar: None },
                    Opcao { nome: "Só da Microsoft", valores: &[valor(Maquina, r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode", Numero(0))], confirmar: None },
                    Opcao { nome: "Desabilitado (Recomendado)", valores: &[valor(Maquina, r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode", Numero(99))], confirmar: None },
                ],
                padrao: 0,
                sem_volta: None,
            },
        },
        Linha {
            id: "loja-automatica",
            nome: "Desativar a atualização automática dos apps da Loja",
            descricao: "Os apps da Microsoft Store só atualizam quando você manda.",
            aviso: Some("Você precisa abrir a Loja para atualizar os apps."),
            controle: Controle::Interruptor {
                pares: &[par(Maquina, r"SOFTWARE\Policies\Microsoft\WindowsStore", "AutoDownload", Ausente, Numero(2))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
    ],
};

const COMPORTAMENTO: Secao = Secao {
    titulo: "Comportamento da atualização",
    filhas: &[],
    requisito: None,
    destravam: &[],
    linhas: &[
        Linha {
            id: "novidades-antecipadas",
            nome: "Receber as novidades assim que saírem",
            descricao: "O Windows instala os recursos novos antes de chegarem para todo mundo.",
            aviso: Some("Recursos novos chegam com mais chance de bugs."),
            controle: Controle::Interruptor {
                pares: &[par(Maquina, r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings", "IsContinuousInnovationOptedIn", Numero(1), Numero(0))],
                ausente_ligado: false,
                aplicar_liga: true,
                confirmar: None,
            },
        },
        Linha {
            id: "reinicio-automatico",
            nome: "Bloquear o reinício automático",
            descricao: "O Windows não reinicia sozinho para terminar uma atualização enquanto você está usando o PC.",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Maquina, AU, "NoAutoRebootWithLoggedOnUsers", Ausente, Numero(1))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "avisos-atualizacao",
            nome: "Avisos de atualização",
            descricao: "Quais avisos do Windows Update aparecem.",
            aviso: Some("Esconder tudo também esconde o aviso de que o PC precisa reiniciar."),
            controle: Controle::Lista {
                opcoes: &[
                    Opcao {
                        nome: "Todos (padrão)",
                        valores: &[valor(Maquina, WU, "SetUpdateNotificationLevel", Ausente), valor(Maquina, WU, "UpdateNotificationLevel", Ausente)],
                        confirmar: None,
                    },
                    Opcao {
                        nome: "Só os de reiniciar",
                        valores: &[valor(Maquina, WU, "SetUpdateNotificationLevel", Numero(1)), valor(Maquina, WU, "UpdateNotificationLevel", Numero(1))],
                        confirmar: None,
                    },
                    Opcao {
                        nome: "Nenhum",
                        valores: &[valor(Maquina, WU, "SetUpdateNotificationLevel", Numero(1)), valor(Maquina, WU, "UpdateNotificationLevel", Numero(2))],
                        confirmar: Some("Você não vai ser avisado nem quando o PC precisar reiniciar para terminar uma atualização. Tem certeza?"),
                    },
                ],
                padrao: 0,
                sem_volta: None,
            },
        },
        Linha {
            id: "conexao-limitada",
            nome: "Bloquear downloads em conexão limitada",
            descricao: "O Windows Update não baixa nada quando a internet está marcada como limitada (por exemplo, o 4G do celular).",
            aviso: None,
            controle: Controle::Interruptor {
                pares: &[par(Maquina, WU, "AllowAutoWindowsUpdateDownloadOverMeteredNetwork", Ausente, Numero(0))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
        Linha {
            id: "drivers-update",
            nome: "Bloquear drivers pelo Windows Update",
            descricao: "O Windows para de trocar sozinho os drivers, como o da placa de vídeo, por versões dele.",
            aviso: Some("Os drivers passam a ser instalados só pelos sites dos fabricantes."),
            controle: Controle::Interruptor {
                pares: &[par(Maquina, WU, "ExcludeWUDriversInQualityUpdate", Ausente, Numero(1))],
                ausente_ligado: true,
                aplicar_liga: false,
                confirmar: None,
            },
        },
    ],
};
