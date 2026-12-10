//! Cores e fontes do aplicativo. Para mudar a aparência, comece por aqui.
//! Fonte dos títulos: Lilita One (licença em assets/fontes/OFL.txt).

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use eframe::egui::{self, Color32, FontFamily, FontId, Stroke, TextStyle};

const fn cor(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Fundo da janela, atrás da moldura.
pub const FUNDO_JANELA: Color32 = cor(0x0C0E13);
pub const FUNDO: Color32 = cor(0x17181C);
pub const FUNDO_LATERAL: Color32 = cor(0x111216);
pub const PAINEL: Color32 = cor(0x24262D);
pub const BORDA: Color32 = cor(0x3A3D47);
/// Contorno grosso e escuro das abas e faixas, no estilo de jogo.
pub const CONTORNO: Color32 = cor(0x0B0C0F);
/// Cor de destaque original: o azul.
pub const AZUL: Color32 = cor(0x2F8CFF);
/// Versão clara do azul original, usada no botão principal e no mouse por cima.
const AZUL_CLARO: Color32 = cor(0x4FC3FF);
pub const CINZA_BOTAO: Color32 = cor(0x4A4E5A);
pub const VERDE: Color32 = cor(0x3DDC84);
pub const VERMELHO: Color32 = cor(0xFF4D5E);
/// Etiqueta de risco moderado.
pub const AMARELO: Color32 = cor(0xFFC14D);
pub const TEXTO: Color32 = cor(0xF2F4F8);
pub const TEXTO_FRACO: Color32 = cor(0xA0A6B4);

/// Cor de destaque escolhida em Configurações, guardada como 0xRRGGBB.
static DESTAQUE: AtomicU32 = AtomicU32::new(0x2F8CFF);

/// Cor principal: item selecionado, faixas de título, borda do marcado.
pub fn destaque() -> Color32 {
    cor(DESTAQUE.load(Ordering::Relaxed))
}

/// Versão clara da cor de destaque: botão principal e mouse por cima.
pub fn destaque_claro() -> Color32 {
    let base = destaque();
    if base == AZUL {
        return AZUL_CLARO;
    }
    // Mistura um pouco de branco, como o azul claro faz com o azul.
    clarear(base, 0.3)
}

/// Mistura `fracao` de branco na cor (0 = igual, 1 = branco).
pub fn clarear(cor: Color32, fracao: f32) -> Color32 {
    let c = |v: u8| v + ((255 - v) as f32 * fracao) as u8;
    Color32::from_rgb(c(cor.r()), c(cor.g()), c(cor.b()))
}

/// Quão clara a cor parece ao olho, de 0 (preto) a 1 (branco).
pub fn luminosidade(cor: Color32) -> f32 {
    (0.299 * cor.r() as f32 + 0.587 * cor.g() as f32 + 0.114 * cor.b() as f32) / 255.0
}

/// Se a cor de destaque é clara a ponto de o texto branco sumir sobre ela.
/// Nesse caso, os textos ganham contorno escuro em vez da sombra.
pub fn destaque_e_clara() -> bool {
    luminosidade(destaque()) > 0.6
}

/// Troca a cor de destaque na hora. Não salva; para isso use [`salvar_destaque`].
pub fn definir_destaque(ctx: &egui::Context, nova: Color32) {
    DESTAQUE.store(
        (nova.r() as u32) << 16 | (nova.g() as u32) << 8 | nova.b() as u32,
        Ordering::Relaxed,
    );
    ctx.style_mut_of(egui::Theme::Dark, |estilo| cores_de_destaque(&mut estilo.visuals));
    ctx.request_repaint();
}

/// Arquivo onde a cor fica salva: %APPDATA%\pos-instalacao\cor.txt
fn arquivo_cor() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("pos-instalacao").join("cor.txt"))
}

