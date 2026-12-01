# 0007 · Svelte 5 y canvas 2D para la vista del grafo

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

La vista combina dos cosas muy distintas: texto (mensajes, autores, fechas, etiquetas de rama), que tiene que verse
nítido y poder seleccionarse, y un grafo de líneas, curvas y nodos que cambia con cada pixel de scroll. Con la
virtualización solo existen unas decenas de filas a la vez.

## Decisión

- **Svelte 5** (runas) con TypeScript estricto. Sin librería de componentes: la vista es una lista y unas etiquetas.
- **Lista virtualizada propia**: un contenedor con scroll nativo, un espaciador del alto total y las filas visibles
  posicionadas en absoluto. La cabecera es *sticky* dentro del mismo contenedor, para que siga alineada con el scroll
  horizontal.
- **El grafo en un `<canvas>` 2D** del alto de la ventana visible (no del historial), colocado en la columna del grafo
  y repintado cuando cambia la ventana. Escala con `devicePixelRatio` para que las líneas salgan nítidas.
- Codos redondeados con `arcTo`; merges como puntos más pequeños; anillo en `HEAD`; línea discontinua de las
  etiquetas a su nodo.
- Tema claro y oscuro con variables CSS según el sistema.

## Alternativas descartadas

- **React.** Más ecosistema, pero más runtime y más código para lo mismo; Svelte compila a actualizaciones directas
  del DOM y su reactividad encaja con la caché de filas.
- **SVG o elementos del DOM para el grafo.** Cientos de nodos y trazos que el navegador tiene que maquetar en cada
  scroll; el canvas se pinta en un paso.
- **WebGL.** Haría falta con millones de segmentos visibles a la vez, no con unas decenas de filas; complica el código
  sin ganancia medible.
- **Una librería de lista virtual.** La lista es sencilla (filas de alto fijo) y una propia evita adaptar el canvas a
  la estructura de otra librería.

## Consecuencias

- **A favor.** El texto es DOM de verdad (nítido, seleccionable, con tooltips) y el grafo, un canvas pequeño que se
  repinta entero en cada cambio de ventana. La lógica que no es de pintar vive en módulos `.ts` con tests de Vitest.
- **En contra.** El canvas no es accesible por sí mismo: la información del grafo (rama, merge, `HEAD`) también está en
  el texto de cada fila y en los roles ARIA de la lista.

## Cuándo revisarla

Si se añaden interacciones sobre el propio grafo (pasar el ratón por una línea, arrastrar ramas), habría que valorar
pasar los nodos a elementos del DOM o mantener un mapa de posiciones para el canvas.
