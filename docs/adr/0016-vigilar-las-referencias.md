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
- **En Windows, los avisos del sistema bloquean la carpeta.** Para avisar de los cambios (`ReadDirectoryChangesW`),
  Windows necesita tener abierta la carpeta vigilada, y mientras lo está no se puede renombrar, mover ni borrar la
  carpeta que la contiene: el repositorio quedaría atado a Delfos. Esos avisos tampoco llegan en las unidades de red
  ni en las rutas de WSL.
- **Hasta ahora la UI siempre pregunta** y el núcleo responde: ningún dato va hacia la UI sin que ella lo pida.

## Decisión

- **El núcleo mira cada 300 ms la fecha y el tamaño de los ficheros que cambian lo que se ve**, en la carpeta común
  del repositorio: `HEAD`, `packed-refs`, `config`, las ramas, las ramas remotas y los tags sueltos, y el `HEAD` de
  cada worktree, sin los `.lock`. Lo hace desde su propio hilo y no deja nada abierto entre una mirada y la siguiente.
- **Agrupa las ráfagas**: tras un cambio, avisa cuando una mirada encuentra todo igual que la anterior.
- **Los comandos pasan el aviso a la UI con un evento de Tauri**, `repo-changed`, sin datos. La UI decide cuándo
  recargar (si ya está leyendo, al terminar) y pide lo que necesita con comandos, como siempre.
- **Una huella de las referencias decide si hay que leer.** Antes de leer el historial, el núcleo calcula una huella de
  `HEAD`, las ramas, los tags, el `HEAD` de cada worktree y la configuración, y la compara con la del historial que se
  ve. Si es la misma, no lee nada.
- **La UI también comprueba la huella al recibir el foco**, por si se perdió un cambio (un sistema de ficheros que
  guarda la fecha con poca precisión).

## Alternativas descartadas

- **Los avisos del sistema, con el crate `notify`** (`ReadDirectoryChangesW` en Windows, inotify en Linux, FSEvents en
  macOS). Fue la primera opción: avisan al momento y no gastan nada mientras no cambia nada. Al probarla, Windows no
  dejaba renombrar la carpeta del repositorio con Delfos abierto, y no funcionan en unidades de red.
- **Comprobar la huella cada pocos segundos.** Leería el contenido de todas las referencias en cada vuelta (miles de
  ficheros en un repositorio con muchos tags sueltos) y tardaría hasta la siguiente. Mirar la fecha y el tamaño cuesta
  mucho menos: en Windows la lista de una carpeta ya los trae, sin abrir cada fichero.
- **Comprobar solo al recibir el foco**, como hacen otros clientes. Es lo más simple, pero no sirve para el caso más
  común: Delfos a la vista en otro monitor mientras se trabaja en la terminal.
- **Vigilar desde la UI con el plugin `fs` de Tauri.** Daría a la WebView acceso al sistema de ficheros y llevaría a
  TypeScript la lista de ficheros y la huella, lejos del núcleo, que es quien sabe qué es una referencia.
- **Vigilar toda `.git`.** Recargaría con cada `git status` y durante todo un fetch.
- **Mandar el historial nuevo con el evento.** Rompería la regla de que el historial no cruza el puente entero
  ([ADR 0006](0006-ventanas-de-filas.md)), y la UI no podría esperar a terminar lo que esté leyendo.

## Consecuencias

- **A favor.**
  - La vista está al día sin pulsar nada, y el repositorio se puede renombrar, mover o borrar con Delfos abierto.
  - Funciona igual en todas las plataformas y en unidades de red, sin dependencias nuevas.
  - Lo que deja las referencias igual no recarga, y una ráfaga se lee una vez.
- **En contra.**
  - Un hilo por ventana que mira unas decenas de ficheros cada 300 ms, aunque no cambie nada. Con miles de
    referencias sueltas es más trabajo, hasta que git las empaqueta.
  - Un cambio tarda hasta 600 ms en notarse: una mirada para verlo y otra para saber que ha acabado.
  - El evento es un camino nuevo del núcleo a la UI. Se mitiga dejándolo en un solo evento sin datos: lo que hay que
    hacer con él sigue pasando por los comandos de siempre.
  - Recargar vuelve a leer todo el historial. En un repositorio enorme que cambia a menudo se nota; la huella y el
    agrupar las ráfagas lo reducen a los cambios de verdad.

## Cuándo revisarla

- Si recargar un repositorio grande pasa de un segundo con la caché caliente, toca leer solo lo nuevo (la carga
  incremental de la Fase 5).
- Si mirar cada 300 ms se nota en la batería o con muchísimas referencias sueltas: mirar más despacio con la ventana
  detrás, o usar los avisos del sistema donde no bloquean la carpeta (Linux, macOS).

## Revisiones

- **2026-12-23.** Hay un vigilante por pestaña con un repositorio leído, no uno por ventana, y el evento
  `repo-changed` dice de qué pestaña es. La UI solo recarga la que se ve; las demás comprueban su huella al elegirlas:
  ver [0017](0017-varios-repositorios-en-una-ventana.md).
- **2026-12-24.** Se vigila también la lista de stashes, `logs/refs/stash`, y entra en la huella: Delfos los enseña
  desde la [spec 0018](../specs/0018-stashes.md). Es el único reflog que cuenta. No basta con `refs/stash`, que se queda
  igual al borrar uno que no es el último.
