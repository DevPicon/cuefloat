# CueFloat

[English](README.md) · [Español](README.es.md) · **Português do Brasil**

O CueFloat é um teleprompter local para macOS, desenvolvido em Rust. Leia suas notas perto da câmera enquanto faz uma apresentação.

![Teste de compartilhamento da tela inteira no Google Meet. O roteiro do CueFloat aparece no Mac do apresentador. A prévia do Meet e o celular do participante mostram a área de trabalho sem o roteiro.](docs/images/cuefloat-hero-pt-BR.webp)

## Instalar com Homebrew em um Mac com Apple Silicon

```sh
brew install --cask devpicon/tools/cuefloat
```

Como alternativa, [baixe o ZIP](https://github.com/DevPicon/cuefloat/releases/download/v0.1.0/CueFloat-0.1.0-macOS-arm64.zip), descompacte-o e mova o **CueFloat.app** para Aplicativos.

[Versão e SHA-256](https://github.com/DevPicon/cuefloat/releases/tag/v0.1.0) · [Guia de uso](docs/guide-pt-BR.md)

## Leia seu primeiro roteiro

Abra o **CueFloat.app** em Aplicativos. Clique no editor e cole seu roteiro com **⌘V**. Guarde o documento original: o CueFloat mantém o texto na memória durante a sessão. Para copiar o texto de volta, selecione-o e pressione **⌘C**.

Arraste a barra de título para posicionar o leitor perto da câmera. Ajuste o tamanho pelo canto inferior direito. A seta no canto superior direito recolhe o leitor para uma linha e restaura o tamanho anterior, mantendo o ponto de leitura.

- **▶ Reproduzir** inicia ou retoma a rolagem. **⏸ Pausar** mantém a posição. **■ Parar** volta ao início. No modo de uma linha, os controles ficam no topo.
- Use a engrenagem para ajustar velocidade, tamanho do texto e opacidade do fundo. Em **CueFloat → Configurações…** (**⌘,**), você também pode escolher o idioma e a aparência do sistema, clara ou escura. O app lembra o idioma escolhido.
- Para corrigir uma frase, pause ou pare a leitura, expanda a janela e clique em **Editar**. A **Prévia** exibe títulos, ênfases, listas, links, código e tabelas em Markdown. **Texto simples** exibe os símbolos literalmente. Limpar o editor reativa a detecção automática. Ao colar uma seleção HTML com uma tabela, o CueFloat converte a tabela e os parágrafos ao redor em Markdown editável.

Ao abrir o CueFloat novamente, a sessão existente vem para a frente. Para trabalhar com roteiros separados, ative **Permitir várias instâncias** nas configurações e execute `open -n /Applications/CueFloat.app`. Desativar essa opção preserva os roteiros já abertos. **Sobre o CueFloat** mostra a versão e os créditos.

## Compartilhe a tela

**Proteger o roteiro ao compartilhar** vem ativado. Desativar a opção tem efeito imediato. Para reativá-la, confirme **Reiniciar e ativar**. O app mantém o roteiro e o ponto de leitura.

No teste com Google Meet no macOS 26.5.2, com a proteção ativa, o celular do participante mostrou a mesa compartilhada sem o roteiro ou os controles. Ao compartilhar apenas o TextEdit, o participante viu o documento ORBIT-24. O guia reúne a foto original do Mac e as capturas do participante. [Veja o teste no Google Meet](docs/guide-pt-BR.md#apresente-no-google-meet).

O apresentador também relatou que o Class ocultou o roteiro ao compartilhar a tela inteira. O compartilhamento de aba no Meet e os testes no OBS, Teams e Riverside ainda estão pendentes. Antes de apresentar, confira em outro dispositivo o que o público recebe na sua configuração.

## Compile a partir do código-fonte

Em um Mac com Apple Silicon, Rust estável, Cargo e as ferramentas de linha de comando do Xcode, execute na raiz do repositório:

```sh
cargo test --locked
./macos/package.sh
open dist/CueFloat.app
```

A janela e o editor usam eframe/egui em `src/main.rs`. A rolagem está em `src/playback.rs` e o empacotamento para macOS em `macos/`. [Guia completo de compilação (em espanhol)](docs/build-from-source.md).

## Licença e marcas

Copyright © 2026 Armando Picón (@devpicon). O CueFloat está disponível sob a [AGPL-3.0](LICENSE). Para distribuição proprietária, entre em contato com [DevPicon](https://picon.dev/) para obter uma licença comercial por escrito. [Licenciamento e atribuição](NOTICE.md).

Forks distribuídos devem usar nome e ícone próprios e exibir **Based on CueFloat by devpicon** na janela Sobre. [Política de marcas](TRADEMARKS.md) · [Avisos de terceiros](THIRD_PARTY_NOTICES.md).
