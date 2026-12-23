# 0017 · Pestañas

- **Estado:** Implementada (*Unreleased*)
- **Fecha:** 2026-12-23
- **ADR:** [0017](../adr/0017-varios-repositorios-en-una-ventana.md)

## Problema

Delfos enseña un repositorio cada vez. Quien trabaja con varios tiene que cerrar uno para ver otro, y al volver ha
perdido dónde estaba: el commit seleccionado, la búsqueda y la posición de la lista. La otra salida es lanzar Delfos
varias veces y buscar la ventana buena en la barra de tareas.

## Criterios de aceptación

- **CA-1.** Arriba de la ventana debe haber una franja con una pestaña por repositorio abierto, con el nombre de su
  carpeta y la ruta completa en el tooltip, y un **+** a la derecha de la última. La franja se ve siempre, también con
  una sola pestaña. Todo lo que hay debajo (la barra, el menú lateral, el grafo, el panel, el diff y la búsqueda) es
  solo del repositorio de la pestaña elegida, y el título de la ventana lleva su nombre.
- **CA-2.** Al elegir otra pestaña, Delfos debe enseñarla como se dejó: el commit seleccionado con su panel y su diff,
  la búsqueda, la posición de la lista y el filtro y las secciones del menú lateral. Si el repositorio no ha cambiado,
  no vuelve a leerlo.
- **CA-3.** El **+** debe abrir una pestaña nueva y vacía a la derecha de todas, y dejarla elegida. En ella están
  «Abrir repositorio…» y la lista de recientes; el repositorio que se elija se abre en esa misma pestaña.
- **CA-4.** Si el repositorio que se elige ya está abierto en otra pestaña, Delfos debe ir a ella en vez de repetirlo, y
  la pestaña vacía se cierra. Dos rutas son el mismo repositorio con la regla del CA-3 de la
  [spec 0013](0013-repositorios-recientes.md).
- **CA-5.** Abrir un worktree desde el menú lateral debe abrirlo en una pestaña nueva, con la vista en su `HEAD`, o ir a
  la suya si ya la tiene. La pestaña en la que se estaba no cambia.
- **CA-6.** La **✕** de una pestaña, o un clic con el botón central, debe cerrar solo esa. Si era la elegida, pasa a
  estarlo la de su derecha o, si no hay, la de su izquierda. Al cerrar la última queda una pestaña vacía.
- **CA-7.** Al arrancar deben volver las pestañas que había al cerrar Delfos, en el mismo orden y con la misma elegida.
  Solo se lee esa; las demás se leen la primera vez que se eligen. Las vacías no se recuerdan.
- **CA-8.** Al arrancar con una ruta en la línea de comandos, deben volver las pestañas y quedar elegida la de esa ruta,
  que se añade si no estaba.
- **CA-9.** Si un repositorio no se puede abrir (la carpeta se borró o se movió), Delfos debe decir por qué en su
  pestaña, que se queda para reintentarlo o cerrarla. Las demás siguen funcionando.
- **CA-10.** La pestaña elegida se pone al día sola, como en la [spec 0016](0016-recarga-automatica.md). Un repositorio
  que cambia en una pestaña de detrás no se lee en ese momento: al elegirla, Delfos comprueba si ha cambiado y lo pone
  al día conservando lo que se veía.
- **CA-11.** Mientras un repositorio se lee o cambia de rama, se debe poder pasar a otra pestaña y usarla. El resultado,
  el aviso o el error salen en la pestaña que los pidió, nunca en otra.
- **CA-12.** Con el teclado: Ctrl+T abre una pestaña, Ctrl+W cierra la elegida, y Ctrl+Tab y Ctrl+Mayús+Tab pasan a la
  siguiente y a la anterior, dando la vuelta. A la franja se llega con Tab, y las flechas se mueven por ella.
- **CA-13.** Si no caben, las pestañas se estrechan hasta un mínimo, con el nombre recortado, y después la franja se
  desplaza en horizontal. La elegida y el **+** están siempre a la vista.
- **CA-14.** El tema, el idioma, el ancho del menú lateral, si está oculto, y los anchos de las columnas son los mismos
  en todas las pestañas.
- **CA-15.** Si Delfos ya está abierto, volver a lanzarlo debe traer delante su ventana, también si estaba minimizada,
  sin abrir otra. Si se lanza con una ruta, queda elegida la pestaña de esa ruta, que se añade si no estaba.

## Fuera de alcance

- Cambiar el orden de las pestañas arrastrándolas, o fijarlas.
- Volver a abrir la última que se cerró: está la primera en los recientes de una pestaña nueva.
- El mismo repositorio en dos pestañas, o ver dos repositorios a la vez, uno al lado del otro o en dos ventanas.
- Avisar en una pestaña de detrás de que su repositorio ha cambiado.

## Decisiones

- **Como en un navegador**: la franja arriba, el **+** a la derecha y la **✕** en cada pestaña, sin nada que aprender.
- **Otro repositorio solo se abre con el +.** «Abrir repositorio…» y los recientes pasan de la barra a la pestaña
  nueva: una sola forma de hacerlo es más intuitiva, y así abrir un repositorio nunca sustituye al que se está viendo.
  Los worktrees del que se ve se siguen abriendo desde su menú lateral. Los ajustes (⚙) siguen en la barra, también con
  una pestaña vacía.
- **Una sola ventana.** Con pestañas, una segunda ventana solo repetiría las mismas y las dos se pisarían lo guardado.
  A cambio, ya no se pueden ver dos repositorios a la vez lanzando Delfos dos veces.
