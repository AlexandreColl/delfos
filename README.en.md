# Delfos

[![CI](https://github.com/AlexandreColl/delfos/actions/workflows/ci.yml/badge.svg?branch=develop)](https://github.com/AlexandreColl/delfos/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/rust-1.100-CE422B)
![Tauri](https://img.shields.io/badge/tauri-2-24C8DB)
![Svelte](https://img.shields.io/badge/svelte-5-FF3E00)
![License](https://img.shields.io/badge/license-MIT-blue)

**English** · [Español](README.md)

A **clean, fast** git branch viewer. Open a repository and it draws its commit graph: each branch in its own lane and
color, merges, local and remote branches, tags, stashes and `HEAD`. On the left, a menu with every branch (local,
remote, worktrees and tags, grouped as in gitflow) to jump to any of them and switch branches with a double click. No
full-blown client and no extras: just the central view of a client like GitKraken, in a lightweight desktop app.

![Delfos with three repositories in tabs: on the left, the menu with local branches, remotes, worktrees and tags; on the right, the graph, with two stashes in dashed boxes](docs/img/grafo.png)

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
| **Core** | [`crates/delfos-core`](crates/delfos-core) | Reads the repository with [gitoxide](https://github.com/GitoxideLabs/gitoxide), orders the commits, computes the lane layout, builds the branch menu and reads the detail of a commit with its changed files. Searches by message, author or SHA. Switches branches with `git switch`. Knows nothing about Tauri or the UI: tested with Rust tests and real repositories created with `git` |
| **App** | [`src-tauri`](src-tauri) | Tauri 2. Loads the history on a worker thread, keeps it in memory and serves it to the UI in windows of rows (`open_repo`, `close_repo`, `get_rows`, `get_branches`, `get_commit`, `get_diff`, `search`, `switch_branch`…), one repository per tab |
| **UI** | [`ui`](ui) | Svelte 5 + 2D canvas. Branch sidebar, search, commit detail panel and file diff; in the graph only the visible rows (plus 20 of overscan) exist in the DOM, and the graph of those rows is painted on a `<canvas>` |

### Design decisions

The full case, with the context, the constraints, the measured performance and what breaks first as it grows:
[docs/architecture.md](docs/architecture.md) (in Spanish). Each decision has its ADR in
[docs/adr](docs/adr/README.md), including the rejected one, and each feature its spec in
[docs/specs](docs/specs/README.md) (in Spanish), with its acceptance criteria and the tests behind them. In short:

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
- **Switching branches is the only write, and `git switch` does it.** Nothing is ever forced: if changes would be
  lost, Delfos says so and does nothing. Everything else is read-only
  ([ADR 0011](docs/adr/0011-cambiar-de-rama.md), which supersedes the read-only one,
  [ADR 0008](docs/adr/0008-solo-lectura.md)).
- **Switching to a tag detaches `HEAD`, and no commit is ever left behind.** Before leaving a detached `HEAD`, Delfos
  checks that every commit on it is in some branch or tag; if not, it does not switch
  ([ADR 0012](docs/adr/0012-checkout-de-un-tag.md)).
- **File diffs are read-only and computed in the core.** They show in place of the graph, with git's rules for
  binaries and algorithm, never running external programs a repository configures, and with size limits
  ([ADR 0013](docs/adr/0013-diff-de-un-fichero.md)).
- **Search goes through the history in the core.** The UI does not have every row, so the core searches on each query
  and only answers how many commits match and which one to jump to, keeping no results
  ([ADR 0014](docs/adr/0014-busqueda-en-el-nucleo.md)).
- **The core watches the references and the UI reloads.** Every 300 ms it looks at the date and size of the reference
  files, without keeping the folder open, and tells the UI; a fingerprint of the references avoids reading the history
  when nothing in view has changed ([ADR 0016](docs/adr/0016-vigilar-las-referencias.md)).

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

Each repository opens in its own **tab**, as in a browser. The **+** opens a new one, with **Open repository…** and the
last 10 opened. A tab comes back just as it was left, and the open ones come back on start. With Delfos open, launching
it again brings its window to the front, and with a path (`delfos C:\path\to\repo`) opens it there.

| Keys | What they do |
|---|---|
| **Ctrl+T** · **Ctrl+W** | Open a tab · close the one in view (or the **✕**, or the middle mouse button) |
| **Ctrl+Tab** · **Ctrl+Shift+Tab** | Go to the next one · to the previous one |

What changes from outside (a commit in the terminal, a fetch by the IDE) shows up by itself, keeping the selection, the
diff and the search; the reload button does the same. The interface is in Catalan, Spanish and English: it uses the
Windows language (or English, for any other) and its light or dark theme, and the settings menu (⚙) in the toolbar
changes both. Switching branches needs `git` installed; viewing the graph does not.

When it opens, Delfos checks GitHub for a new version. If there is one, a button shows up at the right of the tabs:
pressing it downloads the version, closes Delfos, installs it and opens it again with the same tabs. It is the only
thing Delfos connects to the internet for, it sends nothing about the repositories, and it can be turned off in the
settings menu, which also has «Check now» ([ADR 0018](docs/adr/0018-actualizar-desde-github.md)).

## Branch sidebar

| Section | What it shows | Where it comes from |
|---|---|---|
| **Local** | Local branches. `main` and `develop` on top; the rest grouped in folders by prefix (`feature/`, `hotfix/`…). The current one with ✓. Branches tracking a remote show a cloud and `↑2 ↓1` (commits ahead and behind); if the remote branch is gone, "remota borrada". A folders icon means the branch is checked out in another worktree | `refs/heads`, and `branch.<name>.remote` / `.merge` in the config |
| **gitflow** | A label on the Local header when the repository uses gitflow; its tooltip says whether it is configured or inferred from the `develop` branch | `gitflow.*` in `.git/config` (written by `git flow init`); otherwise a `develop` branch and the usual prefixes |
| **Remotes** | The remote branches. With a single remote, listed by their full name (`origin/main`); with several, grouped by remote (`origin`, `upstream`…). Those that already have a local branch are dimmed | `refs/remotes` |
| **Worktrees** | Each worktree with its folder and branch, when there is more than one | `.git/worktrees` |
| **Tags** | Tags from newest to oldest version (`v0.10` after `v0.9`), annotated or lightweight; the message of annotated ones in the tooltip. When `HEAD` is detached at one, that one with ✓ | `refs/tags` |

A **click** jumps to the commit in the graph and selects it. A **double click** (or Ctrl+Enter):

- on a local branch, switches to it with `git switch`;
- on a remote branch without a local one, creates the local branch tracking it and switches to it; if there is a local
  one, switches to that;
- on a branch checked out in another worktree, or on a worktree, opens that worktree in its own tab (git does not allow
  the same branch in two places);
- on a tag, detaches `HEAD` at its commit (`git switch --detach`), to look at that version;
- if uncommitted changes would be lost, does not switch and lists the files.
- if `HEAD` is detached and has commits that are in no branch or tag, does not switch: they would vanish from view.
  Create a branch on them first (`git branch <name>`).

A **right click** (or the Menu key, or Shift+F10) opens a menu with what can be done with that entry:

| Entry | Options |
|---|---|
| Local branch | Switch to it (or open the worktree that has it), Go to the commit, Copy name |
| Remote branch | Switch to the local branch or create it, Go to the commit, Copy name (`origin/…`) |
| Worktree | Open it, Go to the commit, Copy path, Copy branch name |
| Tag | Switch to this tag (detached HEAD), Go to the commit, Copy name |

What cannot be done right now is disabled: switching to the current branch or to the tag `HEAD` is already at, or
switching while another switch runs.
Arrows, Home and End move through it; Enter chooses and Escape closes it. The labels are in Spanish, like the rest of
the interface.

Each row's color bar is the lane color of its commit in the graph. The filter on top searches every section at once.

**Drag** the sidebar's right edge to make it wider or narrower (180 to 560 px, always leaving room for the graph); a
double click on the edge brings back the default width. With the edge focused, the arrows move it (further with
Shift), Home and End go to the limits and Enter hides it. **Hide and show** it with the toolbar button, **Ctrl+B** or
by dragging the edge almost all the way left. Hiding it keeps the filter and the open folders, and the app remembers
the width and whether it was hidden.

## Columns

The columns of the list change width by **dragging their edge** in the header: **Rama / Tag** and **Grafo** by their
right edge, and **Autor**, **Fecha** and **SHA** by their left one. The message keeps the room they leave, never less
than 220 px; when it does not fit, the list scrolls sideways. A **double click** on the edge brings back the default
width, and with the edge focused the arrows move it (further with Shift) and Home and End take it to the limits. The
app remembers the widths.

The **graph** fits its lanes on its own up to 480 px (28 lanes), so a repository with many branches open does not
crowd out the message. Dragging its edge widens it until every lane shows or narrows it down to one, and the double
click fits it to the lanes again.

## Search

The box in the toolbar (**Ctrl+F**) searches commits by **message, author or SHA**: the message summary (the first
line, the one the list shows), the author's name or email, and the start of the SHA from 4 digits. It ignores case,
also with accents (`BÚSQUEDA` finds `búsqueda`).

Typing jumps to the first match from the selected commit, selects it and opens its details. **Enter** and
**Shift+Enter** (or **F3** and **Shift+F3**, or the arrows in the box) go to the next and the previous one, wrapping
around at the end. The box says which one of how many it is (`3 de 120`), and the rows mark the text found.
**Escape** clears the search and goes back to the graph.

The core goes through the whole history on each search, and only two numbers reach the UI, whether 3 commits match or
50,000 ([ADR 0014](docs/adr/0014-busqueda-en-el-nucleo.md)). The body of the message is not searched.

## Commit details

Selecting a commit (with a click, the arrows or from the branch menu) opens a panel on the right with:

- the whole message, title and body. A long body shows its first 3 lines and **Show more**;
- the branches and tags pointing at it;
- the author and their date, in the time zone the commit was made in (as `git log` shows it), and the committer when
  it is someone else or another moment (a rebase, a cherry-pick);
- the parents with their message: a click jumps to that commit in the graph. A merge has two;
- the full SHA;
- the files changed against the first parent, by path: added (**A**), modified (**M**), deleted (**D**) and renamed
  (**R**, with the path they come from). For a merge, those the merged branch brought in.

The copy icon next to the title copies the whole message, and the SHA in the header, the SHA. Close the panel with ✕
or **Escape**, which also clears the selection. The whole message, the parents and the files are read when the
commit is selected, not when the repository opens: graph rows only carry what the list shows.

Renames are detected as git does, following `diff.renames` (and copies, **C**, if it asks for them). A commit with
more than 1,000 files shows the first 1,000 and how many are left. In a partial clone (`--filter`), which lacks the
contents to compare, a file renamed and edited shows as deleted and added; at the edge of a shallow clone they cannot
be listed, because the first parent is missing.

## Stashes

What `git stash` saves shows in the graph as a dashed box, with a dashed line to the commit it was saved on. All of them
show, not just the latest, each where its date puts it. If that commit is in no branch any more (after an `--amend` or a
rebase), it stays in the graph for as long as the stash exists.

Selecting one shows its message, its name in git (`stash@{1}`), its commit and its files in the panel, including the new
ones saved with `git stash -u`. Delfos only shows them: apply or drop them with git, and the graph updates by itself.

## File diff

Clicking a file in the panel list opens its diff against the first parent, in place of the graph and like
`git diff`: one block per changed area, with 3 lines of context and the line numbers before and after. The header
says how many lines were added and removed, and the mode change if any (a script made executable).

With the diff open, **↑** and **↓** in the panel list go to the previous or next file. **Escape** closes the diff (and
again, the panel), and the graph stays where it was. It is read-only: nothing can be staged or discarded
([ADR 0013](docs/adr/0013-diff-de-un-fichero.md)).

git decides what is binary (by content or `.gitattributes`) and which algorithm to use (`diff.algorithm`). Delfos
never runs the external programs a repository configures (`textconv`, `diff.<driver>.command`). Instead of lines, it
explains the cases that have none: binaries (with their size), files over 2 MB, submodules, changes to only the line
endings or the mode, and contents missing from a partial clone. A very long diff shows its first 10,000 lines.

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

**4. Stashes.** They are placed at the end, once the commits have their lanes: each one in the first lane that is free
down to its commit. So they never move a branch.

The UI can paint any window of rows without knowing the rest of the graph. The algorithm is in
[`graph.rs`](crates/delfos-core/src/graph.rs), with one test per case (fork, merge, merge into an existing lane,
reused lanes, unrelated histories).

## Performance

Measured on the development machine (Windows 10), release build, with a synthetic repository of 50,000 commits
(`cargo run --release --example load -p delfos-core -- <repo> [text]`):

| Case | Time |
|---|---|
| Read, order and lay out 50,000 commits | ~0.7 s |
| The same with a commit-graph file (`git commit-graph write --reachable`) | ~0.6 s |
| `git log --all --format=…` over the same commits, for reference | ~0.65 s |
| First read with a cold OS disk cache | ~9 s |
| Searching the 50,000 commits (`-- <repo> <text>`), ASCII text / with accents | ~12 ms / ~20 ms |

The Windows installer (NSIS) is 4 MB: it uses the system WebView instead of shipping a browser.

The core keeps pace with `git log`: the cost is in decompressing objects, not in the layout. After loading, scrolling
only paints the visible rows, so it does not depend on the size of the repository.

## Layout

```
├── crates/delfos-core/   # core: gitoxide reading, ordering, lane layout, branch menu, branch switching
│   ├── src/              # graph.rs (lanes), order.rs (ordering), repo.rs (reading), branches.rs (branch menu),
│   │                     # switch.rs (git switch), detail.rs, changes.rs and file_diff.rs (a commit),
│   │                     # search.rs (search), history.rs
│   ├── tests/            # real repositories created with git: loading, branches, switching, details and diffs
│   └── examples/load.rs  # times loading a repository and a search
├── src-tauri/            # Tauri app: commands, state, config, permissions and icons
├── ui/                   # Svelte 5: App, Sidebar, GraphView (virtualized list), CommitPanel, DiffView, tests
├── assets/logo.svg       # logo; icons are generated from it with `pnpm tauri icon`
├── docs/                 # architecture, ADRs, specs, git workflow and images
└── .github/              # CI, PR titles, release, dependabot and templates
```

## Quality and CI/CD

| Workflow | When | What it does |
|---|---|---|
| `ci.yml` | push to `main`/`develop`, PRs | **UI**: ESLint, Prettier, svelte-check, Vitest and build. **Rust** (Windows): rustfmt, clippy `pedantic` with warnings as errors, and tests. **Installer**: `tauri build` on PRs and pushes to `main`, with the installer as an artifact |
| `pr-title.yml` | PRs | gitmoji + Conventional Commits in the title (`✨ feat(ui): ...`) |
| `release.yml` | tag `vX.Y.Z` | checks the tag matches the project's three versions, builds the installer, signs it and creates the Release with the CHANGELOG notes and `latest.json`, which tells the installed versions |

Dependabot proposes dependency updates (Cargo, pnpm and actions) once a month against `develop`.

Branches, commits and releases: [docs/git-workflow.md](docs/git-workflow.md) · Contributing:
[CONTRIBUTING.md](CONTRIBUTING.md) · Plan: [ROADMAP.md](ROADMAP.md) · Changes: [CHANGELOG.md](CHANGELOG.md)

## License

MIT. See [LICENSE](LICENSE).
