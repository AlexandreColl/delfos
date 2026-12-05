//! Everything the branch sidebar shows: local branches (with their upstream, gitflow role and the
//! worktree where they are checked out), remote branches grouped by remote, worktrees and tags.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use crate::paths::normalize;

use gix::bstr::ByteSlice;
use gix::refs::Category;
use serde::Serialize;

/// Role of a branch in gitflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FlowKind {
    Main,
    Develop,
    Feature,
    Release,
    Hotfix,
    Bugfix,
    Support,
}

/// Where the gitflow names come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FlowSource {
    /// `gitflow.*` keys written by `git flow init`.
    Config,
    /// No configuration, but a `develop` branch and the usual prefixes (`feature/`, `release/`...).
    Convention,
    /// Not a gitflow repository.
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Flow {
    pub source: FlowSource,
    pub main: Option<String>,
    pub develop: Option<String>,
}

/// Position of a reference's commit in the graph, so the UI can jump to it and use its color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Place {
    pub row: usize,
    pub color: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Upstream {
    /// Short name of the remote-tracking branch, e.g. `origin/main`.
    pub name: String,
    /// The upstream is configured but its remote-tracking branch no longer exists.
    pub gone: bool,
    /// Commits in the local branch that are not in the upstream.
    pub ahead: usize,
    /// Commits in the upstream that are not in the local branch.
    pub behind: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalBranch {
    /// Full short name, e.g. `feature/login`.
    pub name: String,
    /// First path segment when the name has one (`feature`), used to group branches in folders.
    pub folder: Option<String>,
    /// Name without the folder (`login`).
    pub short: String,
    pub flow: Option<FlowKind>,
    /// Checked out in the worktree that is open in Delfos.
    pub current: bool,
    pub upstream: Option<Upstream>,
    /// Path of another worktree where this branch is checked out (git refuses to check it out here).
    pub worktree: Option<String>,
    pub place: Option<Place>,
    #[serde(skip)]
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteBranch {
    /// `origin/feature/login`.
    pub name: String,
    /// `feature/login`.
    pub short: String,
    /// A local branch with the same short name exists.
    pub has_local: bool,
    pub place: Option<Place>,
    #[serde(skip)]
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteGroup {
    pub name: String,
    pub branches: Vec<RemoteBranch>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeInfo {
    pub path: String,
    /// Folder name of the worktree.
    pub name: String,
    /// Checked-out branch, or `None` when its `HEAD` is detached.
    pub branch: Option<String>,
    /// The worktree open in Delfos.
    pub current: bool,
    /// The main worktree (the one that holds the `.git` folder).
    pub main: bool,
    pub place: Option<Place>,
    #[serde(skip)]
    pub target: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagInfo {
    pub name: String,
    /// Annotated tags are tag objects with a tagger and a message; lightweight tags point at the commit.
    pub annotated: bool,
    /// First line of the message of an annotated tag.
    pub message: Option<String>,
    /// `HEAD` is detached at the commit of this tag.
    pub current: bool,
    pub place: Option<Place>,
    #[serde(skip)]
    pub target: String,
}

/// The branch sidebar.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Branches {
    /// `HEAD` is detached at this commit (full id); `None` when it is on a branch or unborn.
    pub detached: Option<String>,
    pub local: Vec<LocalBranch>,
    pub remotes: Vec<RemoteGroup>,
    pub worktrees: Vec<WorktreeInfo>,
    pub tags: Vec<TagInfo>,
    pub flow: Flow,
}

impl Default for Flow {
    fn default() -> Self {
        Flow {
            source: FlowSource::None,
            main: None,
            develop: None,
        }
    }
}

impl Branches {
    /// Fills the graph position of every entry from a commit-id → (row, color) lookup.
    pub fn place(&mut self, lookup: impl Fn(&str) -> Option<Place>) {
        for b in &mut self.local {
            b.place = lookup(&b.target);
        }
        for b in self.remotes.iter_mut().flat_map(|g| g.branches.iter_mut()) {
            b.place = lookup(&b.target);
        }
        for w in &mut self.worktrees {
            w.place = w.target.as_deref().and_then(&lookup);
        }
        for t in &mut self.tags {
            t.place = lookup(&t.target);
        }
    }
}

const FLOW_PREFIXES: [(FlowKind, &str); 5] = [
    (FlowKind::Feature, "feature"),
    (FlowKind::Release, "release"),
    (FlowKind::Hotfix, "hotfix"),
    (FlowKind::Bugfix, "bugfix"),
    (FlowKind::Support, "support"),
];

/// Gitflow names and prefixes, from `git flow init`'s configuration or from the usual conventions.
#[derive(Debug, Clone)]
struct FlowConfig {
    flow: Flow,
    /// Prefix (with its trailing `/`) of each kind.
    prefixes: Vec<(FlowKind, String)>,
}

impl FlowConfig {
    fn read(repo: &gix::Repository, local_names: &HashSet<String>) -> Self {
        let config = repo.config_snapshot();
        let get = |key: &str| config.string(key).map(|v| v.to_string()).filter(|v| !v.is_empty());

        let main = get("gitflow.branch.main").or_else(|| get("gitflow.branch.master"));
        let develop = get("gitflow.branch.develop");
        let configured_prefixes: Vec<(FlowKind, String)> = FLOW_PREFIXES
            .iter()
            .filter_map(|&(kind, name)| get(&format!("gitflow.prefix.{name}")).map(|p| (kind, p)))
            .collect();

        if main.is_some() || develop.is_some() || !configured_prefixes.is_empty() {
            let mut prefixes = configured_prefixes;
            for &(kind, name) in &FLOW_PREFIXES {
                if !prefixes.iter().any(|(k, _)| *k == kind) {
                    prefixes.push((kind, format!("{name}/")));
                }
            }
            return FlowConfig {
                flow: Flow {
                    source: FlowSource::Config,
                    main,
                    develop,
                },
                prefixes,
            };
        }

        let prefixes: Vec<(FlowKind, String)> = FLOW_PREFIXES
            .iter()
            .map(|&(kind, name)| (kind, format!("{name}/")))
            .collect();
        let main = ["main", "master"]
            .into_iter()
            .find(|n| local_names.contains(*n))
            .map(String::from);
        let develop = local_names.contains("develop").then(|| "develop".to_owned());
        let source = if develop.is_some() {
            FlowSource::Convention
        } else {
            FlowSource::None
        };
        FlowConfig {
            flow: Flow { source, main, develop },
            prefixes,
        }
    }

    fn kind_of(&self, name: &str) -> Option<FlowKind> {
        if self.flow.source == FlowSource::None {
            return None;
        }
        if self.flow.main.as_deref() == Some(name) {
            return Some(FlowKind::Main);
        }
        if self.flow.develop.as_deref() == Some(name) {
            return Some(FlowKind::Develop);
        }
        self.prefixes
            .iter()
            .find(|(_, prefix)| name.starts_with(prefix.as_str()) && name.len() > prefix.len())
            .map(|&(kind, _)| kind)
    }
}

/// Splits `feature/login` into (`Some("feature")`, `login`).
fn split_folder(name: &str) -> (Option<String>, String) {
    match name.split_once('/') {
        Some((folder, rest)) if !folder.is_empty() && !rest.is_empty() => (Some(folder.to_owned()), rest.to_owned()),
        _ => (None, name.to_owned()),
    }
}

/// Compares names with their digit runs as numbers, so `v0.10.0` comes after `v0.9.0`.
pub(crate) fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.as_bytes(), b.as_bytes());
    loop {
        match (a.first(), b.first()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let da = a.iter().take_while(|c| c.is_ascii_digit()).count();
                let db = b.iter().take_while(|c| c.is_ascii_digit()).count();
                let (na, nb) = (trim_zeros(&a[..da]), trim_zeros(&b[..db]));
                let ord = na.len().cmp(&nb.len()).then_with(|| na.cmp(nb));
                if ord != Ordering::Equal {
                    return ord;
                }
                a = &a[da..];
                b = &b[db..];
            }
            (Some(x), Some(y)) => {
                if x != y {
                    return x.cmp(y);
                }
                a = &a[1..];
                b = &b[1..];
            }
        }
    }
}

fn trim_zeros(digits: &[u8]) -> &[u8] {
    let zeros = digits.iter().take_while(|&&c| c == b'0').count();
    &digits[zeros.min(digits.len().saturating_sub(1))..]
}

/// Sort key of a local branch: main, develop, branches without folder, then folders.
fn local_order(b: &LocalBranch) -> (u8, Option<String>, String) {
    let rank = match b.flow {
        Some(FlowKind::Main) => 0,
        Some(FlowKind::Develop) => 1,
        _ if b.folder.is_none() => 2,
        _ => 3,
    };
    (rank, b.folder.clone(), b.short.clone())
}

struct WorktreeHeads {
    list: Vec<WorktreeInfo>,
    /// Branch → path of the worktree where it is checked out.
    by_branch: HashMap<String, String>,
}

fn read_worktrees(repo: &gix::Repository) -> WorktreeHeads {
    let mut heads = WorktreeHeads {
        list: Vec::new(),
        by_branch: HashMap::new(),
    };
    let current = repo.workdir().map(normalize);
    let Ok(all) = repo.worktrees_including_main() else {
        return heads;
    };

    for (index, wt) in all.enumerate() {
        let Ok(wt) = wt else { continue };
        // A bare main repository has no worktree of its own.
        let Some(dir) = wt.workdir().map(normalize) else {
            continue;
        };
        let branch = wt.head_name().ok().flatten().map(|n| n.as_ref().shorten().to_string());
        let target = wt.head_id().ok().map(|id| id.to_string());
        let path = dir.display().to_string();
        let name = dir
            .file_name()
            .map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned());
        if let Some(branch) = &branch {
            heads.by_branch.insert(branch.clone(), path.clone());
        }
        heads.list.push(WorktreeInfo {
            current: current.as_ref() == Some(&dir),
            main: index == 0,
            path,
            name,
            branch,
            place: None,
            target,
        });
    }
    heads
}

