//! Interface do aplicativo. Só a tela Programas mexe no Windows, pelo instalador.

use std::collections::BTreeSet;

use eframe::egui;

use crate::instalador::{Estado, Instalador, Winget};
use crate::tela_ajustes::TelaAjustes;
use crate::tela_hardware::TelaHardware;
use crate::tela_inicializacao::TelaInicializacao;
use crate::limpeza::{self, Limpador, Medida};
use crate::{botoes, cartoes, dados, inicio, janela, lateral, moldura, seletor_cor, tema};

#[derive(Default, Clone, Copy, PartialEq)]
pub enum Secao {
    #[default]
    Inicio,
    Programas,
    Ajustes,
    Limpeza,
    Inicializacao,
    Hardware,
    Configuracoes,
}

impl Secao {
    /// Itens do topo da barra lateral. Configurações fica no rodapé.
    pub const PRINCIPAIS: [Secao; 6] = [
        Secao::Inicio,
        Secao::Programas,
        Secao::Ajustes,
        Secao::Hardware,
        Secao::Inicializacao,
        Secao::Limpeza,
    ];

    pub fn icone(self) -> egui::ImageSource<'static> {
        match self {
            Secao::Inicio => egui::include_image!("../assets/icones/home.svg"),
            Secao::Programas => egui::include_image!("../assets/icones/apps.svg"),
            Secao::Ajustes => egui::include_image!("../assets/icones/options.svg"),
            Secao::Limpeza => egui::include_image!("../assets/icones/paint_brush.svg"),
            Secao::Inicializacao => egui::include_image!("../assets/icones/gauge.svg"),
            Secao::Hardware => egui::include_image!("../assets/icones/chip.svg"),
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
            Secao::Hardware => "Meu PC",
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
            Secao::Hardware => "As peças do computador e como estão agora.",
            Secao::Configuracoes => "Preferências do aplicativo.",
        }
    }
}

pub struct App {
    /// Se o fundo em volta da moldura é transparente.
    transparente: bool,
    secao: Secao,
    /// Telas visitadas antes da atual, para a seta de voltar.
    historico: Vec<Secao>,
    menu_recolhido: bool,
    programas: BTreeSet<&'static str>,
    limpeza: BTreeSet<&'static str>,
    instalador: Instalador,
    /// Se a janela "Antes de instalar" está aberta.
    confirmar_instalacao: bool,
    tela_ajustes: TelaAjustes,
    tela_hardware: TelaHardware,
    tela_inicializacao: TelaInicializacao,
    limpador: Limpador,
    /// Se a janela "Antes de limpar" está aberta.
    confirmar_limpeza: bool,
    /// Se a janela estava em foco no quadro anterior.
    tinha_foco: bool,
    /// Cor de destaque em edição. Guardada em HSV para não perder o tom
    /// quando a intensidade chega a zero.
    cor_tema: egui::ecolor::HsvaGamma,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.conferir_ao_voltar_foco(ui.ctx());
        self.tela_hardware.ativar(self.secao == Secao::Hardware, ui.ctx());
        self.tela_inicializacao.ativar(self.secao == Secao::Inicializacao);
        self.limpador.ativar(self.secao == Secao::Limpeza, &dados::ids_limpeza(), ui.ctx());
        let fundo = egui::Frame::new().fill(self.cor_fundo());
        egui::CentralPanel::default().frame(fundo).show(ui, |ui| self.moldura(ui));
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.cor_fundo().to_normalized_gamma_f32()
    }
}

impl App {
    pub fn novo(transparente: bool, ctx: &egui::Context) -> Self {
        Self {
            transparente,
            secao: Secao::default(),
            historico: Vec::new(),
            menu_recolhido: false,
            programas: BTreeSet::new(),
            limpeza: BTreeSet::new(),
            instalador: Instalador::novo(ctx),
            confirmar_instalacao: false,
            tela_ajustes: TelaAjustes::default(),
            tela_hardware: TelaHardware::default(),
            tela_inicializacao: TelaInicializacao::default(),
            limpador: Limpador::default(),
            confirmar_limpeza: false,
            tinha_foco: true,
            cor_tema: tema::destaque().into(),
        }
    }

