# 0007 · Cambiar a un tag con `HEAD` desacoplado

- **Estado:** Implementada (v0.2.0)
- **Fecha:** 2026-12-07, escrita después del código
- **ADR:** [0012](../adr/0012-checkout-de-un-tag.md) (`HEAD` desacoplado, sin dejar commits atrás)

## Problema

Para mirar cómo estaba una versión publicada hace falta dejar el directorio de trabajo en su tag. En git eso deja
`HEAD` desacoplado, y desde ahí es fácil perder trabajo: si se hacen commits y se cambia a otra rama, git solo avisa y
esos commits dejan de verse. Delfos tiene que permitir ir a un tag y volver, sin que se pierda nada por el camino.

## Criterios de aceptación

- **CA-1.** Un doble clic, Ctrl+Enter o «Cambiar a este tag» del menú contextual en un tag debe dejar `HEAD`
  desacoplado en su commit con `git switch --detach refs/tags/<tag>`, sea anotado o ligero. Después Delfos debe
  recargar, llevar la vista a `HEAD` y avisar «HEAD desacoplado en el tag <tag>».
- **CA-2.** Un tag que se llama igual que una rama debe llevar al tag, no a la rama.
- **CA-3.** Un tag que no existe debe rechazarse antes de lanzar git.
- **CA-4.** Si se perderían cambios sin guardar, no debe cambiar nada y debe decir qué ficheros son, como al cambiar
  de rama.
- **CA-5.** Con `HEAD` desacoplado en un tag, el menú lateral y la barra de arriba deben decir «HEAD desacoplado en
  <tag>» y «HEAD en <tag>», y ese tag debe llevar ✓. Si en el commit hay varios tags, se nombra el más nuevo.
- **CA-6.** Desde un `HEAD` desacoplado con commits a los que no llega ninguna rama, rama remota ni tag, Delfos no debe
  cambiar ni a una rama ni a un tag. Debe decir cuántos commits son y que se cree antes una rama en `HEAD`
  (`git branch <nombre>`). Un `HEAD` desacoplado dentro de una rama, o en un tag, puede salir sin más.
- **CA-7.** Cambiar al tag en el que ya está `HEAD` no debe hacer nada: la acción sale desactivada en el menú
  contextual y el doble clic no hace nada.

## Fuera de alcance

- Crear la rama que salvaría los commits sueltos: sería otra escritura. Delfos dice cómo hacerlo en la terminal.
- Crear, mover o borrar tags.
- Cambiar a un commit cualquiera del grafo, sin tag.

## Decisiones

- **El nombre completo, `refs/tags/<tag>`**, para que git nunca lo confunda con una rama
  ([ADR 0012](../adr/0012-checkout-de-un-tag.md)).
- **El núcleo cuenta los commits sueltos antes de lanzar git**, en lugar de fiarse del aviso de git, que llega cuando
  ya ha cambiado. La comprobación vale también para cambiar a una rama.
- **El tag que se enseña es el más nuevo** cuando hay varios en el commit de `HEAD`, con el mismo orden que la sección
  Tags.

## Diseño

`switch.rs` añade el cambio a un tag y la comprobación de los commits sueltos, que recorre lo que alcanza `HEAD` y no
alcanza ninguna referencia. `switch_branch` recibe el tipo de destino (rama local, remota o tag). `sidebar.ts`
(`detachedTag`) da el tag en el que está `HEAD`, y el núcleo marca ese tag como el actual.

## Entregado en

- [AlexandreColl/delfos#8](https://github.com/AlexandreColl/delfos/pull/8).

## Verificación

| Criterio | Cómo se comprueba |
|---|---|
| CA-1 | Rust, `tests/switch.rs`: `switches_to_annotated_and_lightweight_tags`. Vitest, `contextmenu.test.ts`: *checks out the tag with a detached HEAD, jumps and copies*. A mano: la vista y el aviso |
| CA-2 | Rust, `tests/switch.rs`: `a_tag_named_like_a_branch_checks_out_the_tag` |
| CA-3 | Rust, `tests/switch.rs`: `unknown_tags_are_rejected_before_running_git` |
| CA-4 | Rust, `tests/switch.rs`: `keeps_local_changes_when_switching_to_a_tag` |
| CA-5 | Rust, `tests/branches.rs`: `detached_head_and_places`. Vitest, `sidebar.test.ts`: *names the newest tag HEAD is detached at*. A mano: la barra y el menú lateral |
| CA-6 | Rust, `tests/switch.rs`: `never_leaves_the_commits_of_a_detached_head_behind`, `a_detached_head_inside_a_branch_can_leave`; `switch.rs`: `says_how_many_commits_would_be_left_behind` |
| CA-7 | Vitest, `contextmenu.test.ts`: *cannot check out the tag HEAD is at, nor while another switch runs*, *detaches HEAD at the tag, or does nothing when it is already there* |
