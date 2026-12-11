# Tu primer guion con CueFloat

[English](guide-en.md) · [Português do Brasil](guide-pt-BR.md)

CueFloat 0.1.0 es un teleprompter para Mac con Apple Silicon.

## Instalar con Homebrew en un Mac con Apple Silicon

```sh
brew install --cask devpicon/tools/cuefloat
```

Como alternativa, [descarga el ZIP](https://github.com/DevPicon/cuefloat/releases/download/v0.1.0/CueFloat-0.1.0-macOS-arm64.zip), descomprímelo y mueve **CueFloat.app** a Aplicaciones.

Abre **CueFloat.app** desde Aplicaciones.

Si partes del repositorio, sigue la [guía de compilación](build-from-source.es.md) para generar la app.

## Pegar y leer

1. Haz clic en el editor y pega tu guion con **⌘V**. Para una primera prueba, usa varios párrafos que ocupen más de una pantalla. Conserva el original en tu documento: CueFloat mantiene el texto en memoria durante la sesión.
2. Pulsa **▶ Reproducir** en la parte inferior. El texto empieza a subir. Pulsa **⏸ Pausar** al llegar a una frase y **▶** para continuar desde ahí. **■ Detener** vuelve al principio.
3. Abre el engranaje de la esquina inferior izquierda. Ajusta **Velocidad (pt/s)** hasta que puedas terminar cada frase antes de que salga de la ventana. Si aumentas **Tamaño del texto**, vuelve a comprobar el ritmo. **Opacidad del fondo** controla cuánto se ve de la ventana que hay detrás.
4. Arrastra el lector por la barra de título para acercarlo a la cámara. La flecha superior derecha lo reduce a una línea y lleva los controles de reproducción arriba. Púlsala de nuevo para recuperar el tamaño anterior.

Para corregir una frase, pausa la lectura y pulsa **Editar** en la ventana expandida. **Vista previa** permite revisar el formato del guion antes de leer. Si pegaste Markdown y quieres pronunciar las marcas tal como están escritas, elige **Texto plano**.

## Presentar en Google Meet

Abre **CueFloat → Ajustes…** con **⌘,** y comprueba **Proteger el guion al compartir**. Si estaba desactivado, **Reiniciar y activar** conserva el guion y el punto de lectura. En **Idioma** puedes cambiar la interfaz a Español. La foto y las capturas siguientes usan la interfaz inglesa.

**Pantalla completa.** En la prueba del 11 de diciembre de 2026 con Chrome y macOS 26.5.2, el presentador veía LUNA-47 sobre el escritorio. El teléfono recibió TextEdit y la web de fondo sin mostrar las notas ni los controles. Las imágenes corresponden a dos momentos del ensayo.

| Foto original del Mac del presentador | Captura del teléfono participante |
| --- | --- |
| ![El lector muestra las notas LUNA-47 sobre el escritorio](images/meet-full-screen-presenter.png) | ![El teléfono muestra el escritorio compartido con TextEdit y la web](images/meet-full-screen-participant.png) |

**Una ventana.** Al compartir únicamente TextEdit, el participante vio «Single window test» y **ORBIT-24**. La captura muestra la ventana seleccionada, sin el guion ni los controles.

![TextEdit con ORBIT-24 en el teléfono participante](images/meet-window-participant.png)

**Otras apps.** El lector también quedó oculto en Microsoft Teams, OBS 32.1.2 y Riverside. Antes de presentar con otra configuración, comparte una frase de prueba y comprueba desde otro dispositivo qué recibe la audiencia.
