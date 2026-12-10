//! Barra lateral: ícone colorido em cima, nome embaixo.
//! Ícones: Fluent UI System Icons, da Microsoft (licença em assets/icones).

use eframe::egui;

use crate::{telas::Secao, tema};

const LARGURA_ABERTA: f32 = 96.0;
const LARGURA_RECOLHIDA: f32 = 56.0;
const TAMANHO_ICONE: f32 = 22.0;
const TAMANHO_TEXTO: f32 = 11.5;
/// Espaço entre o fundo do item e as bordas da barra.
const MARGEM_ITEM: f32 = 6.0;

/// O que o usuário pediu ao clicar na barra.
pub enum Acao {
    Ir(Secao),
    Voltar,
}

pub fn mostrar(
    ui: &mut egui::Ui,
    atual: Secao,
    recolhida: &mut bool,
    pode_voltar: bool,
) -> Option<Acao> {
    let largura = if *recolhida {
        LARGURA_RECOLHIDA
    } else {
        LARGURA_ABERTA
    };
    let mut acao = None;

    // Sem margem lateral, para o tracinho vermelho encostar na borda.
    let moldura = egui::Frame::side_top_panel(ui.style())
        .fill(tema::FUNDO_LATERAL)
        .inner_margin(egui::Margin::symmetric(0, 6));

    egui::Panel::left("menu")
        .resizable(false)
        .exact_size(largura)
        .frame(moldura)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(0.0, 6.0);

            let topo = |ui: &mut egui::Ui, acao: &mut Option<Acao>, recolhida: &mut bool| {
                if botao_voltar(ui, pode_voltar).clicked() {
                    *acao = Some(Acao::Voltar);
                }
                if botao_menu(ui).clicked() {
                    *recolhida = !*recolhida;
                }
            };
            if *recolhida {
                topo(ui, &mut acao, recolhida);
            } else {
                ui.horizontal(|ui| topo(ui, &mut acao, recolhida));
            }
            ui.add_space(6.0);

            for secao in Secao::PRINCIPAIS {
                if item(ui, atual, secao, *recolhida) {
                    acao = Some(Acao::Ir(secao));
                }
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                ui.add_space(4.0);
                if item(ui, atual, Secao::Configuracoes, *recolhida) {
                    acao = Some(Acao::Ir(Secao::Configuracoes));
                }
            });
        });

    acao
}

/// Fundo dos itens: bem fraco ao passar o mouse, mais forte no selecionado.
fn cor_fundo(ui: &egui::Ui, selecionado: bool) -> egui::Color32 {
    let intensidade = if selecionado { 22 } else { 9 };
    if ui.visuals().dark_mode {
        egui::Color32::from_white_alpha(intensidade)
    } else {
        egui::Color32::from_rgba_premultiplied(0, 0, 0, intensidade)
    }
}

/// Área de um botão pequeno do topo (voltar e menu).
fn area_botao_topo(ui: &mut egui::Ui, ativo: bool) -> (egui::Rect, egui::Response) {
    let tamanho = egui::vec2(40.0, 32.0);
    let sentido = if ativo {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (area, resposta) = ui.allocate_exact_size(tamanho, sentido);
    if ativo && resposta.hovered() {
        ui.painter().rect_filled(area.shrink2(egui::vec2(2.0, 0.0)), 6.0, cor_fundo(ui, false));
    }
    (area, resposta)
}

/// Seta que volta para a tela anterior.
fn botao_voltar(ui: &mut egui::Ui, ativo: bool) -> egui::Response {
    let (area, resposta) = area_botao_topo(ui, ativo);
    let cor = if ativo {
        ui.visuals().text_color()
    } else {
        ui.visuals().weak_text_color()
    };
    let traco = egui::Stroke::new(1.5, cor);
    let c = area.center();
    let pintor = ui.painter();
    pintor.line_segment([c + egui::vec2(7.0, 0.0), c + egui::vec2(-7.0, 0.0)], traco);
    pintor.line_segment([c + egui::vec2(-7.0, 0.0), c + egui::vec2(-1.5, -5.5)], traco);
    pintor.line_segment([c + egui::vec2(-7.0, 0.0), c + egui::vec2(-1.5, 5.5)], traco);

    resposta.on_hover_text("Voltar")
}

/// Três traços, que recolhem ou abrem a barra.
fn botao_menu(ui: &mut egui::Ui) -> egui::Response {
    let (area, resposta) = area_botao_topo(ui, true);
    let traco = egui::Stroke::new(1.5, ui.visuals().text_color());
    let c = area.center();
    for deslocamento in [-5.0, 0.0, 5.0] {
        ui.painter().hline((c.x - 8.0)..=(c.x + 8.0), c.y + deslocamento, traco);
    }

    resposta.on_hover_text("Recolher ou abrir o menu")
}

/// Desenha um item da barra. Devolve `true` se ele foi clicado.
fn item(ui: &mut egui::Ui, atual: Secao, secao: Secao, recolhida: bool) -> bool {
    let largura = ui.available_width();
    let selecionado = atual == secao;

    // Com a barra aberta, o nome quebra em mais linhas se não couber.
    let nome = (!recolhida).then(|| {
        let cor = if selecionado {
            ui.visuals().strong_text_color()
        } else {
            ui.visuals().text_color()
        };
        let mut texto = egui::text::LayoutJob::simple(
            secao.titulo().to_owned(),
            egui::FontId::proportional(TAMANHO_TEXTO),
            cor,
            largura - 2.0 * MARGEM_ITEM - 6.0,
        );
        texto.halign = egui::Align::Center;
        ui.painter().layout_job(texto)
    });

    let altura = match &nome {
        Some(nome) => 10.0 + TAMANHO_ICONE + 6.0 + nome.size().y + 10.0,
        None => 44.0,
    };
    let (area, resposta) =
        ui.allocate_exact_size(egui::vec2(largura, altura), egui::Sense::click());

    resposta.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, true, selecionado, secao.titulo())
    });

    if selecionado || resposta.hovered() {
        let fundo = area.shrink2(egui::vec2(MARGEM_ITEM, 0.0));
        ui.painter().rect_filled(fundo, 8.0, cor_fundo(ui, selecionado));
    }
    if selecionado {
        let traco = egui::Rect::from_center_size(
            egui::pos2(area.left() + 2.0, area.center().y),
            egui::vec2(3.0, 16.0),
        );
        ui.painter().rect_filled(traco, 2.0, tema::AZUL);
    }

    let centro_icone = match nome {
        Some(_) => egui::pos2(area.center().x, area.top() + 10.0 + TAMANHO_ICONE / 2.0),
        None => area.center(),
    };
    let area_icone = egui::Rect::from_center_size(centro_icone, egui::Vec2::splat(TAMANHO_ICONE));
    egui::Image::new(secao.icone()).paint_at(ui, area_icone);

    match nome {
        // Texto centralizado: a posição indica o meio da linha.
        Some(nome) => {
            let posicao = egui::pos2(area.center().x, area_icone.bottom() + 6.0);
            ui.painter().galley(posicao, nome, ui.visuals().text_color());
        }
        None => {
            resposta.clone().on_hover_text(secao.titulo());
        }
    }

    resposta.clicked()
}
