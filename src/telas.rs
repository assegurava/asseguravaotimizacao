//! Interface do aplicativo. Por enquanto nada aqui altera o Windows.

use std::collections::BTreeSet;

use eframe::egui;

use crate::{dados, lateral, tema};

#[derive(Default, Clone, Copy, PartialEq)]
pub enum Secao {
    #[default]
    Inicio,
    Programas,
    Ajustes,
    Limpeza,
    Inicializacao,
    Configuracoes,
}

impl Secao {
    /// Itens do topo da barra lateral. Configurações fica no rodapé.
    pub const PRINCIPAIS: [Secao; 5] = [
        Secao::Inicio,
        Secao::Programas,
        Secao::Ajustes,
        Secao::Limpeza,
        Secao::Inicializacao,
    ];

    pub fn icone(self) -> egui::ImageSource<'static> {
        match self {
            Secao::Inicio => egui::include_image!("../assets/icones/home.svg"),
            Secao::Programas => egui::include_image!("../assets/icones/apps.svg"),
            Secao::Ajustes => egui::include_image!("../assets/icones/options.svg"),
            Secao::Limpeza => egui::include_image!("../assets/icones/paint_brush.svg"),
            Secao::Inicializacao => egui::include_image!("../assets/icones/gauge.svg"),
            Secao::Configuracoes => egui::include_image!("../assets/icones/settings.svg"),
        }
    }

    pub fn titulo(self) -> &'static str {
        match self {
            Secao::Inicio => "Início",
            Secao::Programas => "Programas",
            Secao::Ajustes => "Ajustes",
            Secao::Limpeza => "Limpeza",
            Secao::Inicializacao => "Inicialização",
            Secao::Configuracoes => "Configurações",
        }
    }

    fn descricao(self) -> &'static str {
        match self {
            Secao::Inicio => "Por onde você quer começar?",
            Secao::Programas => "Marque o que deseja instalar.",
            Secao::Ajustes => "Escolha as mudanças no Windows.",
            Secao::Limpeza => "Escolha o que analisar para liberar espaço.",
            Secao::Inicializacao => "Programas que abrem junto com o Windows.",
            Secao::Configuracoes => "Preferências do aplicativo.",
        }
    }
}

#[derive(Default)]
pub struct App {
    secao: Secao,
    /// Telas visitadas antes da atual, para a seta de voltar.
    historico: Vec<Secao>,
    menu_recolhido: bool,
    programas: BTreeSet<&'static str>,
    ajustes: BTreeSet<&'static str>,
    limpeza: BTreeSet<&'static str>,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // A ordem importa: os paineis das bordas vem antes do central.
        let pode_voltar = !self.historico.is_empty();
        match lateral::mostrar(ui, self.secao, &mut self.menu_recolhido, pode_voltar) {
            Some(lateral::Acao::Ir(secao)) => self.ir_para(secao),
            Some(lateral::Acao::Voltar) => self.voltar(),
            None => {}
        }

        if let Some((botao, selecionados)) = self.acao() {
            egui::Panel::bottom("acoes").show(ui, |ui| barra_de_acao(ui, botao, selecionados));
        }

        egui::CentralPanel::default().show(ui, |ui| {
            cabecalho(ui, self.secao.titulo(), self.secao.descricao());
            ui.add_space(10.0);

            egui::ScrollArea::vertical()
                .id_salt(self.secao.titulo())
                .auto_shrink(false)
                .show(ui, |ui| match self.secao {
                    Secao::Inicio => self.inicio(ui),
                    Secao::Programas => grupos(ui, dados::PROGRAMAS, &mut self.programas),
                    Secao::Ajustes => grupos(ui, dados::AJUSTES, &mut self.ajustes),
                    Secao::Limpeza => {
                        cartao(ui, "Itens", dados::LIMPEZA, &mut self.limpeza);
                    }
                    Secao::Inicializacao => {
                        ui.add_space(20.0);
                        ui.vertical_centered(|ui| ui.weak("A lista aparecerá aqui."));
                    }
                    Secao::Configuracoes => {
                        ui.add_space(20.0);
                        ui.vertical_centered(|ui| ui.weak("Nenhuma opção por enquanto."));
                    }
                });
        });
    }
}

impl App {
    fn ir_para(&mut self, secao: Secao) {
        if secao != self.secao {
            self.historico.push(self.secao);
            // Guarda só as últimas telas, para a lista não crescer sem fim.
            if self.historico.len() > 20 {
                self.historico.remove(0);
            }
            self.secao = secao;
        }
    }

