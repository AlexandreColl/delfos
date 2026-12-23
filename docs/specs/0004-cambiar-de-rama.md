# 0004 · Cambiar de rama

- **Estado:** Implementada (v0.1.0)
- **Fecha:** 2026-12-07, escrita después del código
- **ADR:** [0011](../adr/0011-cambiar-de-rama.md) (cambiar de rama es la única escritura)

## Problema

Con el menú de ramas delante, lo natural es cambiar a una de ellas sin ir a la terminal. Pero un visor que escribe en
el repositorio puede hacer daño: perder cambios sin guardar, dejar una rama abierta en dos worktrees o confundir un
nombre con una opción de git. Cambiar de rama tiene que ser igual de seguro que `git switch` en la terminal, y nunca
más agresivo.

## Criterios de aceptación

- **CA-1.** Un doble clic o Ctrl+Enter en una rama local del menú lateral debe cambiar a ella con `git switch`. Después
  Delfos debe recargar el historial, llevar la vista al nuevo `HEAD` y avisar «Cambiado a <rama>».
- **CA-2.** En una rama remota sin rama local, debe crear la local que la sigue y cambiar a ella
  (`git switch --create <rama> --track <remoto>/<rama>`), y avisar «Rama <rama> creada desde <remoto>/<rama>».
- **CA-3.** En una rama remota que ya tiene rama local con ese nombre, debe cambiar a la local.
- **CA-4.** En una rama abierta en otro worktree, o en una entrada de la sección Worktrees, debe abrir ese worktree en
  Delfos, desde la [spec 0017](0017-pestanas.md) en su propia pestaña, y avisar «Abierto el worktree <carpeta>», porque
  git no deja tener la misma rama en dos sitios. Si el cambio llega al núcleo de todos modos, debe rechazarlo: «la rama
  <rama> está abierta en otro worktree: <carpeta>».
- **CA-5.** Nunca debe forzar. Si git se niega porque se perderían cambios sin guardar, Delfos no cambia nada y dice
  qué ficheros son. Los cambios que no chocan con la otra rama pasan a ella, como en la terminal.
- **CA-6.** Una rama que no existe debe rechazarse antes de lanzar git, para que un nombre nunca llegue a git como
  opción.
- **CA-7.** Sin git instalado, debe decir que hace falta para cambiar de rama. Ver el grafo no lo necesita.
- **CA-8.** Mientras un cambio está en curso, no debe empezar otro: la entrada que cambia se marca y las acciones de
  cambiar salen desactivadas en el menú contextual ([0006](0006-menu-contextual.md)).
- **CA-9.** Un error de git que no es ninguno de los anteriores debe mostrarse tal cual, sin lista de ficheros.

Salir de un `HEAD` desacoplado que tiene commits sueltos se rechaza desde v0.2.0; está en
[0007](0007-cambiar-a-un-tag.md), CA-6.

## Fuera de alcance

- Cualquier otra escritura: commits, merges, rebase, fetch, crear o borrar ramas a mano. Cada una necesitaría su ADR
  (regla 1 de [CONTRIBUTING](../../CONTRIBUTING.md)).
- Guardar los cambios en un stash para poder cambiar, o descartarlos.
- Cambiar a un commit cualquiera del grafo con `HEAD` desacoplado.

## Decisiones

- **`git switch` y no gitoxide**, lanzado con `LC_ALL=C` para reconocer sus errores y `GIT_TERMINAL_PROMPT=0` para no
  quedarse esperando una contraseña ([ADR 0011](../adr/0011-cambiar-de-rama.md)).
- **Los mensajes de error, en español y desde el núcleo**: `SwitchError` traduce lo que dice git y la UI los enseña
  sin tocarlos.
- **Abrir el worktree en vez de intentar el cambio**: la UI ya sabe dónde está abierta cada rama por el menú lateral.

## Diseño

`switch.rs` comprueba la rama y el worktree con gitoxide, lanza `git switch` y traduce su salida a un `SwitchError`.
El comando `switch_branch` de Tauri lo llama y devuelve el nombre de la rama y si se creó. `App.svelte` recarga el
repositorio con `load(path, true)` para aterrizar en `HEAD`, y enseña el aviso o el error.

## Entregado en

- [AlexandreColl/delfos#1](https://github.com/AlexandreColl/delfos/pull/1), junto con el
  [menú lateral](0003-menu-lateral-de-ramas.md).

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | Rust, `tests/switch.rs`: `switches_to_a_local_branch`. A mano: la vista va al nuevo `HEAD` y sale el aviso |
| CA-2 | Rust, `tests/switch.rs`: `remote_branch_creates_a_tracking_branch` |
| CA-3 | Rust, `tests/switch.rs`: `remote_branch_with_a_local_one_switches_to_the_local_one` |
| CA-4 | Rust, `tests/switch.rs`: `refuses_a_branch_open_in_another_worktree`. Vitest, `contextmenu.test.ts`: *switches, opens the worktree that has the branch, or does nothing for the current one*. A mano: se abre el worktree |
| CA-5 | Rust, `tests/switch.rs`: `keeps_local_changes_that_would_be_overwritten`, `carries_over_changes_that_do_not_conflict`; `switch.rs`: `lists_the_files_git_would_overwrite` |
| CA-6 | Rust, `tests/switch.rs`: `unknown_branches_are_rejected_before_running_git` |
| CA-7 | **Sin test**: el núcleo con git fuera del `PATH` |
| CA-8 | Vitest, `contextmenu.test.ts`: *cannot switch to the current branch, nor while another switch runs* |
| CA-9 | Rust, `switch.rs`: `other_errors_list_no_files` |
