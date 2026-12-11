# CueFloat

[English](README.md) · [Español](README.es.md) · **Português (Brasil)**

[![Licença: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-blue)](LICENSE)
[![Release](https://img.shields.io/github/v/release/DevPicon/cuefloat)](https://github.com/DevPicon/cuefloat/releases)
![Plataforma: macOS Apple Silicon](https://img.shields.io/badge/platform-macOS%20%C2%B7%20Apple%20Silicon-lightgrey)

CueFloat é um teleprompter flutuante para macOS escrito em Rust. Leia suas notas perto da câmera durante a apresentação.

![Teste no Google Meet em tela inteira. As notas do CueFloat aparecem no Mac do apresentador. A prévia do Meet e o celular do convidado mostram a mesa compartilhada sem as notas.](docs/images/cuefloat-hero-pt-BR.webp)

- **Testado no Google Meet, Microsoft Teams, OBS e Riverside.** Com a proteção ativada, o leitor ficou fora do que cada app compartilhou ou gravou. No Google Meet com o Chrome, o participante viu a área de trabalho sem o leitor quando a tela inteira foi compartilhada e apenas a janela do TextEdit quando essa janela foi compartilhada. O compartilhamento de uma aba no Meet ainda precisa ser testado.
- **Local e privado.** Sem acesso à rede, sem telemetria e sem conta. Seu roteiro fica na memória durante a sessão.
- **Entende Markdown.** Títulos, ênfase, listas, links, código e tabelas. Tabelas HTML coladas da área de transferência viram Markdown.
- **Disponível em inglês, espanhol e português do Brasil.**

## Instalação

Requer um Mac com Apple Silicon. Testado no macOS 26.5.2.

```sh
brew install --cask devpicon/tools/cuefloat
```

Você também pode [baixar o ZIP para Apple Silicon](https://github.com/DevPicon/cuefloat/releases/download/v0.1.0/CueFloat-0.1.0-macOS-arm64.zip), descompactá-lo e mover o **CueFloat.app** para Aplicativos.

O CueFloat 0.1.0 foi assinado com um certificado Developer ID Application e notarizado pela Apple. O Homebrew instala o mesmo app que vem no ZIP. A [página da versão inclui a soma SHA-256](https://github.com/DevPicon/cuefloat/releases/tag/v0.1.0).

## Uso

Cole seu roteiro com **⌘V**, arraste o leitor para perto da câmera e pressione **▶ Reproduzir**. Velocidade, tamanho do texto e opacidade do fundo ficam na engrenagem. **CueFloat → Ajustes…** (**⌘,**) acrescenta idioma, aparência, proteção ao compartilhar e múltiplas instâncias.

O [guia de uso](docs/guide-pt-BR.md) explica cada controle, o modo de uma linha, a edição e a prévia de Markdown.

## Como funciona a proteção ao compartilhar

Com **Proteger o roteiro ao compartilhar** ativado (o padrão), o CueFloat envia `ViewportCommand::ContentProtected(true)` do egui. No macOS isso define o `NSWindow.sharingType` da janela como `.none`, o que pede ao servidor de janelas para deixá-la fora de capturas e gravações de tela.

- **Desativar** tem efeito imediato.
- **Reativar** reinicia o app em um processo novo e protegido (`src/restart.rs`). O roteiro, a posição de leitura e o estado da reprodução passam para o novo processo por um socket Unix. Se o novo processo não iniciar, a sessão original continua aberta.
- **Depende do app que captura.** Apps que respeitam a exclusão do sistema ocultam o leitor. Outros podem não fazer isso, então confira sua configuração antes de apresentar.

### Compatibilidade

| App | Modo | Resultado | Notas |
| --- | --- | --- | --- |
| Google Meet (Chrome) | Tela inteira | ✅ Oculto | macOS 26.5.2, 11 dez 2026. [Apresentador vs. participante](docs/guide-pt-BR.md#apresente-no-google-meet) |
| Google Meet (Chrome) | Uma janela | ✅ Oculto | Mesmo teste, compartilhando só o TextEdit |
| Google Meet (Chrome) | Aba | ⏳ Pendente | |
| Class | Tela inteira | ✅ Relatado oculto | Relatado por um apresentador, sem capturas |
| OBS 32.1.2 | Captura de janela ou tela | ✅ Oculto | Confirmado em 11 dez 2026 |
| Microsoft Teams | Janela ou tela inteira | ✅ Oculto | Confirmado em 11 dez 2026 |
| Riverside | Gravação de tela do navegador | ✅ Oculto | Confirmado em 11 dez 2026 |

Para testar um app, execute o CueFloat com `--test-content-protection` (veja [Desenvolvimento](#desenvolvimento)), compartilhe a tela e confira o resultado em um segundo dispositivo. Resultados dos apps pendentes são bem-vindos como [issues](https://github.com/DevPicon/cuefloat/issues). Informe a versão do app, o modo de compartilhamento e sua versão do macOS.

## Desenvolvimento

### Requisitos

- Mac com Apple Silicon. Macs com Intel não foram testados.
- Rust estável e Cargo.
- Ferramentas de linha de comando do Xcode (`xcode-select --install`). O `build.rs` compila com `clang` os fontes Objective-C de `macos/` e vincula o AppKit.

### Compilar, executar e testar

```sh
cargo run --locked      # executar pelo Terminal enquanto você itera
cargo test --locked     # testes unitários, sem abrir janelas
./macos/package.sh      # build release → dist/CueFloat.app, com assinatura ad hoc
open dist/CueFloat.app
```

As compilações locais de `macos/package.sh` usam uma assinatura ad hoc para uso local. As versões oficiais são assinadas com Developer ID e notarizadas pela Apple em uma etapa separada de distribuição.

O [guia de compilação](docs/build-from-source.pt-BR.md) detalha passo a passo como verificar os requisitos e qual saída esperar.

### Testar a proteção manualmente

```sh
cargo run --locked -- --test-content-protection
```

Inicia com a proteção ativa e um roteiro reconhecível (`LUNA-47 · CueFloat` repetido). Compartilhe a tela e confirme que o marcador nunca chega ao outro lado.

`macos/tests/resize_drag.swift` verifica, pela API de Acessibilidade, o redimensionamento pelo canto inferior direito. Dê permissão de Acessibilidade ao seu terminal, abra uma janela nova e expandida e execute:

```sh
swift macos/tests/resize_drag.swift <pid>
```

### Mapa do projeto

| Caminho | Responsabilidade |
| --- | --- |
| `src/main.rs` | Estado do app (`Prompter`), janela eframe/egui, editor, leitor e controles |
| `src/playback.rs` | Posição de rolagem a partir do tempo, da velocidade e dos limites do texto. Com testes unitários. |
| `src/reader_layout.rs` | Layout do texto do leitor |
| `src/markdown.rs` | Parsing de Markdown (pulldown-cmark) e fontes da prévia |
| `src/outline.rs` | Estilos de leitura para roteiros de slides colados como texto simples |
| `src/html_paste.rs` · `macos/html_paste.m` | Converte tabelas HTML coladas em Markdown (htmd) |
| `src/restart.rs` | Reinício que reativa a proteção e transfere a sessão |
| `src/instances.rs` · `macos/instances.m` | Trava de instância única e foco, além das múltiplas instâncias opcionais |
| `src/preferences.rs` | Preferências salvas com `defaults` |
| `src/settings_menu.rs` · `macos/settings_menu.m` · `macos/settings_window.m` | Menu do app, janela Sobre e janela nativa de Ajustes |
| `src/resize_grip.rs` · `macos/resize_grip.m` | Controle nativo de redimensionamento no canto inferior direito |
| `src/language.rs` | Textos da interface em inglês, espanhol e português do Brasil |
| `macos/package.sh` · `macos/Info.plist` | Pacote do app, ícone, avisos legais e assinatura ad hoc |

### Preferências

Os ajustes ficam no domínio de `defaults` `dev.picon.kuromaku`. O bundle ID mantém o codinome original do projeto. Para consultá-los ou redefini-los:

```sh
defaults read dev.picon.kuromaku
defaults delete dev.picon.kuromaku
```

## Contribuir

Relatos de bugs, resultados de compatibilidade com apps de videochamada ou gravação, correções de tradução e sugestões são bem-vindos como [issues](https://github.com/DevPicon/cuefloat/issues/new/choose).

Como o CueFloat tem licença dupla (AGPL-3.0 e comercial), por enquanto as contribuições são recebidas apenas por issues. Pull requests externos são fechados sem revisão do código. Descreva a mudança proposta em uma issue. [Guia de contribuição](CONTRIBUTING.pt-BR.md).

Se o CueFloat é útil para você, considere [apoiar o desenvolvimento do projeto](https://picon.dev/pt/support/) com uma contribuição voluntária.

## Licença e marcas

Copyright © 2026 Armando Picón ([@devpicon](https://picon.dev/)). O CueFloat está disponível sob a [AGPL-3.0](LICENSE). Para distribuição proprietária, entre em contato com a [DevPicon](https://picon.dev/) para obter uma licença comercial por escrito. Veja as [condições de licença e atribuição](NOTICE.md).

Forks distribuídos devem usar nome e ícone próprios e mostrar **Based on CueFloat by devpicon** na janela Sobre. [Política de marcas](TRADEMARKS.md) · [Avisos de terceiros](THIRD_PARTY_NOTICES.md)
