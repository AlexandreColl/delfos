# Contribuir

- Flujo de ramas, commits y releases: [docs/git-workflow.md](docs/git-workflow.md)
- Por qué la aplicación está hecha así: [docs/architecture.md](docs/architecture.md) y los [ADR](docs/adr/README.md)
- Qué hace cada funcionalidad y cómo se comprueba: las [specs](docs/specs/README.md)

Una vez por clon, instala las dependencias y activa el hook de git del proyecto, que formatea y comprueba en cada
commit:

```powershell
pnpm install
git config core.hooksPath .githooks
```

Antes de abrir un PR:

```powershell
pnpm verify       # lo mismo que la CI: lint, tipos y tests de la UI y de Rust
```

## Estilo de código

**Rust.** rustfmt con líneas de 120 caracteres y clippy con el grupo `pedantic` activado y los avisos como errores
(`-D warnings`). `unsafe` está prohibido en todo el workspace. Si una regla no aplica en un sitio concreto, se
desactiva ahí con `#[expect(clippy::…, reason = "…")]`, nunca en bloque. Las funciones públicas que pueden fallar
documentan `# Errors`, y las que pueden entrar en pánico, `# Panics`.

**UI.** TypeScript estricto (svelte-check sin avisos), ESLint con las reglas recomendadas de JavaScript, TypeScript y
Svelte, y Prettier con comillas simples y 120 caracteres. `pnpm format` aplica los arreglos. La lógica que no es
de pintar (agrupar etiquetas, formatear fechas, la caché de filas) va en módulos `.ts` con sus tests de Vitest al
lado.

**Markdown.** Líneas de unos 120 caracteres partidas a mano; Prettier no lo toca, para no deshacer las tablas.

## Reglas del proyecto

1. **La única escritura en el repositorio es cambiar de rama o a un tag**, siempre con `git switch`, por una acción del
   usuario y sin forzar nunca (ni `--force`, ni `--discard-changes`, ni stash automático), y sin dejar atrás commits de
   un `HEAD` desacoplado. Cualquier otra operación que escriba necesita su propia ADR
   ([ADR 0011](docs/adr/0011-cambiar-de-rama.md), [ADR 0012](docs/adr/0012-checkout-de-un-tag.md)).
2. **El núcleo no conoce la UI.** Todo lo que se puede decidir sin pintar (orden, carriles, colores, qué etiquetas
   van en cada fila) se decide en `delfos-core` y se prueba allí.
3. **El historial no cruza el puente entero.** La UI pide filas por ventanas; un comando nuevo que devuelva datos por
   commit también debe paginar ([ADR 0006](docs/adr/0006-ventanas-de-filas.md)).
4. **Cada caso del layout tiene su test.** Un cambio en `graph.rs` o `order.rs` llega con el test del grafo que lo
   motiva.
5. **Una decisión que cambia la forma de la aplicación lleva su ADR** ([plantilla](docs/adr/template.md)).
6. **Una funcionalidad empieza por su spec.** Antes del código, una spec en [docs/specs](docs/specs/README.md) con
   los criterios de aceptación y cómo se comprobará cada uno ([plantilla](docs/specs/template.md)), revisada en su
   propio PR. Un cambio de comportamiento actualiza su spec en el mismo PR.
