# Delfos

[![CI](https://github.com/AlexandreColl/delfos/actions/workflows/ci.yml/badge.svg?branch=develop)](https://github.com/AlexandreColl/delfos/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/rust-1.100-CE422B)
![Tauri](https://img.shields.io/badge/tauri-2-24C8DB)
![Svelte](https://img.shields.io/badge/svelte-5-FF3E00)
![License](https://img.shields.io/badge/license-MIT-blue)

**English** · [Español](README.md)

A **clean, fast** git branch viewer. Open a repository and it draws its commit graph: each branch in its own lane and
color, merges, local and remote branches, tags and `HEAD`. No full-blown client and no extras: just the central view
of a client like GitKraken, in a lightweight desktop app.

![Delfos showing a repository with feature branches, a hotfix, merges, tags and a remote branch](docs/img/grafo.png)

```powershell
pnpm install
pnpm tauri dev -- -- C:\path\to\a\repo
```

## Architecture

```mermaid
flowchart LR
    REPO[(".git<br/>refs + objects")] -->|gitoxide| LOAD["load()<br/>refs, HEAD, commits"]
    subgraph CORE["delfos-core (Rust, no UI)"]
        LOAD --> ORDER["date_order()<br/>children before parents"]
        ORDER --> LAYOUT["layout()<br/>lanes and segments per row"]
        LAYOUT --> HIST["History<br/>rows ready to draw"]
    end
    HIST --> STATE["src-tauri<br/>in-memory state"]
    STATE -->|"get_rows(start, count)<br/>chunks of 256"| UI["ui (Svelte 5)<br/>virtualized list + canvas"]
```

The app has three parts. Each one only knows the one on its left.

| Part | Where | What it does |
|---|---|---|
| **Core** | [`crates/delfos-core`](crates/delfos-core) | Reads the repository with [gitoxide](https://github.com/GitoxideLabs/gitoxide), orders the commits and computes the lane layout. Knows nothing about Tauri or the UI: tested with Rust tests and real repositories created with `git` |
| **App** | [`src-tauri`](src-tauri) | Tauri 2. Loads the history on a worker thread, keeps it in memory and serves it to the UI in windows of rows (`open_repo`, `get_rows`, `initial_path`) |
| **UI** | [`ui`](ui) | Svelte 5 + 2D canvas. Only the visible rows (plus 20 of overscan) exist in the DOM; the graph of those rows is painted on a `<canvas>` |

### Design decisions

The full case, with the context, the constraints, the measured performance and what breaks first as it grows:
[docs/architecture.md](docs/architecture.md) (in Spanish). Each decision has its ADR in
[docs/adr](docs/adr/README.md), including the rejected one. In short:

- **Tauri with a Rust core, not a native .NET app.** The heavy work (reading the repository and computing lanes) is
  in Rust; the interface is HTML and CSS, where polish is cheap
  ([ADR 0002](docs/adr/0002-tauri-con-nucleo-en-rust.md); the .NET + Avalonia option is in
  [ADR 0001](docs/adr/0001-app-nativa-con-dotnet-y-avalonia.md), rejected).
- **gitoxide instead of spawning `git`.** No processes and no text parsing, with Rust types and errors
  ([ADR 0003](docs/adr/0003-leer-el-repositorio-con-gitoxide.md)).
- **The core decides order and lanes.** It orders commits like `git log --date-order` and assigns lanes with a pure,
  row-by-row algorithm. The UI only paints segments, and the layout is tested without opening a window
  ([ADR 0004](docs/adr/0004-orden-de-los-commits-en-el-nucleo.md),
  [ADR 0005](docs/adr/0005-layout-de-carriles-por-filas.md)).
- **The history never crosses the bridge at once.** The backend keeps every row and the UI asks for chunks of 256 as
  it scrolls. A repository with hundreds of thousands of commits is never serialized in one go
  ([ADR 0006](docs/adr/0006-ventanas-de-filas.md)).
- **Svelte 5 and canvas.** Text (messages, authors, labels) lives in the DOM; lines and nodes on a canvas the size of
  the visible window ([ADR 0007](docs/adr/0007-svelte-y-canvas.md)).
- **Read-only.** Delfos never writes to the repository: no refs, no index, no config
  ([ADR 0008](docs/adr/0008-solo-lectura.md)).

## Getting started

Requirements: Rust (the version in [`rust-toolchain.toml`](rust-toolchain.toml) installs itself), Node 20.19 or
later, [pnpm](https://pnpm.io) 12 (`npm install -g pnpm`; the exact version is in `packageManager` in
`package.json`), git and WebView2. Windows 10/11 usually ships WebView2; LTSC editions may lack it, and the Delfos installer
downloads it.

```powershell
pnpm install                              # UI dependencies and the Tauri CLI
pnpm tauri dev                            # app with hot reload
pnpm tauri dev -- -- C:\path\to\repo      # opening a repository right away
pnpm tauri build                          # NSIS installer in target/release/bundle/nsis/
```

| Command | What it does |
|---|---|
| `pnpm verify` | Everything CI checks: lint, types and tests of the UI and of Rust |
| `pnpm lint` · `pnpm lint:rust` | ESLint + Prettier · rustfmt + clippy (`pedantic`, warnings as errors) |
| `pnpm check` | svelte-check on the UI (strict TypeScript) |
| `pnpm test` · `pnpm test:rust` | Vitest · core tests, including the real-repository ones |
| `pnpm format` | Applies Prettier and ESLint fixes |

The app remembers the last repository opened and reopens it on start.

## How the graph is drawn

**1. Order.** Commits reachable from local branches, remote branches, tags and `HEAD` are put in a topological order
that favors the newest (like `git log --date-order`): a child always comes before its parents, even if the
committer's clock was wrong.

**2. Lanes.** Rows are walked top to bottom. A lane is a column waiting for one specific commit further down. In each
row:

- the lanes that were waiting for this commit end at it; the node takes the first one;
- the node's lane goes on towards the first parent, even if another lane already waits for it: both lines meet at
  the parent's row, which is where the branch forked;
- every extra parent (a merge) joins a lane already waiting for it, or opens a new one with a new color;
- free lanes are reused, so two short branches in a row do not widen the graph.

**3. Segments.** Each row is split into two halves around the node, and every edge is stored as segments of a single
row:

```text
  top     ──  top:    from the arriving lane (top) to the node (center)
  center  ●   pass:   a lane crossing the row without touching the node
  bottom  ──  bottom: from the node (center) to the leaving lane (bottom)
```

So the UI can paint any window of rows without knowing the rest of the graph. The algorithm is in
[`graph.rs`](crates/delfos-core/src/graph.rs), with one test per case (fork, merge, merge into an existing lane,
reused lanes, unrelated histories).

## Performance

Measured on the development machine (Windows 10), release build, with a synthetic repository of 50,000 commits
(`cargo run --release --example load -p delfos-core -- <repo>`):

| Case | Time |
|---|---|
| Read, order and lay out 50,000 commits | ~0.7 s |
| The same with a commit-graph file (`git commit-graph write --reachable`) | ~0.6 s |
| `git log --all --format=…` over the same commits, for reference | ~0.65 s |
| First read with a cold OS disk cache | ~9 s |

The Windows installer (NSIS) is 2.5 MB: it uses the system WebView instead of shipping a browser.

The core keeps pace with `git log`: the cost is in decompressing objects, not in the layout. After loading, scrolling
only paints the visible rows, so it does not depend on the size of the repository.

## Layout

```
├── crates/delfos-core/   # core: gitoxide reading, ordering, lane layout, History
│   ├── src/              # graph.rs (lanes), order.rs (ordering), repo.rs (reading), history.rs, model.rs
│   ├── tests/            # loading real repositories created with git
│   └── examples/load.rs  # times loading a repository
├── src-tauri/            # Tauri app: commands, state, config, permissions and icons
├── ui/                   # Svelte 5: App, GraphView (virtualized list), canvas, labels and their tests
├── assets/logo.svg       # logo; icons are generated from it with `pnpm tauri icon`
├── docs/                 # architecture, ADRs, git workflow and images
└── .github/              # CI, PR titles, release, dependabot and templates
```

## Quality and CI/CD

| Workflow | When | What it does |
|---|---|---|
| `ci.yml` | push to `main`/`develop`, PRs | **UI**: ESLint, Prettier, svelte-check, Vitest and build. **Rust** (Windows): rustfmt, clippy `pedantic` with warnings as errors, and tests. **Installer**: `tauri build` on PRs and pushes to `main`, with the installer as an artifact |
| `pr-title.yml` | PRs | gitmoji + Conventional Commits in the title (`✨ feat(ui): ...`) |
| `release.yml` | tag `vX.Y.Z` | checks the tag matches the project's three versions, builds the installer and creates the Release with the CHANGELOG notes |

Dependabot proposes dependency updates (Cargo, pnpm and actions) once a month against `develop`.

Branches, commits and releases: [docs/git-workflow.md](docs/git-workflow.md) · Contributing:
[CONTRIBUTING.md](CONTRIBUTING.md) · Plan: [ROADMAP.md](ROADMAP.md) · Changes: [CHANGELOG.md](CHANGELOG.md)

## License

MIT. See [LICENSE](LICENSE).