- **Los recientes de la pestaña nueva incluyen los que ya están abiertos**: elegir uno lleva a su pestaña.
- **Cada pestaña guarda su historial en memoria** hasta que se cierra, para que volver a ella sea inmediato. No hay un
  máximo de pestañas: con repositorios de cientos de miles de commits, cada una puede ocupar cientos de MB (estimado en
  [architecture.md](../architecture.md#5-rendimiento-y-escalado), sin medir).
- **Las pestañas de detrás no se releen solas**: leer un historial cuesta, y nadie lo está mirando.
- Cambia la [spec 0001](0001-abrir-un-repositorio.md) (CA-10 y fuera de alcance), la
  [spec 0013](0013-repositorios-recientes.md) (CA-1, CA-4, CA-5, CA-7 y CA-8, y fuera de alcance) y la
  [spec 0016](0016-recarga-automatica.md) (CA-7). Con una sola ventana, lo que dicen de varias la
  [spec 0014](0014-tema-manual.md) (CA-4), la [spec 0015](0015-idiomas.md) (CA-7) y la spec 0016 (CA-9) deja de hacer
  falta.

## Diseño

- **Núcleo.** Sin cambios: ya recibe la ruta o el historial en cada llamada.
- **Comandos.** El estado pasa de un repositorio a uno por pestaña, cada uno con su ruta, su historial y su vigilante.
  La UI da un identificador a cada pestaña y lo manda en todos los comandos. `open_repo` abre en esa pestaña, y uno
  nuevo, `close_repo`, suelta su historial y para su vigilante. El evento `repo-changed` dice de qué pestaña es. Si una
  lectura acaba cuando su pestaña ya se cerró, se descarta.
- **Una sola ventana.** El plugin `single-instance` de Tauri avisa a la aplicación abierta de que se ha vuelto a
  lanzar, con la ruta y la carpeta desde la que se lanzó, que hace falta si la ruta es relativa. Delfos trae delante su
  ventana y manda la ruta a la UI en un evento. Solo se activa en la versión publicada: la de desarrollo tiene el mismo
  identificador, y con Delfos abierto no arrancaría.
- **UI.**
  - Lo que en `App.svelte` es de un repositorio (las filas, la selección, el detalle, el diff, la búsqueda y la recarga)
    pasa a un componente, `RepoView.svelte`, con uno por pestaña. El de detrás sigue montado y oculto, así que conserva
    su estado sin guardarlo aparte.
  - `App.svelte` se queda con la franja, los recientes y los ajustes. Los anchos que comparten todas, también los de las
    columnas, están en `layout.svelte.ts`.
  - `App.svelte` deja de volver a leer el tema y el idioma al recibir el foco: no hay otra ventana que los cambie.
  - `tabs.ts` tiene las funciones puras: abrir o ir a la que ya está, cerrar y cuál queda elegida, y leer lo guardado.
  - Se guardan las rutas y cuál estaba elegida en el `localStorage` (`delfos.tabs`). Si no hay nada, se abre el primero
    de los recientes, como hasta ahora.
- **Comprobado al empezar.** WebView2 deja a la página Ctrl+T, Ctrl+W y Ctrl+Tab. Una lista oculta con
  `display: none` no se puede medir ni desplazar; con `visibility: hidden` sí, y conserva su posición, así que los
  `RepoView` de detrás se ocultan de esta forma.

## Entregado en

- [AlexandreColl/delfos#34](https://github.com/AlexandreColl/delfos/pull/34): esta spec y la ADR 0017.
- [AlexandreColl/delfos#35](https://github.com/AlexandreColl/delfos/pull/35): los comandos con un repositorio por
  pestaña, `RepoView.svelte`, la franja con la pestaña nueva y las recordadas, y una sola ventana.

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | A mano: dos repositorios, y el título de la ventana al pasar de uno a otro |
| CA-2 | A mano: con un commit, un diff y una búsqueda en una pestaña, ir a otra y volver |
| CA-3 | Vitest, `tabs.test.ts`: *opens a repository in the empty tab*. A mano: el **+** y los recientes |
| CA-4 | Vitest, `tabs.test.ts`: *goes to the tab that already has the repository* |
| CA-5 | Vitest, `tabs.test.ts`: *opens a worktree in a new tab*. A mano: desde el menú lateral |
| CA-6 | Vitest, `tabs.test.ts`: *closing the chosen tab goes to the one on its right, or on its left*, *closing the last one leaves an empty tab* |
| CA-7 | Vitest, `tabs.test.ts`: *reads the remembered tabs and ignores what is not a list of paths*. A mano: cerrar y abrir Delfos con tres pestañas |
| CA-8 | Vitest, `tabs.test.ts`: *puts the path of the command line in front*. A mano: `delfos <ruta>` |
| CA-9 | A mano: renombrar la carpeta de una pestaña recordada y arrancar |
| CA-10 | A mano: un commit en la terminal en el repositorio de una pestaña de detrás, y elegirla |
| CA-11 | Rust, `src-tauri`: *each tab has its own repository*, *a reading that ends after its tab was closed is dropped*. A mano: pasar a otra pestaña mientras se lee un repositorio de 50.000 commits |
| CA-12 | Vitest, `tabs.test.ts`: *goes to the next and the previous tab, around the ends*. A mano: las teclas y las flechas |
| CA-13 | A mano: 15 pestañas en una ventana estrecha |
| CA-14 | A mano: cambiar el tema y un ancho en una pestaña y mirar otra |
| CA-15 | Rust, `src-tauri`: *a relative path is taken from the folder of the launch*. A mano, con la versión publicada: volver a lanzarla con la ventana minimizada, sin ruta, con una ruta y con una relativa |
