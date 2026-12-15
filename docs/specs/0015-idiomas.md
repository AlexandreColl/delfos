# 0015 · Idiomas de la interfaz

- **Estado:** Implementada (*Unreleased*)
- **Fecha:** 2026-12-15
- **ADR:** [0015](../adr/0015-errores-como-datos.md)

## Problema

Delfos solo habla castellano. Quien tiene Windows en catalán o en inglés, o prefiere otro idioma, lee la interfaz en
un idioma que no ha elegido, y los errores del núcleo también llegan escritos en castellano.

## Criterios de aceptación

- **CA-1.** La interfaz debe estar en catalán, castellano e inglés: todos los textos de la barra, el menú lateral, los
  menús, la lista, el panel de detalle, el diff, los avisos y los errores, también los tooltips y los nombres que lee
  un lector de pantalla. El atributo `lang` del documento dice el idioma que se ve.
- **CA-2.** Mientras no se elija otro, Delfos debe usar el idioma de Windows si es catalán, castellano o inglés, y el
  inglés si es cualquier otro.
- **CA-3.** En la barra de arriba, también sin repositorio abierto, debe haber un botón de ajustes (⚙) en lugar del de
  tema. Abre un menú con dos grupos, cada uno con el elegido marcado: «Tema» («Como el sistema», «Claro», «Oscuro») e
  «Idioma» («Como el sistema», «Català», «Castellano», «English»). Los nombres de los idiomas se escriben siempre en
  su propio idioma.
- **CA-4.** Elegir un idioma debe cambiar al momento toda la ventana, sin volver a leer el repositorio ni perder lo
  que se ve: el commit seleccionado, la búsqueda y el diff abierto siguen ahí.
- **CA-5.** Las fechas y los números deben seguir el idioma elegido: las relativas («fa 3 dies», «hace 3 días»,
  «3 days ago»), las del panel de detalle y los separadores de miles.
- **CA-6.** Los errores del núcleo deben salir en el idioma elegido. El detalle técnico que añaden git o gitoxide sale
  tal cual, como lo escriben ellos (en inglés).
- **CA-7.** La elección debe recordarse al cerrar Delfos y valer para todas las ventanas abiertas: las otras la toman
  al recibir el foco.
- **CA-8.** Si lo guardado no es un idioma conocido, Delfos debe usar el del sistema.
- **CA-9.** El menú de ajustes se usa con el teclado como el de repositorios recientes, y un lector de pantalla
  anuncia cada grupo con su nombre.

## Fuera de alcance

- La documentación: el README sigue en castellano e inglés, y `docs/` en castellano.
- El instalador, que sigue en inglés.
- Otros idiomas. Añadir uno es añadir su diccionario, pero no se traduce a ninguno más.
- Los mensajes de git y gitoxide, que no tienen traducción en Delfos.

## Decisiones

- **El botón de tema pasa a ser el de ajustes**, con el tema y el idioma en el mismo menú: con dos ajustes, un botón
  para cada uno llenaría la barra. Cambia el CA-2 de la [spec 0014](0014-tema-manual.md).
- **Sin biblioteca de traducciones.** Cada idioma es un diccionario en TypeScript con la misma forma, así que el
  compilador avisa si a uno le falta un texto. Los textos con datos o con plural son funciones (`commits(n)`). Para
  unos 200 textos y tres idiomas, una biblioteca o un formato de mensajes añadiría más de lo que ahorra.
- **El idioma del sistema** es el de la WebView2 (`navigator.language`), que sigue el de Windows. No hace falta ningún
  plugin.
- **Los errores del núcleo pasan a ser datos**: un código y sus datos, que la UI escribe en el idioma elegido
  ([ADR 0015](../adr/0015-errores-como-datos.md)).
- **Se guarda en el `localStorage`** (`delfos.lang`: `system`, `ca`, `es` o `en`), como el tema, y cada ventana lo
  vuelve a leer al recibir el foco.
- **Los tests de la UI siguen en castellano**: se fija el idioma antes de cada test, y los tests nuevos comprueban los
  otros dos donde cambia algo más que el diccionario (fechas, números, plurales y errores).

## Diseño

- **UI.** `i18n.svelte.ts` guarda el idioma elegido y el que se ve, y da el diccionario actual (`m()`); cada idioma
  está en `messages/ca.ts`, `es.ts` y `en.ts`. Los componentes y las funciones que escriben textos (`format.ts`,
  `contextmenu.ts`, `detail.ts`…) toman de ahí los textos y los formatos de fecha y de número. El menú de ajustes usa
  `ContextMenu.svelte`, que gana grupos con nombre.
- **Núcleo y comandos.** Los errores (`Error`, `SwitchError` y los de los comandos) se serializan como
  `{ code, detail }`. `api.ts` los tipa y `errorText()` los escribe en el idioma actual.

## Entregado en

- [AlexandreColl/delfos#28](https://github.com/AlexandreColl/delfos/pull/28): esta spec y la ADR 0015.
- [AlexandreColl/delfos#29](https://github.com/AlexandreColl/delfos/pull/29): los errores del núcleo como datos, el
  diccionario de cada idioma, el menú de ajustes y las fechas y números por idioma.

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | TypeScript: los tres diccionarios tienen la misma forma. A mano: recorrer la app en cada idioma |
| CA-2 | Vitest, `i18n.test.ts`: *uses the system language when it is Catalan, Spanish or English, and English otherwise* |
| CA-3 | Vitest, `settings.test.ts`: *lists the theme and the language in the settings menu, marking the chosen ones*. A mano: el botón sin repositorio |
| CA-4 | A mano: con un commit seleccionado, una búsqueda y un diff abierto, cambiar de idioma |
| CA-5 | Vitest, `format.test.ts`: *writes relative dates and numbers in the chosen language* |
| CA-6 | Rust: los tests comparan las variantes de error. Vitest, `i18n.test.ts`: *writes core errors in the chosen language* |
| CA-7 | A mano: reiniciar la app con un idioma elegido; con dos ventanas, cambiarlo en una y pasar a la otra |
| CA-8 | Vitest, `i18n.test.ts`: *reads the stored language and falls back to the system one* |
| CA-9 | A mano |
