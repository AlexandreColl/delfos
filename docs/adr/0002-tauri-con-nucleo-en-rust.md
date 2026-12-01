# 0002 · Tauri 2 con el núcleo en Rust y la interfaz web

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

Al dejar de exigir una aplicación nativa ([0001](0001-app-nativa-con-dotnet-y-avalonia.md)) quedaban dos caminos con
Rust: Tauri (núcleo en Rust, interfaz en HTML dentro de la WebView del sistema) o Rust puro con una librería de
interfaz propia (egui, Iced, Slint, gpui). Las dos comparten lo importante: leer el repositorio y calcular los
carriles en Rust. Cambia cómo se pinta. El requisito visual es explícito: que se vea tan limpio como GitKraken.

## Decisión

- **Tauri 2** (la rama estable; la 3 está en alfa) con WebView2 en Windows.
- **El núcleo es un crate aparte**, `delfos-core`, que no depende de Tauri. La app (`src-tauri`) solo expone comandos.
- **La interfaz en Svelte 5 + TypeScript**, con el grafo en canvas ([0007](0007-svelte-y-canvas.md)).
- El instalador de Windows es NSIS y descarga WebView2 si falta.

## Alternativas descartadas

- **egui.** La más eficiente (un binario, poca memoria, sin IPC) y la más fácil para dibujar a medida, pero el texto
  se ve más blando en Windows a tamaños pequeños, tiene "cara de herramienta" y pulirla cuesta mucho más que con CSS.
- **Iced, Slint, gpui.** Iced aún cambia de API entre versiones; Slint tiene una licencia a revisar (GPL, sin
  regalías o comercial); gpui es potente pero apenas tiene documentación y su API es inestable.
- **Electron.** Trae su propio Chromium: instalador y memoria mucho mayores, que es justo lo que se quería evitar.
- **.NET + Avalonia.** Ver [0001](0001-app-nativa-con-dotnet-y-avalonia.md).

## Consecuencias

- **A favor.**
  - Texto nítido (DirectWrite), etiquetas, temas claro y oscuro y transiciones con unas líneas de CSS.
  - Iterar la interfaz con recarga en caliente.
  - El trabajo pesado va en Rust: 50.000 commits en ~0,7 s, al ritmo de `git log`.
  - Instalador NSIS de 2,5 MB (v0.1.0), porque usa la WebView del sistema en vez de traer un navegador.
  - El núcleo desacoplado permite cambiar de interfaz (por ejemplo, a egui) sin reescribir la lógica.
- **En contra.**
  - Más memoria que una interfaz en Rust puro: WebView2 arranca varios procesos.
  - Hay un puente entre Rust y la WebView; se mitiga paginando las filas ([0006](0006-ventanas-de-filas.md)).
  - Dos lenguajes y dos toolchains (Cargo y pnpm).
  - En Windows LTSC WebView2 puede faltar; el instalador lo descarga, pero necesita conexión.

## Cuándo revisarla

Si la memoria de la WebView fuera un problema real en los equipos de uso, o si el puente IPC apareciera como cuello de
botella en las medidas (más que leer el repositorio), se haría una interfaz en egui sobre el mismo `delfos-core`.
