# 0009 · Calidad de ingeniería y entrega

- **Estado:** Aceptada
- **Fecha:** 2026-12-01

## Contexto

Delfos lo mantiene una sola persona, en dos lenguajes, sobre una dependencia 0.x (gitoxide) cuya API puede cambiar
entre versiones. La parte con más riesgo de errores sutiles es el layout del grafo: un fallo no rompe nada, solo
dibuja mal, y es fácil no verlo.

## Decisión

- **Rust.** rustfmt; clippy con el grupo `pedantic` y los avisos como errores; `unsafe` prohibido en el workspace.
  Las excepciones van en el sitio, con `#[expect(…, reason = "…")]`. La toolchain está fijada en
  `rust-toolchain.toml`.
- **UI.** TypeScript estricto con svelte-check sin avisos; ESLint (recomendadas de JavaScript, TypeScript y Svelte);
  Prettier.
- **Tests.**
  - Un test unitario por caso del orden y del layout.
  - Tests de integración que crean repositorios reales con `git` (merge, tags, repositorio vacío, ruta sin
    repositorio).
  - Vitest para la lógica de la interfaz (etiquetas, fechas, caché de filas).
- **CI en cada PR.** UI en Ubuntu; Rust en Windows, la plataforma de destino; el instalador NSIS en los PR y pushes a
  `main`.
- **Ramas y releases.** Git flow con `develop` y `main` protegidas por rulesets; títulos con gitmoji y Conventional
  Commits; una release por tag con el instalador y las notas del CHANGELOG; Dependabot mensual.
- Un hook de pre-commit opcional formatea y pasa ESLint antes de cada commit.

## Alternativas descartadas

- **Solo clippy por defecto.** Deja pasar documentación incompleta (`# Errors`, `# Panics`), conversiones con pérdida y
  `unwrap` evitables; `pedantic` los encontró en la primera pasada.
- **Tests de capturas de pantalla del grafo.** Detectarían cambios visuales, pero son frágiles (fuentes, escalado);
  los segmentos por fila ya se prueban en el núcleo, que es donde se decide qué se dibuja.
- **Toda la CI en Windows.** Más lenta y cara; la UI no depende del sistema.

## Consecuencias

- **A favor.** Un cambio que rompe el layout falla en su test antes del merge, y una actualización de gitoxide se
  prueba contra repositorios reales en el PR de Dependabot.
- **En contra.** `pedantic` obliga a escribir más (atributos `#[must_use]`, secciones de documentación); el job de
  Windows tarda más que uno de Linux.

## Cuándo revisarla

Si aparecen errores visuales del grafo que los tests del núcleo no ven (por ejemplo, en cómo el canvas traduce los
segmentos), habría que añadir tests de la función de pintado sobre un canvas simulado.
