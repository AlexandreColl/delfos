# Changelog

Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y
[Semantic Versioning](https://semver.org/lang/es/).

## [Unreleased]

## [0.7.1] - 2027-01-01

### Changed

- The dependencies are updated to their latest versions, among them Svelte 5.64 and the libraries Tauri uses for the
  window and the network. Delfos works the same as before.

## [0.7.0] - 2026-12-27

### Added

- Updates from Delfos itself. When it opens it looks for a newer version on GitHub, and if there is one, a button at the
  right of the tabs offers it. Pressing it downloads the version, with its progress, while Delfos can still be used;
  then Delfos closes, installs it and opens again with the same tabs. Nothing is downloaded or installed without
  pressing the button, and only what is signed with the key of Delfos is installed
  ([ADR 0018](docs/adr/0018-actualizar-desde-github.md)). `0.6.0` and earlier cannot do it: this version has to be
  installed by hand.
- «Actualizaciones» in the settings menu (⚙): «Buscar al abrir Delfos», on until it is turned off, and «Buscar ahora».
  Looking for a version is the only thing Delfos connects to the internet for, and it sends nothing about the
  repositories.

## [0.6.0] - 2026-12-24

### Added

- Tabs: several repositories open in one window, as in a browser. The **+** opens a new tab, with «Abrir repositorio…»
  and the recent repositories; a worktree opens from the sidebar in its own tab. Each tab keeps its selected commit,
  diff, search and scroll position, and the open ones come back on start, each read the first time it is chosen. Ctrl+T,
  Ctrl+W, Ctrl+Tab and Ctrl+Shift+Tab work as in a browser
  ([ADR 0017](docs/adr/0017-varios-repositorios-en-una-ventana.md)).
- Stashes in the graph: every one, not just the latest, as a dashed box with a dashed line to the commit it was saved
  on, which stays in the graph even if no branch has it any more. The panel shows its message, its number (`stash@{1}`)
  and its files, including the new ones of `git stash -u`. They are found by the search, never move a branch, and
  creating or dropping one outside Delfos updates the graph by itself.

### Changed

- Only one Delfos runs at a time: launching it again brings its window to the front, and opens the path it was given in
  a tab.
- «Abrir repositorio…» and the recent repositories move from the toolbar to the new tab, so opening one never replaces
  the one in view.

### Fixed

- A message longer than its column no longer pushes the author, date and SHA of its row out of line: it is cut with an
  ellipsis, and every row stays under the header.

## [0.5.0] - 2026-12-17

### Added

- Recent repositories: a ▾ button next to «Abrir repositorio…» lists the last 10 opened, newest first, with the folder
  each one is in, and opens the one chosen in the same window. The open one is left out, the same folder written
  another way (case, slashes, a trailing slash) counts once, and one that can no longer be opened says why and leaves
  the list. Delfos still reopens the latest on start.
- The window title names the open repository (`delfos — Delfos`), to tell windows apart in the taskbar and Alt+Tab.
- Manual theme: the ⚙ settings menu in the toolbar picks light or dark, or following Windows, which is still the
  default. The choice covers the title bar too, is remembered, and reaches every open window.
- The interface in Catalan, Spanish and English: Delfos uses the Windows language, or English for any other, and the
  ⚙ settings menu picks another. The whole window changes at once, keeping the selection, the search and the diff.
  Dates, numbers and error messages follow it; what git or gitoxide add to an error is shown as they write it. The
  core sends its errors as a code and its data, and the UI writes them
  ([ADR 0015](docs/adr/0015-errores-como-datos.md)).
- Automatic reload: Delfos notices by itself, within a second, a commit, a branch switch, a fetch or a rebase made
  outside it, and reads the repository again; worktrees and the configuration too. What leaves the references as they
  were (`git status`, `git gc`, a fetch with no news) reads nothing. The core looks at the reference files every
  300 ms without keeping the folder open, so the repository can still be renamed or deleted
  ([ADR 0016](docs/adr/0016-vigilar-las-referencias.md)).

### Changed

- Reloading, by itself or with the button, keeps what is in view: the selected commit with its details and diff, the
  search with its counter brought up to date, and the commit at the top of the list. Switching branches keeps them too
  and still lands on the new `HEAD`; opening another repository starts afresh.

### Fixed

- The graph is repainted when the theme changes: the outline of its nodes kept the old background until scrolling.

## [0.4.0] - 2026-12-08

### Added

- Search commits by message, author or SHA from a box in the toolbar (Ctrl+F): the message summary, the author's name
  or email, ignoring case also with accents, and the start of the SHA from 4 digits. Typing jumps to the first match
  from the selected commit and selects it; Enter and Shift+Enter, F3 and Shift+F3 or the arrows in the box go to the
  next and previous ones, wrapping around. The box says which one of how many it is, the rows mark the text found and
  Escape clears it. The core goes through the whole history on each search and only answers how many commits match
  and which one to jump to: ~12 ms for 50,000 commits (ADR 0014).
- Resizable columns in the graph view: drag the edge of a column in the header (Rama / Tag and Grafo by their right
  edge, Autor, Fecha and SHA by their left one), with the message keeping the room left (at least 220 px). Double click
  an edge for the default width, or move it from the keyboard (arrows, Shift, Home, End), as the sidebar's. The widths
  are remembered.
- Adjustable graph width: it still fits its lanes on its own up to 480 px, and dragging its edge widens it until every
  lane shows, or narrows it down to one. A double click fits it to the lanes again.
- Docs: a spec for each feature in `docs/specs`, with its acceptance criteria, what it leaves out and the test or
  manual check behind each criterion, written after the fact for everything up to here. From now on a feature starts
  with its spec, reviewed in its own pull request before the code (CONTRIBUTING, rule 6).

### Changed

- Sidebar: with a single remote, its branches are listed under Remotas without a folder, by their full name, as in the
  graph (`origin/main`, the remote dimmed). With several remotes, each one keeps its folder.
- Sidebar: the Local header says «gitflow» also when it is inferred from a `develop` branch, instead of «gitflow (por
  nombres)»; its tooltip says whether `git flow init` configured it. That configuration is per clone and never pushed,
  so most clones of a gitflow team showed the longer label.
- Commit panel: a body longer than 3 lines shows those, ending in «…», and «Mostrar más» to unfold it («Mostrar
  menos» folds it back); each commit starts folded, so its files stay in sight. The message is copied with a copy icon
  next to the title instead of the «Copiar mensaje» button.

### Fixed

- Commit panel: the indented lines that follow a list item in a message carry on with that item, instead of each one
  showing on a line of its own.

## [0.3.0] - 2026-12-07

### Added

- Commit detail panel on the right of the graph for the selected commit: the whole message, its branches and tags,
  the author with the date in the time zone it was recorded in, the committer when it is someone else or another
  moment, the parents with their summary (a click jumps to them) and the full SHA. Copy the message or the SHA. Close
  it with ✕ or Escape, which also clears the selection. The core reads the commit on demand (`get_commit`), once the
  selection stops on a row.
- Changed files in the commit detail panel, against the first parent: added, modified, deleted and renamed (with the
  path they come from), sorted by path. Renames follow `diff.renames`, as in git. A commit with more than 1,000 files
  lists the first 1,000 and how many are left; a partial clone lists them without detecting renames it cannot check,
  and the edge of a shallow clone says why there is nothing to list.
- File diff: clicking a file in the commit detail panel opens its diff against the first parent in place of the graph,
  like `git diff` (3 lines of context, line numbers before and after, lines added and removed). Up and Down in the
  file list move to the previous or next file; Escape closes it. Read-only, computed in the core with gitoxide,
  following `.gitattributes` and `diff.algorithm` and never running external programs a repository configures.
  Binaries, files over 2 MB, submodules, line-ending or mode-only changes and contents missing from a partial clone
  are explained instead of shown; long diffs stop at 10,000 lines (ADR 0013).

## [0.2.0] - 2026-12-06

### Added

- Resizable branch sidebar: drag its edge (180 to 560 px, always leaving 360 px to the graph, also when the window
  gets narrower), double click it for the default width, or move it from the keyboard (arrows, Shift, Home, End),
  following the WAI-ARIA window splitter pattern.
- Hide and show the sidebar with a toolbar button, Ctrl+B, Enter on its edge or by dragging the edge almost all the way
  left. Hiding it keeps the filter and the open folders; the width and whether it is hidden are remembered.
- Context menu on sidebar entries (right click, the Menu key or Shift+F10): switch to a branch or open the worktree
  that has it, create the local branch of a remote one, go to the commit, and copy a branch, tag or worktree name or
  path. Unavailable actions are disabled (the current branch, or while a switch runs); arrows, Home, End, Enter and
  Escape work in it, it flips to stay inside the window, and the entry it belongs to stays highlighted.
- Switch to a tag from the sidebar (double click, Ctrl+Enter or the context menu), which leaves `HEAD` detached at its
  commit: `git switch --detach refs/tags/<tag>`, never forced. The sidebar and the toolbar say which tag a detached
  `HEAD` is at, and that tag is marked as the current one (ADR 0012).
- Leaving a detached `HEAD`, for a tag or a branch, is refused while it has commits that no branch, remote branch or
  tag reaches, since they would vanish from the graph (git only warns). The message says how many there are and to
  create a branch on them first.

## [0.1.0] - 2026-12-03

### Added

- Core (`delfos-core`): reads a repository with gitoxide: local branches, remote branches (without the symbolic
  `<remote>/HEAD`), tags (annotated ones peeled to their commit) and `HEAD`, also when detached or unborn. Parents
  missing from the repository (shallow clones) are ignored. Commits only reachable from a worktree with a detached
  `HEAD` are in the graph too.
- Core: date order with children always before their parents, like `git log --date-order`, robust to committers
  with a wrong clock.
- Core: row-based lane layout. Each edge is stored as `top`, `pass` and `bottom` segments local to one row, so any
  window of rows can be painted on its own. A branch line bends into its parent at the parent's row; merges join an
  existing lane when one already waits for the parent; free lanes are reused.
- Core: `examples/load.rs` to time loading a repository. 50,000 commits in ~0.7 s, on par with `git log`.
- App (Tauri 2): `open_repo` loads the history on a worker thread and keeps it in memory; `get_rows` serves windows
  of rows; `get_branches` serves the branch sidebar; `switch_branch` switches branch; `initial_path` opens the
  repository given on the command line.
- UI (Svelte 5): virtualized list with a fixed header and the graph painted on a canvas for the visible rows only:
  rounded elbows, smaller dots for merges, a ring on `HEAD` and a dashed line from the labels to their node.
- UI: branch and tag labels. A local branch and its remote counterpart on the same commit share one label; the
  checked-out branch is marked; extra labels collapse into `+N` with all names in the tooltip.
- UI: message, author (initials with a stable color), relative date in Spanish and short SHA columns; selection with
  mouse and keyboard; folder dialog, reload, and reopening the last repository on start; dark and light themes.
- Branch sidebar on the left. Local branches with their upstream (`↑ ↓` ahead/behind, or "remota borrada" when the
  remote branch is gone), their gitflow role (from `gitflow.*` in the config, or by convention when there is a
  `develop` branch) and the worktree where they are checked out; `main` and `develop` first and the rest in folders by
  prefix. Remote branches grouped by remote (remote names with `/` included), worktrees with their folder and branch,
  tags sorted by version (`v0.10` after `v0.9`) marked annotated or lightweight, and a detached `HEAD` row. Filter,
  collapsible sections and folders, and each row colored like its lane in the graph. Worktree folders are compared in
  canonical form, so Windows 8.3 short names (`C:\Users\ALEXAN~1`) still match.
- Click on a sidebar entry jumps to its commit in the graph. Double click (or Ctrl+Enter) switches branch with
  `git switch`; on a remote branch without a local one, creates the local branch tracking it; on a branch checked out
  in another worktree, or on a worktree, opens that worktree. Never forced: when local changes would be lost, nothing
  changes and the files are listed. After switching, the graph lands on the new `HEAD`.
- Quality: clippy `pedantic` with warnings as errors, rustfmt, ESLint, Prettier and svelte-check. Rust: unit tests
  for ordering, layout, version sorting and paths, and tests on real repositories created with `git` for loading, the
  branch sidebar (tracking, gitflow, worktrees, tags, detached `HEAD`) and seven branch-switching cases. Vitest for
  labels, dates, the row cache and the sidebar.
- CI: UI checks on Ubuntu; Rust checks and the NSIS installer on Windows; PR title check; release from a tag with the
  notes of this file; monthly Dependabot updates.
- pnpm 12 as the package manager of the UI (`packageManager` in `package.json`, frozen lockfile in CI).
- Docs: README in Spanish and English, architecture case, ADRs 0001-0011 (0011, switching branches as the only write,
  supersedes 0008, read-only), git workflow, contributing guide and roadmap.
