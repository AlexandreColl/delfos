# 0019 · Actualizaciones desde Delfos

- **Estado:** Implementada (*Unreleased*)
- **Fecha:** 2026-12-24
- **ADR:** [0018](../adr/0018-actualizar-desde-github.md)

## Problema

Quien tiene Delfos instalado no se entera de que hay una versión nueva. Tiene que ir a GitHub a mirarlo, bajar el
instalador, cerrar Delfos e instalarlo encima. Casi nadie lo hace, y se queda con fallos que ya están arreglados.

## Criterios de aceptación

- **CA-1.** Al abrir Delfos, si hay publicada una versión más nueva, debe salir el botón «Actualizar a la 0.7.0», con su
  número, a la derecha de la franja de pestañas. Se ve en todas las pestañas, también en una vacía, y se queda ahí hasta
  que se use. Mirarlo no debe retrasar la apertura.
- **CA-2.** Si al abrir no hay versión nueva, no hay internet o GitHub no responde, Delfos no debe decir nada.
- **CA-3.** Delfos no debe descargar ni instalar nada si no se pulsa el botón.
- **CA-4.** Al pulsarlo, debe descargar la versión y enseñar en el mismo botón cuánto lleva («Descargando… 40 %»).
  Mientras tanto, Delfos se puede usar. Si se cierra a medias, no se instala nada.
- **CA-5.** Al terminar la descarga, Delfos debe cerrarse, instalarse sin preguntar nada y volver a abrirse en la
  versión nueva, con las mismas pestañas y la misma elegida. Los ajustes y los recientes se conservan. El commit
  seleccionado, el diff y la búsqueda se pierden, como al cerrar Delfos a mano.
- **CA-6.** Si al terminar la descarga hay un cambio de rama en marcha, Delfos debe esperar a que acabe antes de
  cerrarse.
- **CA-7.** Delfos solo debe instalar lo que está firmado con su clave. Si la firma no es la suya, no instala nada y lo
  dice.
- **CA-8.** Si la descarga falla o el instalador no arranca, Delfos debe seguir abierto como estaba, decir por qué y
  volver a enseñar el botón para reintentarlo.
- **CA-9.** El menú de ajustes (⚙) debe tener un apartado «Actualizaciones» con «Buscar al abrir Delfos», marcado
  mientras no se quite, y «Buscar ahora». La elección se recuerda. Sin marcar, Delfos no se conecta a internet si no se
  pulsa «Buscar ahora» o el botón de actualizar.
- **CA-10.** «Buscar ahora» debe responder siempre: enseña el botón si hay versión nueva, dice «Tienes la última
  versión» con su número si no la hay, o que no se ha podido comprobar y por qué.
- **CA-11.** Delfos solo debe conectarse a GitHub, para leer qué versión es la última y para descargarla. No debe mandar
  nada de los repositorios ni nada que identifique a quien lo usa.
- **CA-12.** Nunca debe ofrecer una versión igual o anterior a la instalada. La versión de desarrollo no busca
  actualizaciones.
- **CA-13.** Publicar una versión debe dejar en GitHub todo lo que Delfos necesita para actualizarse. Si falta la firma
  o el fichero de la versión, la publicación debe fallar, no salir a medias.
- **CA-14.** Al botón se debe llegar con Tab, y un lector de pantalla debe anunciar que hay una versión nueva. Los
  textos salen en los tres idiomas.

## Fuera de alcance

- Actualizar la `0.6.0` y las anteriores: no saben hacerlo. La primera versión con esto se instala a mano.
- Actualizar sin preguntar, o descargar por adelantado.
- Volver a mirar mientras Delfos sigue abierto. Quien no lo cierra en días tiene «Buscar ahora».
- Enseñar dentro de Delfos qué trae la versión nueva. Está en las notas de GitHub.
- Saltarse una versión, volver a una anterior o recibir versiones de prueba.
- Linux y macOS, que aún no tienen versión publicada (Fase 6 del [ROADMAP](../../ROADMAP.md)).
- Firmar el instalador para Windows (Authenticode), que es otra tarea de esa fase. La firma de esta spec es solo entre
  Delfos y sus versiones, y no quita el aviso de SmartScreen al instalarlo a mano.

## Decisiones

- **Un botón, no una ventana.** Una versión nueva no es urgente: el botón no tapa nada ni pide una respuesta. Va en la
  franja de pestañas porque es de toda la ventana, no de un repositorio.
- **Un solo clic.** Pulsar el botón ya es decir que sí: después no se vuelve a preguntar. Su tooltip avisa de que Delfos
  se cerrará y se volverá a abrir.
- **Buscar al abrir viene activado, y se puede quitar.** Hoy Delfos no se conecta nunca a internet, y esto lo cambia.
  Sin activarlo, casi nadie se enteraría de las versiones nuevas. GitHub ve la dirección IP, como al visitar su web.
- **Callar al abrir y responder al preguntar.** Sin internet, un error en cada arranque molestaría; quien pulsa «Buscar
  ahora» sí espera una respuesta.
- **Con el updater de Tauri, desde las Releases de GitHub y con una clave propia**
  ([ADR 0018](../adr/0018-actualizar-desde-github.md)).
- **La clave privada la crea y la guarda quien publica Delfos**, fuera del repositorio. Sin ella no se pueden publicar
  más actualizaciones para las versiones ya instaladas.
- Amplía el menú de ajustes de la [spec 0014](0014-tema-manual.md) y la [spec 0015](0015-idiomas.md).

## Diseño

