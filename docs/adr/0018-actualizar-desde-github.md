# 0018 · Delfos se actualiza con el updater de Tauri, desde las Releases de GitHub y con una clave propia

- **Estado:** Aceptada
- **Fecha:** 2026-12-24

## Contexto

Cada versión de Delfos es un instalador en las Releases de GitHub, y quien lo tiene instalado no se entera de que hay
otra ([spec 0019](../specs/0019-actualizaciones.md)). Las fuerzas en juego:

- **Descargar un programa y ejecutarlo es lo más peligroso que puede hacer una aplicación.** Si alguien cambia el
  fichero por el camino, o en GitHub, Delfos instalaría lo que esa persona quisiera.
- **Delfos no se conecta hoy a internet.** Para un visor de repositorios, que pueden ser privados, es una ventaja que no
  se debe perder sin decirlo.
- **No hay servidor propio**, ni quien lo mantenga. Las versiones ya se publican solas con `release.yml`.
- **En Windows no se puede sobrescribir el ejecutable de un programa abierto**: hay que cerrarlo, instalar y volver a
  abrirlo.

## Decisión

- **Delfos usa el plugin `updater` de Tauri**, que busca, descarga, comprueba la firma, lanza el instalador NSIS de
  siempre y vuelve a abrir la aplicación.
- **La última versión se lee de un fichero, `latest.json`, adjunto a la última Release de GitHub.** Lo escribe
  `release.yml` al publicar.
- **Cada instalador va firmado con una clave propia de Delfos.** La pública va dentro de la aplicación, y la privada
  solo está en los secretos de GitHub y en la copia que guarda quien publica. Sin una firma válida, no se instala nada.
  La firma incluye el número de la versión, para que no se pueda ofrecer una antigua como si fuera nueva.
- **Solo firma `release.yml`.** La CI de los PR y las compilaciones locales no tienen la clave privada ni la necesitan.
- **Delfos busca al abrirse, se puede desactivar, y nunca instala sin que se lo pidan.** Solo se conecta a GitHub, y no
  manda nada de los repositorios ni de quien lo usa.

## Alternativas descartadas

- **Avisar y abrir la página de GitHub.** No necesita clave ni instala nada. Pero deja a cada persona lo que hoy casi
  nadie hace: bajar el instalador, cerrar Delfos y pasar el aviso de SmartScreen.
- **Actualizar sola, sin preguntar**, como los navegadores. Cierra la aplicación o cambia de versión sin que se haya
  pedido, y no hace falta en un visor.
- **Preguntar a la API de GitHub y descargar con código propio.** Habría que escribir la comparación de versiones, la
  descarga, la firma y el relanzamiento, que es lo delicado y lo que el plugin ya tiene hecho y probado. Además, sin
  cuenta la API limita las consultas por dirección IP.
- **Un servidor de actualizaciones propio o de pago.** Permitiría repartir una versión poco a poco, pero cuesta dinero o
  mantenimiento y vería a todos los que usan Delfos.
- **winget o la Microsoft Store.** Actualizan bien, pero fuera de Delfos, y cada versión pasa por su revisión. Se pueden
  añadir más adelante sin cambiar esto.
- **`tauri-action` en vez de `release.yml`.** Escribe `latest.json` sola, a cambio de rehacer un flujo que ya comprueba
  las versiones y saca las notas del CHANGELOG. Lo que falta es un paso corto.

## Consecuencias

- **A favor.**
  - Actualizar pasa a ser un clic, y los arreglos llegan a quien ya tiene Delfos.
  - Ni un instalador cambiado en GitHub ni uno cambiado por el camino se instalan: no tendrían la firma.
  - Sin servidores nuevos: sirve lo que ya se publica.
- **En contra.**
  - Delfos se conecta a internet por primera vez. Se mitiga con un ajuste para quitarlo y sin mandar ningún dato; GitHub
    ve la dirección IP.
  - **Si se pierde la clave privada, las versiones instaladas ya no se pueden actualizar**: habría que publicar una con
    otra clave e instalarla a mano. Se mitiga guardando una copia fuera de GitHub.
  - Quien consiguiera la clave privada y pudiera publicar en el repositorio podría instalar lo que quisiera en los
    ordenadores que usan Delfos. Solo la usa `release.yml`, que se lanza con un tag, y los PR de otras personas no
    tienen acceso a los secretos.
  - La dirección de `latest.json` queda dentro de cada versión instalada: mover el repositorio puede dejarlas sin
    actualizaciones.
  - Un cliente HTTP más entre las dependencias, y un instalador 0,4 MB más grande (de 3,8 a 4,2 MB). Con rustls, el TLS
    que trae el plugin por defecto, crecía 1 MB: Delfos usa el de Windows.

## Cuándo revisarla

- Al publicar para Linux o macOS: `latest.json` tiene que llevar también sus ficheros.
- Si el repositorio cambia de dueño o de nombre: antes hay que publicar una versión que mire en el sitio nuevo.
- Si una versión defectuosa llega a mucha gente: repartirlas poco a poco necesitaría un servidor.
