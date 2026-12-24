# 0016 · Recarga automática

- **Estado:** Implementada (v0.5.0)
- **Fecha:** 2026-12-16
- **ADR:** [0016](../adr/0016-vigilar-las-referencias.md)

## Problema

Delfos lee el repositorio al abrirlo y cuando se pulsa «Recargar». Si se hace un commit o se cambia de rama en la
terminal, o el IDE hace su fetch automático, Delfos sigue enseñando lo de antes hasta que alguien se acuerda de
recargar. Y recargar empieza de cero: borra la selección, la búsqueda y el diff que se estaban mirando.

## Criterios de aceptación

- **CA-1.** Cuando cambian desde fuera las ramas, los tags o `HEAD` del repositorio abierto (un commit, un cambio de
  rama, un fetch, un rebase, crear o borrar una rama o un tag), Delfos debe darse cuenta solo y empezar a leerlo en
  menos de un segundo desde que acaba el cambio. Una operación que cambia muchas referencias seguidas (un rebase, un
  fetch) se lee una vez, no a cada referencia.
- **CA-2.** También debe enterarse de lo que se ve en el menú lateral y no es una referencia: cambiar de rama en otro
  worktree, añadir o quitar un worktree, y la configuración (la rama que sigue cada una, git flow).
- **CA-3.** No debe recargar con lo que no cambia lo que se ve: el índice y los ficheros de trabajo (`git status`,
  `git add`), los objetos, los reflogs de las ramas y de `HEAD`, `FETCH_HEAD` u `ORIG_HEAD`, ni un cambio que deja las
  referencias como estaban (`git gc`, `git pack-refs`, un fetch sin novedades). Tampoco por un cambio de rama hecho
  desde Delfos, que ya recarga. Los stashes, que Delfos enseña desde la [spec 0018](0018-stashes.md), sí recargan.
- **CA-4.** Al recargar, sola o con el botón «Recargar», Delfos debe conservar lo que se ve:
  - el commit seleccionado sigue seleccionado, en su fila nueva, con su panel y el diff que hubiera abierto;
  - la búsqueda sigue escrita y su contador se pone al día, sin mover la selección;
  - la lista no salta: el commit de arriba de la vista sigue arriba. Si la vista estaba arriba del todo, sigue arriba,
    y los commits nuevos aparecen encima;
  - el menú lateral conserva sus secciones abiertas y su filtro, y el foco sigue donde estaba (por ejemplo, en la caja
    de búsqueda mientras se escribe).
- **CA-5.** Si el commit seleccionado ya no está en el historial (un rebase, un reset, una rama borrada), se cierran su
  panel y su diff. Si el que estaba arriba de la vista ya no está, la lista se queda donde estaba.
- **CA-6.** Vigilar no debe impedir renombrar, mover ni borrar la carpeta del repositorio mientras Delfos lo enseña.
  Si recargar falla (la carpeta se borró o se movió), Delfos debe decir por qué y seguir enseñando lo que había; si
  vuelve a poder leerlo (la carpeta vuelve a su sitio), el aviso se quita solo.
- **CA-7.** Abrir otro repositorio empieza de cero, sin selección ni búsqueda; desde la [spec 0017](0017-pestanas.md)
  lo hace en su pestaña, y las demás se quedan como estaban. Cambiar de rama desde Delfos recarga como en el CA-4 y,
  como hasta ahora, lleva la vista al nuevo `HEAD`, que queda seleccionado.
- **CA-8.** Al volver a la ventana de Delfos, también debe comprobar si algo ha cambiado, por si se perdió un cambio.
  Si no ha cambiado nada, no vuelve a leer el historial.
- **CA-9.** Con varios repositorios abiertos, cada uno en su pestaña desde la [spec 0017](0017-pestanas.md), el que se
  ve debe estar al día, y los demás ponerse al día al elegirlos.

## Fuera de alcance

- Los cambios sin commit (el índice y el directorio de trabajo): Delfos no los enseña.
- Decir qué ha cambiado («3 commits nuevos»): la lista se pone al día en silencio.
- Leer solo lo nuevo. Se vuelve a leer el historial entero, como hace el botón; la carga incremental sigue en la Fase 5
  del [ROADMAP](../../ROADMAP.md).

## Decisiones

