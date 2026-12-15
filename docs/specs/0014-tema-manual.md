# 0014 · Tema manual

- **Estado:** Implementada (*Unreleased*)
- **Fecha:** 2026-12-14

## Problema

Delfos sigue siempre el tema claro u oscuro de Windows. Quien tiene Windows en claro y prefiere leer el grafo en oscuro
(o al revés) no tiene forma de cambiarlo sin cambiar todo el sistema.

## Criterios de aceptación

- **CA-1.** Mientras no se elija otro, Delfos debe seguir el tema del sistema, como hasta ahora, también si Windows
  cambia de tema con la app abierta.
- **CA-2.** En la barra de arriba, también sin repositorio abierto, debe haber un botón que abre un menú con «Como el
  sistema», «Claro» y «Oscuro», con el elegido marcado. Desde la [spec 0015](0015-idiomas.md) es el botón de ajustes
  (⚙), que agrupa el tema y el idioma; antes era un botón de tema cuyo icono decía cuál estaba elegido.
- **CA-3.** Elegir «Claro» u «Oscuro» debe cambiar al momento toda la ventana a ese tema, sea cual sea el del sistema:
  la barra de título, la lista y el grafo, los paneles, el diff y los menús. Elegir «Como el sistema» vuelve a
  seguirlo.
- **CA-4.** La elección debe recordarse al cerrar Delfos y aplicarse desde el arranque. Vale para todas las ventanas
  abiertas: su contenido cambia a la vez, y su barra de título al recibir el foco.
- **CA-5.** Si lo guardado no es un tema conocido, Delfos debe seguir el del sistema.
- **CA-6.** El menú debe usarse con el teclado como el de repositorios recientes: el botón se alcanza con Tab y lo
  abre con Intro, Espacio o la flecha abajo; las flechas se mueven por las entradas, Intro elige y Escape lo cierra y
  devuelve el foco al botón. Un lector de pantalla anuncia las entradas como opciones y cuál está marcada.

## Fuera de alcance

- Más temas o colores a elegir: claro y oscuro son los dos que ya hay.
- Un atajo de teclado para cambiar de tema.
- Una ventana de preferencias: con un solo ajuste, el botón en la barra basta.

## Decisiones

- **Sin ADR**: es una mejora de la interfaz que no cambia la forma de la aplicación ni añade comandos.
- **El tema se aplica a la ventana** con la API de ventanas de Tauri (`setTheme`), que necesita el permiso
  `core:window:allow-set-theme`. En Windows, Tauri pasa ese tema a la WebView2, cuyo `prefers-color-scheme` cambia con
  él: el CSS de los dos temas sirve tal cual, sin repetir los colores, y la barra de título va a juego. «Como el
  sistema» quita el tema de la ventana (`setTheme(null)`). Tauri guarda ese tema en el perfil de WebView2, que
  comparten todas las ventanas de Delfos: por eso el contenido de las otras cambia a la vez.
- **Se guarda en el `localStorage`** (`delfos.theme`: `system`, `light` o `dark`; otra cosa, o nada, es el del
  sistema), como los anchos y los recientes. Cada ventana lo vuelve a leer al recibir el foco.
- **El botón va a la izquierda de Recargar**, con los otros botones de la ventana, y el menú es el de los recientes
  (`ContextMenu.svelte`), con las entradas marcables.
- **El grafo se vuelve a pintar al cambiar de tema.** El canvas toma el color de fondo del CSS al pintarse, y hasta
  ahora no se repintaba si Windows cambiaba de tema con la app abierta: el borde de los nodos se quedaba con el fondo
  anterior hasta mover la lista.

## Diseño

`theme.ts` (hoy `settings.ts`, [spec 0015](0015-idiomas.md)) tiene las funciones puras: leer lo guardado y las
entradas del menú con la elegida marcada. `App.svelte` pinta el botón con su menú, guarda la elección y la aplica a la
ventana. `GraphView.svelte` se repinta cuando cambia `prefers-color-scheme`. No hay comandos nuevos ni cambios en el
núcleo.

## Entregado en

- [AlexandreColl/delfos#26](https://github.com/AlexandreColl/delfos/pull/26): esta spec.
- [AlexandreColl/delfos#27](https://github.com/AlexandreColl/delfos/pull/27): `theme.ts` con sus tests, el botón con su
  menú, el tema de la ventana y el repintado del grafo.

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | A mano: sin elegir nada, cambiar el tema de Windows con la app abierta |
| CA-2 | Vitest, `settings.test.ts`: *lists the theme and the language in the settings menu, marking the chosen ones*. A mano: sin repositorio |
| CA-3 | A mano: con Windows en claro, elegir «Oscuro», y al revés; revisar la barra de título, el grafo, el detalle, el diff y los menús |
| CA-4 | A mano: reiniciar la app con «Oscuro» elegido y Windows en claro; con dos ventanas, cambiarlo en una y pasar a la otra |
| CA-5 | Vitest, `settings.test.ts`: *reads the stored theme and falls back to the system one* |
| CA-6 | A mano |
