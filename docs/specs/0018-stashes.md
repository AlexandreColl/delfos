# 0018 · Stashes en el grafo

- **Estado:** Implementada (*Unreleased*)
- **Fecha:** 2026-12-24
- **ADR:** ninguna nueva; revisa la [0005](../adr/0005-layout-de-carriles-por-filas.md) (layout) y la
  [0016](../adr/0016-vigilar-las-referencias.md) (vigilar las referencias)

## Problema

Quien guarda cambios a medias con `git stash` deja de verlos: no salen en el grafo ni en ninguna parte de Delfos. Para
saber cuántos hay, sobre qué commit se guardó cada uno y qué llevan dentro, hay que ir a la terminal, y es fácil
olvidarse de ellos.

## Criterios de aceptación

- **CA-1.** Cada stash de `git stash list` debe tener su fila en la lista, en el lugar que le toca por su fecha, con su
  mensaje, su autor, su fecha y su SHA. Los commits internos con los que git guarda un stash (el del índice y el de los
  ficheros nuevos) no deben salir.
- **CA-2.** Un stash debe distinguirse de un commit: su nodo es un cuadro discontinuo con un icono, y una línea
  discontinua lo une al commit sobre el que se guardó, los dos del color de ese commit.
- **CA-3.** Un stash debe ir en un carril aparte, nunca en el de su commit. Con un stash sobre el último commit de una
  rama, la rama sigue en la columna que tendría sin él y el stash sale a un lado. Varios stashes sobre el mismo commit
  van cada uno en su carril.
- **CA-4.** El mensaje debe salir sin lo que git le pone delante: «On main: Formulario a medias» se lee «Formulario a
  medias». Un stash guardado sin mensaje conserva el de git («WIP on main: 1a2b3c4 Crear la tienda»). El tooltip de la
  fila y los lectores de pantalla deben decir que es un stash y cuál (`stash@{1}`).
- **CA-5.** Al seleccionar un stash debe abrirse el panel de detalle, que dice que es un stash y cuál, con su mensaje,
  su autor, su fecha, su SHA y el commit sobre el que se guardó. Un clic en ese commit salta a él.
- **CA-6.** El panel debe listar los ficheros que cambia el stash respecto a su commit, también los nuevos que se
  guardaron con `git stash -u`, que salen como añadidos. Cada fichero sale una sola vez, y un clic abre su diff.
- **CA-7.** Si el commit de un stash ya no está en ninguna rama (tras un `git commit --amend`, un rebase o borrar la
  rama), ese commit y los anteriores que falten deben salir en el grafo como commits normales, sin etiqueta, mientras
  exista el stash.
- **CA-8.** Crear, aplicar con `git stash pop` o borrar un stash desde fuera debe verse en Delfos sin recargar, como
  un commit en la [spec 0016](0016-recarga-automatica.md). También al borrar uno que no es el último, o todos.
- **CA-9.** La búsqueda debe encontrar los stashes por su mensaje, su autor o su SHA. El número de commits de la barra
  no debe contarlos.
- **CA-10.** Si un stash no se puede leer, Delfos debe enseñar igualmente el historial y los demás stashes.

## Fuera de alcance

- Crear, aplicar o borrar stashes. Delfos los enseña; lo único que cambia en el repositorio sigue siendo la rama o el
  tag en el que se está ([ADR 0011](../adr/0011-cambiar-de-rama.md)).
- Una sección de stashes en el menú lateral.
- Ocultar los stashes del grafo.
- Separar en el panel lo que estaba en el índice (`git add`) de lo que no.

## Decisiones

- **Como en GitKraken**: colgados de su commit y con un nodo propio, para que no parezcan trabajo ya hecho.
- **Por fecha, como todo lo demás** ([ADR 0004](../adr/0004-orden-de-los-commits-en-el-nucleo.md)). Un stash de hoy
  sobre un commit antiguo sale arriba, con una línea larga hasta su commit. Ponerlo pegado a su commit escondería lo que
  se acaba de guardar.
- **Todos, no solo el último.** El último es el único que ve `git log --all`; los demás solo están en el reflog de
  `refs/stash`, y son los que más se olvidan.
- **Un carril por stash.** Muchos stashes sobre commits antiguos ensanchan el grafo, como las ramas abiertas; la salida
  es la misma, compactar carriles, que sigue en el [ROADMAP](../../ROADMAP.md).
