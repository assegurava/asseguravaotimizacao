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
mod inicializacao;
mod janela;
mod lateral;
mod limpeza;
mod moldura;
mod otimizacao;
mod privacidade;
mod seletor_cor;
mod tela_ajustes;
mod tela_hardware;
mod tela_inicializacao;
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
            // Tamanho fixo; só encolhe se a tela for pequena demais.
            .with_inner_size(tamanho_janela())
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

/// Tamanho da janela, em pontos (o Windows aumenta tudo junto conforme a
/// escala do monitor). O normal é 1280x800; numa tela pequena, como um
/// notebook 1920x1080 com escala de 150%, encolhe para caber na área útil.
fn tamanho_janela() -> [f32; 2] {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETWORKAREA, SystemParametersInfoW};

    const NORMAL: [f32; 2] = [1280.0, 800.0];
    const MINIMO: [f32; 2] = [1000.0, 660.0];
    const FOLGA: f32 = 40.0;

    let mut area = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: o Windows preenche o RECT local.
    let lida = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut area).cast(), 0) } != 0;
    // SAFETY: função sem parâmetros.
    let dpi = unsafe { GetDpiForSystem() };
    if !lida || dpi == 0 {
        return NORMAL;
    }
    let escala = dpi as f32 / 96.0;
    let largura = (area.right - area.left) as f32 / escala - FOLGA;
    let altura = (area.bottom - area.top) as f32 / escala - FOLGA;
    [NORMAL[0].min(largura).max(MINIMO[0]), NORMAL[1].min(altura).max(MINIMO[1])]
}
