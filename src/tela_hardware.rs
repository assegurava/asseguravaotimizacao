//! Aba Meu PC: as peças do computador e o desempenho delas agora.

use eframe::egui::{self, Stroke, vec2};

use crate::hardware::{Info, Leitura, Monitor};
use crate::{cartoes, tema};

#[derive(Default)]
pub struct TelaHardware {
    info: Option<Info>,
    monitor: Monitor,
    threads_abertas: bool,
}

impl TelaHardware {
    /// Liga a leitura ao vivo só enquanto a aba está na tela.
    pub fn ativar(&mut self, ativo: bool, ctx: &egui::Context) {
        if ativo && self.info.is_none() {
            self.info = Some(Info::ler());
        }
        let base = self.info.as_ref().map_or(0, |i| i.processador.base_mhz);
        self.monitor.ativar(ativo, ctx, base);
    }

    pub fn mostrar(&mut self, ui: &mut egui::Ui) {
        let Some(info) = &self.info else { return };
        let leitura = self.monitor.leitura();

        cartoes::faixa_grupo(ui, "Processador");
        ui.add_space(8.0);
        let p = &info.processador;
        let mut abrir_fechar = false;
        cartao(ui, |ui| {
            ui.label(
                egui::RichText::new(&p.nome)
                    .size(17.0)
                    .color(tema::TEXTO)
                    .strong(),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                etiqueta(ui, "Núcleos", &p.nucleos.to_string());
                etiqueta(ui, "Threads", &p.threads.to_string());
                etiqueta(ui, "Base", &ghz(f64::from(p.base_mhz)));
                if p.l2_kb > 0 {
                    etiqueta(ui, "Cache L2", &tamanho_kb(p.l2_kb));
                }
                if p.l3_kb > 0 {
                    etiqueta(ui, "Cache L3", &tamanho_kb(p.l3_kb));
                }
            });
            ui.add_space(10.0);
            match &leitura {
                Some(l) => {
                    medida(ui, "Uso", &format!("{:.0}%", l.uso), Some(l.uso / 100.0));
                    medida(ui, "Velocidade agora", &ghz(l.mhz), None);
                }
                None => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(egui::RichText::new("Medindo...").color(tema::TEXTO_FRACO));
                    });
                }
            }
            ui.horizontal(|ui| {
                rotulo(ui, "Temperatura");
                ui.label(egui::RichText::new("Não disponível").color(tema::TEXTO_FRACO))
                    .on_hover_text(
                        "O Windows não informa a temperatura deste processador. Ler direto do chip \
                     exigiria instalar um driver no Windows.",
                    );
            });
            if let Some(l) = &leitura {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    abrir_fechar = crate::tela_ajustes::seta(ui, self.threads_abertas).clicked();
                    ui.label(
                        egui::RichText::new("Velocidade e uso de cada thread").color(tema::TEXTO),
                    );
                });
                if self.threads_abertas {
                    ui.add_space(6.0);
                    threads(ui, l);
                }
            }
        });
        if abrir_fechar {
            self.threads_abertas = !self.threads_abertas;
        }

        ui.add_space(14.0);
        cartoes::faixa_grupo(ui, "Memória");
        ui.add_space(8.0);
        cartao(ui, |ui| memoria(ui, info, leitura.as_ref()));
        ui.add_space(8.0);
    }
}

fn memoria(ui: &mut egui::Ui, info: &Info, leitura: Option<&Leitura>) {
    let total_mb: u32 = info.pentes.iter().map(|p| p.tamanho_mb).sum();
    let tipo = info
        .pentes
        .iter()
        .find(|p| !p.tipo.is_empty())
        .map_or("", |p| p.tipo);
    let resumo = match info.pentes.len() {
        0 => "Memória RAM".to_owned(),
        1 => format!("{} {tipo} · 1 pente", tamanho_mb(total_mb)),
        n => format!("{} {tipo} · {n} pentes", tamanho_mb(total_mb)),
    };
    ui.label(
        egui::RichText::new(resumo)
            .size(17.0)
            .color(tema::TEXTO)
            .strong(),
    );
    ui.add_space(10.0);
    match leitura {
        Some(l) if l.memoria_total > 0 => {
            let gb = |b: u64| b as f64 / (1024.0 * 1024.0 * 1024.0);
            let fracao = l.memoria_usada as f64 / l.memoria_total as f64;
            medida(
                ui,
                "Em uso",
                &format!(
                    "{} de {} GB ({:.0}%)",
                    decimal(gb(l.memoria_usada), 1),
                    decimal(gb(l.memoria_total), 1),
                    fracao * 100.0
                ),
                Some(fracao),
            );
        }
        _ => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(egui::RichText::new("Medindo...").color(tema::TEXTO_FRACO));
            });
        }
    }

    for pente in &info.pentes {
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(&pente.encaixe)
                .color(tema::TEXTO)
                .strong(),
        );
        let velocidade = match (pente.configurada, pente.velocidade) {
            (c, v) if c > 0 && v > c => format!("{c} MHz (aguenta {v} MHz)"),
            (c, _) if c > 0 => format!("{c} MHz"),
            (_, v) => format!("{v} MHz"),
        };
        let detalhes = [
            tamanho_mb(pente.tamanho_mb),
            pente.tipo.to_owned(),
            velocidade,
            pente.fabricante.clone(),
            pente.modelo.clone(),
        ]
        .into_iter()
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
        ui.label(
            egui::RichText::new(detalhes)
                .size(13.0)
                .color(tema::TEXTO_FRACO),
        );
    }
    if info
        .pentes
        .iter()
        .any(|p| p.configurada > 0 && p.velocidade > p.configurada)
    {
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(
                "⚠ Os pentes aguentam mais velocidade do que estão usando. Pode ser o limite do \
                 processador ou da placa-mãe, ou o XMP desligado na BIOS.",
            )
            .size(12.0)
            .color(tema::AMARELO),
        );
    }
}

