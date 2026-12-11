# Compilar o CueFloat a partir do código-fonte

[English](build-from-source.md) · [Español](build-from-source.es.md) · **Português (Brasil)**

Estes passos geram uma cópia local do CueFloat para um Mac com Apple Silicon. Você precisa do Terminal, de uma sessão gráfica do macOS e de acesso à internet para o primeiro download das dependências.

## Preparar o Mac

1. Execute `uname -m` no Terminal. Uma sessão nativa de Apple Silicon mostra `arm64`.
2. Verifique se `xcrun --find clang` retorna um caminho. Se as ferramentas de desenvolvimento estiverem faltando, execute `xcode-select --install`, conclua a instalação e verifique de novo.
3. Instale o Rust estável com o Cargo seguindo as [instruções oficiais do Rust](https://www.rust-lang.org/tools/install). Se acabou de instalar, abra um novo Terminal. Verifique se `rustc -vV` mostra `host: aarch64-apple-darwin` e se `cargo --version` responde.

## Obter o código

Clone o repositório ou use a tag de uma release:

```sh
git clone --branch v0.1.0 --depth 1 https://github.com/DevPicon/cuefloat.git
cd cuefloat
```

Se você baixou um arquivo de código-fonte, descompacte-o e abra o Terminal na pasta que contém `Cargo.toml`, `Cargo.lock` e `macos/`.

## Testar, empacotar e abrir

Execute estes comandos em ordem. Continue apenas quando o anterior terminar com sucesso.

```sh
cargo test --locked
./macos/package.sh
file dist/CueFloat.app/Contents/MacOS/cuefloat
codesign --verify --strict dist/CueFloat.app
open dist/CueFloat.app
```

Os testes terminam com `test result: ok`. O script compila em modo release com as versões fixadas no `Cargo.lock`, inclui o ícone e os avisos legais e aplica uma assinatura ad hoc para uso local. As versões oficiais são assinadas com Developer ID e notarizadas pela Apple em uma etapa separada de distribuição. O `file` indica `Mach-O 64-bit executable arm64`. A verificação da assinatura não imprime nada quando tem sucesso. Durante o desenvolvimento, `cargo run --locked` inicia o app direto pelo Terminal.

Por padrão, abrir o CueFloat de novo traz para frente a instância que já está aberta. Para testar o pacote recém-compilado, salve qualquer roteiro que queira manter, encerre a outra instância e abra o pacote pelo caminho acima.

## Reproduzir o primeiro roteiro

1. Clique no editor e digite ou cole um roteiro com linhas suficientes para ultrapassar a altura da janela. Numerar as linhas ajuda a acompanhar a rolagem.
2. Pressione **▶**. O texto rola e as linhas seguintes aparecem.
3. Pressione **⏸**. A mesma linha continua no lugar. Pressione **▶** para continuar ou **■** para voltar ao início.
