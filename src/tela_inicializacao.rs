//! Aba "Inicialização": lista dos programas que abrem com o Windows, com um
//! interruptor para cada um.

use eframe::egui::{self, Stroke};

use crate::inicializacao::{self, Programa};
use crate::tela_ajustes::interruptor;
use crate::{botoes, cartoes, tema};

#[derive(Default)]
pub struct TelaInicializacao {
    programas: Vec<Programa>,
    /// Se a lista já foi lida desde que a aba foi aberta.
    lida: bool,
    erro: Option<String>,
}

impl TelaInicializacao {
    /// Lê a lista de novo ao abrir a aba (algum programa pode ter mudado).
    pub fn ativar(&mut self, ativa: bool) {
        if ativa && !self.lida {
            self.recarregar();
        }
        self.lida = ativa;
    }

    pub fn recarregar(&mut self) {
        self.programas = inicializacao::listar();
        self.ordenar();
    }

    /// Como no Gerenciador de Tarefas: os ligados em cima, depois os
    /// desligados, cada parte em ordem alfabética.
    fn ordenar(&mut self) {
        self.programas.sort_by_cached_key(|p| (!p.ligado, p.nome.to_lowercase()));
    }

    pub fn mostrar(&mut self, ui: &mut egui::Ui) {
        let ligados = self.programas.iter().filter(|p| p.ligado).count();
        ui.horizontal(|ui| {
            botoes::contador(ui, &format!("{ligados} de {} abrem com o Windows", self.programas.len()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if botoes::secundario(ui, "Atualizar lista", true).clicked() {
                    self.recarregar();
                    self.erro = None;
                }
            });
        });
        if let Some(erro) = &self.erro {
            ui.add_space(6.0);
            ui.colored_label(tema::VERMELHO, erro);
        }
        ui.add_space(10.0);

        if self.programas.is_empty() {
            ui.add_space(20.0);
            ui.vertical_centered(|ui| ui.weak("Nenhum programa abre junto com o Windows."));
            return;
        }

        let mut mudar = None;
        for grupo in [false, true] {
            let titulo = if grupo { "Para todas as contas" } else { "Só para a sua conta" };
            let itens: Vec<usize> = (0..self.programas.len()).filter(|&n| self.programas[n].origem.para_todos() == grupo).collect();
            if itens.is_empty() {
                continue;
            }
            cartoes::faixa_grupo(ui, titulo);
            ui.add_space(8.0);
            for n in itens {
                if let Some(ligar) = linha(ui, &self.programas[n]) {
                    mudar = Some((n, ligar));
                }
                ui.add_space(4.0);
            }
            ui.add_space(8.0);
        }

        if let Some((n, ligar)) = mudar {
            match inicializacao::mudar(&self.programas[n], ligar) {
                Ok(()) => {
                    self.programas[n].ligado = ligar;
                    self.erro = None;
                    self.ordenar();
                }
                Err(e) => self.erro = Some(format!("Não deu para mudar \"{}\": {e}", self.programas[n].nome)),
            }
        }
    }
}

/// Uma linha da lista. Devolve a nova situação quando o interruptor é clicado.
fn linha(ui: &mut egui::Ui, programa: &Programa) -> Option<bool> {
    let mut mudar = None;
    egui::Frame::new()
        .fill(tema::PAINEL)
        .stroke(Stroke::new(2.0, tema::CONTORNO))
        .corner_radius(6.0)
        .inner_margin(egui::Margin::symmetric(12, 5))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let largura_texto = (ui.available_width() - 230.0).max(200.0);
                ui.allocate_ui_with_layout(
                    egui::vec2(largura_texto, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_max_width(largura_texto);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let cor = if programa.ligado { tema::TEXTO } else { tema::TEXTO_FRACO };
                        let fabricante = programa.fabricante.as_deref().unwrap_or("Fabricante desconhecido");
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&programa.nome).color(cor).strong())
                                .on_hover_text(&programa.comando);
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!("{fabricante}  •  {}", programa.origem.nome()))
                                        .size(12.0)
                                        .color(tema::TEXTO_FRACO),
                                )
                                .truncate(),
                            );
                        });
                    },
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if interruptor(ui, programa.ligado)
                        .on_hover_text(if programa.ligado { "Desligar: não abre mais com o Windows" } else { "Ligar: volta a abrir com o Windows" })
                        .clicked()
                    {
                        mudar = Some(!programa.ligado);
                    }
                    ui.add_space(8.0);
                    let (texto, cor) = if programa.ligado { ("LIGADO", tema::VERDE) } else { ("DESLIGADO", tema::TEXTO_FRACO) };
                    ui.label(egui::RichText::new(texto).family(tema::fonte_titulo()).size(12.0).color(cor));
                    ui.add_space(10.0);
                    if let Some(arquivo) = &programa.arquivo {
                        let pasta = ui
                            .add(egui::Label::new(egui::RichText::new("Abrir pasta").size(12.0).color(tema::TEXTO_FRACO).underline()).sense(egui::Sense::click()))
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text("Mostra o arquivo no Explorador.");
                        if pasta.clicked() {
                            inicializacao::mostrar_na_pasta(arquivo);
                        }
                    }
                });
            });
        });
    mudar
}
