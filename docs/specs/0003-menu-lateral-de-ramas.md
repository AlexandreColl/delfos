# 0003 · Menú lateral de ramas

- **Estado:** Implementada (v0.1.0; CA-3 y CA-5 cambiaron en *Unreleased*, para v0.4.0)
- **Fecha:** 2026-12-07, escrita después del código

## Problema

Las etiquetas del grafo solo se ven en los commits que están en pantalla. Para orientarse en un repositorio hace falta
la lista de todo lo que tiene nombre (ramas locales y remotas, worktrees y tags), con lo que importa de cada cosa: cuál
es la actual, qué falta por subir o bajar, en qué worktree está abierta. Y un clic en cualquiera de ellas tiene que
llevar a su commit.

## Criterios de aceptación

- **CA-1.** La sección **Local** debe listar las ramas locales: `main` y `develop` arriba, y el resto agrupado en
  carpetas por lo que va antes de la primera `/` (`feature/`, `hotfix/`…). La rama actual lleva ✓.
- **CA-2.** Una rama que sigue a una remota debe llevar una nube y cuántos commits tiene por delante y por detrás
  (`↑2 ↓1`, solo los que no son cero). Si la remota ya no existe, debe decir «remota borrada».
- **CA-3.** Si el repositorio usa gitflow, la cabecera de Local debe decir «gitflow», tanto si está configurado
  (`gitflow.*` en `.git/config`, lo que escribe `git flow init`) como si no lo está pero hay una rama `develop`. El
  tooltip de la etiqueta dice cuál de los dos es. Sin configuración ni `develop`, nada.
- **CA-4.** Una rama abierta en otro worktree debe llevar un icono con la carpeta en el tooltip. Si hay más de un
  worktree, la sección **Worktrees** debe listar cada uno con su carpeta y su rama. Las carpetas se comparan en forma
  canónica, así que los nombres cortos de Windows (`C:\Users\ALEXAN~1`) también coinciden.
- **CA-5.** La sección **Remotas** debe listar las ramas remotas, sin el simbólico `<remoto>/HEAD`. Con un solo remoto,
  sin carpeta y con su nombre completo, el mismo que en el grafo (`origin/main`), con el remoto en gris. Con varios, en
  una carpeta por remoto (`origin`, `upstream`…), también cuando el nombre del remoto lleva `/`; un filtro que solo deja
  ramas de uno no quita las carpetas. Las que ya tienen rama local salen atenuadas.
- **CA-6.** La sección **Tags** debe listarlos de la versión más nueva a la más vieja, comparando los números como
  números (`v0.10` después de `v0.9`; los ceros a la izquierda no cuentan), y distinguir los anotados de los ligeros.
  El tooltip de un anotado lleva su mensaje.
- **CA-7.** Con `HEAD` desacoplado debe salir una fila arriba que lo diga, con el tag en que está si lo hay.
- **CA-8.** El filtro de arriba debe buscar en todas las secciones a la vez, sin distinguir mayúsculas, enseñando lo que
  coincide aunque esté dentro de una carpeta plegada. Un remoto sin ninguna rama que coincida desaparece; un filtro
  vacío lo enseña todo.
- **CA-9.** Cada sección y cada carpeta deben poder plegarse y desplegarse.
- **CA-10.** Cada entrada debe llevar una barra del color del carril de su commit en el grafo.
- **CA-11.** Un clic en una entrada debe saltar a su commit en el grafo y seleccionarlo.

## Fuera de alcance

- Crear, borrar o renombrar ramas, y `fetch`, `pull` o `push`: Delfos solo escribe al cambiar de rama
  ([ADR 0011](../adr/0011-cambiar-de-rama.md)).
- Ocultar ramas del grafo desde el menú.
- Stashes y submódulos como secciones propias.
- Agrupar las ramas remotas en carpetas (`feature/`…), como las locales.

## Decisiones

- **El núcleo arma el menú entero** (`get_branches`): seguimiento, gitflow, worktrees, orden de los tags y la fila de
  cada entrada en el grafo, con su color. La UI solo agrupa en carpetas, filtra y pinta.
