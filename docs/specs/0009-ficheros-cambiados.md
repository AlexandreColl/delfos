# 0009 · Ficheros cambiados de un commit

- **Estado:** Implementada (v0.3.0)
- **Fecha:** 2026-12-07, escrita después del código

## Problema

El mensaje dice lo que el autor quiso hacer; los ficheros dicen lo que hizo. En el panel de detalle hace falta la
lista de ficheros que cambió el commit, con el tipo de cambio, como `git show --name-status`. Tiene que aguantar
commits con miles de ficheros y repositorios a los que les faltan datos (clones parciales o superficiales) sin
equivocarse ni colgarse.

## Criterios de aceptación

- **CA-1.** El panel debe listar los ficheros que cambió el commit respecto a su primer padre, por ruta: añadidos (A),
  modificados (M), borrados (D) y renombrados (R, con la ruta de la que vienen). Cada fichero enseña su nombre y su
  carpeta por separado, con el tipo de cambio en el tooltip. La cabecera dice cuántos son.
- **CA-2.** Los renombrados deben detectarse como lo hace git, según `diff.renames`, y las copias (C) si la
  configuración pide detectarlas.
- **CA-3.** En un commit sin padres, todos los ficheros deben salir como añadidos.
- **CA-4.** En un merge, la lista debe ser respecto al primer padre, es decir, lo que trajo la rama fusionada, y el
  panel debe decirlo: «Respecto al primer padre, <SHA corto>».
- **CA-5.** En un commit con más de 1.000 ficheros, el panel debe listar los 1.000 primeros y decir cuántos faltan.
- **CA-6.** En un clon parcial (`--filter`), donde faltan los contenidos para compararlos, debe listar los ficheros
  igualmente; un fichero renombrado y editado sale como borrado y añadido.
- **CA-7.** En el borde de un clon superficial, donde falta el primer padre, debe decir «No se pueden listar: el primer
  padre no está en el repositorio (clon superficial)».
- **CA-8.** En un commit que no cambia ningún fichero, debe decir «Ninguno: el commit no cambia ningún fichero».

Un clic en un fichero abre su diff: [0010](0010-diff-de-un-fichero.md).

## Fuera de alcance

- Comparar con el segundo padre de un merge, o con cualquier otro commit.
- Las líneas añadidas y quitadas de cada fichero en la lista; están en la cabecera de su diff.
- Ver la lista como árbol de carpetas.

## Decisiones

- **La lista llega con el detalle**, en la misma llamada a `get_commit`, porque se ve a la vez.
- **El tope de 1.000 ficheros** cumple la regla 3 de [CONTRIBUTING](../../CONTRIBUTING.md): nada por commit cruza el
  puente sin límite. Con el total, la UI puede decir cuántos faltan.
- **Respecto al primer padre, también en los merges**: lo que trajo la rama fusionada es lo que suele interesar de un
  merge, y así no hay que elegir entre dos listas.
- **Sin ADR**: amplía la lectura bajo demanda de [0008](0008-detalle-del-commit.md).

## Diseño

`changes.rs` compara los árboles del commit y de su primer padre con gitoxide, siguiendo la configuración de renombres
del repositorio, y devuelve los primeros 1.000 ficheros ordenados por ruta y el total, o nada si falta el padre.
`CommitPanel.svelte` los pinta con `ChangeLetter.svelte`; `detail.ts` parte las rutas (`splitPath`), escribe el
tooltip (`changeTitle`) y el aviso de los que faltan (`moreFiles`).

## Entregado en

- [AlexandreColl/delfos#13](https://github.com/AlexandreColl/delfos/pull/13).

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | Rust, `tests/changes.rs`: `added_modified_deleted_and_renamed_files`. Vitest, `detail.test.ts`: *separates the file name from its folder*, *names the change and, for a rename, where the file came from* |
| CA-2 | Rust, `tests/changes.rs`: `renames_follow_the_repository_configuration` |
| CA-3 | Rust, `tests/changes.rs`: `a_root_commit_adds_every_file` |
| CA-4 | Rust, `tests/changes.rs`: `a_merge_is_compared_with_its_first_parent`. A mano: el aviso |
| CA-5 | Rust, `tests/changes.rs`: `a_huge_commit_sends_the_first_files_and_how_many_there_are`. Vitest, `detail.test.ts`: *says how many files the core left out* |
| CA-6 | Rust, `tests/changes.rs`: `a_partial_clone_lists_the_files_even_if_it_cannot_detect_renames` |
| CA-7 | Rust, `tests/changes.rs`: `without_the_first_parent_there_is_nothing_to_compare`. A mano: el mensaje |
| CA-8 | A mano |
