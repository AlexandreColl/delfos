# 0006 · Menú contextual del menú lateral

- **Estado:** Implementada (v0.2.0)
- **Fecha:** 2026-12-07, escrita después del código

## Problema

El doble clic hace una sola cosa, y no se ve cuál hasta que se hace. Quien quiere ir al commit de una rama sin cambiar
a ella, copiar su nombre para la terminal o saber qué pasará antes de hacerlo necesita un menú con las opciones de cada
entrada, que diga también qué no se puede hacer en ese momento.

## Criterios de aceptación

- **CA-1.** Un clic derecho, la tecla de menú o Mayús+F10 en una entrada del menú lateral debe abrir su menú
  contextual, y la entrada debe quedar resaltada mientras esté abierto.
- **CA-2.** El menú debe ofrecer, según la entrada:

  | Entrada | Opciones |
  |---|---|
  | Rama local | «Cambiar a esta rama» (o «Abrir el worktree de esta rama»), «Ir al commit», «Copiar nombre» |
  | Rama remota | «Cambiar a la rama local …» o «Crear la rama local … y cambiar a ella», «Ir al commit», «Copiar nombre» (`origin/…`) |
  | Worktree | «Abrir este worktree», «Ir al commit», «Copiar ruta», «Copiar nombre de la rama» |
  | Tag | «Cambiar a este tag (HEAD desacoplado)», «Ir al commit», «Copiar nombre» |

- **CA-3.** Lo que no se puede hacer debe salir desactivado, con un texto que diga por qué cuando hace falta: cambiar
  a la rama actual («Rama actual»), al tag en el que ya está `HEAD` («HEAD está en este tag») o al worktree abierto
  («Worktree abierto»); cualquier cambio mientras otro está en curso; e «Ir al commit» si el commit no está en el
  grafo. Un worktree con `HEAD` desacoplado no tiene «Copiar nombre de la rama».
- **CA-4.** Con el teclado, las flechas deben moverse por las opciones activas, saltando las desactivadas y dando la
  vuelta al llegar a un extremo; Inicio y Fin ir a la primera y la última; Intro elegir y Escape cerrar. Al cerrar, el
  foco vuelve a la entrada.
- **CA-5.** El menú debe abrirse en el puntero (o junto a la entrada, con el teclado), darse la vuelta hacia la
  izquierda o hacia arriba cerca de los bordes y quedarse dentro de una ventana más pequeña que él.
- **CA-6.** Copiar debe poner el texto en el portapapeles y avisar con lo copiado: entero si es corto, solo la primera
  línea si tiene más, y recortado si es largo.

## Fuera de alcance

- Un menú contextual en las filas del grafo o en el panel de detalle.
- Opciones que escriben algo más que cambiar de rama o a un tag (borrar, renombrar, fusionar).

## Decisiones

- **Las opciones se calculan en funciones puras** (`localMenu`, `remoteMenu`, `worktreeMenu`, `tagMenu`) que reciben la
  entrada y si hay un cambio en curso, para probar cada caso sin pintar el menú.
- **La acción principal del menú es la misma que la del doble clic** (`primaryLocal`, `primaryTag`), así que nunca hacen
  cosas distintas.
- **El patrón de menú de WAI-ARIA** (`role="menu"` y `menuitem`), con el foco dentro del menú mientras está abierto.

## Diseño

`contextmenu.ts` construye las opciones, recorre las activas (`nextEnabled`) y coloca el menú dentro de la ventana
(`placeMenu`). `ContextMenu.svelte` lo pinta y lleva el teclado. `Sidebar.svelte` lo abre en cada entrada y ejecuta la
acción elegida: cambiar, saltar al commit o copiar.

## Entregado en

- [AlexandreColl/delfos#7](https://github.com/AlexandreColl/delfos/pull/7). «Cambiar a este tag» llegó después con
  [cambiar a un tag](0007-cambiar-a-un-tag.md), en
  [AlexandreColl/delfos#8](https://github.com/AlexandreColl/delfos/pull/8).

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | A mano: clic derecho, tecla de menú, Mayús+F10 y el resaltado |
| CA-2 | Vitest, `contextmenu.test.ts`: *offers switching, jumping and copying the full name*, *opens the worktree for a branch checked out elsewhere*, *says whether it switches to the local branch or creates it*, *opens it and copies its path and its branch*, *checks out the tag with a detached HEAD, jumps and copies* |
| CA-3 | Vitest, `contextmenu.test.ts`: *cannot switch to the current branch, nor while another switch runs*, *cannot jump when the commit is not in the graph*, *cannot reopen the current one and has no branch to copy when detached*, *cannot check out the tag HEAD is at, nor while another switch runs* |
| CA-4 | Vitest, `contextmenu.test.ts`: *skips disabled entries and wraps around*, *returns -1 when nothing is enabled*. A mano: Inicio, Fin, Intro, Escape y el foco al cerrar |
| CA-5 | Vitest, `contextmenu.test.ts`: *opens at the pointer when it fits*, *flips left and up near the right and bottom edges*, *stays inside a window smaller than the menu would need* |
| CA-6 | Vitest, `format.test.ts`: *shows short single-line texts whole*, *shows only the first line of a message, and says there is more*, *cuts long lines* |
