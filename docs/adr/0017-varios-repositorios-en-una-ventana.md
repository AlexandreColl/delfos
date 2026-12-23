# 0017 · Una sola ventana, con varios repositorios abiertos a la vez en el backend

- **Estado:** Aceptada
- **Fecha:** 2026-12-23

## Contexto

Delfos tiene un repositorio abierto cada vez. Para ver varios hay que cerrar uno y abrir otro, o lanzar Delfos varias
veces. Las pestañas ([spec 0017](../specs/0017-pestanas.md)) piden pasar de uno a otro sin perder dónde se estaba. Las
fuerzas en juego:

- **El backend guarda un solo historial** ([ADR 0006](0006-ventanas-de-filas.md)), y todos los comandos actúan sobre
  él. Abrir otro repositorio lo sustituye.
- **Leer un historial cuesta**: de décimas de segundo a varios segundos en los más grandes
  ([architecture.md](../architecture.md#5-rendimiento-y-escalado)). Volver a leerlo en cada cambio de pestaña se
  notaría.
- **Un historial en memoria también cuesta**: cientos de MB con 500.000 commits (estimado, sin medir).
- **Las lecturas y los cambios de rama van en otro hilo.** Pueden acabar cuando ya se está en otra pestaña, o cuando la
  suya se ha cerrado.
- **Cada vez que se lanza Delfos es un proceso aparte**, pero todos comparten el `localStorage`, donde se recuerdan
  las pestañas.

## Decisión

- **El backend tiene un repositorio por pestaña**, cada uno con su ruta, su historial y su vigilante. Se quedan en
  memoria hasta que se cierra la pestaña.
- **La UI da un identificador a cada pestaña y lo manda en todos los comandos.** El backend no sabe cuál se está viendo.
  Una respuesta es siempre de la pestaña que la pidió, y si esa ya se cerró, se descarta.
- **El evento `repo-changed` dice de qué pestaña es.** La UI solo recarga la que se ve; las demás comprueban su huella
  al elegirlas ([ADR 0016](0016-vigilar-las-referencias.md)).
- **Hay una sola ventana.** Con Delfos abierto, volver a lanzarlo trae delante su ventana y le pasa la ruta, si la hay,
  con el plugin `single-instance` de Tauri.

## Alternativas descartadas

- **Un solo repositorio en el backend, y volver a leer al cambiar de pestaña.** No cambia los comandos ni gasta más
  memoria, pero cada cambio de pestaña costaría una lectura entera.
- **La ruta como identificador.** Ahorra uno, pero al cerrar una pestaña y volver a abrir su repositorio, una lectura de
  la primera acabaría en la segunda.
- **Una WebView por pestaña.** Cada una tendría su estado sin tocar la UI, pero gastaría mucha más memoria, el tema y
  los anchos habría que sincronizarlos, y en Tauri varias WebViews en una ventana todavía es una función inestable.
- **Una ventana por repositorio, como ahora.** No hay que hacer nada, pero es justo el problema: buscar la ventana buena
  en la barra de tareas.
- **Pestañas en varias ventanas.** Permite ver dos repositorios a la vez, pero hay que decidir qué pestañas son de cada
  ventana y cuáles vuelven al arrancar, y las dos se pisarían lo guardado.

## Consecuencias

- **A favor.**
  - Volver a una pestaña es inmediato, y se puede usar una mientras otra se lee.
  - El núcleo no cambia: ya recibe la ruta o el historial en cada llamada.
  - Un solo proceso y una sola WebView para todos los repositorios, y nadie más escribe en lo guardado.
- **En contra.**
  - La memoria crece con cada pestaña leída, sin un máximo. Se mitiga leyendo cada una solo la primera vez que se elige,
    y soltando su historial al cerrarla.
  - Un hilo por pestaña leída que mira sus referencias cada 300 ms, también en las de detrás.
  - Ya no se pueden ver dos repositorios a la vez lanzando Delfos dos veces.
  - Una dependencia más, el plugin `single-instance`, que mantiene el equipo de Tauri.

## Cuándo revisarla

- Si con cinco pestañas Delfos pasa de 1 GB de memoria: soltar el historial de las que llevan un rato detrás y volver a
  leerlo al elegirlas.
- Si se echa en falta ver dos repositorios a la vez: pasar una pestaña a otra ventana del mismo proceso. El estado por
  pestaña ya lo permite.
