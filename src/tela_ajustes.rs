//! Aba Ajustes: botões das sessões, atalhos das seções e linhas com
//! interruptor ou lista. Cada mudança é gravada na hora.

use std::collections::{HashMap, HashSet};

use eframe::egui::{self, Color32, Sense, Stroke, pos2, vec2};

use crate::ajustes::{Ponto, Restauracao};
use crate::otimizacao::{self, Controle, Estado, Sessao, Unidade};
use crate::{atualizacao, botoes, cartoes, energia, jogos, notificacoes, privacidade, sons, tema};

const SESSOES: &[&Sessao] = &[&privacidade::SESSAO, &energia::SESSAO, &jogos::SESSAO, &atualizacao::SESSAO, &notificacoes::SESSAO, &sons::SESSAO];

/// Passos das setas, em minutos (0 = nunca) e em milissegundos.
const PASSOS_MINUTOS: &[u32] = &[0, 1, 2, 3, 5, 10, 15, 20, 25, 30, 45, 60, 90, 120, 180, 240, 300];
const PASSOS_MS: &[u32] = &[0, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000, 10000];
const PASSOS_PORCENTAGEM: &[u32] = &[0, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 65, 70, 75, 80, 85, 90, 95, 100];
const LARGURA_CONTROLE: f32 = 250.0;

/// Mudança que espera a pessoa confirmar numa janela.
struct Pedido {
    secao: usize,
    linha: usize,
    acao: Acao,
    texto: &'static str,
}

/// Onde a linha está: se tem outras dentro (e se estão abertas) e se está
/// travada pelo pai.
#[derive(Clone, Copy)]
struct Lugar {
    pai: Option<bool>,
    travada: bool,
    /// Travada por um cadeado (não por uma mudança aplicada no pai).
    cadeado: bool,
}

#[derive(Clone, Copy)]
enum Acao {
    Interruptor(bool),
    Escolher(usize),
    Numero(u32),
}

#[derive(Default)]
pub struct TelaAjustes {
    sessao: usize,
    estados: HashMap<&'static str, Estado>,
    /// Seção para onde rolar no próximo quadro (clique num atalho).
    ir_para: Option<usize>,
    erro: Option<String>,
    pedido: Option<Pedido>,
    /// Linhas com outras dentro que a pessoa fechou pela setinha.
    fechadas: HashSet<&'static str>,
    /// Janela "aplicar tudo" (`true`) ou "desfazer tudo" (`false`) aberta.
    tudo: Option<bool>,
    /// Nomes das listas montadas na hora (ex.: planos de energia).
    nomes: HashMap<&'static str, Vec<String>>,
    restauracao: Restauracao,
}

impl TelaAjustes {
    /// Lê o registro de novo. Rápido; é chamado ao entrar na aba e ao voltar o foco.
    pub fn verificar(&mut self) {
        self.estados = otimizacao::ler_sessao(SESSOES[self.sessao]);
        self.nomes.clear();
        for secao in SESSOES[self.sessao].secoes {
            for linha in secao.linhas {
                if let Controle::Escolha { nomes, .. } = &linha.controle {
                    self.nomes.insert(linha.id, nomes());
                }
            }
        }
    }

