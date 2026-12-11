# Compilar CueFloat desde el código fuente

[English](build-from-source.md) · **Español** · [Português (Brasil)](build-from-source.pt-BR.md)

Estos pasos generan una copia local de CueFloat para un Mac con Apple Silicon. Necesitas Terminal, una sesión gráfica de macOS y acceso a internet para la primera descarga de dependencias.

## Preparar el Mac

1. Ejecuta `uname -m` en Terminal. En una sesión nativa de Apple Silicon debe mostrar `arm64`.
2. Comprueba que `xcrun --find clang` devuelve una ruta. Si faltan las herramientas de desarrollo, ejecuta `xcode-select --install`, completa la instalación y vuelve a comprobarlo.
3. Instala Rust estable con Cargo siguiendo las [instrucciones oficiales de Rust](https://www.rust-lang.org/tools/install). Si acabas de instalarlo, abre una Terminal nueva. Comprueba que `rustc -vV` muestra `host: aarch64-apple-darwin` y que `cargo --version` responde.

## Obtener el código

Clona el repositorio o usa la etiqueta de una release:

```sh
git clone --branch v0.1.0 --depth 1 https://github.com/DevPicon/cuefloat.git
cd cuefloat
```

Si descargaste un archivo de código fuente, descomprímelo y abre Terminal en la carpeta que contiene `Cargo.toml`, `Cargo.lock` y `macos/`.

## Probar, empaquetar y abrir

Ejecuta estos comandos en orden. Continúa con el siguiente cuando el anterior termine correctamente.

```sh
cargo test --locked
./macos/package.sh
file dist/CueFloat.app/Contents/MacOS/cuefloat
codesign --verify --strict dist/CueFloat.app
open dist/CueFloat.app
```

Las pruebas deben terminar con `test result: ok`. El script compila en modo release usando las versiones de `Cargo.lock`, incorpora el icono y los avisos legales y aplica una firma ad hoc para uso local. Las versiones oficiales se firman con Developer ID y se notarizan con Apple en un paso de distribución aparte. `file` debe indicar `Mach-O 64-bit executable arm64`. La verificación de firma termina sin salida cuando tiene éxito. Para desarrollar, `cargo run --locked` también permite iniciar la aplicación desde Terminal.

Si CueFloat ya está abierto, su comportamiento predeterminado es enfocar la instancia existente. Para probar el paquete recién compilado, guarda primero cualquier guion que quieras conservar, sal de la otra instancia y abre el paquete desde la ruta anterior.

## Reproducir el primer guion

1. Haz clic en el editor y escribe o pega un guion con suficientes líneas para superar la altura de la ventana. Puedes numerarlas para reconocer el avance.
2. Pulsa **▶**. Verás que el texto se desplaza y aparecen líneas posteriores.
3. Pulsa **⏸**. Comprueba que la misma línea permanece en su sitio. Pulsa **▶** para continuar o **■** para volver al principio.
