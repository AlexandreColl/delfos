# 0004 · El núcleo ordena los commits: hijos antes que padres, los recientes primero

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

El layout de carriles ([0005](0005-layout-de-carriles-por-filas.md)) recorre las filas de arriba abajo y necesita que
cada commit aparezca **antes que sus padres**. Ordenar solo por fecha no lo garantiza: si quien hizo un commit tenía
el reloj atrasado, el hijo puede tener una fecha anterior a la del padre. gitoxide ofrece varios órdenes de recorrido,
pero el orden es una precondición del layout y conviene que esté garantizado y probado en el mismo sitio.

## Decisión

- El núcleo recibe los commits en cualquier orden y los ordena él (`order.rs`).
- Algoritmo de Kahn sobre el grafo de padres, con una cola de prioridad por **fecha del committer**: de los commits
  cuyos hijos ya han salido, sale primero el más reciente. Es el mismo criterio que `git log --date-order`.
- Los empates se deshacen por el orden de entrada, así que el resultado es determinista.
- Los padres que no están en el repositorio (clones superficiales) se ignoran.

## Alternativas descartadas

- **Orden por fecha sin más.** Rompe la precondición con relojes desajustados y el layout dibujaría aristas hacia
  arriba.
- **El orden del recorrido de gitoxide.** Válido, pero ataría la corrección del grafo a una opción de una dependencia
  0.x que puede cambiar; aquí el orden tiene sus propios tests.
- **`--topo-order`** (mantener cada rama junta). Agrupa mejor las ramas largas, pero separa en el tiempo commits que
  ocurrieron a la vez; para ver qué pasaba en paralelo, el orden por fecha se lee mejor.

## Consecuencias

- **A favor.** La precondición del layout se cumple siempre (`debug_assert` en `graph.rs`) y está probada: relojes
  desajustados, ramas por fecha y merges.
- **En contra.** Un paso más en la carga (O(n log n)), despreciable frente a leer los commits.

## Cuándo revisarla

Si se añade un selector de orden en la interfaz (por fecha o topológico), el orden pasaría a ser un parámetro del
núcleo con los dos algoritmos.
