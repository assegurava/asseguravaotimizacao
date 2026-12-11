//! Aba Meu PC: as peças do computador e o desempenho delas agora.

use eframe::egui::{self, Stroke, vec2};

use std::sync::{Arc, Mutex};

use crate::hardware::{self, Info, Leitura, Monitor, Pecas};
use crate::{cartoes, tema};

#[derive(Default)]
pub struct TelaHardware {
    info: Option<Info>,
    monitor: Monitor,
    threads_abertas: bool,
    /// Vídeo, discos, placa-mãe e rede: lidos de novo cada vez que a aba abre.
    pecas: Arc<Mutex<Option<Pecas>>>,
    estava_ativo: bool,
}

impl TelaHardware {
    /// Liga a leitura ao vivo só enquanto a aba está na tela.
    pub fn ativar(&mut self, ativo: bool, ctx: &egui::Context) {
        if ativo && self.info.is_none() {
            self.info = Some(Info::ler());
        }
        let base = self.info.as_ref().map_or(0, |i| i.processador.base_mhz);
        self.monitor.ativar(ativo, ctx, base);
        if ativo && !self.estava_ativo {
            let (pecas, ctx) = (self.pecas.clone(), ctx.clone());
            std::thread::spawn(move || {
                let lidas = hardware::ler_pecas();
                *pecas.lock().unwrap() = Some(lidas);
                ctx.request_repaint();
            });
        }
        self.estava_ativo = ativo;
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

        let pecas = self.pecas.lock().unwrap();
        let Some(pecas) = pecas.as_ref() else {
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(
                    egui::RichText::new("Lendo placa de vídeo, discos, placa-mãe e rede...")
                        .color(tema::TEXTO_FRACO),
                );
            });
            return;
        };
        ui.add_space(14.0);
        cartoes::faixa_grupo(ui, "Placa de vídeo");
        ui.add_space(8.0);
        videos(ui, pecas, leitura.as_ref());

        ui.add_space(14.0);
        cartoes::faixa_grupo(ui, "Discos");
        ui.add_space(8.0);
        for disco in &pecas.discos {
            cartao(ui, |ui| self::disco(ui, disco));
            ui.add_space(8.0);
        }

        ui.add_space(6.0);
        cartoes::faixa_grupo(ui, "Placa-mãe");
        ui.add_space(8.0);
        cartao(ui, |ui| placa(ui, &pecas.placa));

        ui.add_space(14.0);
        cartoes::faixa_grupo(ui, "Rede");
        ui.add_space(8.0);
        for rede in &pecas.redes {
            cartao(ui, |ui| self::rede(ui, rede, leitura.as_ref()));
            ui.add_space(8.0);
        }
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

fn titulo(ui: &mut egui::Ui, texto: &str) {
    ui.label(
        egui::RichText::new(texto)
            .size(17.0)
            .color(tema::TEXTO)
            .strong(),
    );
    ui.add_space(6.0);
}

fn indisponivel(ui: &mut egui::Ui, nome: &str, dica: &str) {
    ui.horizontal(|ui| {
        rotulo(ui, nome);
        ui.label(egui::RichText::new("Não disponível").color(tema::TEXTO_FRACO))
            .on_hover_text(dica);
    });
}

fn gb(bytes: u64) -> String {
    format!(
        "{} GB",
        decimal(bytes as f64 / (1024.0 * 1024.0 * 1024.0), 1)
    )
}

/// Tamanho de disco como o fabricante anuncia (1 GB = 1000³ bytes).
fn gb_fabricante(bytes: u64) -> String {
    let gb = bytes as f64 / 1e9;
    if gb >= 1000.0 {
        format!("{} TB", decimal(gb / 1000.0, 1))
    } else {
        format!("{gb:.0} GB")
    }
}

fn por_segundo(bytes: f64) -> String {
    if bytes >= 1024.0 * 1024.0 {
        format!("{} MB/s", decimal(bytes / (1024.0 * 1024.0), 1))
    } else {
        format!("{} KB/s", decimal(bytes / 1024.0, 1))
    }
}

