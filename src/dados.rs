//! Listas exibidas nas telas. Para incluir ou tirar um item, basta editar aqui.

pub const PROGRAMAS: &[(&str, &[&str])] = &[
    ("Navegadores", &["Google Chrome", "Mozilla Firefox", "Brave"]),
    ("Utilitários", &["7-Zip", "Everything", "PowerToys"]),
    ("Mídia", &["VLC", "Spotify"]),
    ("Comunicação", &["Discord", "WhatsApp"]),
    ("Jogos", &["Steam", "Epic Games"]),
    ("Desenvolvimento", &["Visual Studio Code", "Git"]),
];

pub const AJUSTES: &[(&str, &[&str])] = &[
    (
        "Seguro",
        &[
            "Mostrar extensões de arquivos",
            "Alinhar a barra de tarefas à esquerda (Windows 11)",
            "Tirar a pesquisa do Bing do menu Iniciar",
            "Desativar sugestões e anúncios",
            "Menu de contexto clássico (Windows 11)",
        ],
    ),
    (
        "Moderado",
        &[
            "Remover apps que vêm com o Windows",
            "Desativar Widgets e Copilot",
            "Remover o OneDrive",
        ],
    ),
];

pub const LIMPEZA: &[&str] = &[
    "Arquivos temporários do usuário",
    "Arquivos temporários do Windows",
    "Cache do Windows Update",
    "Cache dos navegadores",
    "Lixeira",
];