    pub fn mostrar(&mut self, ui: &mut egui::Ui) {
        if self.estados.is_empty() {
            self.verificar();
        }
        self.cabecalho(ui);
        ui.add_space(8.0);
        self.atalhos(ui);
        if let Some(erro) = &self.erro {
            ui.add_space(6.0);
            ui.colored_label(tema::VERMELHO, erro);
        }
        ui.add_space(8.0);

        const RESERVA_ROLAGEM: f32 = 14.0;
        egui::ScrollArea::vertical()
            .id_salt(("ajustes", self.sessao))
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width() - RESERVA_ROLAGEM);
                let sessao = SESSOES[self.sessao];
                for (s, secao) in sessao.secoes.iter().enumerate() {
                    if self.ir_para == Some(s) {
                        ui.scroll_to_cursor(Some(egui::Align::TOP));
                        self.ir_para = None;
                    }
                    if s > 0 {
                        ui.add_space(14.0);
                    }
                    cartoes::faixa_grupo(ui, secao.titulo);
                    ui.add_space(8.0);
                    if let (false, Some((_, aviso))) = (secao.disponivel(), secao.requisito) {
                        ui.label(egui::RichText::new(aviso).color(tema::TEXTO_FRACO));
                        ui.add_space(6.0);
                    }
                    // Sem o programa, as linhas aparecem apagadas.
                    ui.add_enabled_ui(secao.disponivel(), |ui| {
                        for l in 0..secao.linhas.len() {
                            let id = secao.linhas[l].id;
                            if secao.pai_de(id).is_some() {
                                continue; // desenhada embaixo do pai
                            }
                            let filhas = secao.filhas_de(id);
                            let pai = (!filhas.is_empty()).then_some(!self.fechadas.contains(id));
                            self.linha(ui, s, l, Lugar { pai, travada: false, cadeado: false });
                            ui.add_space(6.0);
                            if pai == Some(true) {
                                // Com a mudança do pai aplicada, as de dentro não valem.
                                let aplicado = self.estados.get(id) == Some(&Estado::Interruptor(true));
                                // Cadeado: travadas até destravar. Nas outras, travadas com o pai aplicado.
                                let cadeado = secao.destravam.contains(&id);
                                let travada = aplicado != cadeado;
                                for f in filhas {
                                    ui.horizontal(|ui| {
                                        ui.add_space(28.0);
                                        ui.vertical(|ui| self.linha(ui, s, f, Lugar { pai: None, travada, cadeado }));
                                    });
                                    ui.add_space(6.0);
                                }
                            }
                        }
                    });
                }
                ui.add_space(8.0);
            });

        self.janela_confirmar(ui);
        self.janela_tudo(ui);
    }

    /// Aplica ou desfaz todos os interruptores da sessão. As listas ficam
    /// de fora, porque algumas não têm volta ou deixam o PC menos seguro.
    fn mudar_tudo(&mut self, aplicar: bool) {
        let sessao = SESSOES[self.sessao];
        let mut falhas = Vec::new();
        for secao in sessao.secoes {
            if !secao.disponivel() {
                continue;
            }
            for linha in secao.linhas {
                // As que pedem confirmação ficam de fora: são as que tiram
                // alguma proteção, e cada uma precisa ser escolhida de propósito.
                if let Controle::Interruptor { confirmar: None, .. }
                | Controle::Funcao { confirmar: None, .. }
                | Controle::Tarefa { confirmar: None, .. } = linha.controle
                {
                    if let Err(e) = linha.aplicar(secao, aplicar) {
                        falhas.push(format!("{} ({e})", linha.nome));
                    }
                }
            }
        }
        self.erro = (!falhas.is_empty()).then(|| format!("Não deu para mudar: {}.", falhas.join("; ")));
        self.verificar();
    }

    fn janela_tudo(&mut self, ui: &mut egui::Ui) {
        let Some(aplicar) = self.tudo else { return };
        let mut fechar = false;
        let mut confirmar = false;
        let resposta = egui::Modal::new(egui::Id::unique("ajustes-tudo"))
            .frame(botoes::quadro_janela())
            .show(ui.ctx(), |ui| {
                ui.set_width(400.0);
                botoes::titulo_janela(ui, if aplicar { "Aplicar tudo" } else { "Desfazer tudo" });
                ui.add_space(6.0);
                ui.label(if aplicar {
                    "Liga todos os interruptores desta sessão, aplicando todas as mudanças de uma vez."
                } else {
                    "Desliga todos os interruptores desta sessão, voltando cada um ao padrão do Windows."
                });
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(
                        "As listas (como o UAC) e as opções que tiram uma proteção não mudam. \
                         Recomendo criar um ponto de restauração antes.",
                    )
                    .size(13.0)
                    .color(tema::TEXTO_FRACO),
                );
                ui.add_space(14.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    confirmar = botoes::principal(ui, if aplicar { "Aplicar tudo" } else { "Desfazer tudo" }, true).clicked();
                    ui.add_space(4.0);
                    fechar = botoes::secundario(ui, "Voltar", true).clicked();
                });
            });
        if resposta.should_close() {
            fechar = true;
        }
        if confirmar {
            self.mudar_tudo(aplicar);
            fechar = true;
        }
        if fechar {
            self.tudo = None;
        }
    }

    /// Linha 1: abas das sessões (quebram de linha se faltar espaço).
    /// Linha 2: aplicar ou desfazer tudo e, à direita, o ponto de restauração.
    fn cabecalho(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            for (n, sessao) in SESSOES.iter().enumerate() {
                if aba_sessao(ui, sessao.titulo, n == self.sessao) && n != self.sessao {
                    self.sessao = n;
                    self.verificar();
                }
            }
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if botoes::principal(ui, "Aplicar tudo", true)
                .on_hover_text("Liga todos os interruptores desta sessão.")
                .clicked()
            {
                self.tudo = Some(true);
            }
            ui.add_space(4.0);
            if botoes::secundario(ui, "Desfazer tudo", true)
                .on_hover_text("Volta todos os interruptores desta sessão ao padrão do Windows.")
                .clicked()
            {
                self.tudo = Some(false);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let situacao = self.restauracao.situacao();
                let criando = situacao == Some(Ponto::Criando);
                if botoes::secundario(ui, "Criar ponto de restauração", !criando)
                    .on_hover_text("Cria um ponto para voltar o Windows como está agora, se algo der errado.")
                    .clicked()
                {
                    self.restauracao.criar(ui.ctx());
                }
                ui.add_space(6.0);
                match situacao {
                    Some(Ponto::Criando) => {
                        ui.spinner();
                        ui.weak("Criando...");
                    }
                    Some(Ponto::Criado) => {
                        ui.colored_label(tema::VERDE, "✓ Criado");
                    }
                    Some(Ponto::JaRecente) => {
                        ui.colored_label(tema::VERDE, "✓ Já existe")
                            .on_hover_text("O Windows só cria um por dia, e já há um de menos de 24 horas.");
                    }
                    Some(Ponto::Desligado) => {
                        ui.colored_label(tema::AMARELO, "Proteção desligada")
                            .on_hover_text("Ligue em Configurações > Sistema > Sobre > Proteção do sistema.");
                    }
                    Some(Ponto::Falhou) => {
                        ui.colored_label(tema::VERMELHO, "Não deu certo");
                    }
                    None => {}
                }
            });
        });
    }

    /// Pílulas com o nome de cada seção; clicar rola até ela.
    fn atalhos(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for (n, secao) in SESSOES[self.sessao].secoes.iter().enumerate() {
                let texto = ui.painter().layout_no_wrap(
                    secao.titulo.to_uppercase(),
                    egui::FontId::new(12.0, tema::fonte_titulo()),
                    tema::TEXTO,
                );
                let tamanho = texto.size() + vec2(20.0, 10.0);
                let (area, resposta) = ui.allocate_exact_size(tamanho, Sense::click());
                let fundo = if resposta.hovered() { tema::destaque() } else { tema::FUNDO_LATERAL };
                ui.painter().rect(area, tamanho.y / 2.0, fundo, Stroke::new(1.5, tema::destaque()), egui::StrokeKind::Inside);
                ui.painter().galley(area.center() - texto.size() / 2.0, texto, tema::TEXTO);
                if resposta.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    self.ir_para = Some(n);
                }
            }
        });
    }

    fn linha(&mut self, ui: &mut egui::Ui, s: usize, l: usize, lugar: Lugar) {
        let secao = &SESSOES[self.sessao].secoes[s];
        let linha = &secao.linhas[l];
        let estado = self.estados.get(linha.id).copied();
        let mut acao = None;
        let mut abrir_fechar = false;

        egui::Frame::new()
            .fill(tema::PAINEL)
            .stroke(Stroke::new(2.0, tema::CONTORNO))
            .corner_radius(6.0)
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let largura_texto = (ui.available_width() - LARGURA_CONTROLE).max(160.0);
                    ui.allocate_ui_with_layout(
                        vec2(largura_texto, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_max_width(largura_texto);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(egui::RichText::new(linha.nome).color(tema::TEXTO).strong());
                            ui.label(egui::RichText::new(linha.descricao).size(12.5).color(tema::TEXTO_FRACO));
                            if let Some(aviso) = linha.aviso {
                                ui.label(egui::RichText::new(format!("⚠ {aviso}")).size(12.0).color(tema::AMARELO));
                            }
                        },
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(aberta) = lugar.pai {
                            abrir_fechar = seta(ui, aberta).clicked();
                            ui.add_space(8.0);
                        }
                        if lugar.travada {
                            ui.disable();
                        }
                        match (&linha.controle, estado) {
                            (Controle::Lista { opcoes, sem_volta, .. }, Some(Estado::Lista(atual))) => {
                                let travada = *sem_volta == Some(atual);
                                let mut escolha = atual;
                                ui.add_enabled_ui(!travada, |ui| {
                                    egui::ComboBox::from_id_salt(("lista", linha.id))
                                        .width(220.0)
                                        .selected_text(opcoes[atual].nome)
                                        .show_ui(ui, |ui| {
                                            for (n, opcao) in opcoes.iter().enumerate() {
                                                ui.selectable_value(&mut escolha, n, opcao.nome);
                                            }
                                        });
                                });
                                if escolha != atual {
                                    acao = Some(Acao::Escolher(escolha));
                                }
                            }
                            (Controle::Servico { padrao, .. }, Some(Estado::Lista(atual))) => {
                                let nome = |n: usize| {
                                    let base = otimizacao::INICIOS[n];
                                    if n as u32 + 2 == *padrao { format!("{base} (padrão)") } else { base.to_owned() }
                                };
                                let mut escolha = atual;
                                egui::ComboBox::from_id_salt(("lista", linha.id))
                                    .width(220.0)
                                    .selected_text(nome(atual))
                                    .show_ui(ui, |ui| {
                                        for n in 0..otimizacao::INICIOS.len() {
                                            ui.selectable_value(&mut escolha, n, nome(n));
                                        }
                                    });
                                if escolha != atual {
                                    acao = Some(Acao::Escolher(escolha));
                                }
                            }
                            (Controle::Servico { .. } | Controle::Tarefa { .. }, Some(Estado::Nenhum)) => {
                                ui.label(egui::RichText::new("Não existe neste PC").color(tema::TEXTO_FRACO));
                            }
                            (Controle::Indice { opcoes, .. }, Some(Estado::Lista(atual))) => {
                                let mut escolha = atual;
                                egui::ComboBox::from_id_salt(("lista", linha.id))
                                    .width(220.0)
                                    .selected_text(opcoes[atual])
                                    .show_ui(ui, |ui| {
                                        for (n, nome) in opcoes.iter().enumerate() {
                                            ui.selectable_value(&mut escolha, n, *nome);
                                        }
                                    });
                                if escolha != atual {
                                    acao = Some(Acao::Escolher(escolha));
                                }
                            }
                            (Controle::Escolha { .. }, Some(Estado::Lista(atual))) => {
                                let nomes = self.nomes.get(linha.id).map(Vec::as_slice).unwrap_or_default();
                                let mut escolha = atual;
                                egui::ComboBox::from_id_salt(("lista", linha.id))
                                    .width(220.0)
                                    .selected_text(nomes.get(atual).map_or("", String::as_str))
                                    .show_ui(ui, |ui| {
                                        for (n, nome) in nomes.iter().enumerate() {
                                            ui.selectable_value(&mut escolha, n, nome);
                                        }
                                    });
                                if escolha != atual {
                                    acao = Some(Acao::Escolher(escolha));
                                }
                            }
                            (Controle::Tempo { unidade, .. }, Some(Estado::Numero(numero))) => {
                                if let Some(novo) = setas(ui, numero, *unidade) {
                                    acao = Some(Acao::Numero(novo));
                                }
                            }
                            (Controle::Abrir { texto, endereco }, _) => {
                                if botoes::secundario(ui, texto, true)
                                    .on_hover_text("Abre a página no app Configurações do Windows.")
                                    .clicked()
                                {
                                    abrir_configuracoes(endereco);
                                }
                            }
                            (_, Some(Estado::Interruptor(aplicado))) => {
                                let clique = interruptor(ui, aplicado);
                                let clique = if lugar.travada {
                                    clique.on_disabled_hover_text(if lugar.cadeado {
                                        "Ligue a opção de cima para mudar esta."
                                    } else {
                                        "Volte a opção de cima ao padrão para usar esta."
                                    })
                                } else {
                                    clique
                                };
                                if clique.clicked() {
                                    acao = Some(Acao::Interruptor(!aplicado));
                                }
                                ui.add_space(6.0);
                                ui.label(
                                    egui::RichText::new(if aplicado { "APLICADO" } else { "PADRÃO" })
                                        .font(egui::FontId::new(13.0, tema::fonte_titulo()))
                                        .color(if aplicado { tema::VERDE } else { tema::TEXTO_FRACO }),
                                )
                                .on_hover_text(if aplicado {
                                    "A mudança está feita. Desligue para voltar ao padrão do Windows."
                                } else {
                                    "Como o Windows vem de fábrica. Ligue para aplicar a mudança."
                                });
                            }
                            _ => {}
                        }
                    });
                });
            });

        if abrir_fechar && !self.fechadas.remove(linha.id) {
            self.fechadas.insert(linha.id);
        }
        if let Some(acao) = acao {
            // Algumas mudanças pedem confirmação antes.
            let texto = match (&linha.controle, acao) {
                (Controle::Interruptor { confirmar: Some(t), .. }, Acao::Interruptor(true)) => Some(*t),
                (Controle::Funcao { confirmar: Some(t), .. }, Acao::Interruptor(true)) => Some(*t),
                (Controle::Tarefa { confirmar: Some(t), .. }, Acao::Interruptor(true)) => Some(*t),
                (Controle::Lista { opcoes, .. }, Acao::Escolher(n)) => opcoes[n].confirmar,
                _ => None,
            };
            match texto {
                Some(texto) => self.pedido = Some(Pedido { secao: s, linha: l, acao, texto }),
                None => self.executar(s, l, acao),
            }
        }
    }

    fn executar(&mut self, s: usize, l: usize, acao: Acao) {
        let secao = &SESSOES[self.sessao].secoes[s];
        let linha = &secao.linhas[l];
        let resultado = match acao {
            Acao::Interruptor(aplicar) => linha.aplicar(secao, aplicar),
            Acao::Escolher(n) => linha.escolher(n),
            Acao::Numero(n) => linha.gravar_numero(n),
        };
        self.erro = resultado.err().map(|e| {
            let dica = if e.kind() == std::io::ErrorKind::PermissionDenied {
                " Abra o app como administrador."
            } else {
                ""
            };
            format!("Não deu para mudar \"{}\": {e}.{dica}", linha.nome)
        });
        self.verificar();
    }

    fn janela_confirmar(&mut self, ui: &mut egui::Ui) {
        let Some(pedido) = &self.pedido else { return };
        let (s, l, acao, texto) = (pedido.secao, pedido.linha, pedido.acao, pedido.texto);
        let nome = SESSOES[self.sessao].secoes[s].linhas[l].nome;
        let mut fechar = false;
        let mut confirmar = false;
        let resposta = egui::Modal::new(egui::Id::unique("confirmar-ajuste"))
            .frame(botoes::quadro_janela())
            .show(ui.ctx(), |ui| {
                ui.set_width(380.0);
                botoes::titulo_janela(ui, "Atenção");
                ui.add_space(6.0);
                ui.label(egui::RichText::new(nome).strong());
                ui.add_space(4.0);
                ui.label(texto);
                ui.add_space(14.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    confirmar = botoes::secundario(ui, "Sim, mudar", true).clicked();
                    ui.add_space(4.0);
                    fechar = botoes::principal(ui, "Cancelar", true).clicked();
                });
            });
        if resposta.should_close() {
            fechar = true;
        }
        if confirmar {
            self.pedido = None;
            self.executar(s, l, acao);
        } else if fechar {
            self.pedido = None;
        }
    }
}

