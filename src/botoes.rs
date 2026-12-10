//! Botões em pílula com contorno grosso e sombra dura, como o "BUY" do modelo.

use eframe::egui::{self, Color32, FontId, Response, Sense, Stroke, vec2};

use crate::tema;

/// Botão principal: versão clara da cor de destaque, com texto escuro.
/// Se a cor escolhida for escura demais, o texto fica branco com sombra.
pub fn principal(ui: &mut egui::Ui, texto: &str, ativo: bool) -> Response {
    let fundo = tema::destaque_claro();
    let mouse = tema::clarear(fundo, 0.25);
    if tema::luminosidade(fundo) < 0.45 {
        pilula(ui, texto, 18.0, fundo, mouse, tema::TEXTO, ativo, true)
    } else {
        pilula(ui, texto, 18.0, fundo, mouse, tema::CONTORNO, ativo, false)
    }
}

/// Botão secundário: cinza com texto claro.
pub fn secundario(ui: &mut egui::Ui, texto: &str, ativo: bool) -> Response {
    pilula(ui, texto, 14.0, tema::CINZA_BOTAO, Color32::from_rgb(0x5A, 0x5F, 0x6D), tema::TEXTO, ativo, true)
}

/// Moldura das janelas que aparecem por cima da tela.
pub fn quadro_janela() -> egui::Frame {
    egui::Frame::new()
        .fill(tema::PAINEL)
        .stroke(Stroke::new(3.0, tema::CONTORNO))
        .corner_radius(10.0)
        .inner_margin(18.0)
}

/// Título grande das janelas.
pub fn titulo_janela(ui: &mut egui::Ui, texto: &str) {
    ui.label(
        egui::RichText::new(texto.to_uppercase())
            .font(FontId::new(22.0, tema::fonte_titulo()))
            .color(tema::destaque_claro()),
    );
}

/// Etiqueta em pílula, só para mostrar informação (não é clicável).
pub fn contador(ui: &mut egui::Ui, texto: &str) {
    let galeria = ui.painter().layout_no_wrap(
        texto.to_uppercase(),
        FontId::new(14.0, tema::fonte_titulo()),
        tema::TEXTO,
    );
    let tamanho = galeria.size() + vec2(24.0, 12.0);
    let (area, _) = ui.allocate_exact_size(tamanho, Sense::hover());
    let pintor = ui.painter();
    pintor.rect(area, tamanho.y / 2.0, tema::FUNDO, Stroke::new(1.5, tema::destaque()), egui::StrokeKind::Inside);
    pintor.galley(area.center() - galeria.size() / 2.0, galeria, tema::TEXTO);
}

#[allow(clippy::too_many_arguments)]
fn pilula(
    ui: &mut egui::Ui,
    texto: &str,
    tamanho_fonte: f32,
    fundo: Color32,
    fundo_mouse: Color32,
    cor_texto: Color32,
    ativo: bool,
    sombra_no_texto: bool,
) -> Response {
    let galeria = ui.painter().layout_no_wrap(
        texto.to_uppercase(),
        FontId::new(tamanho_fonte, tema::fonte_titulo()),
        cor_texto,
    );
    let tamanho = galeria.size() + vec2(36.0, 16.0);
    let sentido = if ativo { Sense::click() } else { Sense::hover() };
    let (area, resposta) = ui.allocate_exact_size(tamanho, sentido);
    resposta.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ativo, texto));

    let apertado = ativo && resposta.is_pointer_button_down_on();
    let raio = tamanho.y / 2.0;
    let pintor = ui.painter();

    // Sombra dura embaixo. Ao apertar, o botão desce e cobre a sombra.
    let desenho = if apertado {
        area.translate(vec2(0.0, 3.0))
    } else {
        pintor.rect_filled(area.translate(vec2(0.0, 3.0)), raio, tema::CONTORNO);
        area
    };
    let mut cor_fundo = if ativo && resposta.hovered() { fundo_mouse } else { fundo };
    let mut cor = cor_texto;
    if !ativo {
        cor_fundo = cor_fundo.gamma_multiply(0.45);
        cor = cor.gamma_multiply(0.6);
    }
    pintor.rect(desenho, raio, cor_fundo, Stroke::new(2.5, tema::CONTORNO), egui::StrokeKind::Inside);

    let posicao = desenho.center() - galeria.size() / 2.0;
    if sombra_no_texto {
        pintor.galley_with_override_text_color(posicao + vec2(1.5, 1.5), galeria.clone(), tema::CONTORNO);
    }
    pintor.galley_with_override_text_color(posicao, galeria, cor);
    resposta
}