fn count_exclusive(repo: &gix::Repository, tip: gix::ObjectId, hidden: gix::ObjectId) -> usize {
    repo.rev_walk([tip])
        .with_hidden([hidden])
        .all()
        .map_or(0, |walk| walk.flatten().count())
}

fn read_upstream(repo: &gix::Repository, full_name: &gix::refs::FullNameRef, local: gix::ObjectId) -> Option<Upstream> {
    let tracking = repo
        .branch_remote_tracking_ref_name(full_name, gix::remote::Direction::Fetch)?
        .ok()?;
    let name = tracking.as_ref().shorten().to_string();
    let Some(remote_id) = repo
        .find_reference(tracking.as_ref())
        .ok()
        .and_then(|mut r| r.peel_to_id().ok())
        .map(gix::Id::detach)
    else {
        return Some(Upstream {
            name,
            gone: true,
            ahead: 0,
            behind: 0,
        });
    };
    Some(Upstream {
        name,
        gone: false,
        ahead: count_exclusive(repo, local, remote_id),
        behind: count_exclusive(repo, remote_id, local),
    })
}

/// Splits `origin/feature/x` into (`origin`, `feature/x`) using the configured remote names, so remotes
/// whose name contains a `/` are still recognized.
fn split_remote<'a>(name: &'a str, remotes: &[String]) -> (String, &'a str) {
    remotes
        .iter()
        .filter(|r| name.len() > r.len() + 1 && name.starts_with(r.as_str()) && name.as_bytes()[r.len()] == b'/')
        .max_by_key(|r| r.len())
        .map_or_else(
            || match name.split_once('/') {
                Some((remote, rest)) => (remote.to_owned(), rest),
                None => (String::new(), name),
            },
            |r| (r.clone(), &name[r.len() + 1..]),
        )
}

