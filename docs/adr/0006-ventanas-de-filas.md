# 0006 · El historial vive en el backend y la UI pide ventanas de filas

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

Entre Rust y la WebView, los datos viajan serializados en JSON. Un repositorio de 500.000 commits, con sus textos y
segmentos, son cientos de megas: mandarlo de golpe bloquearía la interfaz y duplicaría la memoria. En pantalla, sin
embargo, nunca caben más de unas decenas de filas.

## Decisión

- `open_repo` carga el historial en un hilo aparte y lo guarda en el estado de la app (`Mutex<Option<Arc<History>>>`).
  A la interfaz solo le devuelve un resumen: número de filas, ancho en carriles y `HEAD`.
- `get_rows(start, count)` devuelve una porción de filas ya calculadas.
- En la interfaz, `RowStore` pide **bloques de 256 filas** según la ventana visible más 20 filas de margen, no repite
  peticiones en curso y guarda los bloques en un `SvelteMap` reactivo: cuando llega un bloque, solo se repintan sus
  filas.
- Cada repositorio abierto tiene su propio `RowStore`, así que una respuesta tardía del anterior nunca se mezcla.

## Alternativas descartadas

- **Mandar todo el historial al abrir.** Sencillo, pero el coste crece con el repositorio y la interfaz se congela
  mientras llega.
- **Canales de Tauri con datos binarios.** Más eficientes que JSON, pero con bloques de 256 filas el JSON no es el
  cuello de botella; se puede adoptar más adelante sin cambiar la interfaz de `RowStore`.
- **Una fila por petición.** Demasiadas idas y vueltas al hacer scroll rápido.

## Consecuencias

- **A favor.** El coste de abrir y de hacer scroll no depende del tamaño del repositorio; la memoria de la WebView se
  queda en lo que se ha visto.
- **En contra.**
  - Al hacer scroll muy rápido aparecen filas de esqueleto durante unos milisegundos.
  - Los bloques ya cargados no se liberan; en una sesión larga sobre un repositorio enorme la WebView acaba guardando
    lo recorrido.

## Cuándo revisarla

Si al medir el scroll los bloques tardan en llegar de forma visible, se probarían los canales binarios de Tauri o
bloques más grandes. Si la memoria de la WebView crece demasiado, se liberarían los bloques lejanos.

## Revisiones

- **2026-12-23.** El backend guarda un historial por pestaña, no uno solo, y cada petición dice de qué pestaña es: ver
  [0017](0017-varios-repositorios-en-una-ventana.md).
