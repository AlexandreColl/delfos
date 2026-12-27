# Caso de arquitectura: Delfos

Este documento cuenta Delfos como un caso de arquitectura: qué problema resuelve, con qué restricciones, cómo está
montado y, sobre todo, **por qué** se eligió cada pieza y qué se descartó. El uso y los comandos están en el
[README](../README.md); cada decisión, con más detalle, en su [ADR](adr/README.md), y lo que hace cada funcionalidad,
con sus criterios de aceptación, en su [spec](specs/README.md).

## 1. Contexto

**Problema.** Los clientes de git con interfaz gráfica (GitKraken, SourceTree, Fork) dibujan muy bien el grafo de
ramas, pero vienen con todo lo demás: operaciones, integraciones, cuentas, paneles. Pesan cientos de megas y tardan
en arrancar. `git log --graph` es inmediato, pero en la terminal un historial con varias ramas en paralelo se lee
mal. Delfos es solo la vista central: abrir un repositorio, ver sus ramas y cambiar de una a otra, limpio y rápido.

**Restricciones**, que explican casi todas las decisiones:

| Restricción | Consecuencia |
|---|---|
| Ver ramas y cambiar de una a otra, nada más | Todo es de solo lectura salvo cambiar de rama o a un tag, que hace `git switch` sin forzar nunca ([ADR 0011](adr/0011-cambiar-de-rama.md), [ADR 0012](adr/0012-checkout-de-un-tag.md)) |
| Repositorios de cientos de miles de commits | Leer y calcular en código nativo; nunca serializar ni pintar el historial entero ([ADR 0006](adr/0006-ventanas-de-filas.md)) |
| Que se vea tan bien como GitKraken | Interfaz en HTML y CSS, donde el texto nítido, las etiquetas y los temas cuestan poco ([ADR 0002](adr/0002-tauri-con-nucleo-en-rust.md)) |
| Windows primero, sin cerrar la puerta a Linux y macOS | Tauri y Rust compilan en los tres; el instalador de Windows es el único que se publica de momento |
| Una sola persona | Un algoritmo de layout probado sin ventanas, CI desde el primer día y cada decisión documentada |

## 2. Vista general

```mermaid
flowchart LR
    REPO[(".git")] -->|gitoxide| CORE
    subgraph CORE["delfos-core"]
        direction TB
        ST["stash.rs<br/>stashes"] --> R["repo.rs<br/>refs, HEAD, commits"]
        R --> O["order.rs<br/>date order"]
        O --> G["graph.rs<br/>carriles"]
        G --> H["history.rs<br/>filas con etiquetas"]
        B["branches.rs<br/>menú de ramas"] --> H
        D["detail.rs<br/>detalle de un commit"] --> F["changes.rs<br/>ficheros cambiados"]
        FD["file_diff.rs<br/>diff de un fichero"]
        H --> SR["search.rs<br/>búsqueda"]
        W["watch.rs<br/>vigilar y huella"]
    end
    CORE --> APP["src-tauri<br/>un History por pestaña"]
    APP <-->|"IPC: open_repo, close_repo, refresh, row_of,<br/>get_rows, get_branches, get_commit, get_diff,<br/>search, switch_branch"| UI
    APP -.->|"eventos repo-changed, open-path"| UI
    APP -->|switch_branch| GIT["git switch"]
    subgraph UI["ui (WebView2)"]
        direction TB
        T["App<br/>pestañas"] --> Q
        Q["RepoView, uno por pestaña<br/>barra y búsqueda"] --> V
        T --> SB["Sidebar<br/>ramas"] --> V["GraphView<br/>filas visibles"]
        V --> P["CommitPanel<br/>detalle"]
        P --> DV["DiffView<br/>diff de un fichero"]
        S["RowStore<br/>bloques de 256"] --> V
        V --> C["canvas<br/>grafo"]
    end
```

### Abrir un repositorio, paso a paso

1. La UI llama a `open_repo(pestaña, ruta)`: todos los comandos dicen de qué pestaña son
   ([ADR 0017](adr/0017-varios-repositorios-en-una-ventana.md)). El comando lanza la carga en un hilo aparte
   (`spawn_blocking`) para no bloquear el bucle de eventos, así que mientras se puede usar otra pestaña.
