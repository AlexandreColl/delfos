# Delfos

[![CI](https://github.com/AlexandreColl/delfos/actions/workflows/ci.yml/badge.svg?branch=develop)](https://github.com/AlexandreColl/delfos/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/rust-1.100-CE422B)
![Tauri](https://img.shields.io/badge/tauri-2-24C8DB)
![Svelte](https://img.shields.io/badge/svelte-5-FF3E00)
![Licencia](https://img.shields.io/badge/licencia-MIT-blue)

[English](README.en.md) · **Español**

Visor de ramas de git **limpio y rápido**. Abre un repositorio y dibuja su grafo de commits, con cada rama en su carril
y su color, los merges, las ramas locales y remotas, los tags, los stashes y el `HEAD`. A la izquierda, un menú con
todas las ramas (locales, remotas, worktrees y tags, agrupadas como en gitflow) para saltar a cualquiera y cambiar de
rama con un doble clic. Sin clientes completos ni extras: solo la vista central de un cliente como GitKraken, en una
aplicación de escritorio ligera.

![Delfos con tres repositorios en pestañas: a la izquierda, el menú con las ramas locales, las remotas, los worktrees y los tags; a la derecha, el grafo, con dos stashes en cuadros discontinuos](docs/img/grafo.png)

```powershell
pnpm install
pnpm tauri dev -- -- C:\ruta\a\un\repo
```

## Arquitectura

```mermaid
flowchart LR
    REPO[(".git<br/>refs + objetos")] -->|gitoxide| LOAD["load()<br/>refs, HEAD, commits"]
    subgraph CORE["delfos-core (Rust, sin UI)"]
        LOAD --> ORDER["date_order()<br/>hijos antes que padres"]
        ORDER --> LAYOUT["layout()<br/>carriles y segmentos por fila"]
        LAYOUT --> HIST["History<br/>filas listas para pintar"]
    end
    HIST --> STATE["src-tauri<br/>estado en memoria"]
    STATE -->|"get_rows(desde, cuántas)<br/>bloques de 256"| UI["ui (Svelte 5)<br/>lista virtualizada + canvas"]
```

La aplicación tiene tres piezas. Cada una solo conoce a la de su izquierda.

| Pieza | Dónde | Qué hace |
|---|---|---|
| **Núcleo** | [`crates/delfos-core`](crates/delfos-core) | Lee el repositorio con [gitoxide](https://github.com/GitoxideLabs/gitoxide), ordena los commits, calcula el layout de carriles, arma el menú de ramas y lee el detalle de un commit con sus ficheros cambiados. Busca por mensaje, autor o SHA. Cambia de rama con `git switch`. No sabe nada de Tauri ni de la UI: se prueba con tests de Rust y repositorios reales creados con `git` |
| **App** | [`src-tauri`](src-tauri) | Tauri 2. Carga el historial en un hilo aparte, lo guarda en memoria y lo sirve a la UI por ventanas de filas (`open_repo`, `close_repo`, `get_rows`, `get_branches`, `get_commit`, `get_diff`, `search`, `switch_branch`…), un repositorio por pestaña |
| **UI** | [`ui`](ui) | Svelte 5 + canvas 2D. Menú lateral de ramas, búsqueda, panel de detalle del commit y diff de un fichero; en el grafo solo existen en el DOM las filas visibles (y 20 de margen), y el grafo de esas filas se pinta en un `<canvas>` |

### Decisiones de diseño

El caso completo, con el contexto, las restricciones, el rendimiento medido y lo que se rompe primero al crecer:
[docs/architecture.md](docs/architecture.md). Cada decisión tiene su ADR en [docs/adr](docs/adr/README.md), incluida
la que se rechazó, y cada funcionalidad su spec en [docs/specs](docs/specs/README.md), con sus criterios de aceptación
y el test que comprueba cada uno. En resumen:

- **Tauri con el núcleo en Rust, no una app nativa en .NET.** El trabajo pesado (leer el repositorio y calcular los
  carriles) va en Rust; la interfaz, en HTML y CSS, donde dejarla pulida cuesta poco
  ([ADR 0002](docs/adr/0002-tauri-con-nucleo-en-rust.md); la opción .NET + Avalonia está en la
  [ADR 0001](docs/adr/0001-app-nativa-con-dotnet-y-avalonia.md), rechazada).
- **gitoxide en vez de lanzar `git`.** Sin procesos ni parseo de texto, con tipos y errores de Rust
  ([ADR 0003](docs/adr/0003-leer-el-repositorio-con-gitoxide.md)).
- **El núcleo decide el orden y los carriles.** Ordena los commits como `git log --date-order` y asigna carriles con
  un algoritmo puro que trabaja fila a fila. Así la UI solo pinta segmentos y el layout se prueba sin abrir ventanas
  ([ADR 0004](docs/adr/0004-orden-de-los-commits-en-el-nucleo.md),
  [ADR 0005](docs/adr/0005-layout-de-carriles-por-filas.md)).
- **El historial no cruza el puente entero.** El backend guarda todas las filas y la UI pide bloques de 256 según
  hace scroll. Un repositorio de cientos de miles de commits nunca se serializa de golpe
  ([ADR 0006](docs/adr/0006-ventanas-de-filas.md)).
- **Svelte 5 y canvas.** El texto (mensajes, autores, etiquetas) va en el DOM; las líneas y los nodos, en un canvas
  del tamaño de la ventana visible ([ADR 0007](docs/adr/0007-svelte-y-canvas.md)).
- **Cambiar de rama es la única escritura, y la hace `git switch`.** Nunca se fuerza: si se perderían cambios, Delfos
  lo dice y no hace nada. Todo lo demás es de solo lectura
  ([ADR 0011](docs/adr/0011-cambiar-de-rama.md), que sustituye a la de solo lectura,
  [ADR 0008](docs/adr/0008-solo-lectura.md)).
- **Cambiar a un tag deja `HEAD` desacoplado, y nunca se dejan commits atrás.** Antes de salir de un `HEAD`
  desacoplado, Delfos comprueba que todos sus commits están en alguna rama o tag; si no, no cambia
  ([ADR 0012](docs/adr/0012-checkout-de-un-tag.md)).
- **El diff de un fichero, solo para leer y calculado en el núcleo.** Se ve en lugar del grafo, con las reglas de git
  para binarios y algoritmo, sin lanzar nunca programas externos del repositorio y con límites de tamaño
  ([ADR 0013](docs/adr/0013-diff-de-un-fichero.md)).
- **La búsqueda recorre el historial en el núcleo.** La UI no tiene todas las filas, así que el núcleo busca en cada
  consulta y solo le devuelve cuántos commits coinciden y a cuál saltar, sin guardar resultados
  ([ADR 0014](docs/adr/0014-busqueda-en-el-nucleo.md)).
- **El núcleo vigila las referencias y la UI recarga.** Mira cada 300 ms la fecha y el tamaño de los ficheros de
  referencias, sin dejar la carpeta abierta, y avisa a la UI; una huella de las referencias evita leer el historial
  cuando nada de lo que se ve ha cambiado ([ADR 0016](docs/adr/0016-vigilar-las-referencias.md)).

## Puesta en marcha

Requisitos: Rust (se instala solo la versión de [`rust-toolchain.toml`](rust-toolchain.toml)), Node 20.19 o
superior, [pnpm](https://pnpm.io) 12 (`npm install -g pnpm`; la versión exacta está en `packageManager` de
`package.json`), git y WebView2. En Windows 10/11 WebView2 suele venir instalado; en las ediciones LTSC puede faltar y
el instalador de Delfos lo descarga.

```powershell
pnpm install                              # dependencias de la UI y la CLI de Tauri
pnpm tauri dev                            # app con recarga en caliente
pnpm tauri dev -- -- C:\ruta\al\repo      # abriendo ya un repositorio
pnpm tauri build                          # instalador NSIS en target/release/bundle/nsis/
```

| Comando | Qué hace |
|---|---|
| `pnpm verify` | Todo lo que comprueba la CI: lint, tipos y tests de la UI y de Rust |
| `pnpm lint` · `pnpm lint:rust` | ESLint + Prettier · rustfmt + clippy (`pedantic`, avisos como errores) |
| `pnpm check` | svelte-check sobre la UI (TypeScript estricto) |
| `pnpm test` · `pnpm test:rust` | Vitest · tests del núcleo, incluidos los de repositorios reales |
| `pnpm format` | Aplica Prettier y los arreglos de ESLint |

Cada repositorio se abre en su **pestaña**, como en un navegador. El **+** abre una nueva, con «Abrir repositorio…» y
los 10 últimos que se abrieron. Al volver a una pestaña está todo como se dejó, y al arrancar vuelven las que había. Con
Delfos abierto, volver a lanzarlo trae delante su ventana, y con una ruta (`delfos C:\ruta\al\repo`) la abre en ella.

| Teclas | Qué hacen |
|---|---|
| **Ctrl+T** · **Ctrl+W** | Abrir una pestaña · cerrar la que se ve (o la **✕**, o el botón central del ratón) |
| **Ctrl+Tab** · **Ctrl+Mayús+Tab** | Pasar a la siguiente · a la anterior |

Lo que cambia desde fuera (un commit en la terminal, un fetch del IDE) aparece solo, sin perder la selección, el diff ni
la búsqueda; el botón de recargar hace lo mismo. La interfaz está en catalán, castellano e inglés: usa el idioma de
Windows (o el inglés, si es otro) y su tema claro u oscuro, y los dos se cambian en el menú de ajustes (⚙) de la barra.
Cambiar de rama necesita `git` instalado; para ver el grafo no hace falta.

Al abrirse, Delfos mira en GitHub si hay una versión nueva. Si la hay, sale un botón a la derecha de las pestañas: al
pulsarlo la descarga, se cierra, se instala y vuelve a abrirse con las mismas pestañas. Es lo único para lo que se
conecta a internet, no manda nada de los repositorios y se puede quitar en el menú de ajustes, donde también está
«Buscar ahora» ([ADR 0018](docs/adr/0018-actualizar-desde-github.md)).

## Menú lateral de ramas

| Sección | Qué muestra | De dónde sale |
|---|---|---|
| **Local** | Las ramas locales. `main` y `develop` arriba; el resto agrupado en carpetas por su prefijo (`feature/`, `hotfix/`…). La actual con ✓. Las que siguen a una remota llevan una nube y `↑2 ↓1` (commits por delante y por detrás); si la remota ya no existe, "remota borrada". Un icono de carpetas indica que la rama está abierta en otro worktree | `refs/heads`, y `branch.<rama>.remote` / `.merge` de la configuración |
| **gitflow** | Etiqueta en la cabecera de Local cuando el repositorio usa gitflow; su tooltip dice si está configurado o se deduce de la rama `develop` | `gitflow.*` en `.git/config` (lo escribe `git flow init`); si no hay, una rama `develop` y los prefijos de siempre |
| **Remotas** | Las ramas remotas. Con un solo remoto, sueltas y con su nombre completo (`origin/main`); con varios, agrupadas por remoto (`origin`, `upstream`…). Las que ya tienen rama local, atenuadas | `refs/remotes` |
| **Worktrees** | Cada worktree con su carpeta y su rama, si hay más de uno | `.git/worktrees` |
| **Tags** | Los tags, de la versión más nueva a la más vieja (`v0.10` después de `v0.9`), anotados o ligeros; el mensaje de los anotados en el tooltip. Si `HEAD` está desacoplado en uno, ese con ✓ | `refs/tags` |

Un **clic** salta a su commit en el grafo y lo selecciona. Un **doble clic** (o Ctrl+Enter):

- en una rama local, cambia a ella con `git switch`;
- en una remota sin rama local, crea la local que la sigue y cambia a ella; si ya hay una local, cambia a la local;
- en una rama abierta en otro worktree, o en un worktree, abre ese worktree en su pestaña (git no deja tener la misma
  rama en dos sitios);
- en un tag, deja `HEAD` desacoplado en su commit (`git switch --detach`), para mirar esa versión;
- si hay cambios sin guardar que se perderían, no cambia y dice qué ficheros son.
- si `HEAD` está desacoplado y tiene commits que no están en ninguna rama ni tag, no cambia: dejarían de verse.
  Primero hay que crear una rama en ellos (`git branch <nombre>`).

Con **clic derecho** (o la tecla de menú, o Mayús+F10) sale un menú con lo que se puede hacer con esa entrada:

| Entrada | Opciones |
|---|---|
| Rama local | Cambiar a esta rama (o abrir el worktree donde está), Ir al commit, Copiar nombre |
| Rama remota | Cambiar a la rama local o crearla, Ir al commit, Copiar nombre (`origin/…`) |
| Worktree | Abrir este worktree, Ir al commit, Copiar ruta, Copiar nombre de la rama |
| Tag | Cambiar a este tag (HEAD desacoplado), Ir al commit, Copiar nombre |

Lo que no se puede hacer en ese momento sale desactivado: cambiar a la rama actual o al tag donde ya está `HEAD`, o
cambiar mientras otro cambio está en curso. Se recorre con las flechas, Inicio y Fin; Intro elige y Escape lo cierra.

La barra de color de cada fila es la del carril de su commit en el grafo. El filtro de arriba busca en todas las
secciones a la vez.

El menú se **ensancha o estrecha** arrastrando su borde derecho (entre 180 y 560 px, dejando siempre sitio al grafo);
doble clic en el borde vuelve al ancho por defecto. Con el foco en el borde, las flechas lo mueven (más con
Mayús), Inicio y Fin lo llevan a los extremos e Intro lo oculta. Se **oculta y se muestra** con el botón de la barra
de arriba, con **Ctrl+B** o arrastrando el borde casi hasta el final. Al ocultarlo se conservan el filtro y las
carpetas abiertas, y la aplicación recuerda el ancho y si estaba oculto.

## Columnas

Las columnas de la lista cambian de ancho **arrastrando su borde** en la cabecera: **Rama / Tag** y **Grafo** por
su borde derecho, y **Autor**, **Fecha** y **SHA** por el izquierdo. El mensaje se queda con el sitio que dejan, nunca
menos de 220 px; si no cabe, la lista se desplaza en horizontal. Un **doble clic** en el borde vuelve al ancho por
defecto, y con el foco en él las flechas lo mueven (más con Mayús) e Inicio y Fin lo llevan a los extremos. La
aplicación recuerda los anchos.

El **grafo** se ajusta solo a sus carriles hasta 480 px (28 carriles), para que un repositorio con muchas ramas
abiertas no se coma el mensaje. Arrastrando su borde se ensancha hasta ver todos los carriles o se estrecha hasta uno,
y el doble clic lo vuelve a ajustar a los carriles.

## Búsqueda

La caja de la barra de arriba (**Ctrl+F**) busca commits por **mensaje, autor o SHA**: el resumen del mensaje (la
primera línea, la que se ve en la lista), el nombre o el email del autor, y el principio del SHA a partir de 4
dígitos. No distingue mayúsculas, también con acentos (`BÚSQUEDA` encuentra `búsqueda`).

Al escribir salta a la primera coincidencia desde el commit seleccionado, la selecciona y abre su detalle. **Enter** y
**Mayús+Enter** (o **F3** y **Mayús+F3**, o las flechas de la caja) van a la siguiente y a la anterior, y al llegar al
final dan la vuelta. La caja dice cuál es de cuántas (`3 de 120`), y el texto encontrado se marca en las filas.
**Escape** borra la búsqueda y vuelve al grafo.

El núcleo recorre todo el historial en cada búsqueda y a la UI solo le llegan dos números, coincidan 3 commits o
50.000 ([ADR 0014](docs/adr/0014-busqueda-en-el-nucleo.md)). El cuerpo del mensaje no se busca.

## Detalle del commit

Al seleccionar un commit (con un clic, las flechas o desde el menú de ramas) se abre a la derecha un panel con:

- el mensaje completo, con el título y el cuerpo. Un cuerpo largo enseña sus 3 primeras líneas y **Mostrar más**;
- las ramas y tags que apuntan a él;
- el autor y su fecha, en la zona horaria en que se hizo el commit (como `git log`), y el committer cuando es otra
  persona u otro momento (un rebase, un cherry-pick);
- los padres con su mensaje: un clic salta a ese commit en el grafo. Un merge tiene dos;
- el SHA completo;
- los ficheros cambiados respecto al primer padre, por ruta: añadidos (**A**), modificados (**M**), borrados (**D**)
  y renombrados (**R**, con la ruta de la que vienen). En un merge son los que trajo la rama fusionada.

El icono de copiar junto al título copia el mensaje completo, y el SHA de la cabecera, el SHA. El panel se cierra con
✕ o con **Escape**, que también quita la selección. El mensaje completo, los padres y los ficheros se leen al
seleccionar el commit, no al abrir el repositorio: las filas del grafo solo llevan lo que se ve en la lista.

Los renombrados se detectan como lo hace git, según `diff.renames` (y las copias, **C**, si pide detectarlas). Un
commit con más de 1.000 ficheros muestra los 1.000 primeros y cuántos faltan. En un clon parcial (`--filter`), donde
faltan los contenidos para compararlos, un fichero renombrado y editado sale como borrado y añadido; en el borde de un
clon superficial no se pueden listar, porque falta el primer padre.

## Stashes

Lo que se guarda con `git stash` sale en el grafo como un cuadro discontinuo, unido con una línea discontinua al commit
sobre el que se guardó. Salen todos, no solo el último, cada uno en el lugar que le toca por su fecha. Si ese commit ya
no está en ninguna rama (tras un `--amend` o un rebase), sigue en el grafo mientras exista el stash.

Al seleccionar uno, el panel enseña su mensaje, su nombre en git (`stash@{1}`), su commit y sus ficheros, también los
nuevos que se guardaron con `git stash -u`. Delfos solo los enseña: aplicarlos o borrarlos se hace con git, y el grafo
se pone al día solo.

## Diff de un fichero

Un clic en un fichero de la lista del panel abre su diff respecto al primer padre, en lugar del grafo y como
`git diff`: un bloque por cada zona cambiada, con 3 líneas de contexto y los números de línea de antes y de después.
La cabecera dice cuántas líneas se añadieron y se quitaron, y el cambio de modo si lo hay (un script que pasa a ser
ejecutable).

Con el diff abierto, **↑** y **↓** en la lista del panel pasan al fichero anterior o al siguiente. **Escape** cierra el
diff (y otra vez, el panel), y el grafo sigue donde estaba. Es solo para leer: no se puede preparar ni descartar nada
([ADR 0013](docs/adr/0013-diff-de-un-fichero.md)).

git decide qué es binario (por el contenido o por `.gitattributes`) y con qué algoritmo comparar (`diff.algorithm`).
Delfos nunca lanza los programas externos que configure el repositorio (`textconv`, `diff.<driver>.command`). En vez
de líneas, explica los casos que no las tienen: binarios (con su tamaño), ficheros de más de 2 MB, submódulos, cambios
que solo tocan los finales de línea o el modo, y contenidos que faltan en un clon parcial. De un diff muy largo se
muestran las primeras 10.000 líneas.

## Cómo se dibuja el grafo

**1. Orden.** Los commits alcanzables desde las ramas locales, las remotas, los tags y `HEAD` se ordenan con un
orden topológico que prioriza los más recientes (como `git log --date-order`): un hijo siempre va antes que sus
padres, aunque el reloj de quien hizo el commit estuviera mal.

**2. Carriles.** Se recorren las filas de arriba abajo. Un carril es una columna que espera a un commit concreto más
abajo. En cada fila:

- los carriles que esperaban a este commit terminan en él; el nodo ocupa el primero;
- el carril del nodo sigue hacia el primer padre, aunque otro carril ya lo espere: las dos líneas se juntan en la
  fila del padre, que es donde se separó la rama;
- cada padre más (un merge) se une a un carril que ya lo espere, o abre uno nuevo con un color nuevo;
- los carriles libres se reutilizan, así que dos ramas cortas seguidas no ensanchan el grafo.

**3. Segmentos.** Cada fila se parte en dos mitades alrededor del nodo, y cada arista se guarda como segmentos de una
sola fila:

```text
  arriba  ──  top:    del carril que llega (arriba) al nodo (centro)
  centro  ●   pass:   un carril que cruza la fila sin tocar el nodo
  abajo   ──  bottom: del nodo (centro) al carril que sale (abajo)
```

**4. Stashes.** Se colocan al final, cuando los commits ya tienen su carril: cada uno en el primero que está libre hasta
su commit. Así nunca mueven una rama.

La UI puede pintar cualquier ventana de filas sin conocer el resto del grafo. El algoritmo está en
[`graph.rs`](crates/delfos-core/src/graph.rs), con un test por cada caso (fork, merge, merge a un carril existente,
carriles reutilizados, historias sin relación).

## Rendimiento

Medido en el equipo de desarrollo (Windows 10), compilación release, con un repositorio sintético de 50.000 commits
(`cargo run --release --example load -p delfos-core -- <repo> [texto]`):

| Caso | Tiempo |
|---|---|
| Leer, ordenar y calcular los carriles de 50.000 commits | ~0,7 s |
| Lo mismo con el fichero commit-graph (`git commit-graph write --reachable`) | ~0,6 s |
| `git log --all --format=…` de los mismos commits, como referencia | ~0,65 s |
| Primera lectura con la caché de disco del sistema fría | ~9 s |
| Buscar en los 50.000 commits (`-- <repo> <texto>`), con texto ASCII / con acentos | ~12 ms / ~20 ms |

El instalador de Windows (NSIS) ocupa 4 MB: usa la WebView del sistema en vez de traer un navegador.

El núcleo va al ritmo de `git log`: el coste está en descomprimir los objetos, no en el layout. Después de cargar, el
scroll solo pinta las filas visibles, así que no depende del tamaño del repositorio.

## Estructura

```
├── crates/delfos-core/   # núcleo: lectura con gitoxide, orden, layout de carriles, menú de ramas, cambio de rama
│   ├── src/              # graph.rs (carriles), order.rs (orden), repo.rs (lectura), branches.rs (menú de ramas),
│   │                     # switch.rs (git switch), detail.rs, changes.rs y file_diff.rs (un commit),
│   │                     # search.rs (búsqueda), history.rs
│   ├── tests/            # repositorios reales creados con git: carga, ramas, cambio de rama, detalle y diff
│   └── examples/load.rs  # mide la carga de un repositorio y una búsqueda
├── src-tauri/            # app Tauri: comandos, estado, configuración, permisos e iconos
├── ui/                   # Svelte 5: App, Sidebar, GraphView (lista virtualizada), CommitPanel, DiffView y tests
├── assets/logo.svg       # logo; los iconos salen de aquí con `pnpm tauri icon`
├── docs/                 # arquitectura, ADR, specs, flujo de git e imágenes
└── .github/              # CI, título de los PR, release, dependabot y plantillas
```

## Calidad y CI/CD

| Workflow | Cuándo | Qué hace |
|---|---|---|
| `ci.yml` | push a `main`/`develop`, PRs | **UI**: ESLint, Prettier, svelte-check, Vitest y build. **Rust** (Windows): rustfmt, clippy `pedantic` con avisos como errores y tests. **Instalador**: `tauri build` en los PR y pushes a `main`, con el instalador como artefacto |
| `pr-title.yml` | PRs | gitmoji + Conventional Commits en el título (`✨ feat(ui): ...`) |
| `release.yml` | tag `vX.Y.Z` | comprueba que el tag coincide con las tres versiones del proyecto, compila el instalador, lo firma y crea la Release con las notas del CHANGELOG y `latest.json`, que avisa a las versiones instaladas |

Las dependencias (Cargo, pnpm y las actions) las propone Dependabot una vez al mes contra `develop`.

Ramas, commits y releases: [docs/git-workflow.md](docs/git-workflow.md) · Cómo contribuir:
[CONTRIBUTING.md](CONTRIBUTING.md) · Plan: [ROADMAP.md](ROADMAP.md) · Cambios: [CHANGELOG.md](CHANGELOG.md)

## Licencia

MIT. Ver [LICENSE](LICENSE).
