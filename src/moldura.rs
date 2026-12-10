//! Moldura no estilo de jogo: fundo com formas inclinadas, painel principal
//! com contorno grosso, aba de título para fora do painel e barra lateral
//! encaixada à esquerda com tampas e pinos.

use eframe::egui::{self, Color32, CornerRadius, Painter, Rect, Stroke, pos2, vec2};

use crate::{cartoes, tema};

/// Distância entre a moldura e as bordas da janela.
const MARGEM: f32 = 24.0;
/// Espaço entre a barra lateral e o painel principal (onde ficam os pinos).
pub const VAO: f32 = 14.0;
/// Espaço acima do painel para a aba de título.
const ESPACO_TITULO: f32 = 40.0;
const ALTURA_BARRA_TOPO: f32 = 34.0;
const ALTURA_BARRA_ACAO: f32 = 54.0;
/// Espessura do contorno preto.
const CONTORNO: f32 = 4.0;

pub struct Areas {
    pub lateral: Rect,
    pub principal: Rect,
}

pub fn calcular(tela: Rect, largura_lateral: f32) -> Areas {
    let principal = Rect::from_min_max(
        pos2(tela.left() + MARGEM + largura_lateral + VAO, tela.top() + MARGEM + ESPACO_TITULO),
        pos2(tela.right() - MARGEM, tela.bottom() - MARGEM),
    );
    // A barra lateral começa abaixo da barra de descrição, como no modelo.
    let lateral = Rect::from_min_max(
        pos2(tela.left() + MARGEM, principal.top() + 44.0),
        pos2(tela.left() + MARGEM + largura_lateral, principal.bottom() - 24.0),
    );
    Areas { lateral, principal }
}

/// Retângulo que envolve a moldura visível (barra lateral, painel e aba de título).
/// Usado para arrastar a janela, já que o resto dela é transparente.
pub fn limites(areas: &Areas) -> Rect {
    Rect::from_min_max(
        pos2(areas.lateral.left(), areas.principal.top() - ESPACO_TITULO),
        areas.principal.max,
    )
}

/// Forma azul inclinada atrás do painel principal.
pub fn fundo(pintor: &Painter, areas: &Areas) {
    let p = areas.principal;
    let contorno = Stroke::new(3.0, tema::CONTORNO);
    pintor.add(egui::Shape::convex_polygon(
        vec![
            pos2(p.left() + 30.0, p.top() - 50.0),
            pos2(p.right() + 18.0, p.top() - 26.0),
            pos2(p.right() + 12.0, p.bottom() + 18.0),
            pos2(p.right() - 260.0, p.bottom() + 10.0),
        ],
        tema::destaque(),
        contorno,
    ));
}

/// Painel principal: fundo escuro, contorno grosso e uma borda interna clara.
pub fn painel(pintor: &Painter, p: Rect) {
    pintor.rect_filled(p, 12.0, tema::FUNDO);
    pintor.rect_stroke(p, 12.0, Stroke::new(CONTORNO, tema::CONTORNO), egui::StrokeKind::Outside);
    pintor.rect_stroke(p.shrink(3.0), 9.0, Stroke::new(1.0, tema::BORDA), egui::StrokeKind::Inside);
}

/// Aba azul inclinada com o título, saindo por cima do painel.
pub fn aba_titulo(pintor: &Painter, p: Rect, titulo: &str) {
    const ALTURA: f32 = 42.0;
    const INCLINACAO: f32 = 16.0;

    let texto = pintor.layout_no_wrap(
        titulo.to_uppercase(),
        egui::FontId::new(26.0, tema::fonte_titulo()),
        tema::TEXTO,
    );
    let aba = Rect::from_min_size(
        pos2(p.left() + 10.0, p.top() - ALTURA + 6.0),
        vec2(texto.size().x + 32.0 + INCLINACAO, ALTURA),
    );
    pintor.add(egui::Shape::convex_polygon(
        vec![
            aba.left_top(),
            aba.right_top(),
            pos2(aba.right() - INCLINACAO, aba.bottom()),
            aba.left_bottom(),
        ],
        tema::destaque(),
        Stroke::new(3.0, tema::CONTORNO),
    ));
    let posicao = pos2(aba.left() + 16.0, aba.center().y - texto.size().y / 2.0);
    cartoes::texto_com_sombra(pintor, posicao, texto);
}

