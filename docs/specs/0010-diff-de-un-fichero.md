# 0010 · Diff de un fichero

- **Estado:** Implementada (v0.3.0)
- **Fecha:** 2026-12-07, escrita después del código
- **ADR:** [0013](../adr/0013-diff-de-un-fichero.md) (el diff se calcula en el núcleo y solo se lee)

## Problema

La lista de ficheros dice qué cambió, pero no cómo. Para revisar un commit hace falta ver las líneas añadidas y
quitadas de cada fichero, como `git diff`, y pasar de un fichero al siguiente sin perder el sitio en el grafo. Un
repositorio puede tener binarios, ficheros enormes, submódulos y configuración que lanza programas externos; nada de
eso puede colgar Delfos ni ejecutar código del repositorio.

## Criterios de aceptación

- **CA-1.** Un clic en un fichero de la lista del panel debe abrir su diff respecto al primer padre en el área del
  grafo, como `git diff`: un bloque por cada zona cambiada, con su cabecera `@@ -a,b +c,d @@`, 3 líneas de contexto y
  los números de línea de antes y de después. Las tabulaciones se alinean como en una terminal.
- **CA-2.** Dos cambios lejanos deben salir en bloques separados.
- **CA-3.** Un fichero añadido debe salir entero como añadido, y uno borrado entero como quitado.
- **CA-4.** Un fichero renombrado debe compararse con la ruta de la que viene.
- **CA-5.** La cabecera del diff debe decir cuántas líneas se añadieron y se quitaron, y el cambio de modo si lo hay
  (un script que pasa a ser ejecutable).
- **CA-6.** Con el diff abierto, ↑ y ↓ en la lista del panel deben pasar al fichero anterior o al siguiente.
- **CA-7.** Escape (o ✕) debe cerrar el diff y devolver el foco a su fichero en la lista, con el grafo como estaba (el
  desplazamiento y la selección). Otro Escape cierra el panel. Seleccionar otro commit cierra el diff.
- **CA-8.** En vez de líneas, el diff debe explicar los casos que no las tienen:
  - un binario, según el contenido o `.gitattributes`, con sus tamaños;
  - un fichero de más de 2 MiB en cualquiera de los dos lados, que no se compara;
  - un submódulo, con los commits a los que apuntaba antes y después;
  - un cambio que solo toca los finales de línea, o solo el modo;
  - un contenido que no está en un clon parcial, que Delfos no descarga.
- **CA-9.** De un diff muy largo deben verse las primeras 10.000 líneas, y debe decirse que sigue.
- **CA-10.** El diff debe seguir `diff.algorithm` y nunca lanzar los programas externos que configure el repositorio
  (`textconv`, `diff.<driver>.command`): compara siempre el contenido guardado en git.
- **CA-11.** Pedir el diff de una ruta que no está en ninguno de los dos lados debe dar un error.
- **CA-12.** Solo es para leer: no se puede preparar, descartar ni revertir nada.

## Fuera de alcance

- La vista en dos columnas, el resaltado de sintaxis y el de las palabras cambiadas dentro de una línea.
- El diff de los cambios sin guardar del directorio de trabajo.
- Comparar con otro commit que no sea el primer padre.

## Decisiones

- **En el núcleo con gitoxide**, sin lanzar git ni programas del repositorio, y **en lugar del grafo**, dejando a la
  vista el menú lateral y el panel ([ADR 0013](../adr/0013-diff-de-un-fichero.md)).
- **Un comando aparte**, `get_diff(commit, ruta, origen)`, en vez de llegar con la lista: solo se calcula el que se
  abre, y no se repite la comparación de árboles.
- **Se pide 80 ms después** de abrir un fichero, para que recorrer la lista con las flechas no calcule un diff por
  fichero.
- **Límites de 2 MiB por fichero y 10.000 líneas por diff**, para que un fichero generado no bloquee el puente ni la
  pintura (regla 3 de [CONTRIBUTING](../../CONTRIBUTING.md)).

## Diseño

`file_diff.rs` busca la ruta en el árbol del commit y la de origen en el del primer padre, decide los casos sin texto y
calcula los bloques con `gix-diff`. El comando `get_diff` de Tauri lo sirve. `DiffView.svelte` pinta solo las líneas
visibles; `diff.ts` escribe las cabeceras, alinea las tabulaciones, calcula el ancho de los números y redacta los
mensajes de los casos sin texto.

## Entregado en

- [AlexandreColl/delfos#14](https://github.com/AlexandreColl/delfos/pull/14).

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | Rust, `tests/file_diff.rs`: `a_modified_line_with_three_lines_of_context`. Vitest, `diff.test.ts`: *writes the ranges as git does*, *puts each header before its lines*, *counts tabs up to the next stop*, *fits the biggest line number* |
| CA-2 | Rust, `tests/file_diff.rs`: `distant_changes_are_separate_hunks` |
| CA-3 | Rust, `tests/file_diff.rs`: `an_added_and_a_deleted_file` |
| CA-4 | Rust, `tests/file_diff.rs`: `a_renamed_file_is_compared_with_where_it_came_from` |
| CA-5 | Vitest, `diff.test.ts`: *names the modes only when they change*. A mano: las líneas añadidas y quitadas |
| CA-6 | A mano |
| CA-7 | A mano |
| CA-8 | Rust, `tests/file_diff.rs`: `binary_files_by_content_or_by_attributes`, `files_too_large_are_not_compared`, `a_submodule_shows_the_commits_it_points_to`, `only_the_line_endings_or_only_the_mode`, `a_partial_clone_without_the_contents`. Vitest, `diff.test.ts`: *explains what has no lines to show*, *uses the closest unit with one decimal* |
| CA-9 | Rust, `tests/file_diff.rs`: `long_diffs_stop_at_the_limit` |
| CA-10 | **Sin test**: `diff.algorithm` y un `textconv` configurado que no se ejecuta |
| CA-11 | Rust, `tests/file_diff.rs`: `a_file_in_neither_side_is_an_error` |
| CA-12 | Por construcción: el núcleo no tiene ningún comando que escriba salvo `git switch` (regla 1 de [CONTRIBUTING](../../CONTRIBUTING.md)) |