    /// Ao voltar para a janela (por exemplo, depois de desinstalar algo nas
    /// Configurações do Windows), a tela Programas confere tudo de novo.
    fn conferir_ao_voltar_foco(&mut self, ctx: &egui::Context) {
        let foco = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if foco && !self.tinha_foco {
            match self.secao {
                Secao::Programas => self.instalador.verificar(),
                Secao::Ajustes => self.tela_ajustes.verificar(),
                Secao::Inicializacao => self.tela_inicializacao.recarregar(),
                _ => {}
            }
        }
        self.tinha_foco = foco;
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
        if self.secao != Secao::Inicio && self.acao().is_some() {
            let area = moldura::area_barra_acao(p);
            moldura::barra_acao(&pintor, area);
            fim_conteudo = area.top() - 10.0;
            let interior = area.shrink2(egui::vec2(14.0, 0.0));
            let layout = egui::Layout::left_to_right(egui::Align::Center);
            ui.scope_builder(egui::UiBuilder::new().max_rect(interior).layout(layout), |ui| {
                if self.secao == Secao::Programas {
                    self.barra_programas(ui);
                } else if self.secao == Secao::Limpeza {
                    self.barra_limpeza(ui);
                } else if let Some((botao, marcados)) = self.acao() {
                    barra_de_acao(ui, botao, marcados);
                }
            });
        }
        if self.confirmar_instalacao {
            self.janela_confirmar(ui);
        }
        if self.confirmar_limpeza {
            self.janela_limpeza(ui);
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

        if self.secao == Secao::Ajustes {
            // Botões das sessões ficam fixos em cima; só a lista rola.
            self.tela_ajustes.mostrar(ui);
            return;
        }

        let mut ir = None;
        egui::ScrollArea::vertical()
            .id_salt(self.secao.titulo())
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width() - RESERVA_ROLAGEM);
                match self.secao {
                    Secao::Inicio => ir = inicio::mostrar(ui, &mut self.programas),
                    Secao::Programas => {
                        let instalador = &self.instalador;
                        cartoes::grupos_com_situacao(ui, dados::PROGRAMAS, &mut self.programas, |item| {
                            situacao_programa(instalador, item.id)
                        });
                    }
                    // A aba Ajustes tem rolagem própria; nunca chega aqui.
                    Secao::Ajustes => {}
                    Secao::Limpeza => {
                        let limpador = &self.limpador;
                        cartoes::grupos_com_situacao(ui, dados::LIMPEZA, &mut self.limpeza, |item| {
                            situacao_limpeza(limpador, item.id)
                        });
                    }
                    Secao::Inicializacao => self.tela_inicializacao.mostrar(ui),
                    Secao::Hardware => self.tela_hardware.mostrar(ui),
                    Secao::Configuracoes => {
                        cartoes::faixa_grupo(ui, "Cor do tema");
                        ui.add_space(10.0);
                        let mudanca = seletor_cor::mostrar(ui, &mut self.cor_tema);
                        if mudanca.aplicar {
                            tema::definir_destaque(ui.ctx(), seletor_cor::cor_final(&self.cor_tema));
                        }
                        if mudanca.salvar {
                            tema::salvar_destaque();
                        }
                        ui.add_space(24.0);
                        cartoes::faixa_grupo(ui, "Sobre");
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(concat!("Assegurava Optimizer v", env!("CARGO_PKG_VERSION"), "  •  licença MIT"))
                                .color(tema::TEXTO)
                                .strong(),
                        );
                        ui.add_space(4.0);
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
            self.mudar_secao(secao);
        }
    }

    fn voltar(&mut self) {
        if let Some(anterior) = self.historico.pop() {
            self.mudar_secao(anterior);
        }
    }

    fn mudar_secao(&mut self, secao: Secao) {
        self.secao = secao;
        if secao == Secao::Ajustes {
            self.tela_ajustes.verificar();
        }
        if secao == Secao::Programas {
            self.instalador.verificar();
        }
    }

