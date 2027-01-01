# Roadmap

Cada versión es una release en GitHub (`vX.Y.Z`) con su instalador y su entrada en el [CHANGELOG](CHANGELOG.md).
Cada funcionalidad es una rama `feature/<tema>`, un PR a `develop` y un commit `✨ feat(<ámbito>): ...`. Las
decisiones que cambian la forma de la aplicación llevan su [ADR](docs/adr/README.md).

Leyenda: ✅ hecho · 🟡 en curso · ⬜ pendiente · 🔬 requiere investigación

---

## Fase 0 · Decisiones

| Estado | Tarea |
|---|---|
| ✅ | Alcance: solo la vista central de un cliente como GitKraken (el grafo de ramas), sin panel lateral ni operaciones |
| ✅ | Primera opción estudiada: app nativa con .NET 10 + Avalonia → **rechazada** por el pulido visual ([ADR 0001](docs/adr/0001-app-nativa-con-dotnet-y-avalonia.md)) |
| ✅ | Tauri 2 con el núcleo en Rust frente a Rust puro con egui → **Tauri + Svelte** ([ADR 0002](docs/adr/0002-tauri-con-nucleo-en-rust.md)) |
| ✅ | Comprobar el equipo: Rust 1.99 (MSVC), Node 26, pnpm 12, git 2.55 y WebView2 instalados |
| ✅ | Todo a la última versión estable: Rust 1.100.1, pnpm 12.25.1, Tauri 2.13, gix 0.91, Vite 8, Svelte 5.59, ESLint 10 y Vitest 5. TypeScript se queda en 6.0.3 (ver riesgos) |
| ✅ | Gestor de paquetes de la UI: **pnpm** en vez de npm ([ADR 0010](docs/adr/0010-pnpm-como-gestor-de-paquetes.md)) |
| ✅ | Lectura del repositorio con gitoxide 0.91, API comprobada contra su código fuente ([ADR 0003](docs/adr/0003-leer-el-repositorio-con-gitoxide.md)) |

## Fase 1 · v0.1.0 — La vista central del grafo

