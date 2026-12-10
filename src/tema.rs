//! Cores e fontes do aplicativo. Para mudar a aparência, comece por aqui.
//! Fonte dos títulos: Lilita One (licença em assets/fontes/OFL.txt).

use std::sync::Arc;

use eframe::egui::{self, Color32, FontFamily, FontId, Stroke, TextStyle};

const fn cor(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Fundo da janela, atrás da moldura.
pub const FUNDO_JANELA: Color32 = cor(0x0C0E13);
pub const FUNDO: Color32 = cor(0x17181C);
pub const FUNDO_LATERAL: Color32 = cor(0x111216);
pub const PAINEL: Color32 = cor(0x24262D);
pub const BORDA: Color32 = cor(0x3A3D47);
/// Contorno grosso e escuro das abas e faixas, no estilo de jogo.
pub const CONTORNO: Color32 = cor(0x0B0C0F);
/// Cor principal: item selecionado, faixas de título, borda do marcado.
pub const AZUL: Color32 = cor(0x2F8CFF);
/// Botão principal (instalar, aplicar).
pub const AZUL_CLARO: Color32 = cor(0x4FC3FF);
pub const CINZA_BOTAO: Color32 = cor(0x4A4E5A);
pub const VERDE: Color32 = cor(0x3DDC84);
pub const VERMELHO: Color32 = cor(0xFF4D5E);
/// Etiqueta de risco moderado.
pub const AMARELO: Color32 = cor(0xFFC14D);
pub const TEXTO: Color32 = cor(0xF2F4F8);
pub const TEXTO_FRACO: Color32 = cor(0xA0A6B4);

/// Família usada nos títulos.
pub fn fonte_titulo() -> FontFamily {
    FontFamily::Name("titulo".into())
}

pub fn aplicar(ctx: &egui::Context) {
    instalar_fontes(ctx);
    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, |estilo| {
        use FontFamily::Proportional;
        estilo.text_styles.insert(TextStyle::Heading, FontId::new(28.0, fonte_titulo()));
        estilo.text_styles.insert(TextStyle::Body, FontId::new(15.0, Proportional));
        estilo.text_styles.insert(TextStyle::Button, FontId::new(15.0, Proportional));
        estilo.text_styles.insert(TextStyle::Small, FontId::new(12.0, Proportional));
        estilo.spacing.item_spacing = egui::vec2(10.0, 8.0);
        estilo.spacing.button_padding = egui::vec2(12.0, 6.0);

        let v = &mut estilo.visuals;
        v.panel_fill = FUNDO;
        v.window_fill = PAINEL;
        v.window_stroke = Stroke::new(1.0, BORDA);
        v.extreme_bg_color = FUNDO_LATERAL;
        v.faint_bg_color = PAINEL;
        v.weak_text_color = Some(TEXTO_FRACO);
        v.hyperlink_color = AZUL_CLARO;
        v.error_fg_color = VERMELHO;
        v.selection.bg_fill = AZUL;
        v.selection.stroke = Stroke::new(1.0, TEXTO);

        let w = &mut v.widgets;
        w.noninteractive.bg_stroke = Stroke::new(1.0, BORDA);
        w.noninteractive.fg_stroke = Stroke::new(1.0, TEXTO);
        for (estado, fundo) in [
            (&mut w.inactive, CINZA_BOTAO),
            (&mut w.hovered, cor(0x5A5F6D)),
            (&mut w.active, AZUL),
            (&mut w.open, CINZA_BOTAO),
        ] {
            estado.bg_fill = fundo;
            estado.weak_bg_fill = fundo;
            estado.fg_stroke = Stroke::new(1.5, TEXTO);
        }
        w.hovered.bg_stroke = Stroke::new(1.0, AZUL);
    });
}

fn instalar_fontes(ctx: &egui::Context) {
    let mut fontes = egui::FontDefinitions::default();
    fontes.font_data.insert(
        "lilita".into(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fontes/LilitaOne-Regular.ttf"
        ))),
    );
    // Se faltar algum caractere na Lilita, usa a fonte normal.
    let mut titulo = vec!["lilita".to_owned()];
    titulo.extend(fontes.families[&FontFamily::Proportional].iter().cloned());
    fontes.families.insert(fonte_titulo(), titulo);
    ctx.set_fonts(fontes);
}

/// Moldura dos cartões e quadros.
pub fn quadro() -> egui::Frame {
    egui::Frame::new()
        .fill(PAINEL)
        .stroke(Stroke::new(1.0, BORDA))
        .corner_radius(10.0)
        .inner_margin(14.0)
}
