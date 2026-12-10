//! Escolha da cor de destaque: círculo de cores, barra de brilho e cores prontas.

use std::f32::consts::TAU;

use eframe::egui::{self, Color32, Mesh, Pos2, Rect, Sense, Stroke, Vec2, ecolor::HsvaGamma, pos2, vec2};

use crate::tema;

const RAIO: f32 = 92.0;
const LARGURA_BARRA: f32 = 220.0;
const ALTURA_BARRA: f32 = 20.0;
/// Brilho mínimo: abaixo disso a interface fica escura demais.
const BRILHO_MINIMO: f32 = 0.3;

/// Cores prontas, em bolinhas.
const PRONTAS: [(u32, &str); 7] = [
    (0x2F8CFF, "Azul"),
    (0x8B5CF6, "Roxo"),
    (0x22C55E, "Verde"),
    (0xEF4444, "Vermelho"),
    (0xF97316, "Laranja"),
    (0xEC4899, "Rosa"),
    (0x06B6D4, "Ciano"),
];

/// O que aconteceu no seletor neste quadro.
#[derive(Default)]
pub struct Mudanca {
    /// A cor mudou e deve ser aplicada na hora.
    pub aplicar: bool,
    /// A pessoa terminou de escolher: é hora de salvar.
    pub salvar: bool,
}

impl Mudanca {
    fn juntar(&mut self, outra: Mudanca) {
        self.aplicar |= outra.aplicar;
        self.salvar |= outra.salvar;
    }
}

/// Desenha o seletor inteiro. `cor` é editada no lugar.
pub fn mostrar(ui: &mut egui::Ui, cor: &mut HsvaGamma) -> Mudanca {
    let mut mudanca = Mudanca::default();
    ui.horizontal(|ui| {
        mudanca.juntar(circulo(ui, cor));
        ui.add_space(24.0);
        ui.vertical(|ui| {
            ui.add_space(6.0);
            titulo(ui, "Brilho");
            mudanca.juntar(barra_brilho(ui, cor));
            ui.add_space(14.0);
            titulo(ui, "Cores prontas");
            mudanca.juntar(prontas(ui, cor));
            ui.add_space(14.0);
            titulo(ui, "Cor escolhida");
            amostra(ui, cor_final(cor));
            ui.add_space(14.0);
            if crate::botoes::secundario(ui, "Voltar ao azul", cor_final(cor) != tema::AZUL)
                .clicked()
            {
                *cor = HsvaGamma::from(tema::AZUL);
                mudanca.aplicar = true;
                mudanca.salvar = true;
            }
        });
    });
    mudanca
}

fn titulo(ui: &mut egui::Ui, texto: &str) {
    ui.label(
        egui::RichText::new(texto.to_uppercase())
            .font(egui::FontId::new(13.0, tema::fonte_titulo()))
            .color(tema::TEXTO_FRACO),
    );
}

/// Círculo de cores: a volta escolhe o tom, a distância do centro a intensidade.
fn circulo(ui: &mut egui::Ui, cor: &mut HsvaGamma) -> Mudanca {
    let (area, resposta) = ui.allocate_exact_size(Vec2::splat(RAIO * 2.0 + 8.0), Sense::click_and_drag());
    let centro = area.center();
    let pintor = ui.painter();

    // Malha em anéis: cada vértice tem a cor da sua posição.
    const ANEIS: usize = 24;
    const FATIAS: usize = 96;
    let cor_em = |anel: usize, fatia: usize| {
        let s = anel as f32 / ANEIS as f32;
        let h = fatia as f32 / FATIAS as f32;
        Color32::from(HsvaGamma { h, s, v: cor.v, a: 1.0 })
    };
    let ponto = |anel: usize, fatia: usize| {
        let angulo = fatia as f32 / FATIAS as f32 * TAU;
        centro + RAIO * (anel as f32 / ANEIS as f32) * vec2(angulo.cos(), angulo.sin())
    };
    let mut malha = Mesh::default();
    malha.colored_vertex(centro, cor_em(0, 0));
    for anel in 1..=ANEIS {
        for fatia in 0..FATIAS {
            malha.colored_vertex(ponto(anel, fatia), cor_em(anel, fatia));
        }
    }
    let indice = |anel: usize, fatia: usize| -> u32 {
        if anel == 0 { 0 } else { (1 + (anel - 1) * FATIAS + fatia % FATIAS) as u32 }
    };
    for anel in 1..=ANEIS {
        for fatia in 0..FATIAS {
            let (a, b) = (indice(anel, fatia), indice(anel, fatia + 1));
            let (c, d) = (indice(anel - 1, fatia), indice(anel - 1, fatia + 1));
            malha.add_triangle(a, b, c);
            if anel > 1 {
                malha.add_triangle(b, d, c);
            }
        }
    }
    pintor.add(malha);
    pintor.circle_stroke(centro, RAIO + 1.5, Stroke::new(3.0, tema::CONTORNO));

    // Marcador da cor atual.
    let angulo = cor.h * TAU;
    let marcador = centro + cor.s * RAIO * vec2(angulo.cos(), angulo.sin());
    pintor.circle(marcador, 8.0, Color32::from(*cor), Stroke::new(2.5, Color32::WHITE));
    pintor.circle_stroke(marcador, 10.0, Stroke::new(1.5, tema::CONTORNO));

    let mut mudanca = Mudanca::default();
    if let Some(posicao) = ponteiro_ativo(&resposta) {
        let d = posicao - centro;
        let novo_h = (d.y.atan2(d.x) / TAU).rem_euclid(1.0);
        let novo_s = (d.length() / RAIO).min(1.0);
        if (novo_h, novo_s) != (cor.h, cor.s) {
            cor.h = novo_h;
            cor.s = novo_s;
            mudanca.aplicar = true;
        }
    }
    mudanca.salvar = resposta.drag_stopped() || resposta.clicked();
    resposta.on_hover_cursor(egui::CursorIcon::Crosshair);
    mudanca
}

