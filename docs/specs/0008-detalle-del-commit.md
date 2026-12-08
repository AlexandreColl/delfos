# 0008 · Panel de detalle del commit

- **Estado:** Implementada (v0.3.0; CA-2 y CA-6 cambiaron y CA-9 llegó en *Unreleased*, para v0.4.0)
- **Fecha:** 2026-12-07, escrita después del código

## Problema

Una fila de la lista solo cabe el resumen del mensaje, el autor, la fecha relativa y el SHA corto. Para entender un
commit hace falta el mensaje entero, quién lo hizo y cuándo exactamente, de qué commits sale y qué ramas lo tienen,
sin salir de Delfos. Y leerlo no puede hacer más lenta la apertura de un repositorio grande.

## Criterios de aceptación

- **CA-1.** Al seleccionar un commit (con un clic, las flechas, el menú lateral o la búsqueda), Delfos debe abrir a la
  derecha un panel con su detalle. El resumen sale enseguida; el resto se lee cuando la selección se para en una fila,
  no al abrir el repositorio.
- **CA-2.** El panel debe enseñar el mensaje entero, con el título y el cuerpo. Las líneas partidas de un párrafo se
  juntan para que el texto fluya, y las líneas sangradas que siguen a un elemento de lista continúan ese elemento; las
  listas, el código sangrado y los trailers (`Co-Authored-By:`…) conservan sus saltos de línea, también con finales de
  línea de Windows.
- **CA-3.** El panel debe enseñar todas las ramas y tags que apuntan al commit.
- **CA-4.** El panel debe enseñar el autor y su fecha en la zona horaria en que se hizo el commit, como `git log`, con
  su desfase (`+01:00`), sea cual sea la zona del equipo. El committer sale solo cuando es otra persona o la fecha es
  otra (un rebase, un cherry-pick).
- **CA-5.** El panel debe enseñar los padres con su resumen; un clic en uno salta a ese commit en el grafo. Un merge
  tiene dos. Un padre que no está en el grafo (el borde de un clon superficial) sale desactivado con el tooltip «No está
  en el grafo (clon superficial)», y un commit sin padres dice «Ninguno: es el primer commit».
- **CA-6.** El panel debe enseñar el SHA completo. El SHA de la cabecera debe copiar el SHA al portapapeles, y el
  icono de copiar junto al título, el mensaje completo, también con el cuerpo plegado.
- **CA-7.** El panel debe cerrarse con ✕ o con Escape, lo que también quita la selección y devuelve el foco a la lista.
  Escape en la lista con un commit seleccionado hace lo mismo.
- **CA-8.** Pedir el detalle de un SHA que no existe o que no es un SHA debe dar un error, que el panel enseña en vez
  del detalle.
- **CA-9.** Un cuerpo que no cabe en 3 líneas debe enseñar esas 3, acabadas en «…», y «Mostrar más», que lo despliega
  entero; «Mostrar menos» lo vuelve a plegar. Un cuerpo que cabe no lleva el botón. Cada commit empieza plegado.

Los ficheros cambiados del panel están en [0009](0009-ficheros-cambiados.md).

## Fuera de alcance

- Editar el mensaje, firmar o cualquier otra escritura.
- Enlaces a la forja (GitHub, GitLab) desde el SHA o desde los números de issue del mensaje.
- Comprobar las firmas GPG o SSH del commit.

## Decisiones

- **Un comando bajo demanda**, `get_commit`, en vez de añadir el mensaje entero y los padres a cada fila: las filas
  solo llevan lo que se ve en la lista, y el historial no cruza el puente entero (regla 3 de
  [CONTRIBUTING](../../CONTRIBUTING.md)).
- **Se lee 120 ms después de que la selección se pare**, para que bajar con las flechas no lance una lectura por fila.
  Si el repositorio se recarga, se vuelve a leer, porque los padres pueden estar en otras filas.
- **Sin ADR**: un comando de lectura más, que sigue las reglas de las ventanas de filas.
- **El cuerpo, plegado a 3 líneas**: en los 340 px del panel caben unos 45 caracteres por línea, así que en 3 suele
  caber la primera frase, la que dice por qué, y la lista de ficheros queda a la vista. Si cabe o no se mide en
  pantalla, no contando caracteres. Cada commit empieza plegado, aunque el anterior se desplegara.
- **Copiar el mensaje con un icono**, el mismo que el del SHA, junto al título: un botón con texto ocupaba una línea.

## Diseño

`detail.rs` lee el commit con gitoxide y da a cada padre su sitio en el grafo (`place`), para saltar a él. El comando
`get_commit` de Tauri lo sirve. `CommitPanel.svelte` lo pinta y pliega el cuerpo largo; `detail.ts` formatea la
fecha en su zona, decide si se enseña el committer y vuelve a juntar las líneas del mensaje (`reflow`).

## Entregado en

- [AlexandreColl/delfos#12](https://github.com/AlexandreColl/delfos/pull/12).
- [AlexandreColl/delfos#20](https://github.com/AlexandreColl/delfos/pull/20): las líneas sangradas de una lista
  (CA-2), el icono de copiar (CA-6) y el cuerpo plegado (CA-9).

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | A mano: el panel al hacer clic, con las flechas, desde el menú lateral y desde la búsqueda |
| CA-2 | Rust, `tests/detail.rs`: `message_author_and_committer`, `a_title_without_body`. Vitest, `detail.test.ts`: *joins the wrapped lines of a paragraph and keeps the paragraphs*, *keeps lists, indented code and trailers on their own lines*, *carries on a list item with the indented lines that follow it*, *handles Windows line endings and a single line* |
| CA-3 | A mano |
| CA-4 | Rust, `tests/detail.rs`: `message_author_and_committer`. Vitest, `detail.test.ts`: *writes hours and minutes with a sign*, *shows the time in the zone it was recorded in, whatever the viewer zone*, *hides the committer when it is the author at the same moment*, *shows it for another person or another time* |
| CA-5 | Rust, `tests/detail.rs`: `parents_of_a_merge_with_their_place_in_the_graph`. A mano: el salto al padre |
| CA-6 | A mano: el SHA de la cabecera, y el icono junto al título con el cuerpo plegado |
| CA-7 | A mano |
| CA-8 | Rust, `tests/detail.rs`: `unknown_or_invalid_ids_are_errors` |
| CA-9 | A mano: un cuerpo largo y uno corto, desplegar y plegar, y pasar a otro commit con el cuerpo desplegado |
