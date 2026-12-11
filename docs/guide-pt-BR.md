# Leia seu primeiro roteiro com o CueFloat

[Español](guide-es.md) · [English](guide-en.md)

O CueFloat 0.1.0 é um teleprompter para Macs com Apple Silicon.

## Instalar com Homebrew em um Mac com Apple Silicon

```sh
brew install --cask devpicon/tools/cuefloat
```

Como alternativa, [baixe o ZIP](https://github.com/DevPicon/cuefloat/releases/download/v0.1.0/CueFloat-0.1.0-macOS-arm64.zip), descompacte-o e mova o **CueFloat.app** para Aplicativos.

Abra o **CueFloat.app** em Aplicativos.

Se você tem o código-fonte, execute `cargo test --locked` e depois `./macos/package.sh` na raiz do projeto. Abra o app na pasta `dist/`. O [guia de compilação](build-from-source.pt-BR.md) explica como preparar o Rust e as ferramentas do Xcode.

## Cole o roteiro e comece a ler

1. Clique no editor e cole o roteiro com **⌘V**. Para o primeiro teste, use parágrafos suficientes para ocupar mais de uma tela. Guarde o documento original: o CueFloat mantém o roteiro na memória durante a sessão.
2. Clique em **▶ Reproduzir**, na parte inferior. O texto começa a subir. Clique em **⏸ Pausar** ao chegar a uma frase e em **▶** para continuar do mesmo ponto. **■ Parar** volta ao início.
3. Clique na engrenagem no canto inferior esquerdo. Ajuste **Velocidade (pt/s)** até conseguir terminar cada frase antes que ela saia da janela. Se aumentar o **Tamanho do texto**, confira o ritmo de novo. A **Opacidade do fundo** controla quanto da janela atrás do leitor fica visível.
4. Arraste a barra de título para posicionar o leitor perto da câmera. A seta no canto superior direito recolhe o leitor para uma linha e leva os controles de reprodução para o topo. Clique nela novamente para restaurar o tamanho anterior.

Para corrigir uma frase, pause a leitura e clique em **Editar** com a janela expandida. Use **Prévia** para conferir a formatação antes de ler. Se você colou Markdown e quer ler os símbolos exatamente como estão escritos, selecione **Texto simples**.

## Apresente no Google Meet

Pressione **⌘,** para abrir **CueFloat → Configurações…** e confira se **Proteger o roteiro ao compartilhar** está ativado. Se a proteção estava desativada, **Reiniciar e ativar** mantém o roteiro e a posição de leitura. Em **Idioma**, selecione **Português** para usar a interface em português do Brasil. As imagens abaixo mostram a interface em inglês.

**Tela inteira.** No teste de 11 de dezembro de 2026 com o Chrome no macOS 26.5.2, o apresentador via as notas LUNA-47 sobre a mesa do Mac. O celular do participante mostrou o TextEdit e o site ao fundo, sem as notas nem os controles do leitor. As imagens registram dois momentos do mesmo teste.

| Foto original do Mac do apresentador | Captura de tela do celular do participante |
| --- | --- |
| ![Notas LUNA-47 visíveis sobre a mesa do Mac](images/meet-full-screen-presenter.png) | ![TextEdit e site ao fundo na tela compartilhada recebida pelo celular](images/meet-full-screen-participant.png) |

**Uma janela.** Quando o apresentador compartilhou apenas o TextEdit, o participante viu “Single window test” e **ORBIT-24**. A captura mostra a janela selecionada, sem o roteiro nem os controles.

![TextEdit com ORBIT-24 no celular do participante](images/meet-window-participant.png)

**Outros apps.** O leitor também ficou oculto no Microsoft Teams, no OBS 32.1.2 e no Riverside. Antes de apresentar com outra configuração, compartilhe uma frase de teste e confira em outro dispositivo o que o público recebe.