| Estado | Tarea |
|---|---|
| ✅ | Workspace de Cargo (`delfos-core` + `src-tauri`) y UI con Vite, Svelte 5 y TypeScript estricto |
| ✅ | Lectura de ramas locales, remotas (sin `origin/HEAD`), tags (los anotados, pelados hasta el commit) y `HEAD`, también desacoplado o sin commits |
| ✅ | Orden por fecha con hijos antes que padres, resistente a relojes desajustados ([ADR 0004](docs/adr/0004-orden-de-los-commits-en-el-nucleo.md)) |
| ✅ | Layout de carriles por filas con segmentos `top` / `pass` / `bottom` y reutilización de carriles libres ([ADR 0005](docs/adr/0005-layout-de-carriles-por-filas.md)) |
| ✅ | Estado en el backend y bloques de 256 filas bajo demanda ([ADR 0006](docs/adr/0006-ventanas-de-filas.md)) |
| ✅ | Lista virtualizada y grafo en canvas: codos redondeados, merges más pequeños, anillo en `HEAD` y línea de las etiquetas al nodo ([ADR 0007](docs/adr/0007-svelte-y-canvas.md)) |
| ✅ | Etiquetas de rama y tag; una rama local y su remota en el mismo commit comparten etiqueta; `+N` con el resto en el tooltip |
| ✅ | Columnas de mensaje, autor (iniciales con color estable), fecha relativa en español y SHA; cabecera fija |
| ✅ | Selección con ratón y teclado (↑ ↓, RePág, AvPág, Inicio, Fin) |
| ✅ | Abrir con el diálogo de carpetas, por línea de comandos o el último repositorio abierto; recargar |
| ✅ | Tema oscuro y claro según el sistema |
| ✅ | Medido con 50.000 commits: ~0,7 s, al ritmo de `git log` |
| ✅ | Calidad: clippy `pedantic` sin avisos, rustfmt, ESLint, Prettier, svelte-check; 12 tests de Rust y 14 de la UI ([ADR 0009](docs/adr/0009-calidad-de-ingenieria.md)) |
| ✅ | Documentación: README en castellano e inglés, caso de arquitectura, ADR, flujo de git, CONTRIBUTING y CHANGELOG |
| ✅ | Primer commit en `main` y rama `develop` |
| ✅ | Repositorio público en GitHub, `scripts/github-setup.sh` (rulesets de `main` y `develop`), Dependabot y escaneo de secretos con protección al hacer push |
| ✅ | CI en verde en GitHub (UI en Ubuntu, Rust e instalador en Windows) |
| ✅ | [Release `v0.1.0`](https://github.com/AlexandreColl/delfos/releases/tag/v0.1.0) con el instalador NSIS: el grafo y lo ya hecho de la Fase 2 |

## Fase 2 · v0.1.0 y v0.2.0 — Menú lateral de ramas y cambiar de rama

La `v0.1.0` trajo, junto con el grafo, el menú y el cambio de rama; la `v0.2.0`, el menú redimensionable y plegable,
el menú contextual y el cambio a un tag.

| Estado | Tarea |
|---|---|
| ✅ | Cambio de alcance: cambiar de rama es la única escritura, con `git switch` y sin forzar nunca ([ADR 0011](docs/adr/0011-cambiar-de-rama.md), sustituye a la 0008) |
| ✅ | Ramas locales con su remota, `↑ ↓` y "remota borrada"; la actual marcada |
| ✅ | Gitflow: desde `gitflow.*` de la configuración o por convención (`develop` y los prefijos de siempre); `main` y `develop` arriba y el resto en carpetas por prefijo |
| ✅ | Remotas agrupadas por remoto (también remotos con `/` en el nombre) |
| ✅ | Worktrees con su carpeta y su rama; las ramas abiertas en otro worktree, marcadas. Los commits de un worktree desacoplado también salen en el grafo |
| ✅ | Tags anotados y ligeros, ordenados por versión |
| ✅ | `HEAD` desacoplado como primera fila del menú |
| ✅ | Clic: saltar al commit en el grafo. Doble clic o Ctrl+Enter: cambiar de rama, crear la local de una remota o abrir el worktree donde está la rama |
| ✅ | Cambios sin guardar que se perderían: no se cambia y se listan los ficheros |
| ✅ | Filtro de ramas, secciones y carpetas plegables, barra con el color del carril |
| ✅ | Tests con repositorios reales: seguimiento, gitflow, worktrees, tags, `HEAD` desacoplado y los siete casos de cambio de rama |
| ✅ | Rutas de Windows con nombres cortos (`ALEXAN~1`) comparadas bien al detectar el worktree abierto |
| ✅ | Menú lateral redimensionable (arrastrando el borde o con el teclado) y plegable (botón, Ctrl+B o arrastrando hasta el borde); recuerda el ancho y si estaba oculto |
| ✅ | Menú contextual (clic derecho, tecla de menú o Mayús+F10) en ramas, remotas, worktrees y tags: cambiar de rama o abrir el worktree, ir al commit y copiar el nombre o la ruta |
| ✅ | Cambiar a un tag (doble clic, Ctrl+Enter o menú contextual), que deja `HEAD` desacoplado; nunca se sale de un `HEAD` desacoplado con commits sin rama ([ADR 0012](docs/adr/0012-checkout-de-un-tag.md)) |
| ✅ | [Release `v0.2.0`](https://github.com/AlexandreColl/delfos/releases/tag/v0.2.0) con el instalador NSIS: menú redimensionable y plegable, menú contextual y cambio a un tag |

## Fase 3 · v0.3.0 — Detalle del commit

| Estado | Tarea |
|---|---|
| ✅ | Panel lateral con el commit seleccionado: mensaje completo, autor y committer, fechas (en la zona horaria del commit), padres (un clic salta a ellos) y referencias |
| ✅ | Ficheros cambiados respecto al primer padre (añadido, modificado, borrado, renombrado), con gitoxide |
| ✅ | Copiar el SHA y el mensaje |
| ✅ | Diff de un fichero respecto al primer padre, solo para leer y en lugar del grafo ([ADR 0013](docs/adr/0013-diff-de-un-fichero.md)) |
| ✅ | [Release `v0.3.0`](https://github.com/AlexandreColl/delfos/releases/tag/v0.3.0) con el instalador NSIS: panel de detalle del commit, ficheros cambiados y diff de un fichero |

## Fase 4 · v0.4.0 — Navegar repositorios grandes

| Estado | Tarea |
|---|---|
| ✅ | Búsqueda por mensaje, autor o SHA, con saltos entre resultados ([ADR 0014](docs/adr/0014-busqueda-en-el-nucleo.md)) |
| ✅ | Lista de ramas y tags para saltar a su commit (el menú lateral de la Fase 2) |
| ✅ | Columnas redimensionables y ancho del grafo ajustable: se ajusta solo a sus carriles hasta 480 px, y a mano hasta verlos todos |
| ✅ | [Release `v0.4.0`](https://github.com/AlexandreColl/delfos/releases/tag/v0.4.0) con el instalador NSIS: búsqueda de commits, columnas redimensionables y ancho del grafo ajustable |

## Fase 5 · v0.5.0 y v0.6.0 — Repositorios vivos y con muchas ramas

La `v0.5.0` trae los repositorios recientes y la recarga automática; la `v0.6.0`, las pestañas y los stashes. Lo que
sigue en 🔬, para los repositorios con muchas ramas o muy grandes, queda para más adelante.

| Estado | Tarea |
|---|---|
| ✅ | Recargar solo cuando cambian `refs/`, `packed-refs` o `HEAD` (vigilar la carpeta `.git`) ([spec 0016](docs/specs/0016-recarga-automatica.md)) |
| ✅ | Conservar la selección y la posición del scroll al recargar ([spec 0016](docs/specs/0016-recarga-automatica.md)) |
| ✅ | Repositorios recientes junto a «Abrir repositorio…» y el nombre del repositorio en el título de la ventana ([spec 0013](docs/specs/0013-repositorios-recientes.md)) |
| ✅ | Pestañas: varios repositorios en la misma ventana ([spec 0017](docs/specs/0017-pestanas.md)) |
| ✅ | Mostrar los stashes como GitKraken, colgados de su commit ([spec 0018](docs/specs/0018-stashes.md)) |
| 🔬 | Compactar carriles: desplazar las líneas hacia la izquierda cuando se liberan carriles, para que los repositorios con muchas ramas abiertas no se corten |
| 🔬 | Carga incremental: mostrar las primeras filas antes de terminar de leer todo el historial |
| 🔬 | Leer los commits en paralelo o desde el commit-graph para bajar del medio segundo en repositorios de 100.000+ commits |
| ✅ | [Release `v0.5.0`](https://github.com/AlexandreColl/delfos/releases/tag/v0.5.0) con el instalador NSIS: repositorios recientes, recarga automática y, de otras fases, el tema manual y la interfaz en tres idiomas |
| ✅ | [Release `v0.6.0`](https://github.com/AlexandreColl/delfos/releases/tag/v0.6.0) con el instalador NSIS: las pestañas y los stashes en el grafo |

## Fase 6 · v0.7.0 y v1.0.0 — Distribución

| Estado | Tarea |
|---|---|
| ⬜ | Instalador firmado (Authenticode) para evitar el aviso de SmartScreen |
| ✅ | Actualizarse desde Delfos, con el plugin `updater` de Tauri y las Releases de GitHub ([spec 0019](docs/specs/0019-actualizaciones.md)) |
| ⬜ | Builds de Linux (AppImage, deb) y macOS en la release |
| ✅ | Interfaz en catalán, castellano e inglés, por defecto la de Windows ([spec 0015](docs/specs/0015-idiomas.md)) |
| ✅ | [Release `v0.7.0`](https://github.com/AlexandreColl/delfos/releases/tag/v0.7.0) con el instalador NSIS: actualizarse desde Delfos |
| ✅ | [Release `v0.7.1`](https://github.com/AlexandreColl/delfos/releases/tag/v0.7.1) con el instalador NSIS: dependencias al día |

## Extras opcionales

| Estado | Tarea |
|---|---|
| ⬜ | Avatares reales de los autores (Gravatar o GitHub), con opción de desactivarlos: envían el correo (hasheado) a un tercero |
| ✅ | Tema manual (claro / oscuro / sistema), por defecto el del sistema ([spec 0014](docs/specs/0014-tema-manual.md)) |
| ⬜ | Exportar el grafo visible como imagen |
| ⬜ | Ocultar y mostrar ramas (p. ej. solo locales, o sin remotas), recalculando el layout en el núcleo: útil en repositorios con muchas ramas remotas |

---

## Riesgos conocidos

- **gitoxide es 0.x**: cada versión menor puede romper la API. Se fija la versión en `Cargo.toml` y Dependabot
  propone el salto en un PR, donde lo prueban los tests de repositorios reales.
- **Tauri 3** está en alfa. Cuando salga estable habrá que migrar (configuración, permisos y plugins); hasta entonces
  se sigue en la rama 2.
- **WebView2 en Windows LTSC** puede no estar instalado. El instalador NSIS lo descarga, pero sin conexión no
  arranca.
- **Primera carga en frío**: con la caché de disco vacía, 50.000 commits tardan ~9 s en vez de ~0,7 s. Lo
  mitigaría la carga incremental (Fase 5).
- **Grafos muy anchos**: el grafo se ajusta solo hasta 480 px (28 carriles) y corta los de la derecha. Se puede
  ensanchar a mano hasta verlos todos, a costa del mensaje, hasta que haya compactación de carriles (Fase 5).
- **TypeScript 7** (el compilador nativo en Go) ya es estable y svelte-check la acepta, pero typescript-eslint 8.79 solo
  llega a la 6.0.x porque carga la API del compilador, que cambia. Se queda en 6.0.3 y Dependabot ignora sus versiones
  mayores y menores hasta que typescript-eslint la soporte.