struct Refs {
    /// Short name, full name and commit of each local branch.
    locals: Vec<(String, gix::refs::FullName, gix::ObjectId)>,
    /// Short name (`origin/x`) and commit of each remote-tracking branch.
    remotes: Vec<(String, gix::ObjectId)>,
    tags: Vec<TagInfo>,
}

fn collect_refs(repo: &gix::Repository) -> Refs {
    let mut refs = Refs {
        locals: Vec::new(),
        remotes: Vec::new(),
        tags: Vec::new(),
    };
    let Ok(platform) = repo.references() else { return refs };
    let Ok(iter) = platform.all() else { return refs };
    for mut reference in iter.flatten() {
        let Some((category, short)) = reference.name().category_and_short_name() else {
            continue;
        };
        let short = short.to_string();
        match category {
            Category::LocalBranch => {
                if let Ok(id) = reference.peel_to_id() {
                    refs.locals.push((short, reference.name().to_owned(), id.detach()));
                }
            }
            // `origin/HEAD` points at the default branch; it is not a branch of its own.
            Category::RemoteBranch if !short.ends_with("/HEAD") => {
                if let Ok(id) = reference.peel_to_id() {
                    refs.remotes.push((short, id.detach()));
                }
            }
            Category::Tag => refs.tags.extend(read_tag(repo, &mut reference, short)),
            _ => {}
        }
    }
    refs
}

