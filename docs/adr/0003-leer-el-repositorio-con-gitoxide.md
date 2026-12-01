# 0003 · Leer el repositorio con gitoxide

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

Para dibujar el grafo hacen falta las referencias (ramas locales y remotas, tags, `HEAD`) y, de cada commit
alcanzable, sus padres, el autor, las fechas y el resumen del mensaje. En repositorios grandes son cientos de miles
de commits, y es el paso más caro de toda la carga.

## Decisión

- Se usa **gitoxide** (`gix` 0.91), la implementación de git en Rust puro.
- `gix::discover` busca el repositorio hacia arriba desde la ruta, como hace `git`.
- Se leen `refs/heads`, `refs/remotes` (sin el simbólico `<remote>/HEAD`) y `refs/tags`; los tags se pelan hasta el
  commit y los que apuntan a árboles o blobs se ignoran.
- El recorrido (`rev_walk`) visita todo lo alcanzable desde esas puntas y `HEAD`; su orden da igual porque el núcleo
  ordena después ([0004](0004-orden-de-los-commits-en-el-nucleo.md)).
- Los errores se convierten en un `Error` propio con mensajes en castellano para la interfaz.

## Alternativas descartadas

- **Lanzar `git log` y parsear la salida.** Soporta todo lo que soporta git y es igual de rápido, pero obliga a
  mantener un formato de texto por cada campo, a escapar separadores y a depender de que `git` esté en el `PATH` con
  una versión concreta.
- **libgit2 (crate `git2`).** Maduro y muy usado, pero es una librería de C enlazada: compilar en Windows es más
  delicado y sus errores llegan a través de FFI. gitoxide da lo mismo en Rust puro.

## Consecuencias

- **A favor.**
  - 50.000 commits en ~0,7 s, igual que `git log`, y ~0,6 s si el repositorio tiene commit-graph.
  - Tipos de Rust para refs, ids y firmas; sin parseo de texto ni procesos.
  - Un solo binario: no hace falta `git` instalado para usar Delfos (sí para sus tests).
- **En contra.**
  - gitoxide es 0.x: cada versión menor puede romper la API. Se fija la versión y Dependabot propone el salto en un PR,
    que prueban los tests sobre repositorios reales.
  - Compila más dependencias y tarda más la primera vez.

## Cuándo revisarla

Si un repositorio real no se puede abrir porque gitoxide no soporta alguna de sus funciones (por ejemplo, un formato
de índice o de pack nuevo), habría que leer ese caso con `git` como respaldo.
