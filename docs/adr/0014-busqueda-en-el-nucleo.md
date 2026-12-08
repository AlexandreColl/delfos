# 0014 · La búsqueda recorre el historial en el núcleo y solo devuelve a qué commit saltar

- **Estado:** Aceptada
- **Fecha:** 2026-12-07

## Contexto

En un repositorio grande, la manera de encontrar un commit es buscarlo: por una palabra del mensaje, por quién lo
hizo o por el SHA que alguien ha pegado en una conversación. El roadmap pide buscar por mensaje, autor o SHA y saltar
entre los resultados.

Las fuerzas en juego:

- **El historial vive en el núcleo** ([0006](0006-ventanas-de-filas.md)). La UI solo tiene los bloques de filas que ha
  visto, así que no puede buscar en lo que no ha llegado. Mandarle todo para buscar es justo lo que evita esa ADR.
- **Qué hay en memoria.** De cada commit el núcleo guarda el SHA, el resumen del mensaje (el primer párrafo, como
  `%s` en `git log`), el nombre y el email del autor y las fechas. El cuerpo del mensaje no: leerlo cuesta lo mismo que
  volver a abrir el repositorio.
- **El volumen.** Hoy, 50.000 commits; la Fase 5 apunta a más de 100.000. Una búsqueda de una sola letra puede
  coincidir con todos.
- **Lo que necesita la UI:** a qué fila saltar, cuántos resultados hay y cuál es el actual («3 de 120»), y marcar el
  texto encontrado en las filas visibles.

## Decisión

- **Dónde se busca:** en el resumen del mensaje (lo que enseña la columna Mensaje), en el nombre y el email del autor,
  y en el principio del SHA a partir de 4 dígitos hexadecimales, el mínimo de un SHA abreviado en git.
- **Cómo:** el texto entero, sin los espacios de los extremos, como subcadena y sin distinguir mayúsculas (minúsculas
  de Unicode, así que `BÚSQUEDA` encuentra `búsqueda`). Sin expresiones regulares, sin operadores y sin ignorar
  acentos.
- **El núcleo responde con dos números.** `search(consulta, desde, hacia_abajo)` recorre todas las filas en cada
  llamada y devuelve cuántas coinciden y la primera coincidencia desde la fila `desde`, hacia abajo o hacia arriba,
  dando la vuelta al llegar al final. La respuesta no crece con el repositorio ni con los resultados, y el núcleo no
  guarda ningún estado de la búsqueda.
- **En la UI**, una caja de búsqueda en la barra superior (Ctrl+F). Al escribir, tras una pausa de 150 ms, salta a la
  primera coincidencia desde el commit seleccionado. Enter y Shift+Enter, F3 y Shift+F3 o los botones van a la
  siguiente o a la anterior. Escape borra la búsqueda y devuelve el foco al grafo. Saltar selecciona el commit, así
  que el panel de detalle lo enseña.
- **El texto encontrado se marca** en el mensaje, el autor y el SHA de las filas visibles. La UI lo calcula con la
  misma regla (`lib/search.ts`), con los mismos casos de prueba que el núcleo.

## Alternativas descartadas

- **Buscar en la UI.** Habría que mandarle el historial entero, lo que descarta [0006](0006-ventanas-de-filas.md).
- **Devolver todas las filas que coinciden.** Es lo más sencillo para la UI, pero una letra sobre 500.000 commits son
  500.000 números por cada tecla, y el puente vuelve a cargar con un volumen que depende del repositorio.
- **Guardar los resultados en el estado de la app** y pedir la siguiente coincidencia o las de una ventana. Los saltos
  serían más baratos, pero habría que invalidar los resultados al recargar o al cambiar la consulta. Con ~12 ms por
  búsqueda en 50.000 commits no compensa.
- **Buscar en el mensaje entero**, como `git log --grep`. O se guardan los cuerpos en memoria (decenas de MB en
  repositorios con mensajes largos), o se releen todos los commits en cada búsqueda (~0,7 s por cada 50.000, lo que
  tarda abrir el repositorio).
- **Filtrar el grafo para dejar solo los resultados.** Se pierde el contexto de las ramas, que es lo que enseña
  Delfos. El roadmap pide saltar entre resultados; ocultar ramas es otra tarea.
- **Expresiones regulares u operadores** (`author:`, `sha:`). Más potencia, pero también más que aprender, para un uso
  que casi siempre es una palabra o un nombre.

## Consecuencias

- **A favor.**
  - Inmediata con los volúmenes de hoy: ~12 ms con texto ASCII y ~20 ms con acentos sobre 50.000 commits, en release
    (`examples/load.rs`).
  - No hay estado que invalidar: tras recargar o cambiar de rama, la siguiente búsqueda ya ve el historial nuevo.
  - Es pura sobre `History`: los tests del núcleo no necesitan crear repositorios.
- **En contra.**
  - El coste es lineal: con 500.000 commits serían 0,1-0,2 s por búsqueda (extrapolado). Se mitiga con la pausa al
    escribir y porque corre en un hilo aparte, sin congelar la interfaz.
  - El cuerpo del mensaje no se busca: una palabra que solo está en el cuerpo no se encuentra.
  - La regla para marcar el texto está dos veces, en Rust y en TypeScript. Se mitiga con los mismos casos de prueba a
    los dos lados.
  - Un commit encontrado por el email no marca nada en su fila: el email solo se ve al pasar el ratón por el autor y en
    el panel de detalle.

## Cuándo revisarla

Si una búsqueda pasa de 100 ms en repositorios reales, se guardaría junto al historial una copia en minúsculas de los
campos, o un índice. Si se pide buscar en el cuerpo del mensaje, sería un modo aparte que lee los commits en segundo
plano y enseña el progreso.
