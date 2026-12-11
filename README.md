<div align="center">

<img src="assets/icone/icone-256.png" alt="Assegurava Optimizer" width="180">

# Assegurava Optimizer

**Otimizador para Windows 10 e 11, feito em Rust.**
Ajustes de privacidade, energia e jogos, limpeza, programas de inicialização e
informações do PC, tudo num só lugar e com cara de jogo.

![Windows 10 e 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?logo=windows&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white)
![Licença MIT](https://img.shields.io/badge/licen%C3%A7a-MIT-22C55E)

</div>

---

## ✨ O que ele faz

| Aba | O que tem |
|---|---|
| 🏠 **Início** | Atalhos para tudo e o pacote essencial de programas. |
| 📦 **Programas** | Instala programas pelo `winget` do Windows, em fila: Chrome, Firefox, Brave, Opera GX, WinRAR, 7-Zip, Discord, Steam, Epic Games, Parsec, Windhawk e mais. |
| 🎛️ **Ajustes** | Seis sessões de otimização, com interruptores que valem na hora. |
| 🖥️ **Meu PC** | Processador (cada núcleo e thread), memória (cada pente), placa de vídeo, discos, placa-mãe e rede, com uso ao vivo. |
| 🚀 **Inicialização** | Liga e desliga os programas que abrem com o Windows, do mesmo jeito que o Gerenciador de Tarefas. |
| 🧹 **Limpeza** | Mede e apaga temporários, caches (Windows Update, navegadores, miniaturas e shaders), Lixeira, relatórios de erro e logs. |

### As sessões da aba Ajustes

- **Privacidade e Segurança**: telemetria, anúncios, tela de bloqueio, fala, digitação, pesquisa, permissões dos apps e IA do Windows, do Edge e do Office.
- **Energia**: plano de energia, tela, disco, suspensão, hibernação, USB, processador e limitação de energia.
- **Jogos**: modo de jogo, mouse, prioridade do processador, Xbox, elementos gráficos, NVIDIA, VBS, serviços, tarefas agendadas, efeitos visuais e acessibilidade.
- **Atualização**: política do Windows Update, Otimização de entrega, Microsoft Store e reinícios.
- **Notificações**: avisos do Windows, da tela de bloqueio, do sistema e da segurança.
- **Sons**: som de inicialização, volume durante chamadas, ativação por voz e sons de acessibilidade.

## 🛡️ Feito com cuidado

- **Interruptor ligado = otimização aplicada.** Desligado volta ao padrão do Windows.
- **Ponto de restauração** com um clique, antes de mudar qualquer coisa.
- **"Aplicar tudo" pula o que é arriscado.** Opções que tiram uma proteção (VBS, Integridade da memória e outras) sempre pedem confirmação.
- **Só políticas documentadas.** Os nomes das políticas vêm da documentação da Microsoft e dos modelos de política do próprio Windows (`C:\Windows\PolicyDefinitions`).
- **Limpeza segura.** Só apaga o que está dentro das pastas da lista, pula arquivos em uso, não segue atalhos de pasta e, dos navegadores, só tira o cache (senhas, histórico e favoritos ficam).
- **Inicialização sem apagar nada.** Desligar um programa não remove a entrada dele: religar devolve tudo como estava.

## 📥 Baixar

Baixe o `Assegurava Optimizer.exe` na página de **[Releases](https://github.com/assegurava/asseguravaotimizacao/releases)** e abra.
Ele pede permissão de administrador, porque muitos ajustes valem para o PC inteiro.

> **Dica:** crie um ponto de restauração pelo próprio app antes do primeiro uso.

## 🔧 Compilar

Precisa do [Rust](https://rustup.rs) (versão estável) com o Visual Studio Build Tools e o Windows SDK.

```powershell
git clone https://github.com/assegurava/asseguravaotimizacao.git
cd asseguravaotimizacao
cargo build --release
```

O programa fica em `target\release\pos-instalacao.exe`. Na versão `--release`, o pedido de administrador e o ícone já vão embutidos.

## 🗂️ Organização do código

| Arquivo | Para que serve |
|---|---|
| `src/otimizacao.rs` | Motor dos ajustes: registro, plano de energia, serviços e tarefas agendadas. |
| `src/privacidade.rs`, `energia.rs`, `jogos.rs`, `atualizacao.rs`, `notificacoes.rs`, `sons.rs` | As seis sessões da aba Ajustes. |
| `src/hardware.rs` | Leitura das peças e do desempenho do PC. |
| `src/inicializacao.rs` | Programas de inicialização. |
| `src/limpeza.rs` | Medição e limpeza. |
| `src/dados.rs` | Listas de programas e de itens de limpeza. |
| `src/tela_*.rs`, `telas.rs`, `moldura.rs`, `cartoes.rs` | Interface (egui). |

## 📄 Licença

Código sob a [licença MIT](LICENSE).
Os nomes e logotipos dos programas em `assets/logos` pertencem às respectivas empresas, aparecem só para identificar cada programa e **não** estão sob a licença MIT. Este projeto não tem ligação com essas empresas.

> Use por sua conta e risco: o app muda configurações do Windows. Tudo pode ser desfeito pelo próprio app ou pelo ponto de restauração.

## 💜 Créditos

Criado por [assegurava](https://github.com/assegurava).
Desenvolvido com a ajuda do [Claude](https://claude.com/claude-code), da Anthropic.
