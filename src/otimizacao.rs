//! Motor das opções da aba Ajustes: cada opção é um interruptor ou uma lista
//! que grava valores no registro do Windows. As listas de opções ficam em
//! arquivos próprios (por exemplo, `privacidade.rs`).

use std::collections::HashMap;

use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_ALL_ACCESS, KEY_READ};

/// Onde fica o valor: na conta do usuário ou no PC inteiro.
#[derive(Clone, Copy)]
pub enum Raiz {
    Usuario,
    Maquina,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dado {
    Numero(u32),
    Texto(&'static str),
    /// O valor não existe (gravar `Ausente` apaga o valor).
    Ausente,
}

/// Um valor do registro com o dado de cada lado do interruptor.
pub struct Par {
    pub raiz: Raiz,
    pub chave: &'static str,
    pub nome: &'static str,
    pub ligado: Dado,
    pub desligado: Dado,
}

/// Um valor do registro com um dado só (usado nas listas).
pub struct Valor {
    pub raiz: Raiz,
    pub chave: &'static str,
    pub nome: &'static str,
    pub dado: Dado,
}

pub struct Opcao {
    pub nome: &'static str,
    pub valores: &'static [Valor],
    /// Pede confirmação antes de escolher esta opção.
    pub confirmar: Option<&'static str>,
}

pub enum Controle {
    /// Na tela, o interruptor ligado quer dizer "mudança aplicada". Na
    /// maioria das opções isso é o recurso do Windows desligado.
    Interruptor {
        pares: &'static [Par],
        /// O que o Windows faz quando o valor não existe.
        ausente_ligado: bool,
        /// A mudança é ligar o recurso, não desligar (ex.: modo de desenvolvedor).
        aplicar_liga: bool,
        /// Pede confirmação antes de aplicar a mudança.
        confirmar: Option<&'static str>,
    },
    Lista {
        opcoes: &'static [Opcao],
        /// Opção mostrada quando nenhuma combina (o padrão do Windows).
        padrao: usize,
        /// Opção sem volta: quando escolhida, a lista fica travada.
        sem_volta: Option<usize>,
    },
    /// Interruptor que liga ou desliga todos os outros da mesma seção.
    Todos,
    /// Botão que abre uma página do app Configurações do Windows
    /// (endereço "ms-settings:..."). Não grava nada.
    Abrir { texto: &'static str, endereco: &'static str },
    /// Interruptor que lê e grava por funções próprias (ex.: hibernação, pelo
    /// `powercfg`). `ler` diz se a mudança está aplicada.
    Funcao {
        ler: fn() -> bool,
        aplicar: fn(bool) -> std::io::Result<()>,
        confirmar: Option<&'static str>,
    },
    /// Lista montada na hora (ex.: os planos de energia do PC).
    Escolha {
        nomes: fn() -> Vec<String>,
        atual: fn() -> Option<usize>,
        escolher: fn(usize) -> std::io::Result<()>,
    },
    /// Número de um ajuste do plano de energia ativo, mudado por setas.
    Tempo { subgrupo: u128, ajuste: u128, unidade: Unidade },
    /// Lista de um ajuste do plano de energia ativo: a posição da opção é o
    /// valor gravado (como no `powercfg`).
    Indice { subgrupo: u128, ajuste: u128, opcoes: &'static [&'static str] },
}

/// Unidade dos números com setas.
#[derive(Clone, Copy, PartialEq)]
pub enum Unidade {
    /// Gravado em segundos; na tela, minutos (0 = nunca).
    Minutos,
    Milissegundos,
    Porcentagem,
}

pub struct Linha {
    pub id: &'static str,
    pub nome: &'static str,
    pub descricao: &'static str,
    /// Aviso sempre visível, em amarelo.
    pub aviso: Option<&'static str>,
    pub controle: Controle,
}

pub struct Secao {
    pub titulo: &'static str,
    pub linhas: &'static [Linha],
    /// Linhas que ficam dentro de outra: (filha, pai). Na tela, a filha
    /// aparece recuada embaixo do pai, que abre e fecha, e fica travada
    /// enquanto a mudança do pai está aplicada.
    pub filhas: &'static [(&'static str, &'static str)],
    /// Se a seção depende de um programa: (está instalado?, aviso quando não está).
    /// Sem ele, a seção aparece apagada e o "Aplicar tudo" pula ela.
    pub requisito: Option<(fn() -> bool, &'static str)>,
    /// Linhas que funcionam como cadeado: as de dentro ficam travadas enquanto
    /// a linha NÃO está aplicada (ao contrário das outras linhas com filhas).
    pub destravam: &'static [&'static str],
}

impl Secao {
    pub fn disponivel(&self) -> bool {
        self.requisito.map_or(true, |(instalado, _)| instalado())
    }

