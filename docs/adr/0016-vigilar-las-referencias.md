# 0016 · El núcleo vigila las referencias del repositorio y avisa a la UI para que recargue

- **Estado:** Aceptada
- **Fecha:** 2026-12-16

## Contexto

Delfos lee el repositorio al abrirlo y con el botón «Recargar». Lo que se cambia desde fuera (un commit en la
terminal, el fetch automático de un IDE) no se ve hasta recargar a mano
([spec 0016](../specs/0016-recarga-automatica.md)). Las fuerzas en juego:

- **Leer el historial cuesta**: de décimas de segundo a varios segundos en los repositorios más grandes
  ([architecture.md](../architecture.md#5-rendimiento-y-escalado)). Recargar de más se nota.
- **En `.git` se escribe mucho que no cambia lo que se ve.** `git status` reescribe el índice, un fetch escribe miles
  de objetos, y cada operación deja su reflog.
- **Lo que sí cambia lo que se ve llega a ráfagas.** Git escribe cada referencia en un `.lock` y lo renombra, y un
  rebase o un fetch mueven muchas seguidas. Hay cambios que dejan las referencias igual: `git gc` las empaqueta en
  `packed-refs`, y el cambio de rama que hace Delfos ya recarga.
- **Windows no avisa de los cambios en todas partes**: en las unidades de red y en las rutas de WSL los avisos fallan
  o no llegan.
- **Hasta ahora la UI siempre pregunta** y el núcleo responde: ningún dato va hacia la UI sin que ella lo pida.

## Decisión

- **El núcleo vigila la carpeta común del repositorio** con el crate `notify` (`ReadDirectoryChangesW` en Windows,
  inotify en Linux, FSEvents en macOS), y filtra por ruta: solo `HEAD`, `packed-refs`, `config`, `refs/heads`,
  `refs/remotes`, `refs/tags` y el `HEAD` de cada worktree, sin los `.lock`.
- **Agrupa las ráfagas**: avisa 300 ms después del último cambio, desde su propio hilo.
- **Los comandos pasan el aviso a la UI con un evento de Tauri**, `repo-changed`, sin datos. La UI decide cuándo
  recargar (si ya está leyendo, al terminar) y pide lo que necesita con comandos, como siempre.
- **Una huella de las referencias decide si hay que leer.** Antes de leer el historial, el núcleo calcula una huella de
  `HEAD`, las ramas, los tags, el `HEAD` de cada worktree y la configuración, y la compara con la del historial que se
  ve. Si es la misma, no lee nada.
- **La UI también comprueba la huella al recibir el foco**, para cuando la vigilancia no funciona o se pierde un aviso.

## Alternativas descartadas

- **Comprobar la huella cada pocos segundos, sin vigilar.** No necesita dependencias y funciona en unidades de red,
  pero lee las referencias sin parar (miles de ficheros en un repositorio con muchos tags sueltos), gasta batería y
  tarda hasta el siguiente intervalo.
- **Comprobar solo al recibir el foco**, como hacen otros clientes. Es lo más simple, pero no sirve para el caso más
  común: Delfos a la vista en otro monitor mientras se trabaja en la terminal.
- **Vigilar desde la UI con el plugin `fs` de Tauri.** Daría a la WebView acceso al sistema de ficheros y llevaría a
  TypeScript el filtro y la huella, lejos del núcleo, que es quien sabe qué es una referencia.
- **Vigilar toda `.git` sin filtrar.** Recargaría con cada `git status` y durante todo un fetch.
- **Mandar el historial nuevo con el evento.** Rompería la regla de que el historial no cruza el puente entero
  ([ADR 0006](0006-ventanas-de-filas.md)), y la UI no podría esperar a terminar lo que esté leyendo.

## Consecuencias

- **A favor.**
  - La vista está al día sin pulsar nada, y vigilar no cuesta nada mientras no cambia nada.
  - Lo que deja las referencias igual no recarga, y una ráfaga se lee una vez.
  - La comprobación al recibir el foco cubre las carpetas que no se pueden vigilar.
- **En contra.**
  - Una dependencia más (`notify`) y un hilo por ventana.
  - El evento es un camino nuevo del núcleo a la UI. Se mitiga dejándolo en un solo evento sin datos: lo que hay que
    hacer con él sigue pasando por los comandos de siempre.
  - Recargar vuelve a leer todo el historial. En un repositorio enorme que cambia a menudo se nota; la huella y el
    agrupar las ráfagas lo reducen a los cambios de verdad.

## Cuándo revisarla

- Si recargar un repositorio grande pasa de un segundo con la caché caliente, toca leer solo lo nuevo (la carga
  incremental de la Fase 5).
- Si `notify` falla en alguna plataforma, se puede comprobar la huella cada pocos segundos solo allí.
