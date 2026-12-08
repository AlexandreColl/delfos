## Qué cambia

<!-- Resumen en 1-3 frases. Título: gitmoji + Conventional Commits, p. ej. "✨ feat(ui): show commit details" -->
<!-- Tabla de emojis en docs/git-workflow.md -->

## Tipo

- [ ] Núcleo (lectura, orden, carriles)
- [ ] App (Tauri: comandos, permisos, configuración)
- [ ] UI (Svelte, canvas)
- [ ] CI / dependencias
- [ ] Docs

## Checklist

- [ ] `pnpm verify` en verde (lint, tipos y tests de la UI y de Rust)
- [ ] Si es una funcionalidad o cambia una: su spec en `docs/specs`, Implementada y con la verificación de cada criterio
- [ ] Si cambia el orden o el layout: test del grafo que lo motiva en `order.rs` o `graph.rs`
- [ ] Si cambia la interfaz: captura antes / después
- [ ] Si es una decisión de arquitectura: ADR nueva en `docs/adr`, enlazada en su índice
- [ ] La única escritura en el repositorio sigue siendo cambiar de rama o a un tag con `git switch` (ADR 0011 y 0012)
- [ ] `CHANGELOG.md` actualizado en la sección *Unreleased*