/// Grava a cor atual. Se não der (pasta sem permissão), só não fica salva.
pub fn salvar_destaque() {
    let Some(arquivo) = arquivo_cor() else { return };
    let c = destaque();
    if let Some(pasta) = arquivo.parent() {
        let _ = std::fs::create_dir_all(pasta);
    }
    let _ = std::fs::write(arquivo, format!("{:02X}{:02X}{:02X}", c.r(), c.g(), c.b()));
}

/// Lê a cor salva. Arquivo ausente ou estragado: fica o azul.
fn carregar_destaque() -> Option<Color32> {
    let texto = std::fs::read_to_string(arquivo_cor()?).ok()?;
    let hex = u32::from_str_radix(texto.trim(), 16).ok()?;
    (hex <= 0xFF_FFFF).then(|| cor(hex))
}

/// Família usada nos títulos.
pub fn fonte_titulo() -> FontFamily {
    FontFamily::Name("titulo".into())
}

pub fn aplicar(ctx: &egui::Context) {
    instalar_fontes(ctx);
    if let Some(salva) = carregar_destaque() {
        DESTAQUE.store(
            (salva.r() as u32) << 16 | (salva.g() as u32) << 8 | salva.b() as u32,
            Ordering::Relaxed,
        );
    }
    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, |estilo| {
        use FontFamily::Proportional;
        estilo.text_styles.insert(TextStyle::Heading, FontId::new(28.0, fonte_titulo()));
        estilo.text_styles.insert(TextStyle::Body, FontId::new(15.0, Proportional));
        estilo.text_styles.insert(TextStyle::Button, FontId::new(15.0, Proportional));
        estilo.text_styles.insert(TextStyle::Small, FontId::new(12.0, Proportional));
        estilo.spacing.item_spacing = egui::vec2(10.0, 8.0);
        estilo.spacing.button_padding = egui::vec2(12.0, 6.0);

        let v = &mut estilo.visuals;
        v.panel_fill = FUNDO;
        v.window_fill = PAINEL;
        v.window_stroke = Stroke::new(1.0, BORDA);
        v.extreme_bg_color = FUNDO_LATERAL;
        v.faint_bg_color = PAINEL;
        v.weak_text_color = Some(TEXTO_FRACO);
        v.error_fg_color = VERMELHO;
        v.selection.stroke = Stroke::new(1.0, TEXTO);

        let w = &mut v.widgets;
        w.noninteractive.bg_stroke = Stroke::new(1.0, BORDA);
        w.noninteractive.fg_stroke = Stroke::new(1.0, TEXTO);
        for (estado, fundo) in [
            (&mut w.inactive, CINZA_BOTAO),
            (&mut w.hovered, cor(0x5A5F6D)),
            (&mut w.open, CINZA_BOTAO),
        ] {
            estado.bg_fill = fundo;
            estado.weak_bg_fill = fundo;
            estado.fg_stroke = Stroke::new(1.5, TEXTO);
        }
        w.active.fg_stroke = Stroke::new(1.5, TEXTO);
        cores_de_destaque(v);
    });
}

/// Partes do estilo padrão do egui que seguem a cor de destaque.
fn cores_de_destaque(v: &mut egui::Visuals) {
    let (base, clara) = (destaque(), destaque_claro());
    v.hyperlink_color = clara;
    v.selection.bg_fill = base;
    v.widgets.active.bg_fill = base;
    v.widgets.active.weak_bg_fill = base;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, base);
}

fn instalar_fontes(ctx: &egui::Context) {
    let mut fontes = egui::FontDefinitions::default();
    fontes.font_data.insert(
        "lilita".into(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fontes/LilitaOne-Regular.ttf"
        ))),
    );
    // Se faltar algum caractere na Lilita, usa a fonte normal.
    let mut titulo = vec!["lilita".to_owned()];
    titulo.extend(fontes.families[&FontFamily::Proportional].iter().cloned());
    fontes.families.insert(fonte_titulo(), titulo);
    ctx.set_fonts(fontes);
}