    pub fn pai_de(&self, id: &str) -> Option<&'static str> {
        self.filhas.iter().find(|(filha, _)| *filha == id).map(|(_, pai)| *pai)
    }

    /// Posições, em `linhas`, das filhas de `pai`.
    pub fn filhas_de(&self, pai: &str) -> Vec<usize> {
        (0..self.linhas.len()).filter(|&n| self.pai_de(self.linhas[n].id) == Some(pai)).collect()
    }
}

pub struct Sessao {
    pub titulo: &'static str,
    pub secoes: &'static [Secao],
}

/// Situação lida do registro.
#[derive(Clone, Copy, PartialEq)]
pub enum Estado {
    /// `true`: a mudança está aplicada.
    Interruptor(bool),
    Lista(usize),
    /// Número na unidade da linha.
    Numero(u32),
    /// Linha sem estado, como um botão.
    Nenhum,
}

// ---------- registro ----------

fn raiz(r: Raiz) -> RegKey {
    match r {
        Raiz::Usuario => RegKey::predef(HKEY_CURRENT_USER),
        Raiz::Maquina => RegKey::predef(HKEY_LOCAL_MACHINE),
    }
}

/// Valor como está no registro agora.
#[derive(PartialEq)]
enum Lido {
    Numero(u32),
    Texto(String),
    Ausente,
}

/// Lê o valor. `Ausente` se a chave ou o valor não existem.
fn ler(r: Raiz, chave: &str, nome: &str) -> Lido {
    let Ok(k) = raiz(r).open_subkey_with_flags(chave, KEY_READ) else { return Lido::Ausente };
    if let Ok(n) = k.get_value::<u32, _>(nome) {
        return Lido::Numero(n);
    }
    match k.get_value::<String, _>(nome) {
        Ok(t) => Lido::Texto(t),
        Err(_) => Lido::Ausente,
    }
}

fn mesmo(lido: &Lido, dado: Dado) -> bool {
    match (lido, dado) {
        (Lido::Numero(a), Dado::Numero(b)) => *a == b,
        (Lido::Texto(a), Dado::Texto(b)) => a.eq_ignore_ascii_case(b),
        (Lido::Ausente, Dado::Ausente) => true,
        _ => false,
    }
}

fn gravar(r: Raiz, chave: &str, nome: &str, dado: Dado) -> std::io::Result<()> {
    match dado {
        Dado::Ausente => match raiz(r).open_subkey_with_flags(chave, KEY_ALL_ACCESS) {
            Ok(k) => match k.delete_value(nome) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e),
        },
        Dado::Numero(n) => raiz(r).create_subkey(chave)?.0.set_value(nome, &n),
        Dado::Texto(t) => raiz(r).create_subkey(chave)?.0.set_value(nome, &t.to_owned()),
    }
}

// ---------- estados ----------

impl Linha {
    pub fn ler(&self, secao: &Secao) -> Estado {
        match &self.controle {
            Controle::Interruptor { pares, ausente_ligado, aplicar_liga, .. } => {
                Estado::Interruptor(interruptor_ligado(pares, *ausente_ligado) == *aplicar_liga)
            }
            Controle::Lista { opcoes, padrao, .. } => {
                let escolhida = opcoes.iter().position(|o| {
                    o.valores.iter().all(|v| mesmo(&ler(v.raiz, v.chave, v.nome), v.dado))
                });
                Estado::Lista(escolhida.unwrap_or(*padrao))
            }
            Controle::Abrir { .. } => Estado::Nenhum,
            Controle::Funcao { ler, .. } => Estado::Interruptor(ler()),
            Controle::Escolha { atual, .. } => atual().map_or(Estado::Nenhum, Estado::Lista),
            Controle::Tempo { subgrupo, ajuste, unidade } => crate::energia::ler_ajuste(*subgrupo, *ajuste)
                .map_or(Estado::Nenhum, |v| Estado::Numero(if *unidade == Unidade::Minutos { v / 60 } else { v })),
            Controle::Indice { subgrupo, ajuste, opcoes } => crate::energia::ler_ajuste(*subgrupo, *ajuste)
                .filter(|&v| (v as usize) < opcoes.len())
                .map_or(Estado::Nenhum, |v| Estado::Lista(v as usize)),
            // "Todos" fica aplicado só quando todas as outras estão aplicadas.
            Controle::Todos => Estado::Interruptor(secao.linhas.iter().all(|l| match &l.controle {
                Controle::Interruptor { .. } | Controle::Funcao { .. } => l.ler(secao) == Estado::Interruptor(true),
                _ => true,
            })),
        }
    }

