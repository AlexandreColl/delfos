# 0005 · Redimensionar y ocultar el menú lateral

- **Estado:** Implementada (v0.2.0)
- **Fecha:** 2026-12-07, escrita después del código

## Problema

Con nombres de rama largos el menú lateral se queda corto, y en una pantalla pequeña, o cuando solo interesa el grafo,
sobra. Hace falta poder ensancharlo, estrecharlo y quitarlo de en medio, con el ratón y con el teclado, sin perder lo
que se tenía abierto en él.

## Criterios de aceptación

- **CA-1.** Arrastrar el borde derecho del menú debe cambiar su ancho entre 180 y 560 px, dejando siempre 360 px al
  grafo, también cuando la ventana se estrecha después.
- **CA-2.** Un doble clic en el borde debe volver al ancho por defecto, 260 px.
- **CA-3.** Con el foco en el borde, que es un separador de WAI-ARIA, las flechas deben moverlo 16 px (64 con Mayús),
  Inicio y Fin llevarlo al mínimo y al máximo, e Intro ocultar el menú.
- **CA-4.** El menú debe ocultarse y mostrarse con el botón de la barra de arriba y con **Ctrl+B**.
- **CA-5.** Arrastrar el borde a menos de 120 px debe ocultar el menú, y seguir arrastrando hacia fuera sin soltar debe
  volver a mostrarlo.
- **CA-6.** Al ocultarlo y volver a mostrarlo deben conservarse el filtro y las carpetas abiertas.
- **CA-7.** Delfos debe recordar el ancho y si el menú estaba oculto al volver a abrirse.

## Fuera de alcance

- Poner el menú a la derecha o en una ventana aparte.
- Un ancho distinto para cada repositorio.

## Decisiones

- **El patrón de separador de WAI-ARIA** (`role="separator"` con `aria-valuenow`), para que el borde se pueda usar con
  el teclado y con lector de pantalla. El mismo patrón se usó después en los bordes de las columnas
  ([0012](0012-columnas-redimensionables.md)).
- **Sin ADR**: es una mejora de la interfaz que no cambia la forma de la aplicación.
- **Se guarda en el `localStorage`** de la WebView (`delfos.sidebarWidth` y `delfos.sidebarCollapsed`), como el último
  repositorio.

## Diseño

`layout.ts` tiene los límites (`SIDEBAR`) y las funciones puras del ancho: el máximo según la ventana, el arrastre con
su umbral para ocultar, la lectura de lo guardado y las teclas. `App.svelte` pinta el borde, aplica el ancho y lo
guarda. El menú oculto se deja montado, así que su estado no se pierde.

## Entregado en

- [AlexandreColl/delfos#6](https://github.com/AlexandreColl/delfos/pull/6).

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | Vitest, `layout.test.ts`: *leaves room for the graph and never goes past the absolute limits*, *keeps the width between the minimum and what the window allows*, *follows the pointer within the limits* |
| CA-2 | A mano |
| CA-3 | Vitest, `layout.test.ts`: *moves with the arrows, further with Shift*, *jumps to the limits with Home and End, and ignores other keys*. A mano: Intro |
| CA-4 | A mano |
| CA-5 | Vitest, `layout.test.ts`: *collapses when dragged almost to the edge, and comes back when dragged out again* |
| CA-6 | A mano |
| CA-7 | Vitest, `layout.test.ts`: *reads a remembered width within the limits*, *falls back to the default when there is nothing usable*. A mano: al reiniciar la app |
