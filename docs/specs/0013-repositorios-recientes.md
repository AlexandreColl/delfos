# 0013 · Título de la ventana y repositorios recientes

- **Estado:** Implementada (*Unreleased*)
- **Fecha:** 2026-12-12

## Problema

Delfos enseña un repositorio por ventana y solo recuerda el último. Para volver a uno que se tenía abierto hace un
rato hay que buscar su carpeta otra vez en el diálogo. Y con dos ventanas abiertas (lanzando Delfos otra vez), las dos
se llaman «Delfos» en la barra de tareas y en Alt+Tab: no se sabe cuál es cuál sin traerlas delante.

## Criterios de aceptación

- **CA-1.** Con un repositorio abierto, el título de la ventana debe ser `<nombre> — Delfos`, con el nombre de su
  carpeta, el mismo de la barra de arriba. Sin repositorio, solo `Delfos`. Si abrir otro falla, el título sigue con el
  que se ve.
- **CA-2.** Cada repositorio que se abre bien (con el diálogo, desde la lista de recientes, desde la línea de comandos,
  al arrancar, al abrir un worktree o al recargar) debe pasar al principio de la lista de recientes, sin repetirse. La
  lista guarda los 10 últimos y se recuerda al cerrar Delfos.
- **CA-3.** Dos rutas que solo se distinguen en mayúsculas, en `/` frente a `\` o en una barra al final son el mismo
  repositorio: sale una vez, con la ruta de la última vez que se abrió.
- **CA-4.** Junto a «Abrir repositorio…» debe haber un botón ▾ que abre la lista, la más reciente arriba: cada entrada
  con el nombre del repositorio y, atenuada, la carpeta donde está. El repositorio abierto no sale. Sin otros recientes,
  el botón está desactivado.
- **CA-5.** Elegir una entrada debe abrir ese repositorio en la misma ventana, como «Abrir repositorio…».
- **CA-6.** Si una entrada ya no se puede abrir (la carpeta se borró o se movió), Delfos debe decir por qué, como con
  cualquier error al abrir, y quitarla de la lista.
- **CA-7.** La lista debe usarse con el teclado como el menú contextual: el botón se alcanza con Tab y la abre con
  Intro, Espacio o la flecha abajo; las flechas se mueven por las entradas, Intro elige y Escape la cierra y devuelve el
  foco al botón.
- **CA-8.** Al arrancar sin ruta en la línea de comandos, Delfos debe abrir el primero de la lista, el último que se
  abrió, como hasta ahora.

## Fuera de alcance

- Pestañas, varios repositorios en la misma ventana: siguen en la Fase 5 del [ROADMAP](../../ROADMAP.md).
- Abrir un reciente en una ventana nueva. Se puede lanzar Delfos otra vez.
- Quitar una entrada a mano, vaciar la lista o fijar favoritos.
- Reconocer como el mismo repositorio una ruta con nombres cortos de Windows (`ALEXAN~1`) y la misma con nombres
  largos: el diálogo y el Explorador dan siempre los largos.
- Una lista de recientes en la pantalla de bienvenida: el botón ▾ está en la barra también sin repositorio abierto.

## Decisiones

- **Sin ADR**: es una mejora de la interfaz que no cambia la forma de la aplicación ni añade comandos.
- **10 entradas**: caben en el menú sin desplazarlo y cubren los repositorios con los que se trabaja a la vez.
- **El repositorio abierto no sale** en la lista, porque elegirlo no haría nada; la lista son los otros.
- **Una entrada que falla se quita** solo cuando se elige desde la lista. Si falla al recargar o al arrancar, se ve el
  error y la entrada se queda, porque puede ser algo pasajero (una unidad de red sin conectar).
- **Se guarda en el `localStorage`** (`delfos.recentRepos`, una lista JSON de rutas), como los anchos. Sustituye a
  `delfos.lastRepo`, que solo se lee si la lista está vacía, para quien venga de v0.4.0. Cada cambio vuelve a leer lo
  guardado antes de escribir, así que con dos ventanas abiertas una no borra lo que añadió la otra.
- **El título lo pone la UI** con la API de ventanas de Tauri, que necesita el permiso `core:window:allow-set-title`.
- **La lista usa el menú contextual** del menú lateral (`ContextMenu.svelte`), con la carpeta atenuada en cada entrada.

## Diseño

`recent.ts` tiene las funciones puras: comparar rutas, añadir una al principio sin repetirla y con el tope, quitarla,
leer lo guardado (lo que no sea una lista de textos se ignora) y las entradas del menú sin el repositorio abierto.
`App.svelte` las usa al abrir un repositorio, pinta el botón ▾ con su menú y pone el título de la ventana. No hay
comandos nuevos ni cambios en el núcleo.

## Entregado en

- [AlexandreColl/delfos#24](https://github.com/AlexandreColl/delfos/pull/24): esta spec.
- [AlexandreColl/delfos#25](https://github.com/AlexandreColl/delfos/pull/25): `recent.ts` con sus tests, el botón ▾
  con la lista y el título de la ventana.

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | A mano: el título en la barra de tareas con un repositorio, al abrir otro y al fallar la apertura |
| CA-2 | Vitest, `recent.test.ts`: *puts the opened repository first without repeating it*, *keeps the 10 latest*. A mano: la lista sigue al reiniciar la app |
| CA-3 | Vitest, `recent.test.ts`: *treats paths that differ in case, slashes or a trailing slash as the same* |
| CA-4 | Vitest, `recent.test.ts`: *lists the other repositories, newest first, with their folder*. A mano: el botón desactivado sin otros recientes |
| CA-5 | A mano: elegir una entrada |
| CA-6 | Vitest, `recent.test.ts`: *removes a repository*. A mano: renombrar la carpeta de un reciente y elegirlo |
| CA-7 | A mano |
| CA-8 | Vitest, `recent.test.ts`: *reads the remembered list and ignores what is not a list of paths*. A mano: al reiniciar la app |
