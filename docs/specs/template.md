# NNNN · Nombre de la funcionalidad

- **Estado:** Borrador | Aprobada | Implementada (vX.Y.Z o *Unreleased*) | Descartada
- **Fecha:** AAAA-MM-DD
- **ADR:** [NNNN](../adr/NNNN-titulo.md), si la funcionalidad trae una decisión de arquitectura

## Problema

Qué necesita quien usa Delfos y por qué, sin hablar todavía de la solución.

## Criterios de aceptación

Cada criterio es una situación y lo que Delfos debe hacer en ella, de forma que se pueda comprobar sin interpretar.

- **CA-1.** Cuando …, Delfos debe …
- **CA-2.** Si …, Delfos no debe … y debe decir …

## Fuera de alcance

- Lo que alguien podría esperar y no se hace, y por qué.

## Preguntas abiertas

- Lo que hay que decidir antes de aprobar la spec. Al aprobarla, esta sección pasa a llamarse **Decisiones** y cada
  pregunta queda con su respuesta.

## Diseño

Cómo se reparte entre el núcleo, los comandos de Tauri y la UI: qué comando nuevo, qué módulo, qué límite (las reglas
3 y 4 de [CONTRIBUTING](../../CONTRIBUTING.md)). Si la funcionalidad cambia la forma de la aplicación, enlaza su ADR en
vez de repetirla.

## Tareas

- [ ] Pasos del tamaño de un commit, en orden.

Al terminar, esta sección pasa a llamarse **Entregado en** y enlaza los PR.

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | Rust, `tests/fichero.rs`: `nombre_del_test` |
| CA-2 | Vitest, `fichero.test.ts`: *nombre del caso* |
| CA-3 | A mano en la app: los pasos y lo que se espera ver |
