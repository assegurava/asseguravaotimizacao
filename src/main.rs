// Na versao final (release), nao abre uma janela de terminal junto com o app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ajustes;
mod botoes;
mod cartoes;
mod criador;
mod dados;
mod energia;
mod hardware;
mod inicio;
mod atualizacao;
mod jogos;
mod notificacoes;
mod sons;
mod instalador;
mod janela;
mod lateral;
mod moldura;
mod otimizacao;
mod privacidade;
mod seletor_cor;
mod tela_ajustes;
mod tela_hardware;
mod telas;
mod tema;

use eframe::egui;

/// Argumento usado quando o app reabre a si mesmo sem transparência.
const SEM_TRANSPARENCIA: &str = "--sem-transparencia";

fn main() -> eframe::Result {
    if std::env::args().any(|arg| arg == SEM_TRANSPARENCIA) {
        return abrir(false);
    }

    // A transparência precisa de OpenGL. Num Windows recém-instalado, sem
    // driver de vídeo, o OpenGL pode faltar: nesse caso o app reabre a si
    // mesmo no modo de desenho comum, com fundo escuro em vez de transparente.
    // (O Windows não deixa a mesma janela ser criada duas vezes no mesmo processo.)
    match abrir(true) {
        Ok(()) => Ok(()),
        Err(erro) => {
            let reaberto = std::env::current_exe()
                .and_then(|exe| std::process::Command::new(exe).arg(SEM_TRANSPARENCIA).spawn());
            if reaberto.is_ok() { Ok(()) } else { Err(erro) }
        }
    }
}

fn abrir(transparente: bool) -> eframe::Result {
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            // Tamanho único, que cabe até num notebook 1920x1080 com escala de
            // 150% (área útil de cerca de 1280x690). O Windows aumenta tudo
            // junto conforme a escala do monitor.
            .with_inner_size([1000.0, 660.0])
            .with_resizable(false)
            .with_maximize_button(false)
            // Sem a barra de título do Windows: a moldura do app faz esse papel.
            .with_decorations(false)
            .with_transparent(transparente)
            // Ícone da barra de tarefas e do Alt+Tab.
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icone/icone-256.png"))
                    .expect("ícone do app inválido"),
            ),
        centered: true,
        renderer: if transparente {
            eframe::Renderer::Glow
        } else {
            eframe::Renderer::Wgpu
        },
        ..Default::default()
    };

    eframe::run_native(
        "Assegurava Optimizer",
        opcoes,
        Box::new(move |cc| {
            janela::tirar_borda_do_windows(cc);
            egui_extras::install_image_loaders(&cc.egui_ctx);
            tema::aplicar(&cc.egui_ctx);
            Ok(Box::new(telas::App::novo(transparente, &cc.egui_ctx)))
        }),
    )
}
