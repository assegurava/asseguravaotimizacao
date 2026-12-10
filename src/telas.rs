//! Interface do aplicativo. Por enquanto nada aqui altera o Windows.

use std::collections::BTreeSet;

use eframe::egui;

use crate::{botoes, cartoes, dados, inicio, janela, lateral, moldura, tema};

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

    pub fn descricao(self) -> &'static str {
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
    /// Se o fundo em volta da moldura é transparente.
    transparente: bool,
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
        let fundo = egui::Frame::new().fill(self.cor_fundo());
        egui::CentralPanel::default().frame(fundo).show(ui, |ui| self.moldura(ui));
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.cor_fundo().to_normalized_gamma_f32()
    }
}

impl App {
    pub fn novo(transparente: bool) -> Self {
        Self { transparente, ..Default::default() }
    }

    fn cor_fundo(&self) -> egui::Color32 {
        if self.transparente {
            egui::Color32::TRANSPARENT
        } else {
            tema::FUNDO_JANELA
        }
    }

    /// Monta a tela inteira dentro da moldura. A ordem de desenho importa:
    /// o que vem depois fica por cima.
    fn moldura(&mut self, ui: &mut egui::Ui) {
        let tela = ui.max_rect();
        let areas = moldura::calcular(tela, lateral::largura(self.menu_recolhido));
        let pintor = ui.painter().clone();
        let p = areas.principal;
        let limites = moldura::limites(&areas);
        janela::area_arrastar(ui, limites);

        moldura::fundo(&pintor, &areas);
        moldura::painel(&pintor, p);
        moldura::aba_titulo(&pintor, p, self.secao.titulo());
        let barra_topo = moldura::barra_topo(&pintor, p, self.secao.descricao());

        let mut fim_conteudo = p.bottom() - 12.0;
        if let Some((botao, marcados)) = self.acao() {
            let area = moldura::area_barra_acao(p);
            moldura::barra_acao(&pintor, area);
            fim_conteudo = area.top() - 10.0;
            let interior = area.shrink2(egui::vec2(14.0, 0.0));
            let layout = egui::Layout::left_to_right(egui::Align::Center);
            ui.scope_builder(egui::UiBuilder::new().max_rect(interior).layout(layout), |ui| {
                barra_de_acao(ui, botao, marcados)
            });
        }

        let conteudo = egui::Rect::from_min_max(
            egui::pos2(p.left() + 16.0, barra_topo.bottom() + 12.0),
            egui::pos2(p.right() - 12.0, fim_conteudo),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(conteudo), |ui| self.conteudo(ui));

        // A barra lateral por último, para a aba selecionada passar por cima do painel.
        let interior = moldura::painel_lateral(&pintor, areas.lateral);
        let pode_voltar = !self.historico.is_empty();
        let pedido = ui
            .scope_builder(egui::UiBuilder::new().max_rect(interior), |ui| {
                lateral::mostrar(ui, self.secao, &mut self.menu_recolhido, pode_voltar)
            })
            .inner;
        moldura::pinos(&pintor, &areas);
        janela::botoes(ui, barra_topo);

        match pedido {
            Some(lateral::Acao::Ir(secao)) => self.ir_para(secao),
            Some(lateral::Acao::Voltar) => self.voltar(),
            None => {}
        }
    }

    fn conteudo(&mut self, ui: &mut egui::Ui) {
        /// Faixa à direita onde a barra de rolagem aparece, por cima do conteúdo.
        const RESERVA_ROLAGEM: f32 = 14.0;

        let mut ir = None;
        egui::ScrollArea::vertical()
            .id_salt(self.secao.titulo())
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width() - RESERVA_ROLAGEM);
                match self.secao {
                    Secao::Inicio => ir = inicio::mostrar(ui, &mut self.programas),
                    Secao::Programas => cartoes::grupos(ui, dados::PROGRAMAS, &mut self.programas),
                    Secao::Ajustes => cartoes::grupos(ui, dados::AJUSTES, &mut self.ajustes),
                    Secao::Limpeza => cartoes::grupos(ui, dados::LIMPEZA, &mut self.limpeza),
                    Secao::Inicializacao => {
                        ui.add_space(20.0);
                        ui.vertical_centered(|ui| ui.weak("A lista aparecerá aqui."));
                    }
                    Secao::Configuracoes => {
                        ui.add_space(20.0);
                        ui.vertical_centered(|ui| ui.weak("Nenhuma opção por enquanto."));
                        ui.add_space(24.0);
                        cartoes::faixa_grupo(ui, "Sobre");
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(
                                "Os nomes e logotipos dos programas pertencem às respectivas \
                                 empresas e aparecem aqui só para identificar cada programa. \
                                 Este app não tem ligação com essas empresas.",
                            )
                            .size(13.0)
                            .color(tema::TEXTO_FRACO),
                        );
                    }
                }
            });
        if let Some(secao) = ir {
            self.ir_para(secao);
        }
    }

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

    /// Texto do botão principal e os itens marcados na tela atual.
    fn acao(&mut self) -> Option<(&'static str, &mut BTreeSet<&'static str>)> {
        match self.secao {
            Secao::Programas => Some(("Instalar", &mut self.programas)),
            Secao::Ajustes => Some(("Aplicar ajustes", &mut self.ajustes)),
            Secao::Limpeza => Some(("Analisar", &mut self.limpeza)),
            Secao::Inicio | Secao::Inicializacao | Secao::Configuracoes => None,
        }
    }
}

fn barra_de_acao(ui: &mut egui::Ui, botao: &str, marcados: &mut BTreeSet<&'static str>) {
    botoes::contador(ui, &format!("Selecionados: {}", marcados.len()));
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let tem_marcados = !marcados.is_empty();
        botoes::principal(ui, botao, tem_marcados)
            .on_hover_text("Por enquanto não executa nada: esta função vem na próxima etapa.");
        ui.add_space(4.0);
        if botoes::secundario(ui, "Limpar seleção", tem_marcados).clicked() {
            marcados.clear();
        }
    });
}
