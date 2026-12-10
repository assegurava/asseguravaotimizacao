//! Janela sem a barra de título do Windows. Como ela não existe mais, o app
//! cuida sozinho de arrastar, minimizar e fechar. O tamanho é fixo.

use eframe::egui::{self, Color32, Id, PointerButton, Rect, Sense, Stroke, ViewportCommand, pos2, vec2};

use crate::tema;

const VERMELHO_X: Color32 = Color32::from_rgb(0xE5, 0x3B, 0x5A);

/// No Windows 11, mesmo sem a barra de título, o sistema desenha uma borda
/// fina e arredonda os cantos da janela. Isso desliga os dois, para sobrar só
/// a moldura do app. No Windows 10 essas opções não existem e nada muda.
pub fn tirar_borda_do_windows(cc: &eframe::CreationContext<'_>) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
        DwmSetWindowAttribute,
    };

    let Ok(alca) = cc.window_handle() else { return };
    let RawWindowHandle::Win32(win32) = alca.as_raw() else { return };
    let hwnd = win32.hwnd.get() as windows_sys::Win32::Foundation::HWND;

    let sem_cor: u32 = DWMWA_COLOR_NONE;
    let sem_arredondar = DWMWCP_DONOTROUND;
    // Se o Windows recusar (versões antigas), o resultado é ignorado de propósito.
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR as u32,
            (&sem_cor as *const u32).cast(),
            size_of::<u32>() as u32,
        );
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            (&sem_arredondar as *const i32).cast(),
            size_of::<i32>() as u32,
        );
    }
}

/// Segurar e arrastar a moldura move a janela.
/// Deve ser chamada antes dos outros elementos, para eles terem prioridade.
pub fn area_arrastar(ui: &mut egui::Ui, area: Rect) {
    let resposta = ui.interact(area, Id::unique("arrastar-janela"), Sense::drag());
    if resposta.drag_started_by(PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

/// Botões minimizar e fechar, no canto direito de `barra`.
pub fn botoes(ui: &mut egui::Ui, barra: Rect) {
    const LARGURA: f32 = 32.0;
    const ESPACO: f32 = 6.0;

    let altura = barra.height() - 8.0;
    let area = |direita: f32| {
        Rect::from_min_max(
            pos2(direita - LARGURA, barra.center().y - altura / 2.0),
            pos2(direita, barra.center().y + altura / 2.0),
        )
    };
    let fechar = area(barra.right() - 4.0);
    let minimizar = area(fechar.left() - ESPACO);

    if botao(ui, fechar, "fechar", true, "Fechar").clicked() {
        ui.ctx().send_viewport_cmd(ViewportCommand::Close);
    }
    if botao(ui, minimizar, "minimizar", false, "Minimizar").clicked() {
        ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
    }

    // Desenhos dentro dos botões.
    let pintor = ui.painter();
    let traco_x = Stroke::new(2.5, tema::TEXTO);
    let c = fechar.center();
    pintor.line_segment([c + vec2(-5.0, -5.0), c + vec2(5.0, 5.0)], traco_x);
    pintor.line_segment([c + vec2(-5.0, 5.0), c + vec2(5.0, -5.0)], traco_x);

    let c = minimizar.center();
    pintor.hline((c.x - 6.0)..=(c.x + 6.0), c.y + 4.0, Stroke::new(2.0, tema::TEXTO));
}

fn botao(ui: &mut egui::Ui, area: Rect, id: &str, vermelho: bool, dica: &str) -> egui::Response {
    let resposta = ui.interact(area, Id::unique(("botao-janela", id)), Sense::click());
    let fundo = match (vermelho, resposta.hovered()) {
        (true, false) => VERMELHO_X,
        (true, true) => tema::VERMELHO,
        (false, false) => tema::CINZA_BOTAO,
        (false, true) => Color32::from_rgb(0x5A, 0x5F, 0x6D),
    };
    ui.painter().rect(area, 5.0, fundo, Stroke::new(2.0, tema::CONTORNO), egui::StrokeKind::Inside);
    resposta.on_hover_text(dica)
}
