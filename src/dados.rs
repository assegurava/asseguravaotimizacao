//! Listas exibidas nas telas. Para incluir ou tirar um item, basta editar aqui.
//!
//! O `id` é o que o app guarda quando você marca um item. Ele não deve mudar
//! depois de criado; o `nome` e a `descricao` podem mudar à vontade.

use eframe::egui;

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
    pub logo: Option<Logo>,
    /// ID do programa no winget (confira com `winget show --id ... --exact`).
    pub winget: Option<&'static str>,
}

/// Imagem embutida no app: o nome usado pelo egui e os bytes do arquivo.
#[derive(Clone, Copy)]
pub struct Logo {
    pub uri: &'static str,
    pub bytes: &'static [u8],
}

impl Logo {
    /// Desenha o logotipo o maior possível dentro de `caixa`, centralizado e
    /// sem distorcer (logotipos retangulares, como o do Discord, ficam com
    /// sobra em cima e embaixo).
    pub fn desenhar(self, ui: &egui::Ui, caixa: egui::Rect) {
        let imagem = egui::Image::new(egui::ImageSource::Bytes {
            uri: self.uri.into(),
            bytes: egui::load::Bytes::Static(self.bytes),
        });
        let original = imagem
            .load_for_size(ui.ctx(), caixa.size())
            .ok()
            .and_then(|textura| textura.size())
            .unwrap_or(caixa.size());
        let escala = (caixa.width() / original.x).min(caixa.height() / original.y);
        let area = egui::Rect::from_center_size(caixa.center(), original * escala);
        imagem.paint_at(ui, area);
    }
}

/// Embute um arquivo de `assets/logos`.
macro_rules! logo {
    ($arquivo:literal) => {
        Some(Logo {
            uri: concat!("bytes://logos/", $arquivo),
            bytes: include_bytes!(concat!("../assets/logos/", $arquivo)),
        })
    };
}

/// Programa para instalar, com o ID do winget e o logotipo original.
const fn programa_item(
    id: &'static str,
    winget: &'static str,
    nome: &'static str,
    descricao: &'static str,
    etiqueta: &'static str,
    logo: Option<Logo>,
) -> Item {
    Item { id, nome, descricao, etiqueta, tom: Tom::Neutro, logo, winget: Some(winget) }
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
    Item { id, nome, descricao, etiqueta, tom: Tom::Neutro, logo: None, winget: None }
}

const fn ajuste(id: &'static str, nome: &'static str, descricao: &'static str, tom: Tom) -> Item {
    let etiqueta = match tom {
        Tom::Moderado => "Moderado",
        _ => "Seguro",
    };
    Item { id, nome, descricao, etiqueta, tom, logo: None, winget: None }
}

pub const PROGRAMAS: &[Grupo] = &[
    Grupo {
        titulo: "Navegadores",
        itens: &[
            programa_item("google-chrome", "Google.Chrome", "Google Chrome", "Navegador do Google.", "Navegador", logo!("chrome.svg")),
            programa_item("mozilla-firefox", "Mozilla.Firefox.pt-BR", "Mozilla Firefox", "Navegador da Mozilla, em português.", "Navegador", logo!("firefox.png")),
            programa_item("brave", "Brave.Brave", "Brave", "Navegador que bloqueia anúncios.", "Navegador", logo!("brave.png")),
            programa_item("opera-gx", "Opera.OperaGX", "Opera GX", "Navegador feito para quem joga.", "Navegador", logo!("operagx.png")),
        ],
    },
    Grupo {
        titulo: "Compactador",
        itens: &[programa_item(
            "winrar",
            "RARLab.WinRAR",
            "WinRAR",
            "Abre e cria .rar e .zip. Pago, com período de teste.",
            "Compactador",
            logo!("winrar.png"),
        )],
    },
    Grupo {
        titulo: "Comunicação",
        itens: &[programa_item("discord", "Discord.Discord", "Discord", "Chat de voz e texto.", "Chat", logo!("discord.svg"))],
    },
];

/// Programas do "Pacote essencial" da tela Início.
pub const ESSENCIAIS: &[&str] = &["google-chrome", "winrar", "discord"];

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
