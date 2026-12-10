//! Barra lateral em abas: ícone e nome lado a lado, e a aba selecionada
//! em azul com uma ponta de seta apontando para o conteúdo.
//! Ícones: Fluent UI System Icons, da Microsoft (licença em assets/icones).

use eframe::egui::{self, Color32, Pos2, Stroke, pos2, vec2};

use crate::{telas::Secao, tema};

const LARGURA_ABERTA: f32 = 196.0;
const LARGURA_RECOLHIDA: f32 = 60.0;
const ALTURA_ABA: f32 = 40.0;
const TAMANHO_ICONE: f32 = 22.0;
const TAMANHO_TEXTO: f32 = 15.0;
/// Espaço livre à esquerda das abas.
const RECUO: f32 = 8.0;
/// Comprimento da ponta de seta da aba selecionada.
const PONTA: f32 = 12.0;

const CONTORNO: Color32 = Color32::from_rgb(0x0B, 0x0C, 0x0F);
const ABA: Color32 = Color32::from_rgb(0x1E, 0x20, 0x26);
const ABA_MOUSE: Color32 = Color32::from_rgb(0x2A, 0x2D, 0x35);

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

    // Sem margem lateral: a ponta da aba selecionada encosta no conteúdo.
    let moldura = egui::Frame::side_top_panel(ui.style())
        .fill(tema::FUNDO_LATERAL)
        .inner_margin(egui::Margin::symmetric(0, 6));

    egui::Panel::left("menu")
        .resizable(false)
        .exact_size(largura)
        .frame(moldura)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 6.0);

            let topo = |ui: &mut egui::Ui, acao: &mut Option<Acao>, recolhida: &mut bool| {
                if botao_voltar(ui, pode_voltar).clicked() {
                    *acao = Some(Acao::Voltar);
                }
                if botao_menu(ui).clicked() {
                    *recolhida = !*recolhida;
                }
            };
            if *recolhida {
                ui.vertical_centered(|ui| topo(ui, &mut acao, recolhida));
            } else {
                ui.horizontal(|ui| {
                    ui.add_space(RECUO - 4.0);
                    topo(ui, &mut acao, recolhida);
                });
            }
            ui.add_space(10.0);

            for secao in Secao::PRINCIPAIS {
                if aba(ui, atual, secao, *recolhida) {
                    acao = Some(Acao::Ir(secao));
                }
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                ui.add_space(4.0);
                if aba(ui, atual, Secao::Configuracoes, *recolhida) {
                    acao = Some(Acao::Ir(Secao::Configuracoes));
                }
            });
        });

    acao
}

/// Área de um botão pequeno do topo (voltar e menu).
fn area_botao_topo(ui: &mut egui::Ui, ativo: bool) -> (egui::Rect, egui::Response) {
    let sentido = if ativo {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (area, resposta) = ui.allocate_exact_size(vec2(40.0, 32.0), sentido);
    if ativo && resposta.hovered() {
        ui.painter().rect_filled(area.shrink2(vec2(2.0, 0.0)), 6.0, ABA_MOUSE);
    }
    (area, resposta)
}

/// Seta que volta para a tela anterior.
fn botao_voltar(ui: &mut egui::Ui, ativo: bool) -> egui::Response {
    let (area, resposta) = area_botao_topo(ui, ativo);
    let cor = if ativo { tema::TEXTO } else { ui.visuals().weak_text_color() };
    let traco = Stroke::new(1.5, cor);
    let c = area.center();
    let pintor = ui.painter();
    pintor.line_segment([c + vec2(7.0, 0.0), c + vec2(-7.0, 0.0)], traco);
    pintor.line_segment([c + vec2(-7.0, 0.0), c + vec2(-1.5, -5.5)], traco);
    pintor.line_segment([c + vec2(-7.0, 0.0), c + vec2(-1.5, 5.5)], traco);

    resposta.on_hover_text("Voltar")
}

/// Três traços, que recolhem ou abrem a barra.
fn botao_menu(ui: &mut egui::Ui) -> egui::Response {
    let (area, resposta) = area_botao_topo(ui, true);
    let traco = Stroke::new(1.5, tema::TEXTO);
    let c = area.center();
    for deslocamento in [-5.0, 0.0, 5.0] {
        ui.painter().hline((c.x - 8.0)..=(c.x + 8.0), c.y + deslocamento, traco);
    }

    resposta.on_hover_text("Recolher ou abrir o menu")
}

/// Desenha uma aba. Devolve `true` se ela foi clicada.
fn aba(ui: &mut egui::Ui, atual: Secao, secao: Secao, recolhida: bool) -> bool {
    let largura = ui.available_width();
    let (area, resposta) =
        ui.allocate_exact_size(vec2(largura, ALTURA_ABA), egui::Sense::click());
    let selecionada = atual == secao;

    resposta.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, true, selecionada, secao.titulo())
    });

    // Formato da aba. A selecionada ganha a ponta de seta à direita.
    let esquerda = area.left() + RECUO;
    let (cima, baixo, meio) = (area.top(), area.bottom(), area.center().y);
    let pontos: Vec<Pos2> = if selecionada && !recolhida {
        let direita = area.right() - 1.0;
        vec![
            pos2(esquerda, cima),
            pos2(direita - PONTA, cima),
            pos2(direita, meio),
            pos2(direita - PONTA, baixo),
            pos2(esquerda, baixo),
        ]
    } else {
        let direita = area.right() - RECUO - if recolhida { 0.0 } else { PONTA };
        vec![
            pos2(esquerda, cima),
            pos2(direita, cima),
            pos2(direita, baixo),
            pos2(esquerda, baixo),
        ]
    };
    let fundo = if selecionada {
        tema::AZUL
    } else if resposta.hovered() {
        ABA_MOUSE
    } else {
        ABA
    };
    ui.painter()
        .add(egui::Shape::convex_polygon(pontos, fundo, Stroke::new(2.0, CONTORNO)));

    // Ícone colorido na aba selecionada, um pouco apagado nas outras.
    let centro_icone = if recolhida {
        pos2(esquerda + (area.right() - RECUO - esquerda) / 2.0, meio)
    } else {
        pos2(esquerda + 12.0 + TAMANHO_ICONE / 2.0, meio)
    };
    let area_icone = egui::Rect::from_center_size(centro_icone, egui::Vec2::splat(TAMANHO_ICONE));
    let tom = if selecionada || resposta.hovered() {
        Color32::WHITE
    } else {
        Color32::from_gray(170)
    };
    egui::Image::new(secao.icone()).tint(tom).paint_at(ui, area_icone);

    if recolhida {
        resposta.clone().on_hover_text(secao.titulo());
    } else {
        let cor_texto = if selecionada { tema::TEXTO } else { tema::TEXTO_FRACO };
        ui.painter().text(
            pos2(area_icone.right() + 10.0, meio),
            egui::Align2::LEFT_CENTER,
            secao.titulo().to_uppercase(),
            egui::FontId::new(TAMANHO_TEXTO, tema::fonte_titulo()),
            cor_texto,
        );
    }

    resposta.clicked()
}
