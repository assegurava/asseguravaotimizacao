//! Redes do criador do app: faixa na tela Início e ícones na barra lateral.
//! Para trocar o nome ou os links, edite só as constantes abaixo.

use eframe::egui::{self, Rect, Sense, Stroke, pos2, vec2};

use crate::dados::Logo;
use crate::{cartoes, tema};

pub const NOME: &str = "@assegurava";
const FRASE: &str = "Me segue para mais dicas de PC!";

/// O que acontece ao clicar numa rede.
#[derive(Clone, Copy)]
enum Acao {
    /// Abre o link no navegador.
    Abrir(&'static str),
    /// Copia o texto (o Discord não tem link para um usuário).
    Copiar(&'static str),
}

struct Rede {
    nome: &'static str,
    logo: Logo,
    acao: Acao,
}

const REDES: [Rede; 3] = [
    Rede {
        nome: "TikTok",
        logo: Logo {
            uri: "bytes://logos/tiktok.png",
            bytes: include_bytes!("../assets/logos/tiktok.png"),
        },
        acao: Acao::Abrir("https://www.tiktok.com/@assegurava"),
    },
    Rede {
        nome: "Discord",
        logo: Logo {
            uri: "bytes://logos/discord.svg",
            bytes: include_bytes!("../assets/logos/discord.svg"),
        },
        acao: Acao::Copiar("assegurava"),
    },
    Rede {
        nome: "Roblox",
        logo: Logo {
            uri: "bytes://logos/roblox.png",
            bytes: include_bytes!("../assets/logos/roblox.png"),
        },
        acao: Acao::Abrir("https://www.roblox.com/users/12158585893/profile"),
    },
];

/// Por quanto tempo aparece "Copiado!" depois de copiar.
const TEMPO_COPIADO: f64 = 2.0;

/// Faixa da tela Início com o nome e um botão para cada rede.
pub fn faixa(ui: &mut egui::Ui) {
    const ALTURA: f32 = 76.0;
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), ALTURA), Sense::hover());
    let pintor = ui.painter().clone();
    pintor.rect_filled(area, 8.0, tema::PAINEL);
    // Tira colorida na esquerda, como as abas. Fica um pouco para dentro,
    // para o contorno escuro cobrir a beirada e o azul não vazar nos cantos.
    let dentro = area.shrink(1.5);
    let tira = Rect::from_min_size(dentro.min, vec2(8.0, dentro.height()));
    pintor.rect_filled(tira, egui::CornerRadius { nw: 7, sw: 7, ne: 0, se: 0 }, tema::destaque());
    pintor.rect_stroke(area, 8.0, Stroke::new(3.0, tema::CONTORNO), egui::StrokeKind::Inside);

    let esquerda = area.left() + 22.0;
    pintor.text(
        pos2(esquerda, area.top() + 12.0),
        egui::Align2::LEFT_TOP,
        "CRIADOR",
        egui::FontId::new(12.0, tema::fonte_titulo()),
        tema::TEXTO_FRACO,
    );
    let nome = pintor.layout_no_wrap(
        NOME.to_uppercase(),
        egui::FontId::new(22.0, tema::fonte_titulo()),
        tema::destaque_claro(),
    );
    let posicao = pos2(esquerda, area.top() + 26.0);
    pintor.galley_with_override_text_color(posicao + vec2(2.0, 2.0), nome.clone(), tema::CONTORNO);
    pintor.galley(posicao, nome, tema::destaque_claro());
    pintor.text(
        pos2(esquerda, area.bottom() - 12.0),
        egui::Align2::LEFT_BOTTOM,
        FRASE,
        egui::FontId::proportional(12.0),
        tema::TEXTO_FRACO,
    );

    // Botões à direita, do último para o primeiro.
    let botoes = Rect::from_min_max(
        pos2(area.center().x - 40.0, area.top()),
        pos2(area.right() - 14.0, area.bottom()),
    );
    let layout = egui::Layout::right_to_left(egui::Align::Center);
    ui.scope_builder(egui::UiBuilder::new().max_rect(botoes).layout(layout), |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for rede in REDES.iter().rev() {
            botao_grande(ui, rede);
        }
    });
}