- **El núcleo vigila las referencias y la UI decide cuándo recargar**
  ([ADR 0016](../adr/0016-vigilar-las-referencias.md)). Se vigila la carpeta común del repositorio, la misma para todos
  sus worktrees. Solo cuentan `HEAD`, `packed-refs`, `config`, `refs/heads`, `refs/remotes`, `refs/tags`, la lista de
  stashes (`logs/refs/stash`) y el `HEAD` de cada worktree; los `.lock` no.
- **Se mira cada 300 ms la fecha y el tamaño de esos ficheros**, en vez de pedir al sistema que avise: en Windows, sus
  avisos dejan la carpeta abierta y no se podría renombrar ni borrar. Se avisa cuando, tras un cambio, una mirada lo
  encuentra todo igual, para leer una vez lo que git escribe de golpe.
- **Una huella de las referencias** (`HEAD`, ramas, tags, stashes, el `HEAD` de cada worktree y la configuración) se
  compara antes de leer el historial con la del historial que se ve. Si es la misma, no se lee: así no recargan
  `git gc`, un fetch sin novedades ni el cambio de rama que acaba de hacer Delfos.
- **El botón «Recargar» conserva lo mismo que la recarga automática** y lee siempre, sin mirar la huella, por si cambió
  algo que ella no ve.
- **Se conserva por commit, no por fila**: un commit nuevo arriba mueve todas las filas. El núcleo dice en qué fila
  está ahora un commit.
- **Recarga también con la ventana detrás**, para que al volver ya esté al día. Una pestaña de detrás, no: espera a que
  la elijan ([spec 0017](0017-pestanas.md)).
- **La recarga automática no cuenta como abrir el repositorio**: no lo sube en la lista de recientes
  ([spec 0013](0013-repositorios-recientes.md)). El botón «Recargar» sí, como hasta ahora.
- Cambia el CA-10 de la [spec 0001](0001-abrir-un-repositorio.md) y su fuera de alcance (había que pulsar
  «Recargar»), y el CA-10 de la [spec 0011](0011-busqueda.md): recargar ya no borra la búsqueda, abrir otro
  repositorio sí.

## Diseño

- **Núcleo.** `watch.rs`: `watch(ruta, aviso)` mira la fecha y el tamaño de esos ficheros cada 300 ms, desde su propio
  hilo, y llama al aviso cuando han cambiado y dejan de cambiar. `refs_state(ruta)` calcula la huella.
- **Comandos.** `open_repo` guarda en su pestaña, con el historial, su huella y el vigilante; cada aviso llega a la UI
  como el evento `repo-changed`, que solo dice la pestaña. `refresh` lee el historial solo si la huella ha cambiado, y
  `row_of(id)` dice la fila de un commit.
- **UI.** `RepoView.svelte` escucha `repo-changed` y el foco de la ventana, y llama a `refresh`. Recargar guarda el
  commit seleccionado y el de arriba de la vista, y los vuelve a buscar con `row_of`; `GraphView.svelte` desplaza la
  lista para que el de arriba no se mueva. Una recarga cada vez: un aviso que llega mientras se lee se comprueba al
  terminar.

## Entregado en

- [AlexandreColl/delfos#30](https://github.com/AlexandreColl/delfos/pull/30): esta spec y la ADR 0016.
- [AlexandreColl/delfos#31](https://github.com/AlexandreColl/delfos/pull/31): el vigilante y la huella en el núcleo,
  los comandos y el evento, y la recarga que conserva lo que se ve.

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | Rust, `tests/watch.rs`: *a commit from outside is noticed*, *many references written at once are noticed once* |
| CA-2 | Rust, `tests/watch.rs`: *a switch in another worktree is noticed*, *the configuration changes the fingerprint* |
| CA-3 | Rust, `watch.rs`: *watches only what changes the view*; `tests/watch.rs`: *the index and the working tree are not noticed*, *packing the references keeps the fingerprint* |
| CA-4 | Vitest: *keeps the top commit in place, and the top of the list at the top*. A mano: con un commit seleccionado, un diff abierto y una búsqueda, hacer un commit en la terminal |
| CA-5 | A mano: con el último commit seleccionado, `git reset --hard HEAD~1` en la terminal |
| CA-6 | A mano: con Delfos abierto, renombrar la carpeta del repositorio, pulsar «Recargar» y devolverla a su sitio |
| CA-7 | A mano: cambiar de rama desde el menú lateral con una búsqueda escrita |
| CA-8 | A mano: volver a la ventana sin cambios no lee el historial; con un cambio, sí |
| CA-9 | A mano: dos pestañas, un commit en la terminal en el repositorio de la de detrás, y elegirla |
