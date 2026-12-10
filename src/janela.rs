//! Janela sem a barra de título do Windows. Como ela não existe mais, o app
//! cuida sozinho de arrastar, minimizar, maximizar, fechar e redimensionar.

use eframe::egui::{
    self, Color32, CursorIcon, Id, PointerButton, Rect, ResizeDirection, Sense, Stroke,
    ViewportCommand, pos2, vec2,
};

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

fn maximizada(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

fn alternar_maximizar(ctx: &egui::Context) {
    ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximizada(ctx)));
}

/// Segurar e arrastar o fundo move a janela; clique duplo maximiza.
/// Deve ser chamada antes dos outros elementos, para eles terem prioridade.
pub fn area_arrastar(ui: &mut egui::Ui, area: Rect) {
    let resposta = ui.interact(area, Id::unique("arrastar-janela"), Sense::click_and_drag());
    if resposta.drag_started_by(PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if resposta.double_clicked() {
        alternar_maximizar(ui.ctx());
    }
}

/// Botões minimizar, maximizar e fechar, no canto direito de `barra`.
pub fn botoes(ui: &mut egui::Ui, barra: Rect) {
    const LARGURA: f32 = 32.0;
    const ESPACO: f32 = 6.0;

    let altura = barra.height() - 8.0;
    let mut direita = barra.right() - 4.0;
    let mut proximo = || {
        let area = Rect::from_min_max(
            pos2(direita - LARGURA, barra.center().y - altura / 2.0),
            pos2(direita, barra.center().y + altura / 2.0),
        );
        direita -= LARGURA + ESPACO;
        area
    };
    let (fechar, maximizar, minimizar) = (proximo(), proximo(), proximo());
    let ctx = ui.ctx().clone();

    if botao(ui, fechar, "fechar", true, "Fechar").clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
    let resposta = botao(ui, maximizar, "maximizar", false, "Maximizar ou restaurar");
    if resposta.clicked() {
        alternar_maximizar(&ctx);
    }
    if botao(ui, minimizar, "minimizar", false, "Minimizar").clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
    }

    // Desenhos dentro dos botões.
    let pintor = ui.painter();
    let traco = Stroke::new(2.0, tema::TEXTO);
    let c = fechar.center();
    pintor.line_segment([c + vec2(-5.0, -5.0), c + vec2(5.0, 5.0)], Stroke::new(2.5, tema::TEXTO));
    pintor.line_segment([c + vec2(-5.0, 5.0), c + vec2(5.0, -5.0)], Stroke::new(2.5, tema::TEXTO));

    let c = maximizar.center();
    if maximizada(&ctx) {
        // Dois quadrados sobrepostos: restaurar.
        let atras = Rect::from_center_size(c + vec2(2.0, -2.0), vec2(9.0, 9.0));
        pintor.rect_stroke(atras, 1.0, traco, egui::StrokeKind::Middle);
        let frente = Rect::from_center_size(c + vec2(-2.0, 2.0), vec2(9.0, 9.0));
        pintor.rect_filled(frente, 1.0, tema::CINZA_BOTAO);
        pintor.rect_stroke(frente, 1.0, traco, egui::StrokeKind::Middle);
    } else {
        let quadrado = Rect::from_center_size(c, vec2(11.0, 11.0));
        pintor.rect_stroke(quadrado, 1.0, traco, egui::StrokeKind::Middle);
    }

    let c = minimizar.center();
    pintor.hline((c.x - 6.0)..=(c.x + 6.0), c.y + 4.0, traco);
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

/// Faixas finas nas bordas da janela para redimensionar com o mouse.
/// Deve ser chamada por último, para ter prioridade sobre o resto.
pub fn bordas(ui: &mut egui::Ui, tela: Rect) {
    if maximizada(ui.ctx()) {
        return;
    }
    const FINA: f32 = 6.0;
    const CANTO: f32 = 14.0;
    let (l, r, t, b) = (tela.left(), tela.right(), tela.top(), tela.bottom());

    use CursorIcon as C;
    use ResizeDirection as D;
    let regioes = [
        (Rect::from_min_max(pos2(l, t), pos2(l + CANTO, t + CANTO)), D::NorthWest, C::ResizeNorthWest),
        (Rect::from_min_max(pos2(r - CANTO, t), pos2(r, t + CANTO)), D::NorthEast, C::ResizeNorthEast),
        (Rect::from_min_max(pos2(l, b - CANTO), pos2(l + CANTO, b)), D::SouthWest, C::ResizeSouthWest),
        (Rect::from_min_max(pos2(r - CANTO, b - CANTO), pos2(r, b)), D::SouthEast, C::ResizeSouthEast),
        (Rect::from_min_max(pos2(l + CANTO, t), pos2(r - CANTO, t + FINA)), D::North, C::ResizeNorth),
        (Rect::from_min_max(pos2(l + CANTO, b - FINA), pos2(r - CANTO, b)), D::South, C::ResizeSouth),
        (Rect::from_min_max(pos2(l, t + CANTO), pos2(l + FINA, b - CANTO)), D::West, C::ResizeWest),
        (Rect::from_min_max(pos2(r - FINA, t + CANTO), pos2(r, b - CANTO)), D::East, C::ResizeEast),
    ];

    let apertou = ui.input(|i| i.pointer.primary_pressed());
    for (n, (area, direcao, cursor)) in regioes.into_iter().enumerate() {
        let resposta = ui
            .interact(area, Id::unique(("borda-janela", n)), Sense::drag())
            .on_hover_cursor(cursor);
        if apertou && resposta.is_pointer_button_down_on() {
            ui.ctx().send_viewport_cmd(ViewportCommand::BeginResize(direcao));
        }
    }
}