    /// Rodapé da tela Programas: instalar, ou o progresso da fila.
    fn barra_programas(&mut self, ui: &mut egui::Ui) {
        if self.instalador.ocupado() {
            let (feitos, total) = self.instalador.progresso();
            let atual = (feitos + 1).min(total);
            botoes::contador(ui, &format!("Instalando {atual} de {total}"));
            ui.add_space(8.0);
            ui.spinner();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let cancelando = self.instalador.cancelando();
                let texto = if cancelando { "Cancelando..." } else { "Cancelar" };
                if botoes::secundario(ui, texto, !cancelando)
                    .on_hover_text("Para a fila depois do programa que está instalando agora.")
                    .clicked()
                {
                    self.instalador.cancelar();
                }
            });
            return;
        }

        botoes::contador(ui, &format!("Selecionados: {}", self.programas.len()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let tem_marcados = !self.programas.is_empty();
            let winget = self.instalador.winget();
            let pode = tem_marcados && winget == Winget::Disponivel;
            let mut instalar = botoes::principal(ui, "Instalar", pode);
            instalar = match winget {
                Winget::Conferindo => instalar.on_hover_text("Conferindo o instalador do Windows..."),
                Winget::Ausente => instalar.on_hover_text(
                    "O winget não foi encontrado. Atualize o \"Instalador de Aplicativo\" na Microsoft Store.",
                ),
                Winget::Disponivel => instalar,
            };
            if instalar.clicked() {
                self.confirmar_instalacao = true;
            }
            ui.add_space(4.0);
            if botoes::secundario(ui, "Limpar seleção", tem_marcados).clicked() {
                self.programas.clear();
            }
        });
    }

    /// Janela "Antes de instalar", com a lista e o aviso das licenças.
    fn janela_confirmar(&mut self, ui: &mut egui::Ui) {
        let quadro = egui::Frame::new()
            .fill(tema::PAINEL)
            .stroke(egui::Stroke::new(3.0, tema::CONTORNO))
            .corner_radius(10.0)
            .inner_margin(18.0);
        let mut fechar = false;
        let mut instalar = false;
        let resposta = egui::Modal::new(egui::Id::unique("confirmar-instalacao"))
            .frame(quadro)
            .show(ui.ctx(), |ui| {
                ui.set_width(380.0);
                ui.label(
                    egui::RichText::new("ANTES DE INSTALAR")
                        .font(egui::FontId::new(22.0, tema::fonte_titulo()))
                        .color(tema::destaque_claro()),
                );
                ui.add_space(8.0);
                ui.label("Estes programas serão baixados do site oficial e instalados:");
                ui.add_space(4.0);
                for id in &self.programas {
                    if let Some(programa) = dados::programa(id) {
                        ui.label(egui::RichText::new(format!("•  {}", programa.nome)).strong());
                    }
                }
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(
                        "Ao continuar, você aceita a licença de cada programa. \
                         O Windows pode pedir permissão de administrador para alguns deles.",
                    )
                    .size(13.0)
                    .color(tema::TEXTO_FRACO),
                );
                ui.add_space(14.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    instalar = botoes::principal(ui, "Instalar", true).clicked();
                    ui.add_space(4.0);
                    fechar = botoes::secundario(ui, "Voltar", true).clicked();
                });
            });
        if resposta.should_close() {
            fechar = true;
        }
        if instalar {
            let fila: Vec<_> = std::mem::take(&mut self.programas).into_iter().collect();
            self.instalador.instalar(fila);
            fechar = true;
        }
        if fechar {
            self.confirmar_instalacao = false;
        }
    }

    /// Barra de baixo da aba Limpeza: total marcado, Analisar e Limpar.
    fn barra_limpeza(&mut self, ui: &mut egui::Ui) {
        if self.limpador.ocupado() {
            let limpando = dados::ids_limpeza().iter().any(|id| self.limpador.medida(id) == Some(Medida::Limpando));
            botoes::contador(ui, if limpando { "Limpando..." } else { "Analisando..." });
            ui.add_space(8.0);
            ui.spinner();
            return;
        }
        let total = self.limpador.total(self.limpeza.iter().copied());
        botoes::contador(ui, &format!("Selecionados: {}  •  {}", self.limpeza.len(), limpeza::tamanho_legivel(total)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let pode = !self.limpeza.is_empty() && total > 0;
            if botoes::principal(ui, "Limpar", pode).clicked() {
                self.confirmar_limpeza = true;
            }
            ui.add_space(4.0);
            if botoes::secundario(ui, "Analisar de novo", true)
                .on_hover_text("Mede de novo quanto cada item ocupa.")
                .clicked()
            {
                self.limpador.analisar(&dados::ids_limpeza(), ui.ctx());
            }
            ui.add_space(4.0);
            if botoes::secundario(ui, "Limpar seleção", !self.limpeza.is_empty()).clicked() {
                self.limpeza.clear();
            }
        });
    }

    fn janela_limpeza(&mut self, ui: &mut egui::Ui) {
        let quadro = botoes::quadro_janela().inner_margin(18.0);
        let mut fechar = false;
        let mut limpar = false;
        let resposta = egui::Modal::new(egui::Id::unique("confirmar-limpeza")).frame(quadro).show(ui.ctx(), |ui| {
            ui.set_width(380.0);
            ui.label(
                egui::RichText::new("ANTES DE LIMPAR")
                    .font(egui::FontId::new(22.0, tema::fonte_titulo()))
                    .color(tema::destaque_claro()),
            );
            ui.add_space(8.0);
            ui.label("Estes arquivos serão apagados:");
            ui.add_space(4.0);
            for grupo in dados::LIMPEZA {
                for item in grupo.itens.iter().filter(|i| self.limpeza.contains(i.id)) {
                    let tamanho = match self.limpador.medida(item.id) {
                        Some(Medida::Tamanho(n)) => limpeza::tamanho_legivel(n),
                        _ => "?".to_owned(),
                    };
                    ui.label(egui::RichText::new(format!("•  {} ({}): {tamanho}", item.nome, grupo.titulo)).strong());
                }
            }
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("Não dá para desfazer. Arquivos em uso são pulados.")
                    .size(13.0)
                    .color(tema::AMARELO),
            );
            ui.add_space(14.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                limpar = botoes::principal(ui, "Limpar", true).clicked();
                ui.add_space(4.0);
                fechar = botoes::secundario(ui, "Voltar", true).clicked();
            });
        });
        if resposta.should_close() {
            fechar = true;
        }
        if limpar {
            let ids: Vec<_> = std::mem::take(&mut self.limpeza).into_iter().collect();
            self.limpador.limpar(ids, ui.ctx());
            fechar = true;
        }
        if fechar {
            self.confirmar_limpeza = false;
        }
    }

    /// Texto do botão principal e os itens marcados na tela atual.
    fn acao(&mut self) -> Option<(&'static str, &mut BTreeSet<&'static str>)> {
        match self.secao {
            Secao::Programas => Some(("Instalar", &mut self.programas)),
            Secao::Limpeza => Some(("Limpar", &mut self.limpeza)),
            Secao::Inicio | Secao::Ajustes | Secao::Inicializacao | Secao::Hardware | Secao::Configuracoes => None,
        }
    }
}

