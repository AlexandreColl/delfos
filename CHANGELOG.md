# Changelog

Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y
[Semantic Versioning](https://semver.org/lang/es/).

## [Unreleased]

### Added

- Core (`delfos-core`): reads a repository with gitoxide: local branches, remote branches (without the symbolic
  `<remote>/HEAD`), tags (annotated ones peeled to their commit) and `HEAD`, also when detached or unborn. Parents
  missing from the repository (shallow clones) are ignored.
- Core: date order with children always before their parents, like `git log --date-order`, robust to committers
  with a wrong clock.
- Core: row-based lane layout. Each edge is stored as `top`, `pass` and `bottom` segments local to one row, so any
  window of rows can be painted on its own. A branch line bends into its parent at the parent's row; merges join an
  existing lane when one already waits for the parent; free lanes are reused.
- Core: `examples/load.rs` to time loading a repository. 50,000 commits in ~0.7 s, on par with `git log`.
- App (Tauri 2): `open_repo` loads the history on a worker thread and keeps it in memory; `get_rows` serves windows
  of rows; `initial_path` opens the repository given on the command line.
- UI (Svelte 5): virtualized list with a fixed header and the graph painted on a canvas for the visible rows only:
  rounded elbows, smaller dots for merges, a ring on `HEAD` and a dashed line from the labels to their node.
- UI: branch and tag labels. A local branch and its remote counterpart on the same commit share one label; the
  checked-out branch is marked; extra labels collapse into `+N` with all names in the tooltip.
- UI: message, author (initials with a stable color), relative date in Spanish and short SHA columns; selection with
  mouse and keyboard; folder dialog, reload, and reopening the last repository on start; dark and light themes.
- Quality: clippy `pedantic` with warnings as errors, rustfmt, ESLint, Prettier and svelte-check; 12 Rust tests (9
  for ordering and layout, 3 on real repositories created with `git`) and 14 Vitest tests.
- CI: UI checks on Ubuntu; Rust checks and the NSIS installer on Windows; PR title check; release from a tag with the
  notes of this file; monthly Dependabot updates.
- pnpm 12 as the package manager of the UI (`packageManager` in `package.json`, frozen lockfile in CI).
- Docs: README in Spanish and English, architecture case, ADRs 0001-0010, git workflow, contributing guide and
  roadmap.
