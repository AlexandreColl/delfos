# 0001 · Abrir un repositorio y ver su historial

- **Estado:** Implementada (v0.1.0)
- **Fecha:** 2026-12-07, escrita después del código
- **ADR:** [0003](../adr/0003-leer-el-repositorio-con-gitoxide.md) (gitoxide),
  [0004](../adr/0004-orden-de-los-commits-en-el-nucleo.md) (orden),
  [0006](../adr/0006-ventanas-de-filas.md) (ventanas de filas)

## Problema

Quien trabaja con git en Windows quiere ver la historia de un repositorio con todas sus ramas a la vez, como en
GitKraken, sin una cuenta ni un programa pesado. El repositorio puede tener decenas de miles de commits, y la lista
tiene que abrirse en lo que tarda `git log` y recorrerse sin tirones.

## Criterios de aceptación

- **CA-1.** Cuando se elige una carpeta con «Abrir repositorio…», Delfos debe mostrar una fila por commit con el
  resumen del mensaje, el autor (sus iniciales con un color estable y su nombre), la fecha relativa en español y el
  SHA corto. Los tooltips dan el resumen entero, el email, la fecha exacta y el SHA completo.
- **CA-2.** Los commits deben ser todos los alcanzables desde las ramas locales, las ramas remotas (sin el simbólico
  `<remoto>/HEAD`), los tags (los anotados, desde el commit al que apuntan) y `HEAD`, también los que solo alcanza un
  worktree con su `HEAD` desacoplado.
- **CA-3.** Un hijo debe ir siempre antes que sus padres y, entre los que pueden ir, el más reciente primero, como
  `git log --date-order`, aunque el reloj de quien hizo un commit estuviera mal.
- **CA-4.** La barra de arriba debe decir el nombre del repositorio (la ruta, en el tooltip), la rama actual y cuántos
  commits tiene. Con `HEAD` desacoplado dice `HEAD en <tag>` si hay un tag en ese commit (el más nuevo, si hay
  varios) o `HEAD <SHA corto>` si no.
- **CA-5.** Si el repositorio no tiene commits, Delfos debe decir «Este repositorio todavía no tiene commits.».
- **CA-6.** Si la carpeta no es un repositorio git, Delfos debe mostrar el error en una barra que se cierra con ✕, y
  los repositorios que estaban abiertos deben seguir abiertos. Desde la [spec 0017](0017-pestanas.md), el error sale en
  la pestaña donde se eligió.
- **CA-7.** Un clon superficial debe abrirse: los padres que faltan en el repositorio se ignoran.
- **CA-8.** Con 50.000 commits, leer, ordenar y calcular los carriles debe tardar lo mismo que
  `git log --all --format=…` (unos 0,7 s en release en el equipo de desarrollo). Después, desplazarse por la lista no
  debe depender del tamaño del repositorio: la UI pide las filas por bloques de 256 y solo pinta las visibles.
- **CA-9.** Un clic debe seleccionar una fila. Con el foco en la lista, ↑ y ↓, RePág y AvPág, Inicio y Fin deben
  mover la selección, y Escape quitarla.
- **CA-10.** «Recargar» debe volver a leer el repositorio; desde la [spec 0016](0016-recarga-automatica.md) también lo
  hace solo cuando cambia, y conserva lo que se ve. Al arrancar, Delfos debe abrir el repositorio que se le pasa en la
  línea de comandos o, si no hay, el último que se vio; desde la [spec 0017](0017-pestanas.md) vuelven todas las
  pestañas que había.
- **CA-11.** Delfos debe seguir el tema claro u oscuro del sistema, salvo que se elija otro
  ([0014](0014-tema-manual.md)).

## Fuera de alcance

- Escribir en el repositorio. Solo se escribe al cambiar de rama o a un tag ([0004](0004-cambiar-de-rama.md),
  [0007](0007-cambiar-a-un-tag.md)).
- Enterarse solo de los cambios que hace otro programa en el repositorio: hay que pulsar «Recargar». Lo añadió la
  [spec 0016](0016-recarga-automatica.md).
- Tener varios repositorios abiertos a la vez. Lo añadió la [spec 0017](0017-pestanas.md).
- El cuerpo del mensaje en la lista; está en el panel de detalle ([0008](0008-detalle-del-commit.md)).

## Decisiones

- **El núcleo ordena y calcula los carriles, y la UI solo pinta**
  ([ADR 0004](../adr/0004-orden-de-los-commits-en-el-nucleo.md),
  [ADR 0005](../adr/0005-layout-de-carriles-por-filas.md)).
- **El historial se queda en el backend** y la UI le pide las filas por ventanas
  ([ADR 0006](../adr/0006-ventanas-de-filas.md)). La carga se hace en un hilo aparte para no bloquear la ventana.
- **El último repositorio se guarda en el `localStorage`** de la WebView, no en un fichero de configuración: hasta
  v0.4.0 en `delfos.lastRepo`; después, el primero de la lista de recientes (`delfos.recentRepos`,
  [0013](0013-repositorios-recientes.md)).
- **Abrir un repositorio quita la selección y la búsqueda**; después de cambiar de rama, la vista va al nuevo `HEAD`
  ([0004](0004-cambiar-de-rama.md)).

## Diseño

`delfos-core` lee el repositorio con gitoxide (`repo.rs`), ordena (`order.rs`), calcula los carriles (`graph.rs`) y
guarda el resultado en un `History` (`history.rs`). La app de Tauri tiene el `History` en su estado y lo sirve con
`open_repo` (resumen: nombre, ruta, `HEAD`, número de filas) y `get_rows` (una ventana de filas). En la UI, `RowStore`
(`rows.svelte.ts`) pide los bloques que cubren lo visible y `GraphView.svelte` pinta la lista virtualizada.

## Entregado en

- El commit inicial, [b9d65c3](https://github.com/AlexandreColl/delfos/commit/b9d65c3).

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | Rust, `tests/load.rs`: `feature_branch_merged_into_main` (resumen y autor de cada fila). Vitest, `format.test.ts`: *initials* y *relativeTime*. A mano: los tooltips |
| CA-2 | Rust, `tests/load.rs`: `feature_branch_merged_into_main` (ramas y tags); `tests/branches.rs`: `tags_annotated_lightweight_and_by_version`. **Sin test**: que no salga `<remoto>/HEAD` y los commits que solo alcanza un worktree desacoplado |
| CA-3 | Rust, `order.rs`: `children_precede_parents_even_with_clock_skew`, `merge_comes_before_both_parents`, `newest_branch_first` |
| CA-4 | Vitest, `sidebar.test.ts`: *names the newest tag HEAD is detached at*. A mano: la barra en una rama, en un tag y en un commit sin tags |
| CA-5 | Rust, `tests/load.rs`: `empty_repository_has_no_rows`. A mano: el mensaje |
| CA-6 | Rust, `tests/load.rs`: `not_a_repository_is_an_error`. A mano: los repositorios de las otras pestañas siguen abiertos |
| CA-7 | Rust, `tests/changes.rs`: `without_the_first_parent_there_is_nothing_to_compare` (abre un clon con `--depth 1`) |
| CA-8 | `examples/load.rs` sobre un repositorio sintético de 50.000 commits (tabla de rendimiento del README). Vitest, `rows.test.ts`: los cuatro casos de *RowStore* |
| CA-9 | A mano |
| CA-10 | A mano |
| CA-11 | A mano, cambiando el tema de Windows |
