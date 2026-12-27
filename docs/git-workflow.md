# Flujo de trabajo con Git

## Ramas

| Rama | Uso | Protección |
|---|---|---|
| `main` | Solo versiones publicadas. Cada merge lleva un tag `vX.Y.Z` | PR obligatorio, CI + instalador en verde, sin push directo |
| `develop` | Integración. Aquí se mergean las features | PR obligatorio, CI en verde |
| `feature/<tema>` | Una funcionalidad (`feature/commit-details`) | — |
| `fix/<tema>` | Corrección | — |
| `docs/<tema>` | Solo documentación, como una spec antes de su código (`docs/spec-ocultar-ramas`) | — |
| `release/vX.Y.Z` | Preparar versión: subir la versión y el CHANGELOG | — |
| `hotfix/vX.Y.Z` | Corrección urgente desde `main` | — |

```
feature/commit-details ──PR(squash)──► develop ──PR(release/v0.2.0)──► main ──tag v0.2.0──► Release
```

## Commits: gitmoji + Conventional Commits

`<emoji> tipo(ámbito): descripción`. El emoji va en Unicode (✨, no `:sparkles:`) para que se vea igual en GitHub, en
la terminal y en el IDE. La descripción, en imperativo, en minúsculas y sin punto final.

Ámbitos: `core` (lectura, orden, carriles), `app` (Tauri), `ui` (Svelte, canvas), `ci`, `deps`, `release`, `docs`.

| Emoji | Tipo | Cuándo |
|---|---|---|
| 🎉 | `chore` | primer commit |
| ✨ | `feat` | nueva funcionalidad |
| 🐛 | `fix` | corrección de un error |
| 🚑️ | `fix` | corrección urgente |
| 📝 | `docs` | documentación |
| ♻️ | `refactor` | refactorización sin cambio de comportamiento |
| 🎨 | `style` | formato o estructura del código |
| ✅ | `test` | añadir o arreglar tests |
| ⚡️ | `perf` | rendimiento |
| 👷 | `ci` | workflows de CI/CD |
| ⬆️ | `build(deps)` | actualizar dependencias |
| 🔧 | `chore` | configuración |
| 🔥 | `chore` | borrar código o ficheros |
| 🔒️ | `fix` | corrección de seguridad |
| 🔖 | `chore(release)` | publicar versión |
| ⏪️ | `revert` | revertir cambios |
| 🔀 | — | merges (`🔀 Merge branch '...' into develop`) |

```
✨ feat(ui): show the files changed by the selected commit
🐛 fix(core): keep annotated tags pointing at trees out of the labels
⬆️ build(deps): bump gix from 0.91.0 to 0.92.0
```

El workflow `pr-title.yml` exige este formato en el título del PR (que es el mensaje del squash).

## Publicar una versión

La versión está en tres sitios y el workflow de release comprueba que coinciden con el tag:
`Cargo.toml` (`[workspace.package]`), `package.json` y `src-tauri/tauri.conf.json`.

```powershell
git switch develop; git pull
git switch -c release/v0.2.0
# 1. sube la versión en Cargo.toml, package.json y src-tauri/tauri.conf.json (y pnpm install para el lock)
# 2. mueve lo de [Unreleased] a [0.2.0] - AAAA-MM-DD en CHANGELOG.md
git commit -am "🔖 chore(release): v0.2.0"
git push -u origin release/v0.2.0
gh pr create --base main --title "🔖 chore(release): v0.2.0"
# probar el instalador del PR (artefacto delfos-installer) y mergear con merge commit, no squash:
gh pr merge --merge --subject "🔀 Merge branch 'release/v0.2.0' into main"
git switch main; git pull
git tag -a v0.2.0 -m "v0.2.0"; git push origin v0.2.0
```

El tag dispara `release.yml`: compila el instalador NSIS en Windows, lo firma y crea la Release con las notas del
CHANGELOG, el instalador y `latest.json`, el fichero que leen las versiones instaladas para saber que hay una nueva. En
cuanto se publica, Delfos empieza a ofrecerla. Sin la [clave de las actualizaciones](#la-clave-de-las-actualizaciones),
el workflow falla y no publica nada.

Después, `main` vuelve a `develop`. Las reglas de `develop` no dejan hacer push directo, así que va por PR y se
mergea con merge commit (un squash perdería la relación con `main` y el siguiente PR de release saldría con
conflictos):

```powershell
git switch -c backmerge/v0.2.0 main; git push -u origin backmerge/v0.2.0
gh pr create --base develop --title "🔖 chore(release): bring v0.2.0 back to develop"
gh pr merge --merge --subject "🔀 Merge branch 'main' into develop"
```

## Configuración inicial en GitHub (una vez)

```powershell
gh auth login
gh repo create delfos --public --source . --remote origin --description "Clean, fast git branch viewer"
git push -u origin main develop
bash scripts/github-setup.sh           # opciones de merge + protección de ramas
```

### La clave de las actualizaciones

Cada instalador va firmado con una clave propia, y Delfos solo instala lo que lleva esa firma
([ADR 0018](adr/0018-actualizar-desde-github.md)). Son dos ficheros: la clave privada, que firma, y la pública, que
comprueba la firma y va en `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`).

Para crearla, una sola vez. El primer comando pide una contraseña, que es la misma que pide el último:

```powershell
pnpm tauri signer generate -w "$HOME\.tauri\delfos.key"
Get-Content -Raw "$HOME\.tauri\delfos.key" | gh secret set TAURI_SIGNING_PRIVATE_KEY
gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD
```

- **Guarda una copia** de `delfos.key` y de su contraseña fuera de este ordenador, por ejemplo en un gestor de
  contraseñas. De los secretos de GitHub no se pueden volver a leer.
- **Si se pierde**, las versiones instaladas no aceptan ninguna más: hay que crear otra clave, publicar una versión con
  ella y que cada persona la instale a mano.
- **Si se filtra**, quien la tenga puede firmar una versión falsa. Hay que hacer lo mismo, cuanto antes.
- Nunca va en el repositorio. Ni la CI de los PR ni una compilación local la necesitan: solo firma `release.yml`.

### CI

GitHub Actions ejecuta solo los workflows de `.github/workflows/` en cada push y PR. Cada workflow declara sus
permisos (`permissions:`), así que no hace falta tocar *Settings → Actions*.

| Workflow | Jobs (nombre del check) | Cuándo |
|---|---|---|
| `ci.yml` | `UI (lint, types, tests, build)`, `Rust (fmt, clippy, tests)` | push a `main`/`develop`, todos los PR |
| `ci.yml` | `Windows installer` | PR y push a `main` |
| `pr-title.yml` | `conventional` | PR (título con gitmoji + Conventional Commits) |
| `release.yml` | `release` | tag `vX.Y.Z` |

### Protección de ramas

`scripts/github-setup.sh` la aplica con *rulesets* (configuración como código, se puede relanzar):

| Rama | Reglas |
|---|---|
| `develop` | PR obligatorio, los checks de CI + título del PR, rama al día con la base, conversaciones resueltas, sin force-push ni borrado |
| `main` | lo mismo + `Windows installer` |

No se exigen aprobaciones (0 revisores) porque en un proyecto individual GitHub no deja aprobar tu propio PR. Además
fija `develop` como rama por defecto, squash merge para las features, merge commit para los PR de release y borrado
automático de las ramas mergeadas.