/// Ícones pequenos das redes, para o rodapé da barra lateral.
/// `ui` deve estar montando de baixo para cima (como o rodapé da barra).
/// Na barra recolhida eles ficam um embaixo do outro.
pub fn icones(ui: &mut egui::Ui, recolhida: bool) {
    if recolhida {
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            // De baixo para cima, então a ordem é invertida.
            for rede in REDES.iter().rev() {
                icone(ui, rede);
            }
        });
    } else {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.add_space(8.0);
            for rede in &REDES {
                icone(ui, rede);
            }
        });
    }
}

/// Pílula cinza com o logotipo e o nome da rede.
fn botao_grande(ui: &mut egui::Ui, rede: &Rede) {
    const TAMANHO_LOGO: f32 = 20.0;
    let texto = ui.painter().layout_no_wrap(
        rede.nome.to_uppercase(),
        egui::FontId::new(14.0, tema::fonte_titulo()),
        tema::TEXTO,
    );
    let tamanho = vec2(14.0 + TAMANHO_LOGO + 8.0 + texto.size().x + 16.0, 38.0);
    let (area, resposta) = ui.allocate_exact_size(tamanho, Sense::click());
    let resposta = resposta.on_hover_cursor(egui::CursorIcon::PointingHand);
    resposta.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, rede.nome));

    // Mesmo visual dos botões do app: sombra dura que some ao apertar.
    let apertado = resposta.is_pointer_button_down_on();
    let pintor = ui.painter();
    let raio = tamanho.y / 2.0;
    let desenho = if apertado {
        area.translate(vec2(0.0, 3.0))
    } else {
        pintor.rect_filled(area.translate(vec2(0.0, 3.0)), raio, tema::CONTORNO);
        area
    };
    let fundo = if resposta.hovered() { egui::Color32::from_rgb(0x5A, 0x5F, 0x6D) } else { tema::CINZA_BOTAO };
    pintor.rect(desenho, raio, fundo, Stroke::new(2.5, tema::CONTORNO), egui::StrokeKind::Inside);

    let caixa_logo = Rect::from_center_size(
        pos2(desenho.left() + 14.0 + TAMANHO_LOGO / 2.0, desenho.center().y),
        vec2(TAMANHO_LOGO, TAMANHO_LOGO),
    );
    rede.logo.desenhar(ui, caixa_logo);
    let posicao = pos2(caixa_logo.right() + 8.0, desenho.center().y - texto.size().y / 2.0);
    cartoes::texto_com_contorno(ui.painter(), posicao, texto);

    executar(ui, rede, &resposta);
}

/// Quadradinho com o logotipo, para a barra lateral.
fn icone(ui: &mut egui::Ui, rede: &Rede) {
    let (area, resposta) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    let resposta = resposta.on_hover_cursor(egui::CursorIcon::PointingHand);
    resposta.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, rede.nome));
    if resposta.hovered() {
        ui.painter().rect_filled(area, 6.0, egui::Color32::from_rgb(0x2A, 0x2D, 0x35));
    }
    rede.logo.desenhar(ui, area.shrink(5.0));
    executar(ui, rede, &resposta);
}

/// Dica ao passar o mouse e o que acontece ao clicar.
fn executar(ui: &egui::Ui, rede: &Rede, resposta: &egui::Response) {
    let id = egui::Id::unique(("copiado", rede.nome));
    let agora = ui.input(|i| i.time);
    let copiado_em: Option<f64> = ui.data(|d| d.get_temp(id));
    let acabou_de_copiar = copiado_em.is_some_and(|t| agora - t < TEMPO_COPIADO);

    let dica = match rede.acao {
        Acao::Abrir(_) => format!("Abrir meu {} no navegador", rede.nome),
        Acao::Copiar(texto) if acabou_de_copiar => format!("Copiado: {texto}"),
        Acao::Copiar(texto) => format!("{}: {texto} (clique para copiar)", rede.nome),
    };
    resposta.clone().on_hover_text(dica);

    if resposta.clicked() {
        match rede.acao {
            Acao::Abrir(link) => ui.ctx().open_url(egui::OpenUrl::new_tab(link)),
            Acao::Copiar(texto) => {
                ui.ctx().copy_text(texto.to_owned());
                ui.data_mut(|d| d.insert_temp(id, agora));
            }
        }
    }
    if acabou_de_copiar {
        // Redesenha até a dica "Copiado" sumir.
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
    }
}
