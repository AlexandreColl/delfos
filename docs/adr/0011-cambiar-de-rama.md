# 0011 · Cambiar de rama es la única escritura, y la hace `git switch`

- **Estado:** Aceptada (sustituye a [0008](0008-solo-lectura.md))
- **Fecha:** 2026-12-01

## Contexto

La v0.1 era de solo lectura ([0008](0008-solo-lectura.md)). Con el menú lateral de ramas, lo natural es poder cambiar
a una rama desde él: es la operación que más se hace al mirar el grafo, y salir a la terminal para un `git switch`
corta el flujo. Cambiar de rama sí toca el disco: el directorio de trabajo, `HEAD` y, para una rama remota, la
configuración de la rama nueva. Además, git tiene casos delicados: cambios sin guardar que chocarían con la otra rama,
ramas abiertas en otro worktree, repositorios con hooks, sparse checkout o LFS.

## Decisión

- **Cambiar de rama es la única operación que escribe.** Todo lo demás sigue siendo de solo lectura: ni commits, ni
  merges, ni fetch, ni borrar ramas.
- **Solo por una acción explícita**: doble clic (o Ctrl+Enter) sobre una rama del menú lateral.
- **La hace `git switch`, no gitoxide.** Leer sigue con gitoxide ([0003](0003-leer-el-repositorio-con-gitoxide.md)).
  `git switch` actualiza el directorio de trabajo, ejecuta los hooks y respeta sparse checkout y LFS, y es lo mismo
  que haría el usuario en la terminal. Se lanza con mensajes en inglés (`LC_ALL=C`) para reconocer sus errores y sin
  esperar nunca una contraseña (`GIT_TERMINAL_PROMPT=0`).
- **Nunca se fuerza.** No se usa `--force`, `--discard-changes` ni `--merge`, ni se hace stash por el usuario. Si git
  se niega porque se perderían cambios, Delfos muestra los ficheros afectados y no hace nada más.
- **Antes de lanzar git**, el núcleo comprueba que la rama existe (así un nombre nunca llega a git como opción) y que no
  está abierta en otro worktree; en ese caso la interfaz ofrece abrir ese worktree en vez de intentarlo.
- **Una rama remota sin rama local** crea la local que la sigue (`git switch --create <rama> --track <remoto>/<rama>`).
  Si ya existe una local con ese nombre, se cambia a ella.

## Alternativas descartadas

- **Seguir en solo lectura.** Más simple y seguro, pero obliga a salir de Delfos para lo que más se hace al mirar
  ramas.
- **Hacer el checkout con gitoxide.** Sin procesos, pero gitoxide todavía no cubre el cambio de rama en un repositorio
  existente con todas las garantías de git (comprobar cambios locales, hooks, sparse checkout, LFS). Reimplementar esas
  comprobaciones sería arriesgar los datos del usuario.
- **Stash automático de los cambios.** Cómodo, pero esconde trabajo del usuario sin que lo pida y puede acabar en
  conflictos al recuperarlo.
- **Más operaciones (fetch, crear, borrar o fusionar ramas).** Cada una tiene sus propios riesgos; si alguna se pide,
  tendrá su propia ADR.

## Consecuencias

- **A favor.**
  - Se navega por las ramas sin salir de Delfos.
  - Las garantías son las de git: si `git switch` no perdería datos en la terminal, tampoco aquí.
  - Los casos difíciles tienen test con repositorios reales: rama en otro worktree, cambios que chocan, cambios que no
    chocan y se conservan, rama remota que crea la local, nombres inexistentes.
- **En contra.**
  - Cambiar de rama necesita `git` instalado (leer no). Si falta, Delfos lo dice y sigue funcionando como visor.
  - Ya no es cierto que abrir Delfos nunca toque el repositorio; sigue siéndolo mientras no se haga doble clic sobre
    una rama.
  - Un hook `post-checkout` del repositorio se ejecuta, como en la terminal.

## Cuándo revisarla

Si gitoxide llega a cubrir el cambio de rama con las mismas comprobaciones que git (cambios locales, hooks, sparse
checkout), se podría quitar la dependencia de `git` instalado. Si se pide otra operación de escritura, tendrá su propia
ADR.

## Revisiones

- **2026-12-05.** Cambiar a un tag, que deja `HEAD` desacoplado, también es esta escritura, y antes de cambiar desde
  un `HEAD` desacoplado se comprueba que no se dejan commits sin rama: ver [0012](0012-checkout-de-un-tag.md).
