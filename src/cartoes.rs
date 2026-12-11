//! Grade de cartões marcáveis, separados por faixas de grupo.

use std::collections::BTreeSet;

use eframe::egui::{self, Color32, Pos2, Rect, Stroke, pos2, vec2};

use crate::dados::{Grupo, Item, Tom};
use crate::tema;

const LARGURA_MINIMA: f32 = 210.0;
const ALTURA_CARTAO: f32 = 124.0;
const ALTURA_TOPO: f32 = 34.0;
const TAMANHO_LOGO: f32 = 52.0;
const ESPACO: f32 = 12.0;

/// Situação mostrada no lugar da etiqueta, como "INSTALADO" ou "NA FILA".
pub struct Situacao {
    pub texto: std::borrow::Cow<'static, str>,
    pub cor: Color32,
    /// Se o cartão não pode ser marcado nesta situação.
    pub travado: bool,
    pub dica: Option<String>,
}

/// Mostra todos os grupos. `marcados` guarda os IDs dos itens marcados, e
/// cada item pode ter uma situação própria.
pub fn grupos_com_situacao(
    ui: &mut egui::Ui,
    grupos: &[Grupo],
    marcados: &mut BTreeSet<&'static str>,
    situacao: impl Fn(&Item) -> Option<Situacao>,
) {
    for (n, grupo) in grupos.iter().enumerate() {
        if n > 0 {
            ui.add_space(14.0);
        }
        faixa_grupo(ui, grupo.titulo);
        ui.add_space(8.0);
        let ver = |item: &Item| (marcados.contains(item.id), situacao(item));
        if let Some(n) = grade(ui, grupo.itens, ver) {
            let item = &grupo.itens[n];
            if let Some(site) = item.site {
                // O Explorador abre no navegador padrão, sem os direitos de administrador do app.
                let _ = std::process::Command::new("explorer.exe").arg(site).spawn();
            } else if !marcados.remove(item.id) {
                marcados.insert(item.id);
            }
        }
    }
    ui.add_space(8.0);
}

/// Cartões que funcionam como atalhos, sem marcação.
/// Devolve a posição do cartão clicado.
pub fn atalhos(ui: &mut egui::Ui, itens: &[Item]) -> Option<usize> {
    grade(ui, itens, |_| (false, None))
}

/// Faixa azul com as pontas cortadas e uma linha seguindo até a borda.
pub fn faixa_grupo(ui: &mut egui::Ui, titulo: &str) {
    const ALTURA: f32 = 26.0;
    const CORTE: f32 = 10.0;

    let pintor = ui.painter().clone();
    let texto = pintor.layout_no_wrap(
        titulo.to_uppercase(),
        egui::FontId::new(15.0, tema::fonte_titulo()),
        tema::TEXTO,
    );
    let (area, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), ALTURA), egui::Sense::hover());
    let largura = texto.size().x + 2.0 * CORTE + 24.0;
    let (l, t, b, m) = (area.left(), area.top(), area.bottom(), area.center().y);

    pintor.hline((l + largura)..=area.right(), m, Stroke::new(2.0, tema::BORDA));
    pintor.add(egui::Shape::convex_polygon(
        vec![
            pos2(l, t),
            pos2(l + largura, t),
            pos2(l + largura - CORTE, b),
            pos2(l + CORTE, b),
        ],
        tema::destaque(),
        Stroke::new(2.0, tema::CONTORNO),
    ));
    texto_com_sombra(&pintor, pos2(l + CORTE + 12.0, m - texto.size().y / 2.0), texto);
}

