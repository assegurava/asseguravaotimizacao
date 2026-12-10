//! Barra lateral: ícone colorido em cima, nome embaixo.
//! Ícones: Fluent UI System Icons, da Microsoft (licença em assets/icones).

use eframe::egui;

use crate::telas::Secao;

const LARGURA_ABERTA: f32 = 92.0;
const LARGURA_RECOLHIDA: f32 = 56.0;
const COR_DESTAQUE: egui::Color32 = egui::Color32::from_rgb(229, 72, 77);

pub fn mostrar(ui: &mut egui::Ui, atual: &mut Secao, recolhida: &mut bool) {
    let largura = if *recolhida {
        LARGURA_RECOLHIDA
    } else {
        LARGURA_ABERTA
    };

    egui::Panel::left("menu")
        .resizable(false)
        .exact_size(largura)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.add_space(4.0);
            if botao_menu(ui).clicked() {
                *recolhida = !*recolhida;
            }

            for secao in Secao::PRINCIPAIS {
                item(ui, atual, secao, *recolhida);
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                ui.add_space(4.0);
                item(ui, atual, Secao::Configuracoes, *recolhida);
            });
        });
}

/// Botão com três traços, que recolhe ou abre a barra.
fn botao_menu(ui: &mut egui::Ui) -> egui::Response {
    let tamanho = egui::vec2(ui.available_width(), 32.0);
    let (area, resposta) = ui.allocate_exact_size(tamanho, egui::Sense::click());

    if resposta.hovered() {
        let fundo = ui.visuals().widgets.hovered.weak_bg_fill;
        ui.painter().rect_filled(area, 8.0, fundo);
    }

    let traco = egui::Stroke::new(1.5, ui.visuals().text_color());
    let centro = area.center();
    for deslocamento in [-5.0, 0.0, 5.0] {
        ui.painter().hline(
            (centro.x - 8.0)..=(centro.x + 8.0),
            centro.y + deslocamento,
            traco,
        );
    }

    resposta.on_hover_text("Recolher ou abrir o menu")
}

fn item(ui: &mut egui::Ui, atual: &mut Secao, secao: Secao, recolhida: bool) {
    let altura = if recolhida { 44.0 } else { 62.0 };
    let tamanho = egui::vec2(ui.available_width(), altura);
    let (area, resposta) = ui.allocate_exact_size(tamanho, egui::Sense::click());
    let selecionado = *atual == secao;

    resposta.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, true, selecionado, secao.titulo())
    });

    // Fundo arredondado e tracinho colorido no item selecionado.
    if selecionado || resposta.hovered() {
        let estados = &ui.visuals().widgets;
        let fundo = if selecionado {
            estados.inactive.weak_bg_fill
        } else {
            estados.hovered.weak_bg_fill
        };
        ui.painter().rect_filled(area, 8.0, fundo);
    }
    if selecionado {
        let traco = egui::Rect::from_center_size(
            egui::pos2(area.left() + 2.0, area.center().y),
            egui::vec2(3.0, 20.0),
        );
        ui.painter().rect_filled(traco, 2.0, COR_DESTAQUE);
    }

    let centro_icone = if recolhida {
        area.center()
    } else {
        egui::pos2(area.center().x, area.top() + 23.0)
    };
    let area_icone = egui::Rect::from_center_size(centro_icone, egui::vec2(28.0, 28.0));
    egui::Image::new(secao.icone()).paint_at(ui, area_icone);

    if recolhida {
        resposta.clone().on_hover_text(secao.titulo());
    } else {
        ui.painter().text(
            egui::pos2(area.center().x, area.bottom() - 6.0),
            egui::Align2::CENTER_BOTTOM,
            secao.titulo(),
            egui::FontId::proportional(12.0),
            ui.visuals().strong_text_color(),
        );
    }

    if resposta.clicked() {
        *atual = secao;
    }
}