- **El número (`stash@{1}`) sale en el tooltip y en el panel**, no en la lista: cambia cada vez que se crea o se borra
  otro, y solo hace falta para usarlo en la terminal.
- **Un stash no cuenta como rama** al salir de un `HEAD` desacoplado: Delfos sigue avisando de los commits que se
  quedarían sin rama ([ADR 0012](../adr/0012-checkout-de-un-tag.md)), porque borrar el stash los perdería.
- Cambia la [spec 0016](0016-recarga-automatica.md): los stashes dejan de estar en su CA-3 y en su fuera de alcance.

## Diseño

- **Leer los stashes.** `stash.rs`, en el núcleo, lee el reflog de `refs/stash`, del más nuevo al más antiguo. Cada uno
  es un commit con dos o tres padres: el commit sobre el que se guardó, el del índice y, con `-u`, el de los ficheros
  nuevos, que no tiene padres. `repo.rs` recorre el historial también desde los commits de los stashes, no desde los
  propios stashes, y añade cada stash con un solo padre. Así no aparecen los internos. Si una rama o un tag apunta a un
  stash, se queda como el commit normal que ya es y no se repite.
- **Layout.** `graph::layout` coloca primero los commits, como si los stashes no estuvieran, y después cada stash en el
  primer carril libre desde su fila hasta la de su commit. Así un stash nunca mueve una rama ni le cambia el color, y
  toma el de su commit, que ya se sabe.
- **Datos.** `Row` lleva el número del stash, vacío en un commit, y cada segmento dice si es de un stash. El resumen
  del repositorio lleva aparte el número de commits, porque `totalRows` ahora cuenta también los stashes.
- **Ficheros.** `changes.rs` añade a los cambios respecto al primer padre los ficheros del tercero, si lo hay, y
  `file_diff.rs` busca en él los que no están en el stash. Un fichero puede estar en los dos sitios (sacado del índice
  con `git rm --cached` y guardado con `-u`): cuenta el del stash.
- **Vigilar.** `watch.rs` mira también el reflog, `logs/refs/stash`, y lo incluye en la huella. No basta con
  `refs/stash`: al borrar un stash que no es el último, no cambia. Es el mismo para todos los worktrees.
- **UI.** `graph.ts` dibuja el cuadro y la línea discontinua; `GraphView.svelte`, el tooltip y el texto para los
  lectores de pantalla; `CommitPanel.svelte`, el título, el número y el commit sobre el que se guardó.
- **Comprobado antes de escribirla**, con git 2.55 en un repositorio de prueba: los padres de cada tipo de stash, que
  borrar uno del medio deja `refs/stash` igual, y que `git pack-refs` lo empaqueta pero conserva su reflog.

## Entregado en

- [AlexandreColl/delfos#37](https://github.com/AlexandreColl/delfos/pull/37): esta spec.
- [AlexandreColl/delfos#38](https://github.com/AlexandreColl/delfos/pull/38): la lectura, el layout, los ficheros, la
  recarga, la lista y el panel.

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | Rust, `tests/stash.rs`: *every stash is a row and its inner commits are not*, *every worktree shows the stashes*, *a stash with a branch is shown once* |
| CA-2 | Rust, `graph.rs`: *a stash takes the color of its commit*. A mano, en el tema oscuro y en el claro |
| CA-3 | Rust, `graph.rs`: *a stash leaves the lane of its branch alone*, *stashes never move a commit*, *each stash has its own lane*, *a stash avoids the lanes opened on its way down* |
| CA-4 | Rust, `stash.rs`: *drops what git puts before the message*. A mano: el tooltip y el texto de la fila |
| CA-5 | Rust, `tests/stash.rs`: *the detail of a stash has only the commit it was saved on*. A mano: seleccionar un stash y saltar a su commit |
| CA-6 | Rust, `tests/stash.rs`: *lists the new files of a stash once*, *diffs a new file of a stash* |
| CA-7 | Rust, `tests/stash.rs`: *a stash keeps its commit in the graph after an amend* |
| CA-8 | Rust, `tests/watch.rs`: *a stash is noticed*, *dropping an older stash is noticed*. A mano: crear, aplicar y borrar stashes en la terminal, también desde otro worktree |
| CA-9 | Rust, `tests/stash.rs`: *a search finds a stash*, *stashes are not counted as commits* |
| CA-10 | Rust, `tests/stash.rs`: *a stash that cannot be read is left out* |
