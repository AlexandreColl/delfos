# 0012 · Columnas redimensionables y ancho del grafo

- **Estado:** Implementada (v0.4.0)
- **Fecha:** 2026-12-07, escrita después del código

## Problema

Los anchos fijos de las columnas no sirven a todos los repositorios: unos tienen nombres de rama largos, otros autores
con nombres largos, y en una ventana estrecha lo que importa es el mensaje. El grafo se ajusta solo a sus carriles
hasta un tope, para que 40 ramas abiertas no se coman el mensaje; pero entonces no hay forma de ver los carriles que
quedan cortados.

## Criterios de aceptación

- **CA-1.** Cada columna debe tener en la cabecera un borde que se arrastra: Rama / Tag y Grafo por su borde derecho;
  Autor, Fecha y SHA por el izquierdo. El borde sigue al puntero, y el mensaje se queda con el sitio que dejan.
- **CA-2.** Cada columna debe moverse entre sus límites: Rama / Tag de 60 a 600 px (190 por defecto), Autor de 80 a 480
  (170), Fecha de 70 a 320 (130) y SHA de 60 a 360 (80).
- **CA-3.** El mensaje nunca debe quedarse con menos de 220 px. Si las columnas no dejan ese sitio, la lista se desplaza
  en horizontal. Un mensaje que no cabe se corta con puntos suspensivos y no mueve las demás columnas de su fila, que
  siguen alineadas con la cabecera.
- **CA-4.** Sin un ancho elegido, el grafo debe ajustarse a sus carriles hasta 480 px (28 carriles).
- **CA-5.** Arrastrando su borde, el grafo debe poder ensancharse hasta ver todos sus carriles, y no más, o estrecharse
  hasta uno.
- **CA-6.** Un ancho del grafo elegido a mano debe valer para todos los repositorios, pero nunca pasar del ancho de los
  carriles del que se ve: en un repositorio con 5 ramas no queda una columna vacía.
- **CA-7.** Un doble clic en un borde debe volver al ancho por defecto; en el del grafo, a ajustarse a los carriles.
  Un clic sin arrastrar no debe cambiar nada ni fijar el ancho del grafo.
- **CA-8.** Con el foco en un borde, que es un separador de WAI-ARIA, las flechas deben moverlo 16 px (64 con Mayús), e
  Inicio y Fin llevar la columna a su mínimo y a su máximo. Esas teclas no deben mover la selección de la lista.
- **CA-9.** Delfos debe recordar los anchos. Un valor guardado fuera de sus límites se lleva al límite, y uno que falta
  o no se puede leer vuelve al de por defecto.

## Fuera de alcance

- Ocultar, mostrar o reordenar columnas.
- Anchos distintos para cada repositorio.
- El ancho del panel de detalle.

## Decisiones

- **El borde de cada columna es el que da al mensaje**, así arrastrar siempre cambia esa columna y el mensaje absorbe
  la diferencia.
- **El grafo se queda con `null` mientras no se elige un ancho**, lo que significa ajustarse a los carriles; el tope de
  480 px solo vale en ese caso. Un ancho elegido se limita al dibujarlo, porque al leerlo no se conocen los carriles del
  repositorio.
- **El mismo patrón de separador que el borde del menú lateral**
  ([0005](0005-redimensionar-y-ocultar-el-menu-lateral.md)), con el mismo paso de teclado.
- **Sin ADR**: es una mejora de la interfaz que no cambia la forma de la aplicación, como el borde del menú lateral.
- **Mientras se arrastra, el cursor de redimensionar se fuerza** en toda la vista, porque las filas tienen su propio
  cursor.

## Diseño

`columns.ts` guarda los límites de cada columna y las funciones puras: el ancho del grafo según sus carriles
(`graphWidth`), la lectura de lo guardado (`parseWidths`), el arrastre (`dragWidth`) y las teclas (`keyColumnWidth`).
`GraphView.svelte` pinta los bordes, aplica los anchos al `grid-template-columns` y al canvas, y los guarda en el
`localStorage` (`delfos.columns`).

## Entregado en

- [AlexandreColl/delfos#18](https://github.com/AlexandreColl/delfos/pull/18).

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | Vitest, `columns.test.ts`: *follows the pointer: columns left of the message grow to the right, those on the right to the left*. A mano: arrastrar Rama / Tag y Autor |
| CA-2 | Vitest, `columns.test.ts`: *limit the graph by its lanes and the rest by fixed bounds* |
| CA-3 | A mano, en una ventana estrecha y con mensajes más largos que su columna |
| CA-4 | Vitest, `columns.test.ts`: *fits the lanes up to 480 px without a width of its own* |
| CA-5 | Vitest, `columns.test.ts`: *keeps a chosen width, never wider than every lane nor narrower than one*, *stops the graph at its lanes*. A mano: con 40 ramas abiertas, el grafo se para en 660 px |
| CA-6 | Vitest, `columns.test.ts`: *leaves the graph wider than one lane to be limited by the lanes of each repository* |
| CA-7 | A mano: doble clic en los bordes y un clic suelto |
| CA-8 | Vitest, `columns.test.ts`: *moves the edge with the arrows, further with Shift*, *goes to the narrowest and the widest with Home and End, and ignores other keys*. A mano: la selección no se mueve |
| CA-9 | Vitest, `columns.test.ts`: *reads remembered widths within their limits*, *falls back to the defaults for what is missing or unreadable*. A mano: los anchos siguen al recargar |
