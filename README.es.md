# CueFloat

[English](README.md) · **Español** · [Português (Brasil)](README.pt-BR.md)

[![Licencia: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-blue)](LICENSE)
[![Release](https://img.shields.io/github/v/release/DevPicon/cuefloat)](https://github.com/DevPicon/cuefloat/releases)
![Plataforma: macOS Apple Silicon](https://img.shields.io/badge/platform-macOS%20%C2%B7%20Apple%20Silicon-lightgrey)

CueFloat es un teleprompter flotante para macOS escrito en Rust. Lee tus notas cerca de la cámara mientras presentas.

![Prueba en Google Meet a pantalla completa. Las notas de CueFloat aparecen en el Mac del presentador. La vista previa de Meet y el teléfono del invitado muestran el escritorio compartido sin las notas.](docs/images/cuefloat-hero-es.webp)

- **Probado en Google Meet, Microsoft Teams, OBS y Riverside.** Con la protección activada, el lector quedó fuera de lo que cada app compartió o grabó. En Google Meet con Chrome, el participante vio el escritorio sin el lector cuando se compartió la pantalla completa y solo la ventana de TextEdit cuando se compartió esa ventana. Queda pendiente probar el modo de compartir una pestaña en Meet.
- **Local y privado.** Sin acceso a la red, sin telemetría y sin cuenta. Tu guion vive en memoria durante la sesión.
- **Entiende Markdown.** Títulos, énfasis, listas, enlaces, código y tablas. Las tablas HTML pegadas desde el portapapeles se convierten a Markdown.
- **Disponible en inglés, español y portugués de Brasil.**

## Instalación

Requiere un Mac con Apple Silicon. Probado en macOS 26.5.2.

```sh
brew install --cask devpicon/tools/cuefloat
```

También puedes [descargar el ZIP para Apple Silicon](https://github.com/DevPicon/cuefloat/releases/download/v0.1.0/CueFloat-0.1.0-macOS-arm64.zip), descomprimirlo y mover **CueFloat.app** a Aplicaciones.

CueFloat 0.1.0 está firmado con un certificado Developer ID Application y notarizado por Apple. Homebrew instala la misma app que contiene el ZIP. La [release incluye la suma SHA-256](https://github.com/DevPicon/cuefloat/releases/tag/v0.1.0).

## Uso

Pega tu guion con **⌘V**, arrastra el lector junto a la cámara y pulsa **▶ Reproducir**. La velocidad, el tamaño del texto y la opacidad del fondo están en el engranaje. **CueFloat → Ajustes…** (**⌘,**) añade el idioma, la apariencia, la protección al compartir y las instancias múltiples.

La [guía de uso](docs/guide-es.md) explica cada control, el modo de una línea, la edición y la vista previa de Markdown.

## Cómo funciona la protección al compartir

Con **Proteger el guion al compartir** activado (el valor por defecto), CueFloat envía `ViewportCommand::ContentProtected(true)` de egui. En macOS esto asigna `.none` al `NSWindow.sharingType` de la ventana, lo que le pide al servidor de ventanas que la deje fuera de capturas y grabaciones de pantalla.

- **Desactivarla** tiene efecto inmediato.
- **Volver a activarla** reinicia la app en un proceso nuevo y protegido (`src/restart.rs`). El guion, la posición de lectura y el estado de reproducción pasan al nuevo proceso por un socket Unix. Si el nuevo proceso no arranca, la sesión original sigue abierta.
- **Depende de la app que captura.** Las apps que respetan la exclusión del sistema ocultan el lector. Otras podrían no hacerlo, así que comprueba tu configuración antes de presentar.

### Compatibilidad

| App | Modo | Resultado | Notas |
| --- | --- | --- | --- |
| Google Meet (Chrome) | Pantalla completa | ✅ Oculto | macOS 26.5.2, 11 dic 2026. [Presentador vs. participante](docs/guide-es.md#presentar-en-google-meet) |
| Google Meet (Chrome) | Una ventana | ✅ Oculto | Misma prueba, compartiendo solo TextEdit |
| Google Meet (Chrome) | Pestaña | ⏳ Pendiente | |
| Class | Pantalla completa | ✅ Reportado oculto | Reportado por un presentador, sin capturas |
| OBS 32.1.2 | Captura de ventana o pantalla | ✅ Oculto | Confirmado el 11 dic 2026 |
| Microsoft Teams | Ventana o pantalla completa | ✅ Oculto | Confirmado el 11 dic 2026 |
| Riverside | Grabación de pantalla del navegador | ✅ Oculto | Confirmado el 11 dic 2026 |

Para probar una app, ejecuta CueFloat con `--test-content-protection` (consulta [Desarrollo](#desarrollo)), comparte la pantalla y revisa el resultado en un segundo dispositivo. Los resultados de las apps pendientes son bienvenidos como [issues](https://github.com/DevPicon/cuefloat/issues). Indica la versión de la app, el modo de compartir y tu versión de macOS.

## Desarrollo

### Requisitos

- Mac con Apple Silicon. Los Mac con Intel no se han probado.
- Rust estable y Cargo.
- Herramientas de línea de comandos de Xcode (`xcode-select --install`). `build.rs` compila con `clang` los fuentes Objective-C de `macos/` y enlaza AppKit.

### Compilar, ejecutar y probar

```sh
cargo run --locked      # ejecutar desde Terminal mientras iteras
cargo test --locked     # pruebas unitarias, sin abrir ventanas
./macos/package.sh      # build release → dist/CueFloat.app, con firma ad hoc
open dist/CueFloat.app
```

Las compilaciones locales de `macos/package.sh` usan una firma ad hoc para uso local. Las versiones oficiales se firman con Developer ID y se notarizan con Apple en un paso de distribución aparte.

La [guía de compilación](docs/build-from-source.es.md) detalla paso a paso cómo comprobar los requisitos y qué salida esperar.

### Probar la protección a mano

```sh
cargo run --locked -- --test-content-protection
```

Arranca con la protección activa y un guion reconocible (`LUNA-47 · CueFloat` repetido). Comparte la pantalla y confirma que el marcador nunca llega al otro lado.

`macos/tests/resize_drag.swift` comprueba, mediante la API de Accesibilidad, el redimensionado desde la esquina inferior derecha. Da permiso de Accesibilidad a tu terminal, abre una ventana nueva y expandida, y ejecuta:

```sh
swift macos/tests/resize_drag.swift <pid>
```

### Mapa del proyecto

| Ruta | Responsabilidad |
| --- | --- |
| `src/main.rs` | Estado de la app (`Prompter`), ventana eframe/egui, editor, lector y controles |
| `src/playback.rs` | Posición de desplazamiento según tiempo, velocidad y límites del texto. Con pruebas unitarias. |
| `src/reader_layout.rs` | Maquetación del texto del lector |
| `src/markdown.rs` | Parseo de Markdown (pulldown-cmark) y fuentes de la vista previa |
| `src/outline.rs` | Estilos de lectura para guiones de diapositivas pegados como texto plano |
| `src/html_paste.rs` · `macos/html_paste.m` | Convierte tablas HTML pegadas a Markdown (htmd) |
| `src/restart.rs` | Reinicio que reactiva la protección y traspasa la sesión |
| `src/instances.rs` · `macos/instances.m` | Bloqueo de instancia única y enfoque, más las instancias múltiples opcionales |
| `src/preferences.rs` | Preferencias guardadas con `defaults` |
| `src/settings_menu.rs` · `macos/settings_menu.m` · `macos/settings_window.m` | Menú de la app, ventana Acerca de y ventana nativa de Ajustes |
| `src/resize_grip.rs` · `macos/resize_grip.m` | Control nativo de redimensionado en la esquina inferior derecha |
| `src/language.rs` | Textos de la interfaz en inglés, español y portugués de Brasil |
| `macos/package.sh` · `macos/Info.plist` | Paquete de la app, icono, avisos legales y firma ad hoc |

### Preferencias

Los ajustes viven en el dominio de `defaults` `dev.picon.kuromaku`. El bundle ID conserva el nombre en clave original del proyecto. Para consultarlos o restablecerlos:

```sh
defaults read dev.picon.kuromaku
defaults delete dev.picon.kuromaku
```

## Contribuir

Los reportes de errores, resultados de compatibilidad con apps de videollamada o grabación, correcciones de traducción y sugerencias son bienvenidos como [issues](https://github.com/DevPicon/cuefloat/issues/new/choose).

Por la doble licencia de CueFloat (AGPL-3.0 y comercial), por ahora las contribuciones se reciben solo mediante issues. Los pull requests externos se cierran sin revisar el código. Describe el cambio propuesto en un issue. [Guía de contribución](CONTRIBUTING.es.md).

Si CueFloat te resulta útil, puedes [apoyar su desarrollo](https://picon.dev/es/support/) con un aporte voluntario.

## Licencia y marcas

Copyright © 2026 Armando Picón ([@devpicon](https://picon.dev/)). CueFloat se ofrece bajo [AGPL-3.0](LICENSE). Para distribución propietaria, contacta a [DevPicon](https://picon.dev/) y solicita una licencia comercial por escrito. Consulta las [condiciones de licencia y atribución](NOTICE.md).

Los forks distribuidos deben usar nombre e icono propios y mostrar **Based on CueFloat by devpicon** en su ventana About. [Política de marcas](TRADEMARKS.md) · [Avisos de terceros](THIRD_PARTY_NOTICES.md)
