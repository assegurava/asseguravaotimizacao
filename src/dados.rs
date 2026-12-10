//! Listas exibidas nas telas. Para incluir ou tirar um item, basta editar aqui.
//!
//! O `id` é o que o app guarda quando você marca um item. Ele não deve mudar
//! depois de criado; o `nome` e a `descricao` podem mudar à vontade.

/// Cor da etiqueta do cartão.
#[derive(Clone, Copy)]
pub enum Tom {
    Neutro,
    Seguro,
    Moderado,
}

pub struct Item {
    pub id: &'static str,
    pub nome: &'static str,
    pub descricao: &'static str,
    pub etiqueta: &'static str,
    pub tom: Tom,
}

pub struct Grupo {
    pub titulo: &'static str,
    pub itens: &'static [Item],
}

/// Atalho para os itens de etiqueta neutra.
const fn item(
    id: &'static str,
    nome: &'static str,
    descricao: &'static str,
    etiqueta: &'static str,
) -> Item {
    Item { id, nome, descricao, etiqueta, tom: Tom::Neutro }
}

const fn ajuste(id: &'static str, nome: &'static str, descricao: &'static str, tom: Tom) -> Item {
    let etiqueta = match tom {
        Tom::Moderado => "Moderado",
        _ => "Seguro",
    };
    Item { id, nome, descricao, etiqueta, tom }
}

pub const PROGRAMAS: &[Grupo] = &[
    Grupo {
        titulo: "Navegadores",
        itens: &[
            item("google-chrome", "Google Chrome", "Navegador do Google.", "Navegador"),
            item("mozilla-firefox", "Mozilla Firefox", "Navegador da Mozilla, focado em privacidade.", "Navegador"),
            item("brave", "Brave", "Navegador que bloqueia anúncios.", "Navegador"),
        ],
    },
    Grupo {
        titulo: "Utilitários",
        itens: &[
            item("7zip", "7-Zip", "Abre e cria arquivos .zip, .rar e .7z.", "Compactador"),
            item("everything", "Everything", "Encontra qualquer arquivo na hora.", "Busca"),
            item("powertoys", "PowerToys", "Ferramentas extras da Microsoft.", "Ferramentas"),
        ],
    },
    Grupo {
        titulo: "Mídia",
        itens: &[
            item("vlc", "VLC", "Toca praticamente qualquer vídeo ou áudio.", "Player"),
            item("spotify", "Spotify", "Música e podcasts.", "Música"),
        ],
    },
    Grupo {
        titulo: "Comunicação",
        itens: &[
            item("discord", "Discord", "Chat de voz e texto.", "Chat"),
            item("whatsapp", "WhatsApp", "WhatsApp para o computador.", "Mensagens"),
        ],
    },
    Grupo {
        titulo: "Jogos",
        itens: &[
            item("steam", "Steam", "Loja e biblioteca de jogos da Valve.", "Loja"),
            item("epic-games", "Epic Games", "Loja e biblioteca de jogos da Epic.", "Loja"),
        ],
    },
    Grupo {
        titulo: "Desenvolvimento",
        itens: &[
            item("vscode", "VS Code", "Editor de código da Microsoft.", "Editor"),
            item("git", "Git", "Controle de versões de código.", "Ferramenta"),
        ],
    },
];

/// Programas do "Pacote essencial" da tela Início.
pub const ESSENCIAIS: &[&str] = &["google-chrome", "7zip", "vlc", "everything"];

/// Procura um programa pelo ID.
pub fn programa(id: &str) -> Option<&'static Item> {
    PROGRAMAS.iter().flat_map(|grupo| grupo.itens).find(|item| item.id == id)
}

pub const AJUSTES: &[Grupo] = &[
    Grupo {
        titulo: "Seguros",
        itens: &[
            ajuste("mostrar-extensoes", "Mostrar extensões", "Exibe .exe, .pdf e outras no nome dos arquivos.", Tom::Seguro),
            ajuste("barra-esquerda", "Barra à esquerda", "Alinha os ícones da barra de tarefas à esquerda. Só no Windows 11.", Tom::Seguro),
            ajuste("sem-bing-iniciar", "Sem Bing no Iniciar", "Tira a pesquisa na internet do menu Iniciar.", Tom::Seguro),
            ajuste("sem-sugestoes", "Sem sugestões", "Desativa sugestões e anúncios do Windows.", Tom::Seguro),
            ajuste("menu-classico", "Menu clássico", "Volta o menu do botão direito antigo. Só no Windows 11.", Tom::Seguro),
        ],
    },
    Grupo {
        titulo: "Moderados",
        itens: &[
            ajuste("remover-apps", "Remover apps", "Remove apps que vêm com o Windows, como Clipchamp e Notícias.", Tom::Moderado),
            ajuste("sem-widgets-copilot", "Sem Widgets e Copilot", "Desativa os Widgets e o Copilot.", Tom::Moderado),
            ajuste("remover-onedrive", "Remover OneDrive", "Desinstala o OneDrive. Confira antes se há arquivos só na nuvem.", Tom::Moderado),
        ],
    },
];

pub const LIMPEZA: &[Grupo] = &[
    Grupo {
        titulo: "Temporários",
        itens: &[
            item("temp-usuario", "Do usuário", "Arquivos temporários da sua conta.", "Temporários"),
            item("temp-windows", "Do Windows", "Arquivos temporários do sistema.", "Temporários"),
        ],
    },
    Grupo {
        titulo: "Caches",
        itens: &[
            item("cache-windows-update", "Windows Update", "Instaladores de atualizações já aplicadas.", "Cache"),
            item("cache-navegadores", "Navegadores", "Cache do Chrome, Edge e Firefox.", "Cache"),
        ],
    },
    Grupo {
        titulo: "Outros",
        itens: &[item("lixeira", "Lixeira", "Esvazia a Lixeira.", "Lixeira")],
    },
];