/// Desenha os cartões em linhas. Devolve a posição do cartão clicado.
fn grade(
    ui: &mut egui::Ui,
    itens: &[Item],
    ver: impl Fn(&Item) -> (bool, Option<Situacao>),
) -> Option<usize> {
    let largura = ui.available_width();
    let colunas = (((largura + ESPACO) / (LARGURA_MINIMA + ESPACO)).floor() as usize).max(1);
    let largura_cartao = (largura - ESPACO * (colunas - 1) as f32) / colunas as f32;
    let mut clicado = None;

    for (n, linha) in itens.chunks(colunas).enumerate() {
        if n > 0 {
            ui.add_space(ESPACO);
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = ESPACO;
            for (k, item) in linha.iter().enumerate() {
                let (marcado, situacao) = ver(item);
                if cartao(ui, item, marcado, situacao, largura_cartao) {
                    clicado = Some(n * colunas + k);
                }
            }
        });
    }
    clicado
}

/// Desenha um cartão. Devolve `true` se ele foi clicado.
fn cartao(
    ui: &mut egui::Ui,
    item: &Item,
    marcado: bool,
    situacao: Option<Situacao>,
    largura: f32,
) -> bool {
    let travado = situacao.as_ref().is_some_and(|s| s.travado);
    let sentido = if travado { egui::Sense::hover() } else { egui::Sense::click() };
    let (area, mut resposta) = ui.allocate_exact_size(vec2(largura, ALTURA_CARTAO), sentido);
    if let Some(dica) = situacao.as_ref().and_then(|s| s.dica.clone()) {
        resposta = resposta.on_hover_text(dica);
    }
    resposta.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::CheckBox, true, marcado, item.nome)
    });
    let pintor = ui.painter();
    let topo = Rect::from_min_size(area.min, vec2(largura, ALTURA_TOPO));
    let corpo = Rect::from_min_max(pos2(area.left(), topo.bottom()), area.max);

    // Corpo escuro com um brilho diagonal sutil.
    pintor.rect_filled(corpo, 0.0, tema::PAINEL);
    let x = |fracao: f32| corpo.left() + corpo.width() * fracao;
    pintor.add(egui::Shape::convex_polygon(
        vec![
            pos2(x(0.58), corpo.top()),
            pos2(x(0.78), corpo.top()),
            pos2(x(0.48), corpo.bottom()),
            pos2(x(0.28), corpo.bottom()),
        ],
        Color32::from_white_alpha(5),
        Stroke::NONE,
    ));

    // Faixa do topo com o nome.
    let cor_topo = if resposta.hovered() && !travado { tema::destaque_claro() } else { tema::destaque() };
    pintor.rect_filled(topo, 0.0, cor_topo);
    pintor.hline(topo.x_range(), topo.bottom(), Stroke::new(2.0, tema::CONTORNO));
    let reserva_check = if marcado { 28.0 } else { 0.0 };
    let nome = texto_cortado(
        pintor,
        item.nome.to_uppercase(),
        egui::FontId::new(16.0, tema::fonte_titulo()),
        tema::TEXTO,
        largura - 24.0 - reserva_check,
        1,
    );
    texto_com_sombra(
        pintor,
        pos2(topo.left() + 12.0, topo.center().y - nome.size().y / 2.0),
        nome,
    );

    // Logotipo grande à direita do corpo, como a imagem dos itens no modelo.
    let mut largura_texto = largura - 24.0;
    if let Some(logo) = item.logo {
        let caixa = Rect::from_center_size(
            pos2(corpo.right() - 12.0 - TAMANHO_LOGO / 2.0, corpo.center().y),
            vec2(TAMANHO_LOGO, TAMANHO_LOGO),
        );
        logo.desenhar(ui, caixa);
        largura_texto -= TAMANHO_LOGO + 10.0;
    }

    // Descrição.
    let pintor = ui.painter();
    let descricao = texto_cortado(
        pintor,
        item.descricao.to_owned(),
        egui::FontId::proportional(13.0),
        tema::TEXTO_FRACO,
        largura_texto,
        2,
    );
    pintor.galley(corpo.left_top() + vec2(12.0, 10.0), descricao, tema::TEXTO_FRACO);

    match &situacao {
        Some(s) => etiqueta(pintor, corpo, &s.texto, s.cor),
        None => {
            let cor = match item.tom {
                Tom::Neutro => tema::TEXTO_FRACO,
                Tom::Seguro => tema::VERDE,
                Tom::Moderado => tema::AMARELO,
            };
            etiqueta(pintor, corpo, item.etiqueta, cor);
        }
    }

    // Contorno: grosso e azul quando marcado.
    let contorno = if marcado {
        Stroke::new(3.0, tema::destaque_claro())
    } else {
        Stroke::new(2.0, tema::CONTORNO)
    };
    pintor.rect_stroke(area, 2.0, contorno, egui::StrokeKind::Inside);

    if marcado {
        marca_de_ok(pintor, pos2(topo.right() - 18.0, topo.center().y));
    }

    resposta.clicked()
}

