// Na versao final (release), nao abre uma janela de terminal junto com o app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cartoes;
mod dados;
mod janela;
mod lateral;
mod moldura;
mod telas;
mod tema;

use eframe::egui;

fn main() -> eframe::Result {
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1060.0, 720.0])
            .with_min_inner_size([900.0, 600.0])
            // Sem a barra de título do Windows: a moldura do app faz esse papel.
            .with_decorations(false),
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