- **gitflow por convención** cuando no hay configuración: basta una rama `develop` y los prefijos de siempre.
- **La misma etiqueta con configuración o sin ella**: `.git/config` es de cada clon y no se sube, así que casi ningún
  clon de un equipo con gitflow la tiene. Una etiqueta distinta («gitflow (por nombres)») confundía más de lo que
  ayudaba; el tooltip lo dice.
- **Los worktrees solo tienen sección si hay más de uno**; con uno solo, la sección repetiría la rama actual.
- **El menú se abre con todo desplegado**, y lo que se pliega no se recuerda entre sesiones.
- **Con un solo remoto, sin carpeta**: la carpeta solo añadía un nivel, y la mayoría de repositorios tienen solo
  `origin`. El nombre completo es el que dan el grafo y git. Con varios remotos, la carpeta separa los `main` de cada
  uno.

## Diseño

`branches.rs` lee las ramas, el seguimiento (`branch.<rama>.remote` y `.merge`), la configuración de gitflow, los
worktrees (`.git/worktrees`, con las rutas canónicas de `paths.rs`) y los tags, y da a cada entrada su sitio en el
grafo (`place`: fila y color). `Sidebar.svelte` pinta las secciones, con la lógica en `sidebar.ts`.

## Entregado en

- [AlexandreColl/delfos#1](https://github.com/AlexandreColl/delfos/pull/1), junto con
  [cambiar de rama](0004-cambiar-de-rama.md).
- [AlexandreColl/delfos#20](https://github.com/AlexandreColl/delfos/pull/20): la misma etiqueta de gitflow con
  configuración o sin ella (CA-3) y las ramas de un solo remoto sin carpeta (CA-5).

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | Rust, `tests/branches.rs`: `gitflow_by_convention_and_sorting`; `branches.rs`: `folders_split_on_the_first_slash`. Vitest, `sidebar.test.ts`: *keeps branches without folder and groups the rest by folder, in order* |
| CA-2 | Rust, `tests/branches.rs`: `upstream_ahead_behind_and_gone`. Vitest, `sidebar.test.ts`: *shows only the non-zero counts*, *shows nothing without upstream or when it is gone* |
| CA-3 | Rust, `tests/branches.rs`: `gitflow_from_config`, `gitflow_by_convention_and_sorting`, `no_develop_means_no_gitflow`. Vitest, `sidebar.test.ts`: *says gitflow whether it is configured or given away by the names, and the tooltip says which*, *is null when the repository does not use gitflow* |
| CA-4 | Rust, `tests/branches.rs`: `worktrees_and_branches_checked_out_elsewhere`; `paths.rs`: `verbatim_prefixes_are_removed`, `missing_paths_are_kept` |
| CA-5 | Rust, `tests/branches.rs`: `upstream_ahead_behind_and_gone` (rama remota con local); `branches.rs`: `remote_names_with_slashes_are_recognized`. Vitest, `sidebar.test.ts`: *lists the branches of a single remote without a folder*, *keeps a folder for each remote when there are several*, *is the remote and its slash, also when either has slashes*. A mano: el remoto en gris, y un filtro con dos remotos. **Sin test**: que no salga `<remoto>/HEAD` |
| CA-6 | Rust, `tests/branches.rs`: `tags_annotated_lightweight_and_by_version`; `branches.rs`: `versions_compare_as_numbers`, `leading_zeros_do_not_change_the_number` |
| CA-7 | Rust, `tests/branches.rs`: `detached_head_and_places`. Vitest, `sidebar.test.ts`: *names the newest tag HEAD is detached at*, *is null on a branch, or detached at a commit without tags* |
| CA-8 | Vitest, `sidebar.test.ts`: *matches names case-insensitively and drops empty remotes*, *returns everything for an empty query*. A mano: lo que coincide dentro de una carpeta plegada |
| CA-9 | A mano |
| CA-10 | Rust, `tests/branches.rs`: `detached_head_and_places` (la fila de cada entrada). A mano: el color |
| CA-11 | A mano |