/// Etiqueta arredondada no canto inferior esquerdo, como o "x100" do modelo.
fn etiqueta(pintor: &egui::Painter, corpo: Rect, texto: &str, cor: Color32) {
    let texto = pintor.layout_no_wrap(
        texto.to_uppercase(),
        egui::FontId::new(11.0, tema::fonte_titulo()),
        cor,
    );
    let tamanho = texto.size() + vec2(16.0, 6.0);
    let caixa = Rect::from_min_size(
        pos2(corpo.left() + 12.0, corpo.bottom() - 10.0 - tamanho.y),
        tamanho,
    );
    pintor.rect(
        caixa,
        tamanho.y / 2.0,
        tema::FUNDO_LATERAL,
        Stroke::new(1.0, cor.gamma_multiply(0.6)),
        egui::StrokeKind::Inside,
    );
    pintor.galley(caixa.min + vec2(8.0, 3.0), texto, cor);
}

/// Círculo verde com um ✓, no canto do cartão marcado.
fn marca_de_ok(pintor: &egui::Painter, centro: Pos2) {
    pintor.circle(centro, 10.0, tema::VERDE, Stroke::new(2.0, tema::CONTORNO));
    let traco = Stroke::new(2.5, tema::CONTORNO);
    pintor.line_segment([centro + vec2(-4.5, 0.5), centro + vec2(-1.0, 4.0)], traco);
    pintor.line_segment([centro + vec2(-1.0, 4.0), centro + vec2(5.0, -3.5)], traco);
}

/// Texto que quebra até `linhas` linhas e termina com "…" se não couber.
fn texto_cortado(
    pintor: &egui::Painter,
    texto: String,
    fonte: egui::FontId,
    cor: Color32,
    largura: f32,
    linhas: usize,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(texto, fonte, cor, largura);
    job.wrap.max_rows = linhas;
    pintor.layout_job(job)
}

/// Texto branco sobre a cor de destaque: com sombra escura deslocada, como
/// nos jogos, ou com contorno escuro em volta quando a cor é clara.
pub fn texto_com_sombra(pintor: &egui::Painter, posicao: Pos2, texto: std::sync::Arc<egui::Galley>) {
    if tema::destaque_e_clara() {
        texto_com_contorno(pintor, posicao, texto);
    } else {
        pintor.galley_with_override_text_color(posicao + vec2(1.5, 1.5), texto.clone(), tema::CONTORNO);
        pintor.galley(posicao, texto, tema::TEXTO);
    }
}

/// Texto branco com contorno escuro em volta de cada letra.
pub fn texto_com_contorno(pintor: &egui::Painter, posicao: Pos2, texto: std::sync::Arc<egui::Galley>) {
    const GROSSURA: f32 = 1.6;
    // O contorno é o texto escuro repetido em 8 direções, mais a sombra.
    for (x, y) in [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)] {
        let desvio = vec2(x, y).normalized() * GROSSURA;
        pintor.galley_with_override_text_color(posicao + desvio, texto.clone(), tema::CONTORNO);
    }
    pintor.galley_with_override_text_color(posicao + vec2(1.5, 2.5), texto.clone(), tema::CONTORNO);
    pintor.galley(posicao, texto, tema::TEXTO);
}