/// Aba de uma sessão, no estilo das faixas.
fn aba_sessao(ui: &mut egui::Ui, titulo: &str, selecionada: bool) -> bool {
    let texto = ui.painter().layout_no_wrap(
        titulo.to_uppercase(),
        egui::FontId::new(15.0, tema::fonte_titulo()),
        tema::TEXTO,
    );
    let tamanho = texto.size() + vec2(28.0, 14.0);
    let (area, resposta) = ui.allocate_exact_size(tamanho, Sense::click());
    let fundo = if selecionada {
        tema::destaque()
    } else if resposta.hovered() {
        Color32::from_rgb(0x2A, 0x2D, 0x35)
    } else {
        tema::FUNDO_LATERAL
    };
    ui.painter().rect(area, 4.0, fundo, Stroke::new(2.0, tema::CONTORNO), egui::StrokeKind::Inside);
    cartoes::texto_com_sombra(ui.painter(), area.center() - texto.size() / 2.0, texto);
    resposta.clicked()
}

/// Abre uma página do app Configurações ("ms-settings:...").
fn abrir_configuracoes(endereco: &str) {
    // O Explorer sabe abrir esses endereços.
    let _ = std::process::Command::new("explorer.exe").arg(endereco).spawn();
}

/// Setinha que abre e fecha as linhas de dentro.
pub fn seta(ui: &mut egui::Ui, aberta: bool) -> egui::Response {
    let (area, resposta) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
    let resposta = resposta
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(if aberta { "Esconder as opções de dentro" } else { "Mostrar as opções de dentro" });
    let cor = if resposta.hovered() { tema::destaque_claro() } else { tema::TEXTO };
    let c = area.center();
    let (y_ponta, y_base) = if aberta { (-3.5, 3.5) } else { (3.5, -3.5) };
    let traco = Stroke::new(2.5, cor);
    ui.painter().line_segment([c + vec2(-6.0, y_base), c + vec2(0.0, y_ponta)], traco);
    ui.painter().line_segment([c + vec2(0.0, y_ponta), c + vec2(6.0, y_base)], traco);
    resposta
}

