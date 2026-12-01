# 0008 · Delfos nunca escribe en el repositorio

- **Estado:** Sustituida por [0011](0011-cambiar-de-rama.md)
- **Fecha:** 2026-12-01

## Contexto

Delfos nace para ver las ramas, no para trabajar con ellas: el alcance es la vista central de un cliente como
GitKraken. Un visor que escribe (aunque sea un `fetch`, refrescar el índice o guardar una preferencia en
`.git/config`) puede corromper un repositorio o chocar con otro cliente abierto a la vez.

## Decisión

- La aplicación **solo lee**: ni refs, ni índice, ni objetos, ni configuración del repositorio, ni comandos de red.
- Las preferencias propias (el último repositorio abierto) se guardan en el almacenamiento de la propia aplicación,
  nunca dentro del repositorio.
- Los permisos de Tauri se limitan a lo necesario: `core:default` y abrir el diálogo de carpetas. Sin acceso general
  al sistema de ficheros desde la interfaz ni ejecución de comandos.

## Alternativas descartadas

- **Operaciones básicas (checkout, crear rama, fetch).** Son el camino a convertirse en un cliente completo, que es
  justo lo que Delfos no quiere ser; para eso ya hay buenos clientes.

## Consecuencias

- **A favor.**
  - Abrir cualquier repositorio es seguro, incluso mientras otro cliente trabaja en él.
  - La superficie de seguridad es pequeña: la interfaz no puede pedir nada que modifique el disco.
- **En contra.** Para refrescar las ramas remotas hay que hacer `git fetch` fuera de Delfos y recargar.

## Cuándo revisarla

Si una operación concreta se pidiera tan a menudo que salir de Delfos fuera un estorbo real (por ejemplo, `fetch`),
se valoraría como excepción explícita, con su propia ADR y detrás de una acción del usuario.
