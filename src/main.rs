// Na versao final (release), nao abre uma janela de terminal junto com o app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cartoes;
mod dados;
mod lateral;
mod telas;
mod tema;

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
            tema::aplicar(&cc.egui_ctx);
            Ok(Box::new(telas::App::default()))
        }),
    )
}