- **Núcleo.** Sin cambios.
- **Tauri.** Se añade el plugin `updater`, con la clave pública y la dirección del fichero de la última versión en
  `tauri.conf.json`:
  `https://github.com/AlexandreColl/delfos/releases/latest/download/latest.json`. En `capabilities/default.json` solo
  entran los permisos de buscar, descargar e instalar, y el de enseñar la ventana. No hay comandos nuevos: la UI usa los
  del plugin, que compara las versiones, comprueba la firma, lanza el instalador en modo pasivo (una barra, sin
  preguntas) y cierra Delfos.
  - La firma lleva dentro el número de la versión, y con `requireSignedVersion` tiene que ser el que anuncia
    `latest.json`. Sin esto, quien cambiara ese fichero podría hacer pasar una versión antigua por una nueva.
  - El plugin vuelve a abrir Delfos con los argumentos con los que se lanzó, y una ruta relativa (`delfos .`) ya no
    apuntaría a la misma carpeta, o llevaría a otra pestaña que la que se veía. Delfos instala sin esa opción
    (`restartAfterInstall: false`) y pide al instalador que lo abra sin argumentos (`/R`). Va en `tauri.conf.json`
    (`windows.installerArgs`): si esa sección no está, el plugin descarta sin avisar lo que se le pide desde Rust.
  - Justo antes de lanzar el instalador, el plugin esconde la ventana. Si el instalador no arranca, la UI la vuelve a
    enseñar con el error.
- **UI.**
  - `updates.ts` tiene las funciones puras: leer el ajuste guardado y el texto del botón según el estado (hay versión,
    descargando, nada).
  - `App.svelte` busca al arrancar, sin esperar la respuesta para abrir las pestañas, y pinta el botón. Al pulsarlo
    vuelve a buscar, porque puede haber otra más nueva. Descarga e instala en dos pasos, para poder esperar a un cambio
    de rama entre uno y otro.
  - Se espera 10 segundos a que GitHub conteste, y 10 minutos a que acabe la descarga.
  - `settings.ts` añade el apartado al menú. El ajuste se guarda en el `localStorage` (`delfos.updates`).
  - Las respuestas de «Buscar ahora» y los errores usan los avisos que ya tiene la pestaña elegida.
- **Publicar.**
  - `release.yml` compila con la clave privada, que sale de los secretos de GitHub (`TAURI_SIGNING_PRIVATE_KEY` y
    `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`). Después se escribe `latest.json` con la versión, la fecha, las notas del
    CHANGELOG, la dirección del instalador y su firma, y se sube con el instalador.
  - Las firmas solo se piden ahí (`createUpdaterArtifacts`, con `--config`). Con ellas activadas, `tauri build` falla si
    no tiene la clave privada, y ni la CI de los PR ni una compilación local la tienen.
  - `scripts/latest-json.mjs` escribe `latest.json`, y falla si falta el instalador o su firma, o si la clave que ha
    firmado no es la de `tauri.conf.json`: Tauri solo avisa, y ninguna versión instalada la aceptaría.
  - `docs/git-workflow.md` explica cómo crear la clave, dónde guardarla y qué pasa si se pierde.
- **Tamaño.** El instalador crece 0,4 MB, de 3,8 a 4,2, con el TLS de Windows en vez del que trae el plugin, con el que
  crecía 1 MB. El arranque no espera a la búsqueda. Cada actualización deja su instalador en la carpeta temporal de
  Windows.

## Entregado en

- [AlexandreColl/delfos#43](https://github.com/AlexandreColl/delfos/pull/43): esta spec y la ADR 0018.
- [AlexandreColl/delfos#44](https://github.com/AlexandreColl/delfos/pull/44): el plugin, el botón, el apartado del menú de
  ajustes, la firma y `latest.json` al publicar.

## Verificación

La prueba completa usa dos versiones compiladas con una clave de prueba y un servidor local que hace de GitHub, sin
tocar la clave de verdad ni publicar nada. Se instalan como un programa aparte, con su nombre, su carpeta y sus datos.

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | Vitest, `updates.test.ts`: *offers the new version by its number*. Prueba completa: el botón, también en una pestaña vacía |
| CA-2 | A mano: abrir Delfos sin internet, sin `latest.json` y con la última versión |
| CA-3 | Prueba completa: el servidor local no recibe la descarga hasta pulsar el botón |
| CA-4 | Vitest, `updates.test.ts`: *shows how much is downloaded*. Prueba completa: usar las pestañas y cerrar Delfos durante la descarga |
| CA-5 | Prueba completa, instalando de verdad: con tres pestañas, un tema y un idioma elegidos, y lanzado con una ruta relativa |
| CA-6 | Prueba completa: pulsar el botón durante un cambio de rama de 5 segundos (un hook `post-checkout` lento) |
| CA-7 | Vitest, `updates.test.ts`: *says apart that the signature is not valid*. Prueba completa: un instalador firmado con otra clave y otro firmado para otra versión |
| CA-8 | Prueba completa: cortar la descarga a la mitad, y un instalador que Windows no deja arrancar; reintentar después |
| CA-9 | Vitest, `updates.test.ts`: *looks on start unless it was turned off*; `settings.test.ts`: el menú con el apartado nuevo. A mano: sigue sin marcar al volver a abrir |
| CA-10 | A mano: con versión nueva, sin ella, sin internet y contra GitHub |
| CA-11 | Prueba completa: las peticiones que recibe el servidor local y sus cabeceras |
| CA-12 | Prueba completa: el servidor ofrece la misma versión y una anterior |
| CA-13 | A mano, `scripts/latest-json.mjs`: sin instalador, sin firma, firmado con otra clave y con la buena. Con la primera versión que se publique con esto: los ficheros de la release |
| CA-14 | Vitest, `i18n.test.ts`. A mano: con el teclado y en los tres idiomas |