    fn voltar(&mut self) {
        if let Some(anterior) = self.historico.pop() {
            self.secao = anterior;
        }
    }

    fn inicio(&mut self, ui: &mut egui::Ui) {
        for secao in &Secao::PRINCIPAIS[1..] {
            tema::quadro().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.strong(secao.titulo());
                        ui.weak(secao.descricao());
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Abrir").clicked() {
                            self.ir_para(*secao);
                        }
                    });
                });
            });
        }
    }

    /// Texto do botão principal e quantos itens estão marcados na tela atual.
    fn acao(&self) -> Option<(&'static str, usize)> {
        match self.secao {
            Secao::Programas => Some(("Instalar selecionados", self.programas.len())),
            Secao::Ajustes => Some(("Aplicar ajustes", self.ajustes.len())),
            Secao::Limpeza => Some(("Analisar", self.limpeza.len())),
            Secao::Inicio | Secao::Inicializacao | Secao::Configuracoes => None,
        }
    }
}

/// Topo da tela: título numa aba azul inclinada e, embaixo, uma faixa
/// escura com a descrição.
fn cabecalho(ui: &mut egui::Ui, titulo: &str, descricao: &str) {
    use egui::{Stroke, pos2, vec2};

    const ALTURA_ABA: f32 = 40.0;
    const ALTURA_FAIXA: f32 = 34.0;
    const INCLINACAO: f32 = 16.0;
    let contorno = Stroke::new(2.0, tema::CONTORNO);

    let pintor = ui.painter().clone();
    let texto = pintor.layout_no_wrap(
        titulo.to_uppercase(),
        egui::FontId::new(26.0, tema::fonte_titulo()),
        tema::TEXTO,
    );

    let (area, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), ALTURA_ABA + ALTURA_FAIXA),
        egui::Sense::hover(),
    );
    let aba = egui::Rect::from_min_size(
        area.min,
        vec2(texto.size().x + 32.0 + INCLINACAO, ALTURA_ABA),
    );
    let faixa = egui::Rect::from_min_max(pos2(area.left(), aba.bottom()), area.max);

    // A faixa primeiro, para a aba ficar por cima da borda dela.
    pintor.rect(faixa, 0.0, tema::FUNDO_LATERAL, contorno, egui::StrokeKind::Inside);
    pintor.add(egui::Shape::convex_polygon(
        vec![
            aba.left_top(),
            aba.right_top(),
            pos2(aba.right() - INCLINACAO, aba.bottom()),
            aba.left_bottom(),
        ],
        tema::AZUL,
        contorno,
    ));

    // Título com uma sombra escura deslocada, como nos jogos.
    let posicao = pos2(aba.left() + 16.0, aba.center().y - texto.size().y / 2.0);
    pintor.galley_with_override_text_color(posicao + vec2(2.0, 2.0), texto.clone(), tema::CONTORNO);
    pintor.galley(posicao, texto, tema::TEXTO);

    pintor.text(
        pos2(faixa.left() + 14.0, faixa.center().y),
        egui::Align2::LEFT_CENTER,
        descricao,
        egui::FontId::proportional(14.0),
        tema::TEXTO,
    );
}

fn barra_de_acao(ui: &mut egui::Ui, botao: &str, selecionados: usize) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(format!("Selecionados: {selecionados}"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_enabled(false, egui::Button::new(botao))
                .on_disabled_hover_text("Esta função ainda será criada.");
        });
    });
    ui.add_space(8.0);
}

fn grupos(
    ui: &mut egui::Ui,
    lista: &[(&'static str, &[&'static str])],
    marcados: &mut BTreeSet<&'static str>,
) {
    for (titulo, itens) in lista {
        cartao(ui, titulo, itens, marcados);
    }
}

/// Caixa com um título e uma lista de itens marcáveis.
fn cartao(
    ui: &mut egui::Ui,
    titulo: &str,
    itens: &[&'static str],
    marcados: &mut BTreeSet<&'static str>,
) {
    tema::quadro().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.strong(titulo);
        for &item in itens {
            let mut marcado = marcados.contains(item);
            if ui.checkbox(&mut marcado, item).changed() {
                if marcado {
                    marcados.insert(item);
                } else {
                    marcados.remove(item);
                }
            }
        }
    });
}
