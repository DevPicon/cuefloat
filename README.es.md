# CueFloat

[English](README.md) · **Español** · [Português do Brasil](README.pt-BR.md)

Teleprompter local para macOS, escrito en Rust. Lee tus notas cerca de la cámara mientras presentas.

![Prueba de pantalla completa en Google Meet. El guion de CueFloat aparece en el Mac del presentador. La vista previa de Meet y el teléfono del invitado muestran el escritorio sin el guion.](docs/images/cuefloat-hero-es.webp)

## Instalar con Homebrew en un Mac con Apple Silicon

```sh
brew install --cask devpicon/tools/cuefloat
```

Como alternativa, [descarga el ZIP](https://github.com/DevPicon/cuefloat/releases/download/v0.1.0/CueFloat-0.1.0-macOS-arm64.zip), descomprímelo y mueve **CueFloat.app** a Aplicaciones.

[Release y SHA-256](https://github.com/DevPicon/cuefloat/releases/tag/v0.1.0) · [Guía de uso](docs/guide-es.md)

Abre **CueFloat.app** desde Aplicaciones. Haz clic en el área de texto y pega el guion con ⌘V. Para copiar, selecciona texto en el editor y pulsa ⌘C. El guion vive en memoria durante la sesión.

Al pegar con ⌘V una selección que contiene una tabla HTML, CueFloat convierte la selección a Markdown editable, incluidos los párrafos que rodean la tabla.

Al escribir o pegar Markdown, el editor conserva el original. **Vista previa** muestra el guion en pausa con títulos, énfasis, listas, enlaces, código y tablas Markdown con encabezados, columnas alineadas y ajuste de texto por celda. Usa la rueda o el trackpad para revisarlo. **Editar** vuelve al original y **Texto plano** permite leer las marcas literalmente. Al vaciar el editor se restablece la detección automática.

**CueFloat → Acerca de CueFloat** muestra la versión, los créditos de DevPicon y el enlace al sitio del proyecto.

Arrastra la barra de título para colocar el lector cerca de la cámara. Ajusta su tamaño desde la esquina inferior derecha. El chevrón superior derecho contrae el guion a una línea y, al pulsarlo otra vez, restaura el tamaño anterior. La lectura sigue avanzando si estaba en marcha y conserva su posición si estaba pausada.

Los controles están centrados abajo y pasan a la franja superior en modo de una línea. **▶ Reproducir** inicia o reanuda la lectura, **⏸ Pausar** conserva el punto actual y **■ Detener** vuelve al principio. Para modificar el guion, pausa o detén la lectura y pulsa **Editar** en la ventana expandida.

El engranaje inferior izquierdo abre los ajustes rápidos de velocidad, tamaño del texto y opacidad del fondo (0–100 %). También puedes cambiarlos en **CueFloat → Ajustes…** (⌘,), junto con el idioma, la apariencia y la protección al compartir. La ventana nativa de Ajustes sigue la apariencia de macOS por defecto. Puedes elegir Claro u Oscuro para Ajustes y la barra de título del lector. CueFloat recuerda el idioma elegido para la próxima sesión.

Por defecto, volver a abrir CueFloat trae al frente la sesión existente. Para trabajar con guiones en procesos separados, activa **Permitir varias instancias** en Ajustes y abre otra copia con `open -n dist/CueFloat.app`. Al desactivar el ajuste, las sesiones abiertas conservan sus guiones.

## Guía de uso

[Español](docs/guide-es.md) · [English](docs/guide-en.md) · [Português do Brasil](docs/guide-pt-BR.md)

## Compartir con un solo monitor

Al abrir CueFloat por primera vez, la protección del guion está activa y el editor está listo para pegar texto. Puedes desactivarla o reactivarla en **CueFloat → Ajustes…** (⌘,). Desactivar la protección tiene efecto inmediato. Para reactivarla, confirma **Reiniciar y activar**. CueFloat vuelve a abrir tu guion en el mismo punto de lectura y recuerda la elección. La tabla recoge los resultados por aplicación.

| Aplicación | Resultado o prueba pendiente |
| --- | --- |
| Meet | Pantalla completa en macOS 26.5.2 con la protección activa (11 dic 2026). En la captura del participante se ven TextEdit y el escritorio compartido. No aparecen el guion ni los controles de CueFloat. Al compartir solo TextEdit, el teléfono mostró la ventana con ORBIT-24, sin el guion ni los controles. La pestaña sigue pendiente. |
| Class | Pantalla completa en el mismo ensayo: el presentador reportó guion oculto con protección. |
| OBS | Reproducir una grabación de la ventana objetivo y otra de la pantalla. |
| Teams | Revisar desde otro participante la ventana compartida y la pantalla completa. |
| Riverside | Comprobar en la grabación de pantalla cada fuente ofrecida por el navegador. |

[Ver la comparación entre presentador y participante en Google Meet](docs/google-meet.md).

En cada prueba, superponer el lector a la fuente, reproducir un guion identificable, cambiar el fondo y revisar tanto el texto como los controles.

## Desarrollo

La guía [Compilar CueFloat desde el código fuente](docs/build-from-source.md) explica cómo preparar un Mac con Apple Silicon, ejecutar las pruebas, generar y abrir el paquete local y reproducir un guion.

La interfaz de ventana, edición y renderizado usa eframe/egui en `src/main.rs`. El módulo `src/playback.rs` calcula el avance a partir del tiempo transcurrido, la velocidad y los límites del texto. Se prueba sin abrir una ventana. El empaquetado de macOS está en `macos/`.

## Licencia y marcas

Copyright © 2026 Armando Picón (@devpicon). CueFloat se ofrece bajo [AGPL-3.0](LICENSE) y mediante una licencia comercial por acuerdo escrito con [DevPicon](https://picon.dev/) para distribución propietaria. Consulta las [condiciones de licencia y atribución](NOTICE.md).

Los forks distribuidos deben usar nombre e icono propios y mostrar **Based on CueFloat by devpicon** en su ventana About. Consulta la [política de marcas](TRADEMARKS.md) y los [avisos de terceros](THIRD_PARTY_NOTICES.md).
