# 0005 · Layout de carriles por filas, puro y en el núcleo

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

Dibujar el grafo es asignar a cada commit una columna (carril) y unir cada commit con sus padres. La interfaz solo
pinta las filas visibles ([0006](0006-ventanas-de-filas.md)), así que tiene que poder dibujar cualquier ventana de
filas sin conocer el resto del grafo. Y es la parte con más casos raros (forks, merges, historias sin relación), así
que tiene que poder probarse sin abrir una ventana.

## Decisión

- `graph::layout` es una **función pura**: recibe, por fila, los índices de las filas de sus padres y devuelve, por
  fila, el carril del nodo, su color y sus segmentos. No conoce git ni la interfaz.
- Cada fila se parte en dos mitades alrededor del nodo y cada arista se guarda como **segmentos de una sola fila**:
  `top` (del carril que llega al nodo), `pass` (un carril que cruza sin tocar el nodo) y `bottom` (del nodo al carril
  que sale).
- El carril del nodo sigue hacia el **primer padre aunque otro carril ya lo espere**: las dos líneas se juntan en la
  fila del padre, que es donde se separó la rama (así se lee como en GitKraken).
- Cada padre más (un merge) se une a un carril que ya lo espere o abre uno nuevo con color nuevo.
- Los carriles libres se reutilizan (el primero libre) y los vacíos del final se recortan.
- Los colores son índices; la interfaz los traduce a su paleta.

## Alternativas descartadas

- **Calcular el layout en la interfaz (TypeScript).** Obligaría a mandar el grafo entero por el puente, y las pruebas
  serían más lentas y menos directas.
- **Aristas como polilíneas de varias filas.** Más compactas, pero para pintar una ventana habría que buscar las
  aristas que la cruzan; con segmentos por fila, cada fila se pinta sola.
- **Unir el primer padre a un carril existente en cuanto aparece.** Produce menos líneas paralelas, pero dibuja la
  rama como si saliera del commit equivocado.
- **Compactar carriles** (mover las líneas a la izquierda al liberarse un carril). Más estrecho, pero las líneas
  cambian de columna y se siguen peor; queda como investigación en el roadmap.

## Consecuencias

- **A favor.**
  - Un test por caso: historia lineal, fork, merge, merge a un carril existente, carriles reutilizados e historias sin
    relación.
  - La interfaz solo traduce segmentos a líneas y codos; cualquier ventana se pinta igual.
- **En contra.**
  - Cada fila repite los carriles que la cruzan, así que la memoria crece con filas × carriles activos. En la práctica
    los carriles activos son pocos.
  - Sin compactación, un repositorio con muchas ramas abiertas a la vez puede superar el ancho visible.

## Cuándo revisarla

Si los repositorios de uso real superan a menudo los 28 carriles visibles, se añadiría compactación como opción del
layout, con sus propios tests.

## Revisiones

- **2026-12-24.** `graph::layout` recibe también qué filas son stashes ([spec 0018](../specs/0018-stashes.md)). Los
  coloca al final, cuando los commits ya tienen su carril, en el primero que está libre hasta su commit, así que el
  algoritmo de los commits no cambia. Cada segmento dice si es de la línea de un stash. Un stash sobre un commit antiguo
  añade un carril a todas las filas que cruza: en un repositorio de 50.000 commits, 30 stashes sobre commits de hace
  49.000 alargan la lectura de unos 0,54 s a unos 0,63 s.
