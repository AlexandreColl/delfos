# 0013 · Título de la ventana y repositorios recientes

- **Estado:** Implementada (v0.5.0)
- **Fecha:** 2026-12-12

## Problema

Delfos enseña un repositorio por ventana y solo recuerda el último. Para volver a uno que se tenía abierto hace un
rato hay que buscar su carpeta otra vez en el diálogo. Y con dos ventanas abiertas (lanzando Delfos otra vez), las dos
se llaman «Delfos» en la barra de tareas y en Alt+Tab: no se sabe cuál es cuál sin traerlas delante.

## Criterios de aceptación

- **CA-1.** Con un repositorio abierto, el título de la ventana debe ser `<nombre> — Delfos`, con el nombre de su
  carpeta, el mismo de la barra de arriba. Sin repositorio, solo `Delfos`. Desde la [spec 0017](0017-pestanas.md) es
  el de la pestaña elegida, también si no se pudo abrir.
- **CA-2.** Cada repositorio que se abre bien (con el diálogo, desde la lista de recientes, desde la línea de comandos,
  al arrancar, al abrir un worktree o al recargar) debe pasar al principio de la lista de recientes, sin repetirse.
  También al cerrar su pestaña. La lista guarda los 10 últimos y se recuerda al cerrar Delfos.
- **CA-3.** Dos rutas que solo se distinguen en mayúsculas, en `/` frente a `\` o en una barra al final son el mismo
  repositorio: sale una vez, con la ruta de la última vez que se abrió.
- **CA-4.** Una pestaña nueva ([spec 0017](0017-pestanas.md)) debe enseñar la lista debajo de «Abrir repositorio…», la
  más reciente arriba: cada entrada con el nombre del repositorio y, atenuada, la carpeta donde está. También salen los
  que ya están abiertos. Hasta la v0.5.0 era un botón ▾ en la barra, sin el repositorio abierto.
- **CA-5.** Elegir una entrada debe abrir ese repositorio en esa pestaña, como «Abrir repositorio…», o ir a la suya si
  ya está abierto.
- **CA-6.** Si una entrada ya no se puede abrir (la carpeta se borró o se movió), Delfos debe decir por qué, como con
  cualquier error al abrir, y quitarla de la lista.
- **CA-7.** La lista debe usarse con el teclado: a cada entrada se llega con Tab, e Intro o Espacio la eligen.
- **CA-8.** Al arrancar sin ruta en la línea de comandos y sin pestañas recordadas (al venir de la v0.5.0), Delfos debe
  abrir el primero de la lista, el último que se abrió.

## Fuera de alcance

- Pestañas, varios repositorios en la misma ventana. Las añadió la [spec 0017](0017-pestanas.md).
- Abrir un reciente en una ventana nueva.
- Quitar una entrada a mano, vaciar la lista o fijar favoritos.
- Reconocer como el mismo repositorio una ruta con nombres cortos de Windows (`ALEXAN~1`) y la misma con nombres
  largos: el diálogo y el Explorador dan siempre los largos.

## Decisiones

- **Sin ADR**: es una mejora de la interfaz que no cambia la forma de la aplicación ni añade comandos.
- **10 entradas**: caben en el menú sin desplazarlo y cubren los repositorios con los que se trabaja a la vez.
- **Los repositorios abiertos también salen**: elegir uno lleva a su pestaña. Con un repositorio por ventana no salían,
  porque elegir el abierto no habría hecho nada.
- **Una entrada que falla se quita** solo cuando se elige desde la lista. Si falla al recargar o al arrancar, se ve el
  error y la entrada se queda, porque puede ser algo pasajero (una unidad de red sin conectar).
- **Se guarda en el `localStorage`** (`delfos.recentRepos`, una lista JSON de rutas), como los anchos. Sustituye a
  `delfos.lastRepo`, que solo se lee si la lista está vacía, para quien venga de v0.4.0.
- **El título lo pone la UI** con la API de ventanas de Tauri, que necesita el permiso `core:window:allow-set-title`.

## Diseño

`recent.ts` tiene las funciones puras: comparar rutas, añadir una al principio sin repetirla y con el tope, quitarla,
y leer lo guardado (lo que no sea una lista de textos se ignora). `App.svelte` las usa al abrir un repositorio y pone el
título de la ventana, y `RepoView.svelte` pinta la lista en una pestaña vacía. No hay comandos nuevos ni cambios en el
núcleo.

## Entregado en

- [AlexandreColl/delfos#24](https://github.com/AlexandreColl/delfos/pull/24): esta spec.
- [AlexandreColl/delfos#25](https://github.com/AlexandreColl/delfos/pull/25): `recent.ts` con sus tests, el botón ▾
  con la lista y el título de la ventana.

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | A mano: el título en la barra de tareas con un repositorio, al pasar a otra pestaña y al fallar la apertura |
| CA-2 | Vitest, `recent.test.ts`: *puts the opened repository first without repeating it*, *keeps the 10 latest*. A mano: la lista sigue al reiniciar la app |
| CA-3 | Vitest, `recent.test.ts`: *treats paths that differ in case, slashes or a trailing slash as the same* |
| CA-4 | A mano: la lista en una pestaña nueva |
| CA-5 | Vitest, `tabs.test.ts`: *opens a repository in the empty tab*, *goes to the tab that already has the repository*. A mano: elegir una entrada |
| CA-6 | Vitest, `recent.test.ts`: *removes a repository*. A mano: renombrar la carpeta de un reciente y elegirlo |
| CA-7 | A mano |
| CA-8 | Vitest, `recent.test.ts`: *reads the remembered list and ignores what is not a list of paths*; `tabs.test.ts`: *opens the last repository when there are no remembered tabs* |
