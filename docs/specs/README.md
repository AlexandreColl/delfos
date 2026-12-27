# Specs de funcionalidades

Cada funcionalidad de Delfos tiene su spec: el problema que resuelve, los criterios de aceptación que debe cumplir, lo
que deja fuera y cómo se comprueba cada criterio. Se escribe y se revisa **antes del código**, para discutir el qué
cuando todavía es barato cambiarlo.

Una spec y una ADR se complementan. La spec dice **qué hace** una funcionalidad y cómo se sabe que lo hace; la
[ADR](../adr/README.md) dice **por qué la aplicación tiene la forma** que tiene. Una funcionalidad que cambia esa forma
(un comando que escribe en el repositorio, un dato que cruza el puente de otra manera) lleva las dos, y la spec enlaza
la ADR en vez de repetirla. Las nuevas se escriben con la [plantilla](template.md).

## Estados

| Estado | Significado |
|---|---|
| Borrador | Se está escribiendo; quedan preguntas abiertas |
| Aprobada | Revisada y fusionada en `develop`; ya se puede escribir el código |
| Implementada (vX.Y.Z) | Está en esa versión (o en *Unreleased*) y cada criterio tiene su verificación |
| Descartada | Se estudió y no se hace; se guarda el porqué |

## Cómo se trabaja

1. **Spec.** En una rama `docs/spec-<nombre>`, la spec en Borrador con el siguiente número libre. Cuando no quedan
   preguntas abiertas pasa a Aprobada y se fusiona con su propio PR (`📝 docs: add the spec for …`).
2. **Código.** El PR de la funcionalidad enlaza la spec. Cada criterio de aceptación acaba en un test o, si solo se
   puede ver en la app, en un paso de la comprobación a mano del PR.
3. **Cierre.** En el mismo PR, la spec pasa a Implementada: las tareas se cambian por los PR en que se entregó y la
   tabla de verificación nombra el test o la comprobación de cada criterio.

A diferencia de una ADR, una spec implementada se mantiene al día. Un PR que cambia el comportamiento de una
funcionalidad cambia también sus criterios y su verificación; git guarda cómo eran antes.

## Las specs de lo que ya había

Las specs 0001 a 0012 se escribieron después del código, el 2026-12-07, para que todo lo que Delfos ya hace tenga
también la suya. Por eso cambian dos secciones de la plantilla:

- **Decisiones** en vez de *Preguntas abiertas*: lo que se decidió al implementarla y no estaba escrito en ninguna ADR.
- **Entregado en** en vez de *Tareas*: los PR, o el commit inicial para lo que llegó en él.

En las tablas de verificación, **A mano** marca un criterio que se comprueba en la app real porque depende de lo que
se ve o de la interacción, sin test automático. **Sin test** marca uno que se podría probar con un test y todavía no
lo tiene.

## Índice

| Spec | Funcionalidad | Estado | ADR |
|---|---|---|---|
| [0001](0001-abrir-un-repositorio.md) | Abrir un repositorio y ver su historial | Implementada (v0.1.0) | [0003](../adr/0003-leer-el-repositorio-con-gitoxide.md), [0004](../adr/0004-orden-de-los-commits-en-el-nucleo.md), [0006](../adr/0006-ventanas-de-filas.md) |
| [0002](0002-grafo-de-carriles.md) | Grafo de carriles y etiquetas | Implementada (v0.1.0) | [0005](../adr/0005-layout-de-carriles-por-filas.md), [0007](../adr/0007-svelte-y-canvas.md) |
| [0003](0003-menu-lateral-de-ramas.md) | Menú lateral de ramas | Implementada (v0.1.0; CA-3 y CA-5, v0.4.0) | — |
| [0004](0004-cambiar-de-rama.md) | Cambiar de rama | Implementada (v0.1.0) | [0011](../adr/0011-cambiar-de-rama.md) |
| [0005](0005-redimensionar-y-ocultar-el-menu-lateral.md) | Redimensionar y ocultar el menú lateral | Implementada (v0.2.0) | — |
| [0006](0006-menu-contextual.md) | Menú contextual del menú lateral | Implementada (v0.2.0) | — |
| [0007](0007-cambiar-a-un-tag.md) | Cambiar a un tag con `HEAD` desacoplado | Implementada (v0.2.0) | [0012](../adr/0012-checkout-de-un-tag.md) |
| [0008](0008-detalle-del-commit.md) | Panel de detalle del commit | Implementada (v0.3.0; CA-2, CA-6 y CA-9, v0.4.0) | — |
| [0009](0009-ficheros-cambiados.md) | Ficheros cambiados de un commit | Implementada (v0.3.0) | — |
| [0010](0010-diff-de-un-fichero.md) | Diff de un fichero | Implementada (v0.3.0) | [0013](../adr/0013-diff-de-un-fichero.md) |
| [0011](0011-busqueda.md) | Buscar commits por mensaje, autor o SHA | Implementada (v0.4.0) | [0014](../adr/0014-busqueda-en-el-nucleo.md) |
| [0012](0012-columnas-redimensionables.md) | Columnas redimensionables y ancho del grafo | Implementada (v0.4.0) | — |
| [0013](0013-repositorios-recientes.md) | Título de la ventana y repositorios recientes | Implementada (v0.5.0) | — |
| [0014](0014-tema-manual.md) | Tema manual | Implementada (v0.5.0) | — |
| [0015](0015-idiomas.md) | Idiomas de la interfaz: catalán, castellano e inglés | Implementada (v0.5.0) | [0015](../adr/0015-errores-como-datos.md) |
| [0016](0016-recarga-automatica.md) | Recarga automática | Implementada (v0.5.0) | [0016](../adr/0016-vigilar-las-referencias.md) |
| [0017](0017-pestanas.md) | Pestañas: varios repositorios en la misma ventana | Implementada (v0.6.0) | [0017](../adr/0017-varios-repositorios-en-una-ventana.md) |
| [0018](0018-stashes.md) | Stashes en el grafo | Implementada (v0.6.0) | — |
| [0019](0019-actualizaciones.md) | Actualizaciones desde Delfos | Implementada (*Unreleased*) | [0018](../adr/0018-actualizar-desde-github.md) |
