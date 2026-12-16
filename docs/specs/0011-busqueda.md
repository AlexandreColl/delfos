# 0011 · Buscar commits por mensaje, autor o SHA

- **Estado:** Implementada (v0.4.0)
- **Fecha:** 2026-12-07, escrita después del código
- **ADR:** [0014](../adr/0014-busqueda-en-el-nucleo.md) (la búsqueda recorre el historial en el núcleo)

## Problema

En un historial de miles de commits, desplazarse hasta el que se busca no es práctico. Hace falta encontrar un commit
por lo que se recuerda de él (una palabra del mensaje, quién lo hizo, el principio de su SHA, copiado de un log o de un
PR) y saltar de una coincidencia a otra. Tiene que ser igual de rápido con 50.000 commits, y sin traer el historial
entero a la interfaz.

## Criterios de aceptación

- **CA-1.** La caja de búsqueda de la barra de arriba debe encontrar los commits cuyo resumen del mensaje (la primera
  línea, la que se ve en la lista), nombre del autor o email del autor contienen el texto, o cuyo SHA empieza por él a
  partir de 4 dígitos hexadecimales.
- **CA-2.** La búsqueda no debe distinguir mayúsculas, también con letras que no son ASCII (`BÚSQUEDA` encuentra
  `búsqueda`). Los espacios alrededor del texto no cuentan, y un texto vacío no encuentra nada.
- **CA-3.** Al escribir, Delfos debe saltar a la primera coincidencia desde el commit seleccionado (incluido), o desde
  arriba si no hay ninguno, seleccionarla y abrir su detalle. Una selección que sigue coincidiendo mientras se afina el
  texto se queda donde está.
- **CA-4.** Enter y Mayús+Enter, F3 y Mayús+F3 (también con el foco fuera de la caja) y los botones ▲ ▼ de la caja deben
  ir a la coincidencia siguiente y a la anterior desde el commit seleccionado, y dar la vuelta al llegar al final o al
  principio.
- **CA-5.** La caja debe decir cuál es de cuántas (`3 de 120`) cuando la selección es una coincidencia; si no, cuántas
  hay (`120 resultados`), o «Sin resultados».
- **CA-6.** Las filas visibles deben marcar el texto encontrado en el resumen y en el autor, y el principio del SHA si
  coincide.
- **CA-7.** Ctrl+F debe llevar el foco a la caja y seleccionar lo que tenga escrito, en vez de abrir la barra de
  búsqueda de la WebView. Escape en la caja debe borrar la búsqueda y devolver el foco al grafo.
- **CA-8.** Con 50.000 commits, cada búsqueda debe tardar del orden de 10 ms en el núcleo, y a la interfaz solo deben
  llegarle cuántos commits coinciden y a cuál saltar.
- **CA-9.** Si se escribe deprisa, solo debe contar la respuesta a la última búsqueda.
- **CA-10.** Abrir o recargar un repositorio debe borrar la búsqueda. Desde la
  [spec 0016](0016-recarga-automatica.md), recargar la conserva y pone al día su contador; abrir otro repositorio la
  sigue borrando.

## Fuera de alcance

- Buscar en el cuerpo del mensaje, en el committer, en los nombres de fichero o en el contenido de los cambios
  (`git log -S`).
- Expresiones regulares y operadores (`author:`, rangos de fechas).
- Filtrar la lista para ver solo los commits que coinciden: la búsqueda salta, no oculta.

## Decisiones

- **El núcleo recorre el historial que ya tiene en memoria** en cada búsqueda y solo devuelve el total y la siguiente
  coincidencia ([ADR 0014](../adr/0014-busqueda-en-el-nucleo.md)). La UI no guarda la lista de coincidencias.
- **Saltar, no filtrar**: el grafo sigue entero y con sus carriles, que es lo que da contexto al commit encontrado.
- **150 ms de espera** al escribir antes de buscar, y el resultado de una búsqueda vieja se descarta.
- **El SHA, solo por su principio y desde 4 dígitos**, como las abreviaturas de git; con menos coincidiría casi todo.
- **Marcar en la UI** con la misma regla que el núcleo, solo en las filas visibles. Si pasar a minúsculas cambia la
  longitud del texto (algunas letras fuera del ASCII), no se marca nada antes que marcar mal.

## Diseño

`search.rs` añade `History::search(texto, desde, adelante)`, que devuelve `total` y `hit` (fila e índice de la
coincidencia). El comando `search` de Tauri lo sirve. `App.svelte` tiene la caja, la espera y los atajos;
`search.ts` calcula las marcas (`marks`, `shaMark`), desde dónde dar el siguiente paso (`stepStart`) y el contador
(`counter`), y `GraphView.svelte` pinta las marcas con su prop `find`.

## Entregado en

- [AlexandreColl/delfos#17](https://github.com/AlexandreColl/delfos/pull/17).

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | Rust, `search.rs`: `message_ignoring_case`, `author_name_or_email`, `start_of_the_sha_from_four_digits`. Vitest, `search.test.ts`: *matches the start of the SHA from four digits* |
| CA-2 | Rust, `search.rs`: `message_ignoring_case`, `non_ascii_text_ignoring_case`, `spaces_around_are_ignored_and_empty_finds_nothing` |
| CA-3 | Vitest, `search.test.ts`: *starts from the first row going down and the last going up without a selection*. A mano: la selección y el detalle al escribir |
| CA-4 | Rust, `search.rs`: `forward_from_a_row_and_around_the_end`, `backward_from_a_row_and_around_the_start`, `empty_history`. Vitest, `search.test.ts`: *starts after the selection going down and before it going up, around the ends*. A mano: Enter, Mayús+Enter, F3, Mayús+F3 y los botones |
| CA-5 | Vitest, `search.test.ts`: *says which result is selected, how many there are, or that there are none* |
| CA-6 | Vitest, `search.test.ts`: *marks every occurrence, ignoring case*, *marks text that is not ASCII, ignoring case*, *ignores the spaces around the query*, *keeps the text whole when there is nothing to mark*, *marks the whole text and occurrences next to each other*, *marks nothing when lowercase changes the length of the text* |
| CA-7 | A mano |
| CA-8 | `examples/load.rs -- <repo> <texto>` sobre el repositorio sintético de 50.000 commits: ~12 ms con texto ASCII y ~20 ms con acentos |
| CA-9 | A mano, escribiendo deprisa |
| CA-10 | A mano |