fn videos(ui: &mut egui::Ui, pecas: &Pecas, leitura: Option<&Leitura>) {
    let mut nvidia = 0;
    for video in pecas
        .videos
        .iter()
        .filter(|v| !hardware::video_virtual(&v.nome))
    {
        // As placas NVIDIA aparecem na mesma ordem no Windows e no driver.
        let gpu = if video.nome.to_ascii_lowercase().contains("nvidia") {
            nvidia += 1;
            leitura.and_then(|l| l.gpus.get(nvidia - 1))
        } else {
            None
        };
        cartao(ui, |ui| {
            titulo(ui, &video.nome);
            ui.horizontal_wrapped(|ui| {
                if !video.driver.is_empty() {
                    etiqueta(ui, "Driver", &video.driver);
                }
                if let Some((l, a, hz)) = video.resolucao {
                    etiqueta(ui, "Tela", &format!("{l}×{a} · {hz} Hz"));
                }
                if let Some((_, total)) = gpu.and_then(|g| g.memoria) {
                    etiqueta(ui, "Memória", &gb(total));
                }
            });
            ui.add_space(10.0);
            let Some(g) = gpu else {
                ui.label(
                    egui::RichText::new(
                        "O uso e a temperatura só aparecem em placas NVIDIA, pelo driver delas.",
                    )
                    .size(12.5)
                    .color(tema::TEXTO_FRACO),
                );
                return;
            };
            if let Some(u) = g.uso {
                medida(ui, "Uso", &format!("{u}%"), Some(f64::from(u) / 100.0));
            }
            match g.temperatura {
                Some(t) => medida(
                    ui,
                    "Temperatura",
                    &format!("{t} °C"),
                    Some(f64::from(t) / 100.0),
                ),
                None => indisponivel(ui, "Temperatura", "O driver não informou a temperatura."),
            }
            if let Some((usada, total)) = g.memoria {
                let fracao = usada as f64 / total.max(1) as f64;
                medida(
                    ui,
                    "Memória de vídeo",
                    &format!("{} de {}", gb(usada), gb(total)),
                    Some(fracao),
                );
            }
            if let Some(c) = g.clock {
                medida(ui, "Clock do chip", &format!("{c} MHz"), None);
            }
            if let Some(c) = g.clock_memoria {
                medida(ui, "Clock da memória", &format!("{c} MHz"), None);
            }
            if let Some(v) = g.ventoinha {
                medida(
                    ui,
                    "Ventoinha",
                    &format!("{v}%"),
                    Some(f64::from(v) / 100.0),
                );
            }
            if let Some(w) = g.watts {
                medida(ui, "Consumo", &format!("{} W", decimal(w, 1)), None);
            }
        });
        ui.add_space(8.0);
    }
}

fn disco(ui: &mut egui::Ui, disco: &hardware::Disco) {
    titulo(ui, &disco.nome);
    ui.horizontal_wrapped(|ui| {
        if !disco.midia.is_empty() {
            etiqueta(ui, "Tipo", &disco.midia);
        }
        if !disco.barramento.is_empty() {
            etiqueta(ui, "Conexão", &disco.barramento);
        }
        etiqueta(ui, "Capacidade", &gb_fabricante(disco.tamanho));
    });
    ui.add_space(10.0);
    let sem_dado = "O disco não informou este dado ao Windows.";
    match disco.temperatura {
        Some(t) => medida(ui, "Temperatura", &format!("{t} °C"), None),
        None => indisponivel(ui, "Temperatura", sem_dado),
    }
    if !disco.saude.is_empty() {
        medida(ui, "Saúde", &disco.saude, None);
    }
    if let Some(d) = disco.desgaste {
        medida(ui, "Desgaste", &format!("{d}%"), Some(f64::from(d) / 100.0));
    }
    if let Some(h) = disco.horas_ligado {
        medida(ui, "Tempo ligado", &format!("{h} horas"), None);
    }
    ui.add_space(6.0);
    if disco.particoes.is_empty() {
        ui.label(
            egui::RichText::new("Sem letra no Windows (nenhuma partição aparece no Explorador).")
                .size(12.5)
                .color(tema::TEXTO_FRACO),
        );
    }
    for p in &disco.particoes {
        let nome = if p.rotulo.is_empty() {
            format!("{}:", p.letra)
        } else {
            format!("{}: ({})", p.letra, p.rotulo)
        };
        let usado = p.tamanho.saturating_sub(p.livre);
        let fracao = usado as f64 / p.tamanho.max(1) as f64;
        medida(
            ui,
            &nome,
            &format!("{} livres de {} · {}", gb(p.livre), gb(p.tamanho), p.sistema),
            Some(fracao),
        );
    }
}

fn placa(ui: &mut egui::Ui, placa: &hardware::Placa) {
    titulo(ui, &format!("{} {}", placa.fabricante, placa.modelo));
    ui.horizontal_wrapped(|ui| {
        if !placa.bios_fabricante.is_empty() {
            etiqueta(ui, "BIOS", &placa.bios_fabricante);
        }
        if !placa.bios_versao.is_empty() {
            etiqueta(ui, "Versão", &placa.bios_versao);
        }
        if !placa.bios_data.is_empty() {
            etiqueta(ui, "Data", &placa.bios_data);
        }
    });
}

fn rede(ui: &mut egui::Ui, rede: &hardware::Rede, leitura: Option<&Leitura>) {
    titulo(ui, &rede.descricao);
    ui.horizontal_wrapped(|ui| {
        etiqueta(ui, "Nome", &rede.nome);
        etiqueta(
            ui,
            "Situação",
            if rede.conectada {
                "Conectada"
            } else {
                "Desconectada"
            },
        );
        if rede.conectada && !rede.velocidade.is_empty() {
            etiqueta(ui, "Conexão", &rede.velocidade);
        }
    });
    if !rede.conectada {
        return;
    }
    ui.add_space(10.0);
    let contador = hardware::nome_contador_rede(&rede.descricao);
    match leitura.and_then(|l| l.rede.iter().find(|(n, _, _)| *n == contador)) {
        Some((_, recebidos, enviados)) => {
            medida(ui, "Recebendo", &por_segundo(*recebidos), None);
            medida(ui, "Enviando", &por_segundo(*enviados), None);
        }
        None => indisponivel(
            ui,
            "Tráfego",
            "O Windows não mostrou o tráfego desta placa.",
        ),
    }
}
