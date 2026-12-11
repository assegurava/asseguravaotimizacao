//! Listas exibidas nas telas. Para incluir ou tirar um item, basta editar aqui.
//!
//! O `id` é o que o app guarda quando você marca um item. Ele não deve mudar
//! depois de criado; o `nome` e a `descricao` podem mudar à vontade.

use eframe::egui;

/// Cor da etiqueta do cartão.
#[derive(Clone, Copy)]
pub enum Tom {
    Neutro,
    #[allow(dead_code)] // sem uso desde que os ajustes viraram linhas
    Seguro,
    #[allow(dead_code)]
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
    /// Página oficial de download, para programas que o winget não tem.
    /// Clicar no cartão abre a página em vez de marcar.
    pub site: Option<&'static str>,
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
    Item { id, nome, descricao, etiqueta, tom: Tom::Neutro, logo, winget: Some(winget), site: None }
}

/// Programa que não está no winget: o cartão abre o site oficial.
const fn site_item(
    id: &'static str,
    site: &'static str,
    nome: &'static str,
    descricao: &'static str,
    logo: Option<Logo>,
) -> Item {
    Item { id, nome, descricao, etiqueta: "Abrir site", tom: Tom::Neutro, logo, winget: None, site: Some(site) }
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
    Item { id, nome, descricao, etiqueta, tom: Tom::Neutro, logo: None, winget: None, site: None }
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
        itens: &[
            programa_item("winrar", "RARLab.WinRAR", "WinRAR", "Abre e cria .rar e .zip. Pago, com período de teste.", "Compactador", logo!("winrar.png")),
            programa_item("7zip", "7zip.7zip", "7-Zip", "Abre e cria .7z, .zip e .rar. Grátis.", "Compactador", logo!("7zip.png")),
        ],
    },
    Grupo {
        titulo: "Comunicação",
        itens: &[
            programa_item("discord", "Discord.Discord", "Discord", "Chat de voz e texto.", "Chat", logo!("discord.svg")),
            site_item(
                "tiktok-studio",
                "https://www.tiktok.com/studio/download",
                "TikTok LIVE Studio",
                "Para fazer lives no TikTok. Abre o site oficial para baixar.",
                logo!("tiktokstudio.png"),
            ),
        ],
    },
    Grupo {
        titulo: "Jogos",
        itens: &[
            programa_item("steam", "Valve.Steam", "Steam", "Loja e biblioteca de jogos da Valve.", "Jogos", logo!("steam.png")),
            programa_item("epic-games", "EpicGames.EpicGamesLauncher", "Epic Games", "Loja da Epic, com jogos grátis toda semana.", "Jogos", logo!("epicgames.png")),
            programa_item("parsec", "Parsec.Parsec", "Parsec", "Jogue ou use outro PC pela internet, com pouco atraso.", "Acesso remoto", logo!("parsec.png")),
        ],
    },
    Grupo {
        titulo: "Personalização",
        itens: &[programa_item("windhawk", "RamenSoftware.Windhawk", "Windhawk", "Mods para mudar o visual e o jeito do Windows.", "Personalização", logo!("windhawk.png"))],
    },
];

/// Programas do "Pacote essencial" da tela Início.
pub const ESSENCIAIS: &[&str] = &["google-chrome", "winrar", "discord"];

/// Procura um programa pelo ID.
pub fn programa(id: &str) -> Option<&'static Item> {
    PROGRAMAS.iter().flat_map(|grupo| grupo.itens).find(|item| item.id == id)
}

pub const LIMPEZA: &[Grupo] = &[
    Grupo {
        titulo: "Temporários",
        itens: &[
            item("temp-usuario", "Do usuário", "Arquivos temporários que os programas deixaram na sua conta.", "Temporários"),
            item("temp-windows", "Do Windows", "Arquivos temporários do sistema.", "Temporários"),
        ],
    },
    Grupo {
        titulo: "Caches",
        itens: &[
            item("cache-windows-update", "Windows Update", "Instaladores de atualizações que já foram baixadas.", "Cache"),
            item("cache-navegadores", "Navegadores", "Só o cache do Chrome, Edge, Brave e Firefox. Senhas, histórico e favoritos ficam.", "Cache"),
            item("cache-miniaturas", "Miniaturas", "Miniaturas de fotos e vídeos do Explorador. São refeitas quando precisa.", "Cache"),
            item("cache-shaders", "Shaders da placa de vídeo", "Cache de jogos do DirectX, NVIDIA e AMD. O primeiro jogo depois pode travar um pouco.", "Cache"),
        ],
    },
    Grupo {
        titulo: "Outros",
        itens: &[
            item("lixeira", "Lixeira", "Esvazia a Lixeira de todos os discos.", "Lixeira"),
            item("relatorios-erro", "Relatórios de erro", "Relatórios e despejos de memória de programas que travaram.", "Relatórios"),
            item("logs-windows", "Logs do Windows", "Registros de instalação de atualizações (CBS e DISM).", "Logs"),
        ],
    },
];

/// IDs de todos os itens da aba Limpeza.
pub fn ids_limpeza() -> Vec<&'static str> {
    LIMPEZA.iter().flat_map(|grupo| grupo.itens).map(|item| item.id).collect()
}
