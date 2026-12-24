# Registro de decisiones de arquitectura (ADR)

Cada fichero recoge una decisión: el contexto en que se tomó, lo que se decidió, las alternativas que se
descartaron, lo que cuesta y cuándo habría que revisarla. Una decisión no se borra nunca. Cuando otra la sustituye,
cambia su estado y enlaza a la nueva, así que el registro también cuenta cómo ha evolucionado la aplicación.

La vista de conjunto (diagramas, atributos de calidad, rendimiento y escalado) está en el
[caso de arquitectura](../architecture.md). Las nuevas se escriben con la [plantilla](template.md).

## Estados

| Estado | Significado |
|---|---|
| Aceptada | En vigor |
| Sustituida | Otra ADR la reemplaza; se enlaza a ella |
| Rechazada | Se estudió y no se adoptó; se guarda el porqué |

Una ADR aceptada que cambia en parte, sin cambiar de fondo, lleva una sección **Revisiones** con la fecha y el
cambio.

## Índice

| ADR | Decisión | Estado | Fecha |
|---|---|---|---|
| [0001](0001-app-nativa-con-dotnet-y-avalonia.md) | Aplicación nativa con .NET y Avalonia | Rechazada | 2026-12-01 |
| [0002](0002-tauri-con-nucleo-en-rust.md) | Tauri 2 con el núcleo en Rust y la interfaz web | Aceptada | 2026-12-01 |
| [0003](0003-leer-el-repositorio-con-gitoxide.md) | Leer el repositorio con gitoxide | Aceptada | 2026-12-01 |
| [0004](0004-orden-de-los-commits-en-el-nucleo.md) | El núcleo ordena los commits: hijos antes que padres, los recientes primero | Aceptada | 2026-12-01 |
| [0005](0005-layout-de-carriles-por-filas.md) | Layout de carriles por filas, puro y en el núcleo | Aceptada | 2026-12-01 |
| [0006](0006-ventanas-de-filas.md) | El historial vive en el backend y la UI pide ventanas de filas | Aceptada | 2026-12-01 |
| [0007](0007-svelte-y-canvas.md) | Svelte 5 y canvas 2D para la vista del grafo | Aceptada | 2026-12-01 |
| [0008](0008-solo-lectura.md) | Delfos nunca escribe en el repositorio | Sustituida por [0011](0011-cambiar-de-rama.md) | 2026-12-01 |
| [0009](0009-calidad-de-ingenieria.md) | Calidad de ingeniería y entrega | Aceptada | 2026-12-01 |
| [0010](0010-pnpm-como-gestor-de-paquetes.md) | pnpm como gestor de paquetes de la UI | Aceptada | 2026-12-01 |
| [0011](0011-cambiar-de-rama.md) | Cambiar de rama es la única escritura, y la hace `git switch` | Aceptada | 2026-12-01 |
| [0012](0012-checkout-de-un-tag.md) | Cambiar a un tag deja `HEAD` desacoplado, y nunca se dejan commits atrás | Aceptada | 2026-12-05 |
| [0013](0013-diff-de-un-fichero.md) | El diff de un fichero se calcula en el núcleo y se ve en lugar del grafo, solo para leer | Aceptada | 2026-12-06 |
| [0014](0014-busqueda-en-el-nucleo.md) | La búsqueda recorre el historial en el núcleo y solo devuelve a qué commit saltar | Aceptada | 2026-12-07 |
| [0015](0015-errores-como-datos.md) | El núcleo devuelve los errores como datos y la UI los escribe | Aceptada | 2026-12-15 |
| [0016](0016-vigilar-las-referencias.md) | El núcleo vigila las referencias del repositorio y avisa a la UI para que recargue | Aceptada | 2026-12-16 |
| [0017](0017-varios-repositorios-en-una-ventana.md) | Una sola ventana, con varios repositorios abiertos a la vez en el backend | Aceptada | 2026-12-23 |
| [0018](0018-actualizar-desde-github.md) | Delfos se actualiza con el updater de Tauri, desde las Releases de GitHub y con una clave propia | Aceptada | 2026-12-24 |