    /// Aplica a mudança (`aplicar`) ou volta ao padrão do Windows.
    /// Em "Todos", faz isso com todos os interruptores da seção.
    pub fn aplicar(&self, secao: &Secao, aplicar: bool) -> std::io::Result<()> {
        match &self.controle {
            Controle::Interruptor { pares, aplicar_liga, .. } => gravar_pares(pares, aplicar == *aplicar_liga),
            Controle::Funcao { aplicar: f, .. } => f(aplicar),
            Controle::Todos => {
                for linha in secao.linhas {
                    if let Controle::Interruptor { .. } | Controle::Funcao { .. } = &linha.controle {
                        linha.aplicar(secao, aplicar)?;
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    pub fn escolher(&self, indice: usize) -> std::io::Result<()> {
        if let Controle::Escolha { escolher, .. } = &self.controle {
            return escolher(indice);
        }
        if let Controle::Indice { subgrupo, ajuste, .. } = &self.controle {
            return crate::energia::gravar_ajuste(*subgrupo, *ajuste, indice as u32);
        }
        if let Controle::Lista { opcoes, .. } = &self.controle {
            if let Some(opcao) = opcoes.get(indice) {
                for v in opcao.valores {
                    gravar(v.raiz, v.chave, v.nome, v.dado)?;
                }
            }
        }
        Ok(())
    }
}

/// Ligado só se nenhum valor está no lado "desligado". Basta um desligado
/// (por exemplo, uma política deixada por outro programa) para o recurso
/// não funcionar, então a linha mostra desligado e ligar grava todos.
fn interruptor_ligado(pares: &[Par], ausente_ligado: bool) -> bool {
    !pares.iter().any(|p| {
        let atual = ler(p.raiz, p.chave, p.nome);
        if mesmo(&atual, p.desligado) {
            true
        } else if mesmo(&atual, p.ligado) {
            false
        } else {
            atual == Lido::Ausente && !ausente_ligado
        }
    })
}

fn gravar_pares(pares: &[Par], ligar: bool) -> std::io::Result<()> {
    for p in pares {
        gravar(p.raiz, p.chave, p.nome, if ligar { p.ligado } else { p.desligado })?;
    }
    Ok(())
}

/// Lê a situação de todas as linhas de uma sessão.
pub fn ler_sessao(sessao: &Sessao) -> HashMap<&'static str, Estado> {
    let mut estados = HashMap::new();
    for secao in sessao.secoes {
        for linha in secao.linhas {
            estados.insert(linha.id, linha.ler(secao));
        }
    }
    estados
}

// ---------- atalhos para escrever as listas ----------

/// Interruptor de um valor numérico.
pub const fn par(raiz: Raiz, chave: &'static str, nome: &'static str, ligado: Dado, desligado: Dado) -> Par {
    Par { raiz, chave, nome, ligado, desligado }
}

pub const fn valor(raiz: Raiz, chave: &'static str, nome: &'static str, dado: Dado) -> Valor {
    Valor { raiz, chave, nome, dado }
}

impl Linha {
    /// Grava um número na unidade da linha.
    pub fn gravar_numero(&self, numero: u32) -> std::io::Result<()> {
        match &self.controle {
            Controle::Tempo { subgrupo, ajuste, unidade } => {
                let valor = if *unidade == Unidade::Minutos { numero * 60 } else { numero };
                crate::energia::gravar_ajuste(*subgrupo, *ajuste, valor)
            }
            _ => Ok(()),
        }
    }
}