/// Interruptor no estilo do app: pílula com bolinha e contorno grosso.
pub fn interruptor(ui: &mut egui::Ui, ligado: bool) -> egui::Response {
    let (area, resposta) = ui.allocate_exact_size(vec2(48.0, 26.0), Sense::click());
    let resposta = resposta.on_hover_cursor(egui::CursorIcon::PointingHand);
    resposta.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, ligado, ""));
    let animacao = ui.ctx().animate_bool_responsive(resposta.id, ligado);
    let pintor = ui.painter();
    let raio = area.height() / 2.0;
    let fundo = if ligado { tema::destaque() } else { tema::CINZA_BOTAO };
    pintor.rect(area, raio, fundo, Stroke::new(2.0, tema::CONTORNO), egui::StrokeKind::Inside);
    let x = egui::lerp((area.left() + raio)..=(area.right() - raio), animacao);
    let bolinha = if resposta.hovered() { Color32::WHITE } else { tema::TEXTO };
    pintor.circle(pos2(x, area.center().y), raio - 5.0, bolinha, Stroke::new(2.0, tema::CONTORNO));
    resposta
}

/// Número com uma seta de cada lado. Devolve o novo valor quando uma seta é
/// clicada. Desenhado da direita para a esquerda.
fn setas(ui: &mut egui::Ui, numero: u32, unidade: Unidade) -> Option<u32> {
    let passos = match unidade {
        Unidade::Minutos => PASSOS_MINUTOS,
        Unidade::Milissegundos => PASSOS_MS,
        Unidade::Porcentagem => PASSOS_PORCENTAGEM,
    };
    let mais = passos.iter().copied().find(|&p| p > numero);
    let menos = passos.iter().rev().copied().find(|&p| p < numero);
    let mut novo = None;
    if ui.add_enabled(mais.is_some(), egui::Button::new("▶").min_size(vec2(28.0, 28.0))).clicked() {
        novo = mais;
    }
    let texto = match numero {
        m if unidade == Unidade::Milissegundos => format!("{m} ms"),
        m if unidade == Unidade::Porcentagem => format!("{m}%"),
        0 => "Nunca".to_owned(),
        m if m % 60 == 0 => format!("{} h", m / 60),
        m if m > 60 => format!("{} h {} min", m / 60, m % 60),
        m => format!("{m} min"),
    };
    ui.add_sized(
        vec2(96.0, 28.0),
        egui::Label::new(egui::RichText::new(texto).font(egui::FontId::new(14.0, tema::fonte_titulo())).color(tema::TEXTO)),
    );
    if ui.add_enabled(menos.is_some(), egui::Button::new("◀").min_size(vec2(28.0, 28.0))).clicked() {
        novo = menos;
    }
    novo
}