/// O que aparece na etiqueta do cartão de um programa.
fn situacao_programa(instalador: &Instalador, id: &str) -> Option<cartoes::Situacao> {
    let situacao = |texto: &'static str, cor, travado, dica: Option<String>| cartoes::Situacao { texto: texto.into(), cor, travado, dica };
    match instalador.estado(id)? {
        Estado::Verificando => Some(situacao("Conferindo...", tema::TEXTO_FRACO, false, None)),
        Estado::NaoInstalado => None,
        Estado::Instalado => Some(situacao(
            "Instalado",
            tema::VERDE,
            true,
            Some("Este programa já está instalado.".into()),
        )),
        Estado::NaFila => Some(situacao("Na fila", tema::TEXTO_FRACO, true, None)),
        Estado::Instalando => Some(situacao("Instalando...", tema::destaque_claro(), true, None)),
        Estado::Falhou(codigo) => Some(situacao(
            "Falhou",
            tema::VERMELHO,
            false,
            Some(format!(
                "A instalação não terminou (código 0x{codigo:08X}). \
                 Se você recusou o pedido de administrador, marque e tente de novo."
            )),
        )),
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

/// Etiqueta do cartão da Limpeza: o tamanho medido, ou quanto foi liberado.
fn situacao_limpeza(limpador: &Limpador, id: &str) -> Option<cartoes::Situacao> {
    let situacao = |texto: String, cor, travado, dica: Option<&str>| cartoes::Situacao {
        texto: texto.into(),
        cor,
        travado,
        dica: dica.map(str::to_owned),
    };
    Some(match limpador.medida(id)? {
        Medida::Medindo => situacao("Medindo...".into(), tema::TEXTO_FRACO, false, None),
        Medida::Tamanho(0) => situacao("Vazio".into(), tema::TEXTO_FRACO, true, Some("Não há nada para limpar aqui.")),
        Medida::Tamanho(n) => situacao(limpeza::tamanho_legivel(n), tema::AMARELO, false, None),
        Medida::Limpando => situacao("Limpando...".into(), tema::destaque_claro(), true, None),
        Medida::Limpo(n) => situacao(
            format!("Liberou {}", limpeza::tamanho_legivel(n)),
            tema::VERDE,
            false,
            Some("Clique em \"Analisar de novo\" para ver quanto sobrou (arquivos em uso ficam)."),
        ),
    })
}