2. `repo.rs` busca el repositorio hacia arriba desde la ruta (`gix::discover`), lee `HEAD` y todas las referencias
   de `refs/heads`, `refs/remotes` y `refs/tags`, y pela los tags anotados hasta su commit.
3. `stash.rs` lee los stashes del reflog de `refs/stash`. `repo.rs` recorre todos los commits alcanzables desde esas
   puntas y desde los commits de los stashes, y decodifica de cada uno los padres, el autor, las dos fechas y la primera
   línea del mensaje. Cada stash se añade como una fila más, con un solo padre: el commit sobre el que se guardó
   ([spec 0018](specs/0018-stashes.md)).
4. `order.rs` los ordena: hijos antes que padres y, entre los disponibles, el más reciente primero.
5. `graph.rs` recorre las filas y asigna carril, color y segmentos a cada una (ver el
   [README](../README.md#cómo-se-dibuja-el-grafo)).
6. `history.rs` une cada fila con su commit y sus etiquetas (rama actual primero, luego locales, remotas y tags).
7. `branches.rs` arma el menú lateral: ramas locales con su remota (y `↑ ↓`), su papel en gitflow y el worktree donde
   están abiertas; remotas por remoto; worktrees y tags. Cada entrada sabe su fila y su color en el grafo.
8. El comando guarda el `History` en el estado, en su pestaña, y devuelve un resumen: número de filas y de commits,
   ancho del grafo en carriles, `HEAD` y su fila. Si la pestaña se cerró mientras se leía, lo suelta. La UI pide el menú
   con `get_branches`.
9. La UI crea un `RowStore` y, según el scroll, pide con `get_rows` los bloques de 256 filas que cubren lo visible
   más 20 filas de margen. Las filas que aún no han llegado se ven como esqueleto.
10. Cada vez que cambia la ventana visible, el canvas (del alto de esa ventana, no del historial) se repinta.

### Pasar de una pestaña a otra, paso a paso

1. Cada pestaña tiene su `RepoView`, con su selección, su diff, su búsqueda y su menú lateral. Los de detrás siguen
   montados y ocultos con `visibility: hidden`, que conserva la posición de sus listas, así que cambiar de pestaña es
   cambiar cuál se ve ([ADR 0017](adr/0017-varios-repositorios-en-una-ventana.md)).
2. La primera vez que se elige una pestaña recordada, se lee su repositorio. Las demás veces, la UI llama a `refresh`,
   que solo lee si la huella de las referencias ha cambiado mientras estaba detrás.
3. Cerrar una pestaña desmonta su `RepoView` y llama a `close_repo`, que suelta su historial y para su vigilante.
4. Las rutas abiertas y cuál se ve se guardan en el `localStorage` en cada cambio, y vuelven al arrancar.
5. Si Delfos ya está abierto y se vuelve a lanzar, el plugin `single-instance` cierra el proceso nuevo y avisa al
   primero, que trae delante su ventana y manda la ruta, si la hay, en el evento `open-path`. La UI va a su pestaña o la
   abre.

### Buscar un commit, paso a paso

1. Al escribir en la caja de búsqueda (Ctrl+F), la UI espera 150 ms sin teclas y llama a
   `search(texto, desde, hacia_abajo)`, con `desde` el commit seleccionado.
2. En un hilo aparte, `search.rs` recorre todas las filas del `History` en memoria: compara el texto, sin los espacios
   de los extremos y sin distinguir mayúsculas, con el resumen del mensaje, el nombre y el email del autor, y con el
   principio del SHA si son 4 o más dígitos hexadecimales. Si el texto y el campo son ASCII compara los bytes sin
   copiarlos; si no, pasa los dos a minúsculas de Unicode.
3. Devuelve cuántas filas coinciden y la primera desde `desde` en ese sentido (dando la vuelta al llegar al final), con
   cuántas coincidencias hay antes de ella. No guarda nada: la siguiente búsqueda vuelve a recorrer las filas
   ([ADR 0014](adr/0014-busqueda-en-el-nucleo.md)).
4. La UI selecciona esa fila y la centra, así que el panel de detalle la muestra. Enter, F3 o las flechas de la caja
   piden la siguiente o la anterior desde la fila de al lado de la seleccionada. Solo cuenta la respuesta a la última
   petición.
5. En las filas visibles, la UI marca el texto encontrado con la misma regla (`lib/search.ts`).

### Ver el detalle de un commit, paso a paso

1. Al seleccionar una fila, el panel de la derecha muestra al momento lo que ya trae la fila: título, autor, fecha,
   etiquetas y SHA.
2. Si la selección se queda 120 ms en esa fila (con las flechas se seleccionan muchas seguidas), la UI llama a
   `get_commit(id)`.
3. `detail.rs` abre el repositorio y lee ese commit con gitoxide: el mensaje completo, el autor y el committer con su
   zona horaria, y el título de cada padre. La fila de cada padre en el grafo sale del `History` en memoria.
   `changes.rs` compara su árbol con el del primer padre (o con el árbol vacío si es el primer commit), detecta los
   renombrados según `diff.renames` y devuelve los ficheros ordenados por ruta, como mucho 1.000, y cuántos son. Si
   la detección falla porque un clon parcial no tiene los contenidos, los lista sin detectarlos; nunca los descarga.
   De un stash, el único padre que cuenta es el commit sobre el que se guardó, y los ficheros nuevos de
   `git stash -u`, que git guarda aparte, se añaden a la lista.
4. La UI descarta las respuestas que llegan tarde, de una fila que ya no es la seleccionada.

### Ver el diff de un fichero, paso a paso

1. Un clic en un fichero de la lista del panel (o ↑ y ↓ con un diff abierto) pide su diff: la UI llama a
   `get_diff(id, ruta, origen)` cuando el fichero lleva 80 ms elegido. El origen es la ruta de la que viene un
   renombrado.
2. `file_diff.rs` busca la ruta en el árbol del commit y el origen en el de su primer padre: dos búsquedas por ruta, sin
   repetir la comparación de árboles de la lista. Un submódulo o un fichero que solo cambia de modo se resuelven aquí.
3. Mira el tamaño de cada lado en la cabecera del objeto, sin leer el contenido. Si falta el objeto (un clon parcial)
   o pasa de 2 MiB, no compara.
4. Prepara los dos contenidos como los guarda git, con las reglas de `.gitattributes` para decidir si son binarios y
   sin lanzar nunca programas externos, y los compara con el algoritmo de `diff.algorithm`
   ([ADR 0013](adr/0013-diff-de-un-fichero.md)).
5. Devuelve los bloques con 3 líneas de contexto y los números de línea, como mucho 10.000 líneas, y cuántas se
   añadieron y se quitaron en total.
6. La UI pinta el diff encima del grafo, que sigue montado debajo con su desplazamiento. Del diff solo existen en el DOM
   las líneas visibles (y 30 de margen), como en el grafo. Descarta las respuestas de un fichero que ya no es el abierto,
   y cierra el diff si cambia el commit seleccionado.

### Cambiar de rama, paso a paso

1. Doble clic en una rama o un tag del menú: la UI llama a `switch_branch(tipo, nombre)`, con tipo `local`, `remote`
   o `tag`.
2. `switch.rs` abre el repositorio, comprueba que la rama o el tag existe (un nombre nunca llega a git como opción) y
   que la rama no está abierta en otro worktree.
3. Si `HEAD` está desacoplado, cuenta sus commits a los que no llega ninguna rama, remota o tag. Si hay alguno, no
   sigue: dejarían de verse en el grafo ([ADR 0012](adr/0012-checkout-de-un-tag.md)).
4. Lanza `git switch <rama>`, `git switch --create <rama> --track <remoto>/<rama>` para una remota sin rama local, o
   `git switch --detach refs/tags/<tag>` para un tag, con mensajes en inglés y sin poder pedir contraseñas. Nunca con
   `--force`.
5. Si git se niega porque se perderían cambios, devuelve los ficheros afectados y la UI los muestra; nada ha cambiado.
6. Si sale bien, la UI vuelve a abrir el repositorio, conservando lo que se ve como al recargar, y salta a la fila del
   nuevo `HEAD`.

### Recargar sola, paso a paso

1. Al abrir un repositorio, `open_repo` arranca con `watch.rs` un hilo que mira cada 300 ms la fecha y el tamaño de
   `HEAD`, `packed-refs`, `config`, las ramas, las remotas, los tags, la lista de stashes y el `HEAD` de cada worktree,
   en la carpeta común del repositorio. No deja nada abierto, así que la carpeta se puede renombrar o borrar
   ([ADR 0016](adr/0016-vigilar-las-referencias.md)).
2. Cuando algo cambia y en la mirada siguiente ya no, el comando manda a la UI el evento `repo-changed`, que solo dice
   la pestaña. Si es la que se ve, la UI sigue con el paso 3; si no, espera a que la elijan. También lo hace al recibir
   el foco la ventana.
3. La UI llama a `refresh`. El núcleo calcula la huella de las referencias (ramas, tags y su destino, los stashes, el
   `HEAD` de cada worktree y la configuración) y la compara con la del historial que se ve, que se tomó antes de leerlo.
   Si es la misma (`git gc`, un fetch sin novedades, el cambio de rama que acaba de hacer Delfos), no lee nada.
4. Si ha cambiado, vuelve a leer el historial como al abrir y devuelve el resumen nuevo. La UI pregunta con `row_of`
   en qué fila están ahora el commit seleccionado y el de arriba de la vista, carga en un `RowStore` nuevo las filas
   que se van a ver, y solo entonces lo cambia todo a la vez: sin parpadeos, con el panel y el diff abiertos.
5. Desplaza la lista para que el commit de arriba siga en su sitio (arriba del todo se queda arriba, y los commits
   nuevos aparecen encima) y vuelve a contar la búsqueda sin mover la selección. Si el seleccionado ya no está, su
   panel se cierra. Una lectura cada vez: un aviso que llega mientras se lee se comprueba al terminar.

### Actualizarse, paso a paso

1. Al abrirse, y sin esperar la respuesta para enseñar las pestañas, la UI pide al plugin `updater` de Tauri que busque
   una versión nueva. El plugin lee `latest.json`, un fichero de la última Release de GitHub, y compara su versión con
   la instalada ([ADR 0018](adr/0018-actualizar-desde-github.md)). Si no hay una más nueva, o no hay internet, no pasa
   nada.
2. Si la hay, sale el botón en la franja de pestañas. Al pulsarlo, la UI vuelve a buscar, por si ya hay otra, y el
   plugin descarga el instalador en memoria y comprueba que lo ha firmado la clave de Delfos, y para esa versión.
3. Si hay un cambio de rama en marcha, la UI espera a que acabe.
4. El plugin lanza el instalador, que solo enseña una barra, y cierra Delfos. Al acabar, el instalador lo vuelve a abrir
   sin la ruta con la que se lanzó: las pestañas vuelven solas.
5. Si algo falla, no se instala nada: Delfos sigue abierto, dice por qué en la pestaña que se ve y el botón vuelve a
   ofrecer la versión.

## 3. Decisiones

| ADR | Decisión | Por qué, en una línea |
|---|---|---|
| [0001](adr/0001-app-nativa-con-dotnet-y-avalonia.md) | App nativa con .NET y Avalonia — **rechazada** | Buena opción nativa, pero pulirla como GitKraken cuesta más que en CSS |
| [0002](adr/0002-tauri-con-nucleo-en-rust.md) | Tauri 2 con el núcleo en Rust y la interfaz web | Rust para lo pesado, la web para lo visual; instalador de 4 MB |
| [0003](adr/0003-leer-el-repositorio-con-gitoxide.md) | Leer el repositorio con gitoxide | Sin procesos ni parseo de texto, y al ritmo de `git log` |
| [0004](adr/0004-orden-de-los-commits-en-el-nucleo.md) | El núcleo ordena los commits | El layout necesita hijos antes que padres, garantizado y probado |
| [0005](adr/0005-layout-de-carriles-por-filas.md) | Layout de carriles por filas | Cada fila se pinta sola; el algoritmo es puro y tiene un test por caso |
| [0006](adr/0006-ventanas-de-filas.md) | El historial vive en el backend; la UI pide ventanas | El coste del IPC no crece con el repositorio |
| [0007](adr/0007-svelte-y-canvas.md) | Svelte 5 y canvas 2D | Texto en el DOM, líneas en un canvas pequeño |
| [0008](adr/0008-solo-lectura.md) | Solo lectura — **sustituida por 0011** | Un visor nunca debe poner en riesgo un repositorio |
| [0009](adr/0009-calidad-de-ingenieria.md) | Calidad de ingeniería y entrega | Lint estricto, tests del layout y CI en Windows desde el primer commit |
| [0010](adr/0010-pnpm-como-gestor-de-paquetes.md) | pnpm como gestor de paquetes de la UI | `node_modules` estricto y sin scripts de instalación sin permiso |
| [0011](adr/0011-cambiar-de-rama.md) | Cambiar de rama es la única escritura, y la hace `git switch` | Las garantías de git, sin reimplementarlas; nunca se fuerza |
| [0012](adr/0012-checkout-de-un-tag.md) | Cambiar a un tag deja `HEAD` desacoplado, y nunca se dejan commits atrás | git solo avisa al abandonar commits; Delfos no los deja atrás |
| [0013](adr/0013-diff-de-un-fichero.md) | El diff de un fichero se calcula en el núcleo y se ve en lugar del grafo, solo para leer | Ver qué cambió sin salir de Delfos, con las reglas de git y sin ejecutar nada del repositorio |
| [0014](adr/0014-busqueda-en-el-nucleo.md) | La búsqueda recorre el historial en el núcleo y solo devuelve a qué commit saltar | Buscar en todo el historial sin que la respuesta crezca con el repositorio ni con los resultados |
| [0015](adr/0015-errores-como-datos.md) | El núcleo devuelve los errores como datos y la UI los escribe | Los errores se leen en el idioma elegido, y un código sin texto no compila |
| [0016](adr/0016-vigilar-las-referencias.md) | El núcleo vigila las referencias del repositorio y avisa a la UI para que recargue | La vista al día sin pulsar nada, sin bloquear la carpeta y sin leer de más |
| [0017](adr/0017-varios-repositorios-en-una-ventana.md) | Una sola ventana, con un repositorio por pestaña en el backend | Volver a una pestaña es inmediato, y se puede usar una mientras otra se lee |
| [0018](adr/0018-actualizar-desde-github.md) | Delfos se actualiza con el updater de Tauri, desde las Releases de GitHub y con una clave propia | Actualizar es un clic, sin servidor propio, y nunca se instala lo que no está firmado |

## 4. Atributos de calidad

| Atributo | Cómo se consigue | Cómo se comprueba |
|---|---|---|
| **Rendimiento** | Lectura y layout en Rust (release con LTO); virtualización; canvas del tamaño de la ventana | `examples/load.rs`: 50.000 commits en ~0,7 s |
| **Corrección del grafo** | Orden topológico garantizado por el núcleo; layout puro | Tests unitarios del orden y del layout, y de carga sobre repositorios reales creados con `git` |
| **Seguridad de los datos** | Cambiar de rama o a un tag solo con `git switch`, sin `--force` ni stash; el núcleo comprueba que la rama o el tag existe y que la rama no está en otro worktree antes de lanzar git, y no sale de un `HEAD` desacoplado con commits sin rama | Tests sobre repositorios reales: cambios que chocan, cambios que se conservan, rama en otro worktree, rama remota que crea la local, tags anotados y ligeros, tag con el nombre de una rama, commits sin rama |
| **Seguridad** | Una sola escritura, acotada (ADR 0011 y 0012); el diff nunca lanza los programas externos que configure el repositorio (ADR 0013); CSP estricta en la WebView; permisos de Tauri mínimos (`core:default`, el título y el tema de la ventana, abrir el diálogo y actualizar); solo se instala una versión firmada con la clave de Delfos, y solo si se pide (ADR 0018); `unsafe` prohibido | Revisión de `capabilities/default.json` y de los comandos en cada PR |
| **Mantenibilidad** | Núcleo sin UI; lógica de la UI en módulos `.ts` con tests; ADR por decisión | clippy `pedantic`, ESLint, svelte-check y tests en la CI |
| **Portabilidad** | Tauri y gitoxide son multiplataforma; la única API de Windows (no abrir una consola al lanzar `git`) va tras `cfg(windows)` | La CI compila la UI en Linux; los builds de Linux y macOS están en la Fase 6 del roadmap |

## 5. Rendimiento y escalado

### Volumen de hoy

Repositorio sintético de 50.000 commits, compilación release, en el equipo de desarrollo:

| Paso | Tiempo |
|---|---|
| Carga completa (leer, ordenar, carriles) | ~0,7 s |
| Con commit-graph | ~0,6 s |
| `git log --all` de referencia | ~0,65 s |
| Primera lectura con la caché de disco fría | ~9 s |
| Una búsqueda en los 50.000 commits, con texto ASCII / con acentos | ~12 ms / ~20 ms |

Casi todo el tiempo está en descomprimir y decodificar los commits (lo mismo que hace `git log`). El orden y el layout
son lineales en el número de commits por el número de carriles activos, que en la práctica es pequeño.

### Qué se rompe primero al crecer

| Escala | Qué se nota | Qué haría falta |
|---|---|---|
| 10× (500.000 commits) | ~7 s de carga con la ventana vacía (extrapolado); cientos de MB de filas en memoria, porque cada fila guarda sus textos y segmentos (estimado, sin medir) | Carga incremental (mostrar las primeras filas mientras se lee el resto), filas más compactas (índices en vez de cadenas repetidas) |
| Muchas pestañas con repositorios grandes | Cada pestaña leída guarda su historial en memoria hasta que se cierra | Soltar el historial de las que llevan un rato detrás y volver a leerlo al elegirlas (ADR 0017) |
| Muchas ramas abiertas a la vez | Sin ancho propio, el grafo se ajusta a sus carriles hasta 480 px (28) y corta los de la derecha; ensancharlo a mano para verlos todos le quita sitio al mensaje | Compactar carriles (Fase 5) |
| Monorepos con miles de refs | Muchas etiquetas por fila y carga de refs lenta | Filtro de ramas y leer solo las refs elegidas |
| Muchas ramas con remota muy divergente | Calcular `↑ ↓` recorre los commits que separan cada rama de su remota, una vez por rama al abrir | Calcularlo bajo demanda o con el commit-graph (números de generación) |
| Commits que tocan decenas de miles de ficheros | El diff recorre todos los árboles y, con muchos borrados y añadidos, compara contenidos para encontrar renombrados (hasta 1.000 × 1.000 parejas, el límite de git), antes de mostrar el resto del detalle; a la UI solo llegan 1.000 ficheros | Leer los ficheros aparte, sin retrasar el mensaje y los padres |
| Ficheros enormes o diffs de cientos de miles de líneas | Más de 2 MiB no se comparan; de un diff cruzan 10.000 líneas y solo se pintan las visibles | Pedir las líneas del diff por ventanas, como las filas del historial |
| Búsquedas en cientos de miles de commits | Cada búsqueda recorre todas las filas: con 500.000 commits serían 0,1-0,2 s por consulta (extrapolado), en un hilo aparte y tras la pausa al escribir | Guardar junto al historial una copia en minúsculas de los campos, o un índice (ADR 0014) |

## 6. Limitaciones y siguientes pasos

- El panel de detalle tiene un ancho fijo; con él abierto, las columnas de la lista se desplazan en horizontal si no
  caben.
- El diff es de una columna, sin resaltado de sintaxis ni de palabras. Los ficheros de más de 2 MiB y las líneas a
  partir de la 10.000 hay que verlos en la terminal, y un repositorio que use `textconv` ve esos ficheros como binarios
  ([ADR 0013](adr/0013-diff-de-un-fichero.md)).
- La búsqueda mira el resumen del mensaje, no el cuerpo; no admite expresiones regulares ni ignora los acentos
  ([ADR 0014](adr/0014-busqueda-en-el-nucleo.md)).
- Recargar, solo o con el botón, vuelve a leer todo el historial: en un repositorio enorme que cambia a menudo se nota
  (la carga incremental de la Fase 5).
- Solo hay una ventana: no se pueden ver dos repositorios a la vez, uno al lado del otro
  ([ADR 0017](adr/0017-varios-repositorios-en-una-ventana.md)).
- Las notas de git no se muestran.
- Cada stash ocupa un carril: muchos sobre commits antiguos ensanchan el grafo, como las ramas abiertas, hasta que haya
  compactación de carriles.
- La única operación es cambiar de rama o a un tag: no hay fetch, ni crear o borrar ramas.
- La interfaz está en catalán, castellano e inglés, pero lo que añaden git y gitoxide a un error sale en inglés
  ([ADR 0015](adr/0015-errores-como-datos.md)).
- Las actualizaciones dependen de una clave que solo tiene quien publica: si se pierde, las versiones instaladas no
  pueden actualizarse solas ([ADR 0018](adr/0018-actualizar-desde-github.md)).
- Solo se publica el instalador de Windows.
