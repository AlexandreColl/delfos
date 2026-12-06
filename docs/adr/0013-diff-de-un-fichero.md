# 0013 · El diff de un fichero se calcula en el núcleo y se ve en lugar del grafo, solo para leer

- **Estado:** Aceptada
- **Fecha:** 2026-12-06

## Contexto

El panel de detalle lista los ficheros que cambió un commit respecto a su primer padre, pero no qué cambió en cada
uno. El roadmap dejaba la duda abierta: el objetivo de Delfos es ver ramas, no revisar código. Sin el diff, la
pregunta que sigue a «qué tocó este commit» obliga a salir a la terminal o a otra herramienta.

Las fuerzas en juego:

- **El ancho.** El panel mide 340 px; un diff necesita el ancho de una línea de código.
- **El volumen.** Un fichero cambiado puede ser un `pnpm-lock.yaml` de miles de líneas, un binario o un fichero de
  cientos de MB. Ni el historial ([0006](0006-ventanas-de-filas.md)) ni la lista de ficheros cruzan el puente enteros.
- **La configuración del repositorio.** git decide qué es binario y con qué algoritmo comparar según
  `.gitattributes` y `diff.algorithm`, y puede lanzar programas externos (`textconv`, `diff.<driver>.command`).
- **La única escritura** sigue siendo cambiar de rama o a un tag ([0011](0011-cambiar-de-rama.md),
  [0012](0012-checkout-de-un-tag.md)).

## Decisión

- **El diff entra, solo para leer.** Un clic en un fichero de la lista abre su diff respecto al primer padre, la misma
  base que la lista. No se puede preparar, descartar ni revertir nada.
- **Se ve en lugar del grafo, por encima de él.** Ocupa el área del grafo y deja visibles el menú de ramas y el panel,
  para pasar de un fichero a otro con un clic. Se cierra con ✕ o con Escape, y el grafo sigue como estaba (el
  desplazamiento y la selección). Cambiar de commit lo cierra.
- **Vista unificada**, como `git diff`: una columna con los números de línea de antes y de después, 3 líneas de
  contexto y una cabecera por bloque. Sin resaltado de sintaxis ni de palabras.
- **Lo calcula el núcleo con gitoxide** (`gix-diff`, que usa imara-diff), con el algoritmo de `diff.algorithm`.
  `.gitattributes` decide qué es binario. Delfos nunca lanza los programas externos que configure el repositorio:
  compara siempre el contenido guardado en git.
- **La UI pide el diff con `get_diff(commit, ruta, origen)`.** El núcleo busca la ruta en el árbol del commit y la ruta
  de origen (la misma salvo en un renombrado) en el del primer padre. No repite la comparación de árboles de la lista.
- **Límites.** Un fichero de más de 2 MiB en cualquiera de los dos lados no se compara. Del diff cruzan el puente como
  mucho 10.000 líneas, y la UI pinta solo las visibles, como en el grafo.
- **Los casos sin texto se explican en vez de fallar:** un binario (con los tamaños), un fichero demasiado grande, un
  submódulo (de qué commit a qué commit), un cambio que solo toca los finales de línea, un cambio de modo y un contenido
  que no está en un clon parcial (Delfos no lo descarga).

## Alternativas descartadas

- **Dejarlo fuera y ofrecer abrir la herramienta de diff del usuario** (`git difftool`). Lanzar un programa externo
  configurado en el repositorio es ejecutar código ajeno, y saca al usuario de la aplicación.
- **Mostrarlo dentro del panel.** 340 px no dan para una línea de código; ensancharlo encogería el grafo.
- **Una ventana o un modal aparte.** Taparía la lista de ficheros, que es justo lo que se usa para saltar de uno a otro.
- **Calcularlo en la UI** (por ejemplo con `jsdiff`). Habría que mandar los dos ficheros enteros por el puente y
  reimplementar en JavaScript lo que git decide con `.gitattributes`.
- **Un editor de código embebido** (Monaco, CodeMirror) con vista lado a lado y resaltado. Varios MB más en un
  instalador de 2,5 MB para una aplicación que no edita código.

## Consecuencias

- **A favor.**
  - Se ve qué cambió sin salir de Delfos, con las mismas reglas de git para binarios y algoritmo.
  - El coste no depende del tamaño del repositorio, solo de los dos ficheros, y está acotado por los límites.
  - El núcleo se prueba con repositorios reales: modificado, añadido, borrado, renombrado con cambios, binario,
    demasiado grande, solo finales de línea, cambio de modo, submódulo y recorte de líneas.
- **En contra.**
  - Una vista más que mantener. Se mitiga reutilizando la virtualización del grafo.
  - Sin resaltado ni vista lado a lado, leer cambios grandes cuesta más que en una herramienta de revisión.
  - Los ficheros de más de 2 MiB y las líneas a partir de la 10.000 hay que verlos en la terminal.
  - Un repositorio que use `textconv` (por ejemplo, para ver documentos de Office como texto) los verá como binarios.

## Cuándo revisarla

Si se pide resaltado de sintaxis o vista lado a lado, o si los límites se quedan cortos en repositorios reales. Si
Delfos llega a escribir algo más que el cambio de rama, preparar o descartar cambios desde esta vista necesitaría su
propia ADR.
