// Na versao final (release), nao abre uma janela de terminal junto com o app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod dados;
mod lateral;
mod telas;

use eframe::egui;

fn main() -> eframe::Result {
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 640.0])
            .with_min_inner_size([760.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Pós-Instalação Windows",
        opcoes,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            configurar_estilo(&cc.egui_ctx);
            Ok(Box::new(telas::App::default()))
        }),
    )
}

/// Tema escuro por padrão, textos maiores e mais espaço entre os itens.
fn configurar_estilo(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|estilo| {
        use egui::{FontFamily::Proportional, FontId, TextStyle};
        estilo.text_styles.insert(TextStyle::Heading, FontId::new(24.0, Proportional));
        estilo.text_styles.insert(TextStyle::Body, FontId::new(15.0, Proportional));
        estilo.text_styles.insert(TextStyle::Button, FontId::new(15.0, Proportional));
        estilo.text_styles.insert(TextStyle::Small, FontId::new(12.0, Proportional));
        estilo.spacing.item_spacing = egui::vec2(10.0, 8.0);
        estilo.spacing.button_padding = egui::vec2(12.0, 6.0);
    });
}