/// Barra que vai do escuro à cor cheia.
fn barra_brilho(ui: &mut egui::Ui, cor: &mut HsvaGamma) -> Mudanca {
    let (area, resposta) = ui.allocate_exact_size(vec2(LARGURA_BARRA, ALTURA_BARRA), Sense::click_and_drag());
    let pintor = ui.painter();

    const PASSOS: usize = 32;
    let mut malha = Mesh::default();
    for passo in 0..=PASSOS {
        let t = passo as f32 / PASSOS as f32;
        let v = BRILHO_MINIMO + t * (1.0 - BRILHO_MINIMO);
        let c = Color32::from(HsvaGamma { v, ..*cor });
        let x = area.left() + t * area.width();
        malha.colored_vertex(pos2(x, area.top()), c);
        malha.colored_vertex(pos2(x, area.bottom()), c);
        if passo > 0 {
            let i = (passo * 2) as u32;
            malha.add_triangle(i - 2, i - 1, i);
            malha.add_triangle(i - 1, i + 1, i);
        }
    }
    pintor.add(malha);
    pintor.rect_stroke(area, 0.0, Stroke::new(2.5, tema::CONTORNO), egui::StrokeKind::Outside);

    let t = ((cor.v - BRILHO_MINIMO) / (1.0 - BRILHO_MINIMO)).clamp(0.0, 1.0);
    let x = area.left() + t * area.width();
    let alca = Rect::from_center_size(pos2(x, area.center().y), vec2(8.0, ALTURA_BARRA + 8.0));
    pintor.rect(alca, 3.0, Color32::WHITE, Stroke::new(2.0, tema::CONTORNO), egui::StrokeKind::Outside);

    let mut mudanca = Mudanca::default();
    if let Some(posicao) = ponteiro_ativo(&resposta) {
        let t = ((posicao.x - area.left()) / area.width()).clamp(0.0, 1.0);
        let novo_v = BRILHO_MINIMO + t * (1.0 - BRILHO_MINIMO);
        if novo_v != cor.v {
            cor.v = novo_v;
            mudanca.aplicar = true;
        }
    }
    mudanca.salvar = resposta.drag_stopped() || resposta.clicked();
    mudanca
}

fn prontas(ui: &mut egui::Ui, cor: &mut HsvaGamma) -> Mudanca {
    let mut mudanca = Mudanca::default();
    let atual = cor_final(cor);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (hex, nome) in PRONTAS {
            let pronta = Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8);
            let (area, resposta) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
            let pintor = ui.painter();
            let raio = if resposta.hovered() { 13.0 } else { 11.5 };
            pintor.circle(area.center(), raio, pronta, Stroke::new(2.5, tema::CONTORNO));
            if pronta == atual {
                pintor.circle_stroke(area.center(), 6.0, Stroke::new(2.5, Color32::WHITE));
            }
            if resposta.on_hover_text(nome).clicked() {
                *cor = HsvaGamma::from(pronta);
                mudanca.aplicar = true;
                mudanca.salvar = true;
            }
        }
    });
    mudanca
}

/// Retângulo com a cor e a versão clara lado a lado.
fn amostra(ui: &mut egui::Ui, cor: Color32) {
    let (area, _) = ui.allocate_exact_size(vec2(LARGURA_BARRA, 28.0), Sense::hover());
    let pintor = ui.painter();
    let metade = area.split_left_right_at_fraction(0.5);
    pintor.rect_filled(metade.0, 0.0, cor);
    pintor.rect_filled(metade.1, 0.0, tema::destaque_claro());
    pintor.rect_stroke(area, 0.0, Stroke::new(2.5, tema::CONTORNO), egui::StrokeKind::Outside);
    let texto = format!("#{:02X}{:02X}{:02X}", cor.r(), cor.g(), cor.b());
    let galeria = pintor.layout_no_wrap(texto, egui::FontId::new(14.0, tema::fonte_titulo()), tema::TEXTO);
    crate::cartoes::texto_com_sombra(pintor, metade.0.center() - galeria.size() / 2.0, galeria);
}

/// Cor final em RGB. A conversão de HSV pode errar por 1 ou 2 pontos; se a
/// cor estiver praticamente igual a uma pronta, usa a pronta exata (assim o
/// azul original continua idêntico).
pub fn cor_final(cor: &HsvaGamma) -> Color32 {
    let c = Color32::from(*cor);
    for (hex, _) in PRONTAS {
        let pronta = Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8);
        let perto = |a: u8, b: u8| a.abs_diff(b) <= 2;
        if perto(c.r(), pronta.r()) && perto(c.g(), pronta.g()) && perto(c.b(), pronta.b()) {
            return pronta;
        }
    }
    c
}

/// Posição do ponteiro enquanto o botão está apertado sobre o elemento.
fn ponteiro_ativo(resposta: &egui::Response) -> Option<Pos2> {
    if resposta.is_pointer_button_down_on() {
        resposta.interact_pointer_pos()
    } else {
        None
    }
}