/// Quadradinhos com a velocidade e o uso de cada thread.
fn threads(ui: &mut egui::Ui, l: &Leitura) {
    // Linhas montadas aqui, com o mesmo número de quadradinhos em cada uma.
    const LARGURA: f32 = 118.0 + 2.0 * 8.0 + 3.0;
    const ESPACO: f32 = 6.0;
    let colunas = (((ui.available_width() + ESPACO) / (LARGURA + ESPACO)) as usize).max(1);
    for (linha, grupo) in l.threads.chunks(colunas).enumerate() {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = vec2(ESPACO, ESPACO);
            for (c, (mhz, uso)) in grupo.iter().enumerate() {
                let n = linha * colunas + c;
                egui::Frame::new()
                    .fill(tema::FUNDO_LATERAL)
                    .stroke(Stroke::new(1.5, tema::BORDA))
                    .corner_radius(5.0)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        // O quadro herda o layout da linha (lado a lado); aqui é de cima para baixo.
                        ui.vertical(|ui| {
                            ui.set_width(118.0);
                            ui.spacing_mut().item_spacing.y = 3.0;
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("Thread {}", n + 1))
                                        .size(12.0)
                                        .color(tema::TEXTO_FRACO),
                                );
                                // Altura fixa: sem ela, o bloco cresce até o fim da tela.
                                let resto = vec2(ui.available_width(), 16.0);
                                ui.allocate_ui_with_layout(
                                    resto,
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(format!("{uso:.0}%"))
                                                .size(12.0)
                                                .color(tema::TEXTO_FRACO),
                                        );
                                    },
                                );
                            });
                            ui.label(
                                egui::RichText::new(ghz(*mhz))
                                    .font(egui::FontId::new(15.0, tema::fonte_titulo()))
                                    .color(tema::TEXTO),
                            );
                            barra(ui, uso / 100.0, 5.0);
                        });
                    });
            }
        });
        ui.add_space(ESPACO);
    }
}

fn cartao(ui: &mut egui::Ui, conteudo: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(tema::PAINEL)
        .stroke(Stroke::new(2.0, tema::CONTORNO))
        .corner_radius(6.0)
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            conteudo(ui);
        });
}

/// Pílula "nome: valor" com as informações fixas.
fn etiqueta(ui: &mut egui::Ui, nome: &str, valor: &str) {
    egui::Frame::new()
        .fill(tema::FUNDO_LATERAL)
        .stroke(Stroke::new(1.5, tema::destaque()))
        .corner_radius(20.0)
        .inner_margin(egui::Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            ui.label(
                egui::RichText::new(nome)
                    .size(12.5)
                    .color(tema::TEXTO_FRACO),
            );
            ui.label(
                egui::RichText::new(valor)
                    .size(12.5)
                    .color(tema::TEXTO)
                    .strong(),
            );
        });
}

/// Linha "nome ...... valor", com barra quando há uma fração.
fn medida(ui: &mut egui::Ui, nome: &str, valor: &str, fracao: Option<f64>) {
    ui.horizontal(|ui| {
        rotulo(ui, nome);
        if let Some(f) = fracao {
            ui.allocate_ui(vec2(220.0, 20.0), |ui| {
                ui.set_width(220.0);
                barra(ui, f, 10.0);
            });
            ui.add_space(6.0);
        }
        ui.label(
            egui::RichText::new(valor)
                .font(egui::FontId::new(15.0, tema::fonte_titulo()))
                .color(tema::TEXTO),
        );
    });
}

fn barra(ui: &mut egui::Ui, fracao: f64, altura: f32) {
    let (area, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), altura), egui::Sense::hover());
    let r = altura / 2.0;
    ui.painter().rect_filled(area, r, tema::BORDA);
    let largura = area.width() * fracao.clamp(0.0, 1.0) as f32;
    if largura > 0.5 {
        let cheia = egui::Rect::from_min_size(area.min, vec2(largura.max(altura), altura));
        let cor = if fracao > 0.9 {
            tema::VERMELHO
        } else {
            tema::destaque()
        };
        ui.painter().rect_filled(cheia, r, cor);
    }
}

fn decimal(valor: f64, casas: usize) -> String {
    format!("{valor:.casas$}").replace('.', ",")
}

fn ghz(mhz: f64) -> String {
    format!("{} GHz", decimal(mhz / 1000.0, 2))
}

fn tamanho_kb(kb: u32) -> String {
    if kb >= 1024 {
        tamanho_mb(kb / 1024)
    } else {
        format!("{kb} KB")
    }
}

fn tamanho_mb(mb: u32) -> String {
    if mb >= 1024 && mb % 1024 == 0 {
        format!("{} GB", mb / 1024)
    } else if mb >= 1024 {
        format!("{} GB", decimal(f64::from(mb) / 1024.0, 1))
    } else {
        format!("{mb} MB")
    }
}

/// Nome à esquerda de uma medida, com largura fixa para os valores alinharem.
fn rotulo(ui: &mut egui::Ui, nome: &str) {
    ui.allocate_ui_with_layout(
        vec2(140.0, 20.0),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_width(140.0);
            ui.label(egui::RichText::new(nome).color(tema::TEXTO_FRACO));
        },
    );
}
