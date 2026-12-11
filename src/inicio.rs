//! Tela Início: destaque do pacote essencial (como o "BUNDLE" do modelo)
//! e atalhos para as outras áreas.

use std::collections::BTreeSet;

use eframe::egui::{self, FontId, Rect, Stroke, pos2, vec2};

use crate::dados::{self, Item, Tom};
use crate::telas::Secao;
use crate::{botoes, cartoes, tema};

const ALTURA_DESTAQUE: f32 = 172.0;
const SLOT: f32 = 58.0;
const COLUNA_SLOT: f32 = 96.0;

/// Desenha a tela. Devolve a tela para onde o usuário quer ir, se houver.
pub fn mostrar(ui: &mut egui::Ui, programas: &mut BTreeSet<&'static str>) -> Option<Secao> {
    let mut ir = None;

    if destaque(ui) {
        // Por enquanto, escolher o pacote só marca os programas e abre a tela
        // de Programas, onde dá para conferir antes de instalar.
        programas.extend(dados::ESSENCIAIS.iter().copied());
        ir = Some(Secao::Programas);
    }

    ui.add_space(12.0);
    crate::criador::faixa(ui);

    ui.add_space(18.0);
    cartoes::faixa_grupo(ui, "Áreas");
    ui.add_space(8.0);
    let secoes = &Secao::PRINCIPAIS[1..];
    let itens: Vec<Item> = secoes
        .iter()
        .map(|secao| Item {
            id: secao.titulo(),
            nome: secao.titulo(),
            descricao: secao.descricao(),
            etiqueta: "Abrir",
            tom: Tom::Neutro,
            logo: None,
            winget: None,
            site: None,
        })
        .collect();
    if let Some(n) = cartoes::atalhos(ui, &itens) {
        ir = Some(secoes[n]);
    }
    ui.add_space(8.0);

    ir
}

/// Painel do pacote essencial. Devolve `true` se o botão foi clicado.
fn destaque(ui: &mut egui::Ui) -> bool {
    let (area, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), ALTURA_DESTAQUE),
        egui::Sense::hover(),
    );
    let pintor = ui.painter().clone();
    let dentro = area.shrink(3.0);

    pintor.rect_filled(area, 8.0, tema::PAINEL);

    // Faixa azul inclinada no canto inferior direito, como a laranja do modelo.
    pintor.add(egui::Shape::convex_polygon(
        vec![
            pos2(dentro.right() - 330.0, dentro.bottom()),
            pos2(dentro.right() - 280.0, dentro.bottom() - 52.0),
            pos2(dentro.right(), dentro.bottom() - 52.0),
            pos2(dentro.right(), dentro.bottom()),
        ],
        tema::destaque(),
        Stroke::new(2.0, tema::CONTORNO),
    ));
    pintor.rect_stroke(area, 8.0, Stroke::new(3.0, tema::CONTORNO), egui::StrokeKind::Inside);

    // Título e descrição.
    let titulo = pintor.layout_no_wrap(
        "PACOTE ESSENCIAL".to_owned(),
        FontId::new(24.0, tema::fonte_titulo()),
        tema::destaque_claro(),
    );
    let posicao = dentro.left_top() + vec2(14.0, 10.0);
    pintor.galley_with_override_text_color(posicao + vec2(2.0, 2.0), titulo.clone(), tema::CONTORNO);
    pintor.galley(posicao, titulo, tema::destaque_claro());
    pintor.text(
        dentro.left_top() + vec2(16.0, 44.0),
        egui::Align2::LEFT_TOP,
        "Navegador, compactador e chat: o básico depois de formatar.",
        FontId::proportional(13.0),
        tema::TEXTO_FRACO,
    );

    fita(&pintor, pos2(dentro.right() - 12.0, dentro.top() + 12.0), "Recomendado");

    // Um quadro por programa, com a inicial e o nome embaixo.
    for (n, id) in dados::ESSENCIAIS.iter().enumerate() {
        let Some(programa) = dados::programa(id) else { continue };
        let centro_x = dentro.left() + 14.0 + COLUNA_SLOT / 2.0 + n as f32 * COLUNA_SLOT;
        let quadro = Rect::from_center_size(pos2(centro_x, dentro.top() + 70.0 + SLOT / 2.0), vec2(SLOT, SLOT));
        pintor.rect(quadro, 4.0, tema::FUNDO_LATERAL, Stroke::new(2.0, tema::destaque()), egui::StrokeKind::Inside);
        if let Some(logo) = programa.logo {
            let caixa = quadro.shrink(9.0);
            logo.desenhar(ui, caixa);
        } else {
            let inicial: String = programa.nome.chars().take(1).collect();
            pintor.text(quadro.center(), egui::Align2::CENTER_CENTER, inicial, FontId::new(28.0, tema::fonte_titulo()), tema::destaque_claro());
        }

        let nome = pintor.layout_no_wrap(
            programa.nome.to_uppercase(),
            FontId::new(10.0, tema::fonte_titulo()),
            tema::TEXTO_FRACO,
        );
        let tamanho = nome.size() + vec2(12.0, 4.0);
        let pilula = Rect::from_center_size(pos2(centro_x, quadro.bottom() + 6.0 + tamanho.y / 2.0), tamanho);
        pintor.rect_filled(pilula, tamanho.y / 2.0, tema::FUNDO_LATERAL);
        pintor.galley(pilula.center() - nome.size() / 2.0, nome, tema::TEXTO_FRACO);
    }

    // Botão no canto inferior direito, sobre a faixa azul.
    let area_botao = Rect::from_min_max(
        pos2(dentro.right() - 260.0, dentro.bottom() - 50.0),
        pos2(dentro.right() - 14.0, dentro.bottom() - 6.0),
    );
    let layout = egui::Layout::right_to_left(egui::Align::Center);
    ui.scope_builder(egui::UiBuilder::new().max_rect(area_botao).layout(layout), |ui| {
        botoes::principal(ui, "Escolher pacote", true)
            .on_hover_text("Marca estes programas e abre a tela Programas.")
            .clicked()
    })
    .inner
}

/// Fita inclinada com texto, presa pelo canto direito em `direita_topo`.
fn fita(pintor: &egui::Painter, direita_topo: egui::Pos2, texto: &str) {
    let galeria = pintor.layout_no_wrap(
        texto.to_uppercase(),
        FontId::new(13.0, tema::fonte_titulo()),
        tema::TEXTO,
    );
    let largura = galeria.size().x + 36.0;
    let (d, t, b) = (direita_topo.x, direita_topo.y, direita_topo.y + 26.0);
    pintor.add(egui::Shape::convex_polygon(
        vec![
            pos2(d - largura, t),
            pos2(d, t),
            pos2(d - 10.0, b),
            pos2(d - largura - 10.0, b),
        ],
        tema::destaque(),
        Stroke::new(2.0, tema::CONTORNO),
    ));
    let posicao = pos2(d - largura + 10.0, t + 13.0 - galeria.size().y / 2.0);
    cartoes::texto_com_sombra(pintor, posicao, galeria);
}
