# 0012 · Cambiar a un tag deja `HEAD` desacoplado, y nunca se dejan commits atrás

- **Estado:** Aceptada (amplía [0011](0011-cambiar-de-rama.md))
- **Fecha:** 2026-12-05

## Contexto

Desde el menú lateral se cambia de rama ([0011](0011-cambiar-de-rama.md)), pero los tags solo servían para ir a su
commit. Mirar el código de una versión publicada (reproducir un fallo de la `v0.1.0`, compilar una versión vieja) es
el otro uso habitual, y obliga a salir a la terminal para un `git switch --detach v0.1.0`.

Un tag no es una rama: no se puede estar «en» un tag, así que `HEAD` queda desacoplado en su commit. Eso trae un riesgo
que no había con las ramas: si el usuario hace commits con `HEAD` desacoplado y después cambia a otra cosa, esos
commits ya no están en ninguna rama. git solo avisa y los deja atrás; desaparecen del grafo y solo quedan en el reflog
hasta que caduca.

## Decisión

- **Cambiar a un tag es la misma escritura de 0011**: la hace `git switch` y no se fuerza nunca. Si se perderían
  cambios locales, Delfos muestra los ficheros afectados y no hace nada más.
- **Solo por una acción explícita**: doble clic, Ctrl+Enter o el menú contextual sobre un tag del menú lateral.
- **La hace `git switch --detach refs/tags/<tag>`.** Con el nombre completo, git nunca lo confunde con una rama que se
  llame igual. Antes de lanzarlo, el núcleo comprueba que el tag existe (así el nombre nunca llega a git como opción).
- **Nunca se dejan commits atrás.** Antes de cambiar desde un `HEAD` desacoplado, a un tag o a una rama, el núcleo
  cuenta los commits de `HEAD` a los que no llega ninguna referencia (ramas, ramas remotas, tags). Si hay alguno, no
  lanza git y dice cuántos son y que hay que crear una rama en ellos. Delfos no crea esa rama: sería otra escritura.
- **La interfaz dice dónde está `HEAD`**: «HEAD desacoplado en v0.1.0» en el menú lateral y en la barra, y marca el
  tag como el actual.

## Alternativas descartadas

- **Dejar los tags solo para navegar.** Obliga a salir a la terminal para mirar una versión.
- **Crear una rama desde el tag** (`git switch --create <rama> <tag>`). Evita el `HEAD` desacoplado, pero deja ramas
  que el usuario no pidió y tendría que borrar, y crear ramas es otra operación de escritura.
- **Hacer como git: avisar y dejar los commits atrás.** Seguirían en el reflog, pero Delfos no lo muestra, así que para
  el usuario estarían perdidos.
- **Ofrecer crear la rama al encontrar commits sin rama.** Cómodo, pero es otra escritura; si se pide, tendrá su
  propia ADR.

## Consecuencias

- **A favor.**
  - Se mira cualquier versión sin salir de Delfos, con las mismas garantías que al cambiar de rama.
  - Protege de un caso en el que git solo avisa: abandonar commits con `HEAD` desacoplado.
  - Los casos tienen test con repositorios reales: tag anotado y ligero, tag que se llama como una rama, tag
    inexistente, cambios locales que chocan, commits sin rama (se bloquea, y deja de bloquearse al crear una rama) y
    volver a una rama.
- **En contra.**
  - Contar los commits sin rama recorre el historial desde `HEAD` hasta las referencias. Solo se hace con `HEAD`
    desacoplado, y es inmediato cuando `HEAD` está justo en un tag o una rama, que es el caso normal.
  - Quien quiera abandonar esos commits a propósito tiene que hacerlo en la terminal.

## Cuándo revisarla

Si se pide crear ramas desde Delfos, la protección podría ofrecer crear la rama en vez de solo pararse.
