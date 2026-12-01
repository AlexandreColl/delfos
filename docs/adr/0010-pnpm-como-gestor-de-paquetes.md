# 0010 · pnpm como gestor de paquetes de la UI

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

La interfaz y sus herramientas (Vite, Svelte, ESLint, Vitest, la CLI de Tauri) son unos 175 paquetes de npm. El
proyecto empezó con npm, el que trae Node. Con npm, `node_modules` es plano: un paquete puede importar una dependencia
que no ha declarado porque otra la instaló al lado, y eso funciona hasta que esa otra cambia. Además, npm ejecuta los
scripts de instalación de cualquier dependencia.

## Decisión

- Se usa **pnpm 12**. La versión exacta está en `packageManager` de `package.json` y el lockfile es
  `pnpm-lock.yaml`.
- En la CI, `pnpm/action-setup` instala esa versión y `pnpm install --frozen-lockfile` falla si el lockfile no coincide
  con `package.json`.
- Tauri llama a pnpm para la UI (`beforeDevCommand: pnpm dev`, `beforeBuildCommand: pnpm build`).
- Ninguna dependencia necesita scripts de instalación hoy; si alguna los pidiera, se autorizaría una a una.

## Alternativas descartadas

- **npm.** Viene con Node, pero `node_modules` plano permite imports no declarados y ejecuta todos los scripts de
  instalación.
- **Yarn (Berry).** Estricto con Plug'n'Play, pero PnP choca con algunas herramientas (svelte-check, plugins de
  ESLint) y su modo `node_modules` pierde la ventaja.
- **Bun.** Muy rápido, pero añade otro runtime al proyecto solo para instalar, y la CLI de Tauri y Vitest se prueban
  sobre Node.

## Consecuencias

- **A favor.**
  - `node_modules` estricto: un import que no está en `package.json` falla en local y en la CI, no meses después.
  - Instalaciones más rápidas y un almacén compartido en disco entre proyectos.
  - Los scripts de instalación de las dependencias no se ejecutan sin permiso.
- **En contra.**
  - Hace falta instalar pnpm (`npm install -g pnpm`): Node 25+ ya no trae corepack.
  - Dependabot lo gestiona dentro del ecosistema `npm`, leyendo `pnpm-lock.yaml`.

## Cuándo revisarla

Si alguna herramienta de la UI dejara de funcionar con el `node_modules` estricto de pnpm y no tuviera arreglo con
`public-hoist-pattern`, se volvería a npm.
