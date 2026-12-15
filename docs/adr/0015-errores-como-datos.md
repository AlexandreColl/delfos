# 0015 · El núcleo devuelve los errores como datos y la UI los escribe

- **Estado:** Aceptada
- **Fecha:** 2026-12-15

## Contexto

Los errores del núcleo (`Error` al leer el repositorio y `SwitchError` al cambiar de rama) y los de los comandos de
Tauri se escriben en castellano en Rust, con `thiserror`, y cruzan el puente como texto. La UI los enseña tal cual.

La interfaz va a estar en catalán, castellano e inglés ([spec 0015](../specs/0015-idiomas.md)). Las fuerzas en juego:

- **Los textos de la UI están en la UI.** Allí se elige el idioma y allí están los diccionarios.
- **Hay unos 15 errores**, y varios llevan datos: la rama, la ruta del worktree, los ficheros con cambios o cuántos
  commits se perderían.
- **Parte del texto no es de Delfos**: lo que dicen gitoxide o git cuando algo falla. Está en inglés y no se traduce.
- **Los tests del núcleo** comprueban hoy los errores buscando frases en castellano.

## Decisión

- **Cada error es una variante con un código y sus datos**, y cruza el puente como `{ code, detail }`: por ejemplo
  `{ "code": "local-changes", "detail": ["src/main.rs"] }` o `{ "code": "in-other-worktree", "detail": { "branch":
  "main", "path": "C:\\wt" } }`. Los códigos van en kebab-case.
- **La UI escribe el texto** de cada código en el idioma elegido (`errorText`). Cuando el error trae el detalle
  técnico de gitoxide o de git, lo añade tal cual detrás.
- **Los comandos de Tauri** devuelven esos errores en vez de texto. Sus propios fallos (no hay repositorio abierto, un
  hilo que no termina) son variantes más del mismo tipo.
- **El `Display` de los errores pasa a inglés** y solo sirve para registros y depuración: nunca llega a la pantalla.
  Los tests comparan variantes, no frases.

## Alternativas descartadas

- **Pasar el idioma al núcleo y escribir allí el texto.** Habría textos en dos sitios, en Rust y en TypeScript, y un
  parámetro más en cada comando, para cambiar de idioma sin poder reescribir un error ya enseñado.
- **Traducir en la UI el texto en castellano que manda el núcleo**, buscando patrones. Se rompe en cuanto cambia una
  frase, y los datos del error habría que sacarlos del texto.
- **Dejar los errores en castellano.** La interfaz mezclaría idiomas justo en los mensajes que más hay que entender.

## Consecuencias

- **A favor.**
  - El núcleo no tiene textos para la pantalla: solo datos, como el resto de lo que cruza el puente.
  - Un error ya enseñado se vuelve a escribir al cambiar de idioma, porque la UI guarda el código y no el texto.
  - Los tests del núcleo comprueban qué error sale, no cómo se escribe.
- **En contra.**
  - Los tipos de error están dos veces, en Rust y en TypeScript, como los demás tipos del puente. Se mitiga con un
    tipo cerrado en TypeScript: un código sin texto en un idioma no compila.
  - Un error nuevo pide su texto en los tres diccionarios.

## Cuándo revisarla

Si el núcleo se usara fuera de Delfos (otra interfaz, una línea de comandos), sus errores necesitarían un texto
propio: el `Display` en inglés sería ese texto, sin cambiar lo que cruza el puente.
