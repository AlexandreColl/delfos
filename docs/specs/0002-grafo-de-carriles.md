# 0002 · Grafo de carriles y etiquetas

- **Estado:** Implementada (v0.1.0)
- **Fecha:** 2026-12-07, escrita después del código
- **ADR:** [0005](../adr/0005-layout-de-carriles-por-filas.md) (layout por filas),
  [0007](../adr/0007-svelte-y-canvas.md) (canvas)

## Problema

Una lista de commits no cuenta de dónde sale cada rama ni dónde se fusiona. Junto a la lista hace falta el grafo,
con cada rama en su columna y su color, y las etiquetas de las ramas y los tags en el commit al que apuntan. Tiene que
pintarse igual de rápido con 3 ramas que con 40 abiertas a la vez, y en cualquier trozo de la lista.

## Criterios de aceptación

- **CA-1.** Cada commit debe ser un nodo en un carril. Una historia lineal debe usar un solo carril.
- **CA-2.** El carril de un nodo debe seguir hacia su primer padre, aunque otro carril ya lo espere: las dos líneas se
  juntan en la fila del padre, que es donde se separó la rama.
- **CA-3.** Cada padre más de un merge debe unirse a un carril que ya lo espere o, si no hay ninguno, abrir uno nuevo
  con un color nuevo.
- **CA-4.** Un carril que queda libre debe reutilizarse, así que dos ramas cortas seguidas no ensanchan el grafo. Un
  commit sin padres (una historia sin relación con las demás) debe liberar su carril.
- **CA-5.** Cada arista debe guardarse como segmentos de una sola fila (`top`, `pass` y `bottom`), para que la UI pueda
  pintar cualquier ventana de filas sin conocer el resto del grafo.
- **CA-6.** El grafo debe pintarse con codos redondeados, un nodo más pequeño para los merges, un anillo en el commit
  de `HEAD` y una línea discontinua desde las etiquetas hasta su nodo. El mensaje de los merges sale atenuado.
- **CA-7.** Cada carril debe tener un color estable, que se repite cada 10 carriles. Ese color es el mismo en la barra
  de la entrada del menú lateral ([0003](0003-menu-lateral-de-ramas.md)).
- **CA-8.** La columna Rama / Tag debe mostrar las ramas y los tags de cada commit. Una rama local y su remota en el
  mismo commit comparten una etiqueta, con los iconos de local y de remota; también con remotos cuyo nombre lleva
  `/`. La rama actual lleva ✓ y los tags su icono.
- **CA-9.** Si un commit tiene más de una etiqueta, la columna debe enseñar la primera y `+N`, con todos los nombres en
  el tooltip.
- **CA-10.** La columna del grafo debe ajustarse a sus carriles, hasta un máximo para que muchas ramas abiertas no se
  coman el mensaje. El ancho a mano llegó después, en [0012](0012-columnas-redimensionables.md).

## Fuera de alcance

- Ocultar ramas del grafo, o enseñar solo la actual.
- Mover o reordenar carriles a mano.
- Pintar el grafo entero de una vez, para exportarlo o imprimirlo.

## Decisiones

- **El layout es una función pura en el núcleo** que recorre las filas de arriba abajo con una lista de carriles que
  esperan a un commit concreto ([ADR 0005](../adr/0005-layout-de-carriles-por-filas.md)). No depende de la UI ni del
  tamaño de la ventana.
- **Un canvas 2D del alto de lo visible**, no del historial, pinta el grafo con los segmentos de cada fila; el resto
  de la lista es HTML virtualizado ([ADR 0007](../adr/0007-svelte-y-canvas.md)).
- **El color es un número por carril** que el núcleo da al abrirlo; la UI lo traduce con una paleta de 10 colores, la
  misma que da a cada autor el color de sus iniciales.
- **Las etiquetas que se agrupan son local y remota con el mismo nombre en el mismo commit**; un tag nunca se agrupa
  con una rama.

## Diseño

`graph.rs` calcula, para cada fila, el carril y el color del nodo y sus segmentos. `GraphView.svelte` pasa a
`drawGraph` (`graph.ts`) las filas visibles y el ancho de la columna. `badges.ts` agrupa las etiquetas y
`RefBadges.svelte` las pinta, en la lista con `+N` y en el panel de detalle todas.

## Entregado en

- El commit inicial, [b9d65c3](https://github.com/AlexandreColl/delfos/commit/b9d65c3).

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | Rust, `graph.rs`: `linear_history_uses_one_lane` |
| CA-2 | Rust, `graph.rs`: `fork_bends_into_parent_row` |
| CA-3 | Rust, `graph.rs`: `merge_joins_existing_lane`, `merge_opens_lane_for_second_parent` |
| CA-4 | Rust, `graph.rs`: `freed_lanes_are_reused`, `root_commits_free_their_lane` |
| CA-5 | Rust, `graph.rs`: los seis tests comprueban los segmentos de cada fila |
| CA-6 | A mano, en el tema oscuro y en el claro |
| CA-7 | A mano |
| CA-8 | Vitest, `badges.test.ts`: *merges a local branch with its remote counterpart*, *keeps remotes without a local branch and tags as their own badges*, *matches remote names with slashes on the part after the remote*, *returns nothing for a commit without references*. Rust, `tests/load.rs`: `feature_branch_merged_into_main` (la rama actual) |
| CA-9 | A mano |
| CA-10 | Vitest, `columns.test.ts`: *fits the lanes up to 480 px without a width of its own* |