fn read_tag(repo: &gix::Repository, reference: &mut gix::Reference<'_>, name: String) -> Option<TagInfo> {
    let direct = reference.target().try_id().map(ToOwned::to_owned);
    let tag_object = direct
        .and_then(|id| repo.find_object(id).ok())
        .filter(|o| o.kind == gix::object::Kind::Tag);
    let message = tag_object.as_ref().and_then(|o| {
        let tag = o.try_to_tag_ref().ok()?;
        let first = tag
            .message
            .lines()
            .next()
            .unwrap_or_default()
            .to_str_lossy()
            .trim()
            .to_owned();
        (!first.is_empty()).then_some(first)
    });
    // Tags pointing at trees or blobs have no place in a commit graph.
    let commit = reference.peel_to_commit().ok()?;
    Some(TagInfo {
        name,
        annotated: tag_object.is_some(),
        message,
        current: false,
        place: None,
        target: commit.id().to_string(),
    })
}

/// Reads the sidebar of the repository. Entries have no [`Place`] yet: see [`Branches::place`].
pub(crate) fn read(repo: &gix::Repository) -> Branches {
    let current_branch = repo
        .head_name()
        .ok()
        .flatten()
        .map(|n| n.as_ref().shorten().to_string());
    let detached = if current_branch.is_none() {
        repo.head_id().ok().map(|id| id.to_string())
    } else {
        None
    };
    let worktrees = read_worktrees(repo);
    let current_dir = repo.workdir().map(|p| normalize(p).display().to_string());
    let remote_names: Vec<String> = repo.remote_names().iter().map(ToString::to_string).collect();
    let Refs {
        locals,
        mut remotes,
        mut tags,
    } = collect_refs(repo);

    let local_names: HashSet<String> = locals.iter().map(|(n, _, _)| n.clone()).collect();
    let flow = FlowConfig::read(repo, &local_names);

    let mut local: Vec<LocalBranch> = locals
        .iter()
        .map(|(name, full, id)| {
            let (folder, short) = split_folder(name);
            let elsewhere = worktrees
                .by_branch
                .get(name)
                .filter(|path| current_dir.as_ref() != Some(*path))
                .cloned();
            LocalBranch {
                flow: flow.kind_of(name),
                current: current_branch.as_deref() == Some(name.as_str()),
                upstream: read_upstream(repo, full.as_ref(), *id),
                worktree: elsewhere,
                place: None,
                target: id.to_string(),
                name: name.clone(),
                folder,
                short,
            }
        })
        .collect();
    local.sort_by_key(local_order);

    let mut groups: Vec<RemoteGroup> = Vec::new();
    remotes.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, id) in remotes {
        let (remote, short) = split_remote(&name, &remote_names);
        let branch = RemoteBranch {
            has_local: local_names.contains(short),
            short: short.to_owned(),
            name: name.clone(),
            place: None,
            target: id.to_string(),
        };
        match groups.iter_mut().find(|g| g.name == remote) {
            Some(group) => group.branches.push(branch),
            None => groups.push(RemoteGroup {
                name: remote,
                branches: vec![branch],
            }),
        }
    }

    // Newest versions first.
    tags.sort_by(|a, b| natural_cmp(&b.name, &a.name));
    for tag in &mut tags {
        tag.current = detached.as_deref() == Some(tag.target.as_str());
    }

    Branches {
        detached,
        local,
        remotes: groups,
        worktrees: worktrees.list,
        tags,
        flow: flow.flow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_as_numbers() {
        let mut tags = vec!["v0.9.0", "v0.10.0", "v0.2.1", "v1.0.0", "v0.10.0-rc1", "release"];
        tags.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(
            tags,
            ["release", "v0.2.1", "v0.9.0", "v0.10.0", "v0.10.0-rc1", "v1.0.0"]
        );
    }

    #[test]
    fn leading_zeros_do_not_change_the_number() {
        assert_eq!(natural_cmp("build-007", "build-7"), Ordering::Equal);
        assert_eq!(natural_cmp("build-010", "build-9"), Ordering::Greater);
    }

    #[test]
    fn folders_split_on_the_first_slash() {
        assert_eq!(
            split_folder("feature/ui/canvas"),
            (Some("feature".into()), "ui/canvas".into())
        );
        assert_eq!(split_folder("main"), (None, "main".into()));
        assert_eq!(split_folder("/odd"), (None, "/odd".into()));
    }

    #[test]
    fn remote_names_with_slashes_are_recognized() {
        let remotes = vec!["origin".to_owned(), "team/upstream".to_owned()];
        assert_eq!(
            split_remote("team/upstream/main", &remotes),
            ("team/upstream".into(), "main")
        );
        assert_eq!(
            split_remote("origin/feature/x", &remotes),
            ("origin".into(), "feature/x")
        );
        assert_eq!(split_remote("unknown/dev", &remotes), ("unknown".into(), "dev"));
    }
}