/// Barra escura no topo do painel, com a descrição da tela.
/// Devolve a área que ela ocupa.
pub fn barra_topo(pintor: &Painter, p: Rect, descricao: &str) -> Rect {
    let barra = Rect::from_min_max(
        pos2(p.left() + 10.0, p.top() + 12.0),
        pos2(p.right() - 10.0, p.top() + 12.0 + ALTURA_BARRA_TOPO),
    );
    pintor.rect(barra, 4.0, tema::FUNDO_LATERAL, Stroke::new(2.0, tema::CONTORNO), egui::StrokeKind::Inside);
    pintor.text(
        pos2(barra.left() + 14.0, barra.center().y),
        egui::Align2::LEFT_CENTER,
        descricao,
        egui::FontId::proportional(14.0),
        tema::TEXTO,
    );
    barra
}

/// Área da barra de ação, no rodapé do painel.
pub fn area_barra_acao(p: Rect) -> Rect {
    Rect::from_min_max(
        pos2(p.left() + 10.0, p.bottom() - 10.0 - ALTURA_BARRA_ACAO),
        pos2(p.right() - 10.0, p.bottom() - 10.0),
    )
}

pub fn barra_acao(pintor: &Painter, area: Rect) {
    pintor.rect(area, 4.0, tema::FUNDO_LATERAL, Stroke::new(2.0, tema::CONTORNO), egui::StrokeKind::Inside);
}

/// Painel da barra lateral, com tampas azuis em cima e embaixo.
/// Devolve a área livre para as abas.
pub fn painel_lateral(pintor: &Painter, l: Rect) -> Rect {
    const TAMPA: f32 = 10.0;
    const RAIO: u8 = 10;

    pintor.rect_filled(l, RAIO, tema::FUNDO_LATERAL);
    let tampa_cima = Rect::from_min_max(l.min, pos2(l.right(), l.top() + TAMPA));
    let tampa_baixo = Rect::from_min_max(pos2(l.left(), l.bottom() - TAMPA), l.max);
    pintor.rect_filled(tampa_cima, CornerRadius { nw: RAIO, ne: RAIO, sw: 0, se: 0 }, tema::destaque());
    pintor.rect_filled(tampa_baixo, CornerRadius { nw: 0, ne: 0, sw: RAIO, se: RAIO }, tema::destaque());
    let traco = Stroke::new(2.0, tema::CONTORNO);
    pintor.hline(l.x_range(), tampa_cima.bottom(), traco);
    pintor.hline(l.x_range(), tampa_baixo.top(), traco);
    pintor.rect_stroke(l, RAIO, Stroke::new(CONTORNO, tema::CONTORNO), egui::StrokeKind::Outside);

    Rect::from_min_max(
        pos2(l.left(), tampa_cima.bottom() + 8.0),
        pos2(l.right(), tampa_baixo.top() - 8.0),
    )
}

/// Pinos de metal que prendem a barra lateral ao painel principal.
pub fn pinos(pintor: &Painter, areas: &Areas) {
    let l = areas.lateral;
    for y in [l.top() + 46.0, l.bottom() - 46.0] {
        let pino = Rect::from_min_max(
            pos2(l.right() - 2.0, y - 5.0),
            pos2(areas.principal.left() + 4.0, y + 5.0),
        );
        pintor.rect(
            pino,
            3.0,
            Color32::from_rgb(0x7A, 0x7F, 0x8C),
            Stroke::new(2.0, tema::CONTORNO),
            egui::StrokeKind::Outside,
        );
    }
}
