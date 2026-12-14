//! The folder tree's `Rename by Capture Date…`: the plan that names a folder
//! after the capture date of the photos directly in it, or splits it into
//! one sibling folder per date when they span several, the preview the
//! confirmation dialog shows, and the split that carries it out. The scan
//! check and the sidecar writer's drain are the caller's.
//!
//! The date is the Exif `DateTimeOriginal` as the camera wrote it, its local
//! date with no time-zone handling, taken from the index when the file has a
//! row and read from the file's bounded head otherwise. Only the files the
//! folder lists count (its RAWs, or its JPEGs when it is JPEG-only);
//! subfolders are not descended into. A target name that exists in the
//! parent is a collision, which the dialog shows as the reason the run is
//! disabled; nothing is merged. A split moves each dated file with its
//! sidecars into its sibling date folder, its index rows following, leaves
//! the undated files, and removes the folder only when it ends up empty. A
//! `.xmp` shared by RAWs of one stem ends up beside each of them: it is
//! copied into a date folder while another of its RAWs is still in the
//! folder, moved with the last one to leave, and dropped from the folder
//! once each of its RAWs went into a date folder that already holds it.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;

use crate::index::{self, Index};
use crate::listing::{canonicalize, read_listing};
use crate::rename::{
    add_warning, apply, file_run, folder_target, same_entry, shared_xmps, Context, FilePlan, Op,
    Renamed,
};
use crate::sidecar::{existing_sidecar, SidecarFormat};
use crate::trash::Failure;
use crate::treewatch;
use crate::watch;

/// The `YYYY-MM-DD` of an Exif `YYYY:MM:DD HH:MM:SS` time, `None` for an
/// empty or malformed one (including the all-zero time some cameras write
/// when the clock was never set).
pub fn date_of(capture_time: &str) -> Option<String> {
    let date = capture_time.trim().get(..10)?;
    let bytes = date.as_bytes();
    let digits = |range: std::ops::Range<usize>| bytes[range].iter().all(u8::is_ascii_digit);
    if !(digits(0..4) && bytes[4] == b':' && digits(5..7) && bytes[7] == b':' && digits(8..10)) {
        return None;
    }
    let year: u32 = date[0..4].parse().ok()?;
    let month: u32 = date[5..7].parse().ok()?;
    let day: u32 = date[8..10].parse().ok()?;
    if year == 0 || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(format!("{}-{}-{}", &date[0..4], &date[5..7], &date[8..10]))
}

/// What the folder becomes: renamed to its one date, split into one sibling
/// folder per date, or left alone because it is already named its one date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Rename,
    Split,
    Named,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Rename => "rename",
            Self::Split => "split",
            Self::Named => "named",
        }
    }
}

/// The dated files going into the folder `name`, sorted by file name.
#[derive(Debug, PartialEq, Eq)]
pub struct Group {
    pub name: String,
    pub files: Vec<PathBuf>,
}

/// The plan of a date rename or split: the groups in date order (one for a
/// rename or an already named folder), the undated files, which stay where
/// they are in a split and come along in a rename, sorted by file name, and
/// the target names that exist in the parent as another entry.
#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub kind: Kind,
    pub groups: Vec<Group>,
    pub undated: Vec<PathBuf>,
    pub collisions: Vec<String>,
}

/// The last component of `path`, else the whole path.
pub fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.to_string_lossy().into_owned(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// Group the files of `dir`, each with its date (`date_of`), into the plan.
/// Refuses a folder with no parent (a root) and one with no dated file. A
/// rename's target is checked as `rename_folder` checks it; a split's
/// targets are siblings of `dir`, so any existing entry by that name, `dir`
/// itself included, is a collision.
pub fn plan(dir: &Path, dated: &[(PathBuf, Option<String>)]) -> Result<Plan, String> {
    let folder = file_name(dir);
    let parent = dir
        .parent()
        .ok_or_else(|| format!("{}: a root cannot be renamed", dir.display()))?;
    let mut by_date: BTreeMap<&str, Vec<PathBuf>> = BTreeMap::new();
    let mut undated = Vec::new();
    for (path, date) in dated {
        match date {
            Some(date) => by_date.entry(date).or_default().push(path.clone()),
            None => undated.push(path.clone()),
        }
    }
    if by_date.is_empty() {
        return Err(format!("{folder}: no photo has a capture date"));
    }
    let by_name = |a: &PathBuf, b: &PathBuf| a.file_name().cmp(&b.file_name());
    undated.sort_by(by_name);
    let groups: Vec<Group> = by_date
        .into_iter()
        .map(|(name, mut files)| {
            files.sort_by(by_name);
            Group {
                name: name.to_string(),
                files,
            }
        })
        .collect();
    let (kind, collisions) = if let [group] = groups.as_slice() {
        if group.name == folder {
            (Kind::Named, Vec::new())
        } else if folder_target(dir, &group.name).is_err() {
            (Kind::Rename, vec![group.name.clone()])
        } else {
            (Kind::Rename, Vec::new())
        }
    } else {
        let collisions = groups
            .iter()
            .filter(|group| parent.join(&group.name).symlink_metadata().is_ok())
            .map(|group| group.name.clone())
            .collect();
        (Kind::Split, collisions)
    };
    Ok(Plan {
        kind,
        groups,
        undated,
        collisions,
    })
}

/// The files `dir` lists, each with its date: the index's capture time from
/// `indexed` when the file has a row, else `read`'s.
fn dated(
    dir: &Path,
    indexed: &HashMap<String, Option<String>>,
    read: impl Fn(&Path) -> Option<String>,
) -> Result<Vec<(PathBuf, Option<String>)>, String> {
    let listing = read_listing(dir, None)?;
    Ok(listing
        .files
        .into_iter()
        .map(|path| {
            let time = match indexed.get(&path) {
                Some(time) => time.clone(),
                None => read(Path::new(&path)),
            };
            let date = time.as_deref().and_then(date_of);
            (PathBuf::from(path), date)
        })
        .collect())
}

/// One target folder of the dialog and the number of files going into it.
#[derive(Debug, PartialEq, Serialize)]
pub struct Target {
    pub name: String,
    pub count: usize,
}

/// What the confirmation dialog shows: the kind
/// (`rename`, `split` or `named`), the folder's current name, the targets
/// with their file counts, the undated files' names and the colliding target
/// names, any of which disables the run.
#[derive(Debug, PartialEq, Serialize)]
pub struct Preview {
    pub kind: &'static str,
    pub name: String,
    pub targets: Vec<Target>,
    pub undated: Vec<String>,
    pub collisions: Vec<String>,
}

pub fn preview(dir: &Path, plan: Plan) -> Preview {
    Preview {
        kind: plan.kind.name(),
        name: file_name(dir),
        targets: plan
            .groups
            .into_iter()
            .map(|group| Target {
                name: group.name,
                count: group.files.len(),
            })
            .collect(),
        undated: plan.undated.iter().map(|path| file_name(path)).collect(),
        collisions: plan.collisions,
    }
}

/// Plan the canonical `dir` from its listing, the dates taken from `index`
/// first when there is one.
pub fn plan_of(index: Option<&Mutex<Index>>, dir: &str) -> Result<Plan, String> {
    let indexed: HashMap<String, Option<String>> = match index {
        Some(index) => index::lock(index)
            .entries(dir)?
            .into_iter()
            .map(|entry| (entry.path, entry.capture_time))
            .collect(),
        None => HashMap::new(),
    };
    let dir = Path::new(dir);
    let files = dated(dir, &indexed, |path| {
        handpic_core::reader::read_metadata(path)
            .ok()
            .and_then(|arw| arw.shot.capture_time)
    })?;
    plan(dir, &files)
}

/// The steps that move `file` into the folder `target`, file first: a RAW
/// takes the existing sidecars of both formats along, their targets minted
/// from the moved RAW's path (a `.dop` name embeds the RAW's whole name), its
/// `.xmp` by `xmp` (`None` leaves it), and a JPEG moves alone. Refuses any
/// target that already exists, so nothing is overwritten.
pub fn move_plan(file: &Path, target: &Path, xmp: Option<Op>) -> Result<FilePlan, String> {
    let to = target.join(file.file_name().unwrap_or_default());
    let mut steps = vec![(Op::Move, file.to_path_buf(), to.clone())];
    if handpic_core::scan::is_raw_file(file) {
        for (format, op) in [
            (SidecarFormat::Xmp, xmp),
            (SidecarFormat::Dop, Some(Op::Move)),
        ] {
            if let (Some(op), Some(sidecar)) = (op, existing_sidecar(file, format)) {
                steps.push((op, sidecar, format.sidecar_path(&to)));
            }
        }
    }
    if let Some((_, _, taken)) = steps
        .iter()
        .find(|(_, _, to)| to.symlink_metadata().is_ok())
    {
        return Err(format!("{} already exists", file_name(taken)));
    }
    Ok(FilePlan { steps })
}

/// One file a split moved: where it was, and the folder it is in now.
#[derive(Debug, PartialEq)]
struct Move {
    from: PathBuf,
    dir: PathBuf,
}

/// Create each group's folder in `parent` and move the files of `dir` in
/// with `apply`, never stopping at a failure: a file whose move fails (rolled
/// back by `file_run`, a copy deleted with `remove`) is listed and stays, and
/// a folder nothing moved into is removed again. A `.xmp` shared by RAWs of
/// `dir` (`shared_xmps`) is copied while another of its RAWs is still in
/// `dir` (undated, failed or not moved yet), moved with the last one, left
/// out when the date folder already holds it, and removed from `dir` once
/// none of its RAWs is left there. Returns each folder that received files
/// with its count, the failures and every file moved.
fn split(
    dir: &Path,
    parent: &Path,
    groups: &[Group],
    mut apply: impl FnMut(Op, &Path, &Path) -> Result<(), String>,
    mut remove: impl FnMut(&Path) -> Result<(), String>,
) -> (Vec<(String, usize)>, Vec<Failure>, Vec<Move>) {
    let mut counts = Vec::new();
    let mut failed = Vec::new();
    let mut moves = Vec::new();
    let shared = shared_xmps(dir);
    let xmp_of: HashMap<&Path, &Path> = shared
        .iter()
        .flat_map(|(xmp, raws)| raws.iter().map(move |raw| (raw.as_path(), xmp.as_path())))
        .collect();
    let mut gone: HashSet<PathBuf> = HashSet::new();
    let mut placed: HashSet<PathBuf> = HashSet::new();
    for group in groups {
        let target = parent.join(&group.name);
        if let Err(e) = std::fs::create_dir(&target) {
            failed.extend(group.files.iter().map(|file| Failure {
                path: file.to_string_lossy().into_owned(),
                message: format!("{}: {e}", group.name),
            }));
            continue;
        }
        let mut count = 0;
        for file in &group.files {
            let xmp = xmp_of.get(file.as_path()).map(|&xmp| {
                let to = SidecarFormat::Xmp.sidecar_path(&target.join(file_name(file)));
                let staying = shared[xmp]
                    .iter()
                    .any(|raw| raw != file && !gone.contains(raw));
                (xmp, to, staying)
            });
            let op = match &xmp {
                None => Some(Op::Move),
                Some((_, to, _)) if placed.iter().any(|p| same_entry(p, to)) => None,
                Some((_, _, true)) => Some(Op::Copy),
                Some((_, _, false)) => Some(Op::Move),
            };
            match move_plan(file, &target, op)
                .and_then(|plan| file_run(plan, &mut apply, &mut remove))
            {
                Ok(()) => {
                    if let Some((xmp, to, staying)) = xmp {
                        if op.is_none() && !staying {
                            if let Err(e) = remove(xmp) {
                                log::warn!("could not remove {}: {e}", xmp.display());
                            }
                        }
                        placed.insert(to);
                    }
                    gone.insert(file.clone());
                    count += 1;
                    moves.push(Move {
                        from: file.clone(),
                        dir: target.clone(),
                    });
                }
                Err(message) => failed.push(Failure {
                    path: file.to_string_lossy().into_owned(),
                    message,
                }),
            }
        }
        if count == 0 {
            if let Err(e) = std::fs::remove_dir(&target) {
                log::warn!("could not remove the empty {}: {e}", target.display());
            }
        } else {
            counts.push((group.name.clone(), count));
        }
    }
    (counts, failed, moves)
}

/// Remove `dir` when it holds nothing, else list what is left in it, sorted.
/// `remove_dir` refuses a folder that is not empty, so an entry that appeared
/// meanwhile keeps it.
fn remove_if_empty(dir: &Path) -> (bool, Vec<String>) {
    let mut left: Vec<String> = match std::fs::read_dir(dir) {
        Ok(entries) => entries
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect(),
        Err(e) => {
            log::warn!("could not list {}: {e}", dir.display());
            return (false, Vec::new());
        }
    };
    if left.is_empty() {
        match std::fs::remove_dir(dir) {
            Ok(()) => return (true, left),
            Err(e) => log::warn!("could not remove {}: {e}", dir.display()),
        }
    }
    left.sort();
    (false, left)
}

/// One date folder a split moved files into: its name, its path spelled the
/// caller's way, and how many files went in.
#[derive(Debug, PartialEq, Serialize)]
pub struct Moved {
    pub name: String,
    pub path: String,
    pub count: usize,
}

/// What a split produced: the date folders with their file counts, the files
/// that could not be moved, the names left in the original folder, whether
/// the original folder was removed (its index state forgotten; the caller
/// opens the first date folder if it was the open one), and a warning when
/// the disk changed but the index rows did not follow.
#[derive(Debug, Serialize)]
pub struct Split {
    pub moved: Vec<Moved>,
    pub failed: Vec<Failure>,
    pub left: Vec<String>,
    pub removed: bool,
    pub warning: Option<String>,
}

/// What a date run did: a rename (`rename_folder`'s result) or a split.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Ran {
    Renamed(Renamed),
    Split(Split),
}

/// Split the canonical `dir` (spelled `caller` by the caller) along `plan`.
/// Does not check for a scan: the caller refuses a running scan and holds
/// that refusal across the call (the app's idle gate), and drains the
/// sidecar writer first, so a sidecar a pending judgment has just written
/// moves too.
/// The open folder's watcher and the tree watches on `dir` and under it are
/// released before the moves (Windows refuses to remove a watched folder);
/// the open folder's watcher is put back when `dir` remains, and the tree
/// re-render sets the tree watches again. Each date folder that received
/// files gets its `folder_counts` row (`Moved.path`, `Moved.count`, which is
/// the count `folders::list` gives it: one per listed file, its sidecars
/// not counting), and the row of `dir`, keyed `caller`, is always deleted:
/// gone with the folder when it is removed, and not guessed when undated
/// files keep it (its next listing writes the true count). Each of those date
/// folders also takes the library label of `dir` (keyed `caller`) when it has
/// one, and `dir`'s label row goes when the folder is removed. A failed index
/// or label write after the moves still returns `Ok` with a warning, as in
/// `rename_folder`.
pub fn split_folder(cx: &Context, dir: &str, caller: &str, plan: &Plan) -> Result<Split, String> {
    let path = Path::new(dir);
    let parent = path
        .parent()
        .ok_or_else(|| format!("{dir}: a root cannot be renamed"))?;
    let released = watch::release_under(cx.watch, dir);
    let ((counts, failed, moves), (removed, left)) =
        treewatch::with_released(cx.trees, dir, || {
            let split = split(
                path,
                parent,
                &plan.groups,
                |op, from, to| apply(op, from, to).map_err(|e| format!("{}: {e}", file_name(from))),
                |path| std::fs::remove_file(path).map_err(|e| format!("{}: {e}", file_name(path))),
            );
            Ok((split, remove_if_empty(path)))
        })?;
    if !removed {
        if let Some((dir, owner)) = released {
            watch::set(cx.watch, &dir, &owner);
        }
    }
    let caller_parent = Path::new(caller).parent().unwrap_or(parent);
    let moved: Vec<Moved> = counts
        .into_iter()
        .map(|(name, count)| Moved {
            path: caller_parent.join(&name).to_string_lossy().into_owned(),
            name,
            count,
        })
        .collect();
    let mut warning = None;
    if let Some(index) = cx.index {
        let mut index = index::lock(index);
        let mut result = moves.iter().try_for_each(|m| {
            let to_dir = canonicalize(&m.dir.to_string_lossy());
            let to = Path::new(&to_dir).join(m.from.file_name().unwrap_or_default());
            index.move_file(&m.from.to_string_lossy(), &to_dir, &to.to_string_lossy())
        });
        if removed && result.is_ok() {
            result = index.forget_dir(dir);
        }
        if result.is_ok() {
            let counts: Vec<(String, usize)> = moved
                .iter()
                .map(|m| (m.path.clone(), m.count))
                .chain([(caller.to_string(), 0)])
                .collect();
            result = index.set_folder_counts(&counts);
        }
        if let Err(e) = result {
            log::warn!("split folder {dir} but not its index rows: {e}");
            warning = Some(format!(
                "the files were moved but their cache was not ({e}); \
                 it is rebuilt on the next open"
            ));
        }
    }
    if let Some(library) = cx.library {
        let into: Vec<String> = moved.iter().map(|m| m.path.clone()).collect();
        if let Err(e) = index::lock(library).split_folder(caller, &into, removed) {
            log::warn!("split folder {dir} but not its labels: {e}");
            add_warning(
                &mut warning,
                format!("the files were moved but the folder's color label was not carried over to the date folders ({e})"),
            );
        }
    }
    let split = Split {
        moved,
        failed,
        left,
        removed,
        warning,
    };
    log::info!("split folder by capture date: {dir} {split:?}");
    Ok(split)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::Library;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("handpic-datefolder-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn folder(name: &str) -> PathBuf {
        let dir = temp_dir(name).join("100MSDCF");
        std::fs::create_dir(&dir).unwrap();
        dir
    }

    fn file(dir: &Path, name: &str, date: Option<&str>) -> (PathBuf, Option<String>) {
        (dir.join(name), date.map(str::to_string))
    }

    #[test]
    fn date_of_takes_the_date_of_an_exif_time() {
        assert_eq!(
            date_of("2026:10:31 09:23:33").as_deref(),
            Some("2026-10-31")
        );
        assert_eq!(date_of("2026:10:31").as_deref(), Some("2026-10-31"));
    }

    #[test]
    fn date_of_refuses_an_empty_or_malformed_time() {
        for time in [
            "",
            "   ",
            "2026-10-31 09:23:33",
            "2026:1:31 09:23:33",
            "0000:00:00 00:00:00",
            "2026:13:01 00:00:00",
            "2026:10:00 00:00:00",
            "    :  :     :  :  ",
            "２０２６:10:31 09:23:33",
        ] {
            assert_eq!(date_of(time), None, "{time:?} was accepted");
        }
    }

    #[test]
    fn one_date_renames() {
        let dir = folder("rename");
        let files = [
            file(&dir, "b.ARW", Some("2026-10-31")),
            file(&dir, "a.ARW", Some("2026-10-31")),
            file(&dir, "c.ARW", None),
        ];
        let plan = plan(&dir, &files).unwrap();
        assert_eq!(plan.kind, Kind::Rename);
        assert_eq!(
            plan.groups,
            vec![Group {
                name: "2026-10-31".to_string(),
                files: vec![dir.join("a.ARW"), dir.join("b.ARW")],
            }]
        );
        assert_eq!(plan.undated, vec![dir.join("c.ARW")]);
        assert!(plan.collisions.is_empty());
    }

    #[test]
    fn several_dates_split_grouped_and_sorted() {
        let dir = folder("split");
        let files = [
            file(&dir, "d.ARW", Some("2026-11-01")),
            file(&dir, "c.ARW", Some("2026-10-31")),
            file(&dir, "z.ARW", None),
            file(&dir, "a.ARW", Some("2026-10-31")),
            file(&dir, "b.ARW", Some("2026-11-01")),
            file(&dir, "y.ARW", None),
        ];
        let plan = plan(&dir, &files).unwrap();
        assert_eq!(plan.kind, Kind::Split);
        assert_eq!(
            plan.groups,
            vec![
                Group {
                    name: "2026-10-31".to_string(),
                    files: vec![dir.join("a.ARW"), dir.join("c.ARW")],
                },
                Group {
                    name: "2026-11-01".to_string(),
                    files: vec![dir.join("b.ARW"), dir.join("d.ARW")],
                },
            ]
        );
        assert_eq!(plan.undated, vec![dir.join("y.ARW"), dir.join("z.ARW")]);
        assert!(plan.collisions.is_empty());
    }

    #[test]
    fn no_dated_file_is_refused() {
        let dir = folder("undated");
        assert!(plan(&dir, &[]).is_err());
        assert!(plan(&dir, &[file(&dir, "a.ARW", None)]).is_err());
    }

    #[test]
    fn a_folder_named_its_one_date_is_already_named() {
        let dir = temp_dir("named").join("2026-10-31");
        std::fs::create_dir(&dir).unwrap();
        let plan = plan(&dir, &[file(&dir, "a.ARW", Some("2026-10-31"))]).unwrap();
        assert_eq!(plan.kind, Kind::Named);
        assert!(plan.collisions.is_empty());
    }

    #[test]
    fn a_rename_onto_an_existing_sibling_collides() {
        let dir = folder("rename-collision");
        let parent = dir.parent().unwrap();
        std::fs::create_dir(parent.join("2026-10-31")).unwrap();
        std::fs::write(parent.join("2026-11-01"), b"").unwrap();
        for date in ["2026-10-31", "2026-11-01"] {
            let plan = plan(&dir, &[file(&dir, "a.ARW", Some(date))]).unwrap();
            assert_eq!(plan.kind, Kind::Rename);
            assert_eq!(plan.collisions, vec![date.to_string()]);
        }
    }

    #[test]
    fn a_split_onto_existing_siblings_collides() {
        let dir = folder("split-collision");
        let parent = dir.parent().unwrap();
        std::fs::create_dir(parent.join("2026-10-31")).unwrap();
        std::fs::write(parent.join("2026-11-02"), b"").unwrap();
        let files = [
            file(&dir, "a.ARW", Some("2026-10-31")),
            file(&dir, "b.ARW", Some("2026-11-01")),
            file(&dir, "c.ARW", Some("2026-11-02")),
        ];
        let plan = plan(&dir, &files).unwrap();
        assert_eq!(plan.kind, Kind::Split);
        assert_eq!(plan.collisions, vec!["2026-10-31", "2026-11-02"]);
    }

    #[test]
    fn a_split_target_named_like_the_folder_itself_collides() {
        let dir = temp_dir("split-self").join("2026-10-31");
        std::fs::create_dir(&dir).unwrap();
        let files = [
            file(&dir, "a.ARW", Some("2026-10-31")),
            file(&dir, "b.ARW", Some("2026-11-01")),
        ];
        let plan = plan(&dir, &files).unwrap();
        assert_eq!(plan.kind, Kind::Split);
        assert_eq!(plan.collisions, vec!["2026-10-31"]);
    }

    #[test]
    fn dated_takes_the_index_first_and_reads_the_rest() {
        let dir = folder("dated");
        for name in ["a.ARW", "b.ARW", "c.ARW", "notes.txt"] {
            std::fs::write(dir.join(name), b"").unwrap();
        }
        std::fs::create_dir(dir.join("sub")).unwrap();
        std::fs::write(dir.join("sub").join("d.ARW"), b"").unwrap();
        let key = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let indexed = HashMap::from([
            (key("a.ARW"), Some("2026:10:31 09:23:33".to_string())),
            (key("b.ARW"), None),
        ]);
        let files = dated(&dir, &indexed, |path| {
            assert_eq!(path, dir.join("c.ARW"));
            Some("2026:11:01 10:00:00".to_string())
        })
        .unwrap();
        assert_eq!(
            files,
            vec![
                file(&dir, "a.ARW", Some("2026-10-31")),
                file(&dir, "b.ARW", None),
                file(&dir, "c.ARW", Some("2026-11-01")),
            ]
        );
    }

    #[test]
    fn a_jpeg_only_folder_is_planned_like_a_raw_folder() {
        let dir = folder("jpeg");
        for name in ["a.JPG", "b.jpg"] {
            std::fs::write(dir.join(name), b"").unwrap();
        }
        let files = dated(&dir, &HashMap::new(), |path| {
            (path.file_name().unwrap() == "a.JPG").then(|| "2026:10:31 09:23:33".to_string())
        })
        .unwrap();
        let plan = plan(&dir, &files).unwrap();
        assert_eq!(plan.kind, Kind::Rename);
        assert_eq!(plan.groups[0].files, vec![dir.join("a.JPG")]);
        assert_eq!(plan.undated, vec![dir.join("b.jpg")]);
    }

    #[test]
    fn preview_counts_the_targets_and_names_the_undated() {
        let dir = folder("preview");
        let files = [
            file(&dir, "a.ARW", Some("2026-10-31")),
            file(&dir, "b.ARW", Some("2026-11-01")),
            file(&dir, "c.ARW", Some("2026-11-01")),
            file(&dir, "d.ARW", None),
        ];
        let preview = preview(&dir, plan(&dir, &files).unwrap());
        assert_eq!(
            preview,
            Preview {
                kind: "split",
                name: "100MSDCF".to_string(),
                targets: vec![
                    Target {
                        name: "2026-10-31".to_string(),
                        count: 1,
                    },
                    Target {
                        name: "2026-11-01".to_string(),
                        count: 2,
                    },
                ],
                undated: vec!["d.ARW".to_string()],
                collisions: Vec::new(),
            }
        );
    }

    fn touch(dir: &Path, names: &[&str]) {
        for name in names {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    fn fs_apply(op: Op, from: &Path, to: &Path) -> Result<(), String> {
        apply(op, from, to).map_err(|e| e.to_string())
    }

    fn fs_remove(path: &Path) -> Result<(), String> {
        std::fs::remove_file(path).map_err(|e| e.to_string())
    }

    fn group(name: &str, files: Vec<PathBuf>) -> Group {
        Group {
            name: name.to_string(),
            files,
        }
    }

    #[test]
    fn a_raw_moves_with_the_sidecars_of_both_formats_and_a_jpeg_alone() {
        let dir = folder("move-plan");
        let target = dir.parent().unwrap().join("2026-10-31");
        touch(&dir, &["a.ARW", "a.xmp", "a.ARW.dop", "b.JPG", "b.xmp"]);
        assert_eq!(
            move_plan(&dir.join("a.ARW"), &target, Some(Op::Move))
                .unwrap()
                .steps,
            vec![
                (Op::Move, dir.join("a.ARW"), target.join("a.ARW")),
                (Op::Move, dir.join("a.xmp"), target.join("a.xmp")),
                (Op::Move, dir.join("a.ARW.dop"), target.join("a.ARW.dop")),
            ]
        );
        assert_eq!(
            move_plan(&dir.join("b.JPG"), &target, Some(Op::Move))
                .unwrap()
                .steps,
            vec![(Op::Move, dir.join("b.JPG"), target.join("b.JPG"))]
        );
    }

    #[test]
    fn a_move_onto_an_existing_file_is_refused() {
        let dir = folder("move-collision");
        let target = dir.parent().unwrap().join("2026-10-31");
        std::fs::create_dir(&target).unwrap();
        touch(&dir, &["a.ARW", "a.xmp", "b.ARW"]);
        touch(&target, &["a.xmp", "b.ARW"]);
        assert!(move_plan(&dir.join("a.ARW"), &target, Some(Op::Move)).is_err());
        assert!(move_plan(&dir.join("b.ARW"), &target, Some(Op::Move)).is_err());
    }

    #[test]
    fn split_moves_each_file_into_its_date_folder_and_leaves_the_undated() {
        let dir = folder("split-run");
        let parent = dir.parent().unwrap();
        touch(&dir, &["a.ARW", "a.xmp", "b.ARW", "b.ARW.dop", "c.ARW"]);
        let groups = [
            group("2026-10-31", vec![dir.join("a.ARW")]),
            group("2026-11-01", vec![dir.join("b.ARW")]),
        ];
        let (counts, failed, moves) = split(&dir, parent, &groups, fs_apply, fs_remove);
        assert_eq!(
            counts,
            vec![("2026-10-31".to_string(), 1), ("2026-11-01".to_string(), 1)]
        );
        assert!(failed.is_empty());
        assert_eq!(
            moves,
            vec![
                Move {
                    from: dir.join("a.ARW"),
                    dir: parent.join("2026-10-31"),
                },
                Move {
                    from: dir.join("b.ARW"),
                    dir: parent.join("2026-11-01"),
                },
            ]
        );
        assert_eq!(names(&parent.join("2026-10-31")), ["a.ARW", "a.xmp"]);
        assert_eq!(names(&parent.join("2026-11-01")), ["b.ARW", "b.ARW.dop"]);
        assert_eq!(names(&dir), ["c.ARW"]);
    }

    #[test]
    fn a_failing_sidecar_rolls_its_file_back_and_the_rest_still_move() {
        let dir = folder("split-rollback");
        let parent = dir.parent().unwrap();
        touch(&dir, &["a.ARW", "a.xmp", "b.ARW", "c.ARW", "c.ARW.dop"]);
        let groups = [
            group("2026-10-31", vec![dir.join("a.ARW"), dir.join("b.ARW")]),
            group("2026-11-01", vec![dir.join("c.ARW")]),
        ];
        let refuse = |op: Op, from: &Path, to: &Path| {
            if from
                .file_name()
                .is_some_and(|n| n == "a.xmp" || n == "c.ARW.dop")
            {
                return Err("refused".to_string());
            }
            fs_apply(op, from, to)
        };
        let (counts, failed, moves) = split(&dir, parent, &groups, refuse, fs_remove);
        assert_eq!(counts, vec![("2026-10-31".to_string(), 1)]);
        let failed: Vec<_> = failed.iter().map(|f| f.path.clone()).collect();
        assert_eq!(
            failed,
            [dir.join("a.ARW"), dir.join("c.ARW")].map(|p| p.to_string_lossy().into_owned())
        );
        assert_eq!(moves.len(), 1);
        assert_eq!(names(&parent.join("2026-10-31")), ["b.ARW"]);
        assert!(!parent.join("2026-11-01").exists());
        assert_eq!(names(&dir), ["a.ARW", "a.xmp", "c.ARW", "c.ARW.dop"]);
    }

    #[test]
    fn split_never_merges_into_an_existing_folder() {
        let dir = folder("split-existing");
        let parent = dir.parent().unwrap();
        std::fs::create_dir(parent.join("2026-10-31")).unwrap();
        touch(&dir, &["a.ARW"]);
        let groups = [group("2026-10-31", vec![dir.join("a.ARW")])];
        let (counts, failed, moves) = split(&dir, parent, &groups, fs_apply, fs_remove);
        assert!(counts.is_empty());
        assert_eq!(failed.len(), 1);
        assert!(moves.is_empty());
        assert_eq!(names(&dir), ["a.ARW"]);
        assert!(names(&parent.join("2026-10-31")).is_empty());
    }

    #[test]
    fn the_folder_is_removed_only_when_empty() {
        let dir = folder("remove-empty");
        assert_eq!(remove_if_empty(&dir), (true, Vec::new()));
        assert!(!dir.exists());

        let dir = folder("remove-left");
        touch(&dir, &["b.ARW", "a.txt"]);
        std::fs::create_dir(dir.join("sub")).unwrap();
        assert_eq!(
            remove_if_empty(&dir),
            (
                false,
                vec!["a.txt".to_string(), "b.ARW".to_string(), "sub".to_string()]
            )
        );
        assert!(dir.exists());
    }

    #[test]
    fn a_split_gives_each_date_folder_its_count_and_drops_the_original() {
        let dir = folder("split-counts");
        let parent = dir.parent().unwrap().to_path_buf();
        touch(
            &dir,
            &["a.ARW", "a.xmp", "b.ARW", "b.ARW.dop", "c.ARW", "d.ARW"],
        );
        let caller = dir.to_string_lossy().into_owned();
        let canonical = canonicalize(&caller);
        let files = [
            file(Path::new(&canonical), "a.ARW", Some("2026-10-31")),
            file(Path::new(&canonical), "b.ARW", Some("2026-10-31")),
            file(Path::new(&canonical), "c.ARW", Some("2026-11-01")),
            file(Path::new(&canonical), "d.ARW", None),
        ];
        let plan = plan(Path::new(&canonical), &files).unwrap();
        let index = Mutex::new(Index::open(&parent.join("index.sqlite")).unwrap());
        index::lock(&index)
            .set_folder_counts(&[(caller.clone(), 4)])
            .unwrap();
        let watch = crate::watch::Watch::spawn(|_| {});
        let trees = crate::treewatch::TreeWatch::spawn(|_| {});
        let runs = crate::trash::Runs::default();
        let cx = Context {
            watch: &watch,
            trees: &trees,
            index: Some(&index),
            library: None,
            runs: &runs,
        };

        let split = split_folder(&cx, &canonical, &caller, &plan).unwrap();

        assert!(!split.removed);
        let first = parent.join("2026-10-31");
        let second = parent.join("2026-11-01");
        let s = |p: &Path| p.to_string_lossy().into_owned();
        assert_eq!(
            split.moved,
            [
                Moved {
                    name: "2026-10-31".to_string(),
                    path: s(&first),
                    count: 2,
                },
                Moved {
                    name: "2026-11-01".to_string(),
                    path: s(&second),
                    count: 1,
                },
            ]
        );
        assert_eq!(crate::folders::list(&first).unwrap().raw_count, 2);
        assert_eq!(crate::folders::list(&second).unwrap().raw_count, 1);
        assert_eq!(
            index::lock(&index).folder_counts().unwrap(),
            [(s(&first), 2), (s(&second), 1)]
        );
    }

    /// Splits a folder of `a.ARW` (2026-10-31), `b.ARW` (2026-11-01) and,
    /// when `undated`, `c.ARW` with no date, its label `color`, and gives the
    /// split, the original's and the two date folders' paths and the
    /// library's rows after it.
    fn split_labeled(
        name: &str,
        undated: bool,
        color: Option<&str>,
    ) -> (Split, [String; 3], Vec<(String, String)>) {
        let dir = folder(name);
        let parent = dir.parent().unwrap().to_path_buf();
        touch(&dir, &["a.ARW", "b.ARW"]);
        let caller = dir.to_string_lossy().into_owned();
        let canonical = canonicalize(&caller);
        let mut files = vec![
            file(Path::new(&canonical), "a.ARW", Some("2026-10-31")),
            file(Path::new(&canonical), "b.ARW", Some("2026-11-01")),
        ];
        if undated {
            touch(&dir, &["c.ARW"]);
            files.push(file(Path::new(&canonical), "c.ARW", None));
        }
        let plan = plan(Path::new(&canonical), &files).unwrap();
        let mut library = Library::open(&parent.join("library.sqlite"), false).unwrap();
        library.set_label(&caller, color).unwrap();
        let library = Mutex::new(library);
        let watch = crate::watch::Watch::spawn(|_| {});
        let trees = crate::treewatch::TreeWatch::spawn(|_| {});
        let runs = crate::trash::Runs::default();
        let cx = Context {
            watch: &watch,
            trees: &trees,
            index: None,
            library: Some(&library),
            runs: &runs,
        };

        let split = split_folder(&cx, &canonical, &caller, &plan).unwrap();

        let s = |p: PathBuf| p.to_string_lossy().into_owned();
        let paths = [
            caller,
            s(parent.join("2026-10-31")),
            s(parent.join("2026-11-01")),
        ];
        let rows = index::lock(&library).labels().unwrap();
        (split, paths, rows)
    }

    fn rows(pairs: &[(&String, &str)]) -> Vec<(String, String)> {
        let mut rows: Vec<_> = pairs
            .iter()
            .map(|(f, c)| (f.to_string(), c.to_string()))
            .collect();
        rows.sort();
        rows
    }

    #[test]
    fn a_split_gives_the_date_folders_the_label_and_keeps_the_remaining_original() {
        let (split, [original, first, second], labels) =
            split_labeled("split-label-kept", true, Some("Red"));
        assert!(!split.removed);
        assert_eq!(split.warning, None);
        assert_eq!(
            labels,
            rows(&[(&original, "Red"), (&first, "Red"), (&second, "Red")])
        );
    }

    #[test]
    fn a_split_that_removes_the_original_drops_its_label() {
        let (split, [_, first, second], labels) =
            split_labeled("split-label-removed", false, Some("Blue"));
        assert!(split.removed);
        assert_eq!(split.warning, None);
        assert_eq!(labels, rows(&[(&first, "Blue"), (&second, "Blue")]));
    }

    #[test]
    fn a_split_of_a_folder_with_no_label_gives_none() {
        let (split, _, labels) = split_labeled("split-label-none", false, None);
        assert!(split.removed);
        assert!(labels.is_empty());
    }

    fn read(path: &Path) -> Vec<u8> {
        std::fs::read(path).unwrap()
    }

    fn xmp_folder(name: &str, raws: &[&str]) -> PathBuf {
        let dir = folder(name);
        touch(&dir, raws);
        std::fs::write(dir.join("a.xmp"), b"shared").unwrap();
        dir
    }

    #[test]
    fn mates_of_different_dates_each_get_the_shared_xmp() {
        let dir = xmp_folder("shared-dates", &["a.ARW", "a.ARW.dop", "a.NEF"]);
        let parent = dir.parent().unwrap();
        let groups = [
            group("2026-10-31", vec![dir.join("a.ARW")]),
            group("2026-11-01", vec![dir.join("a.NEF")]),
        ];
        let (counts, failed, _) = split(&dir, parent, &groups, fs_apply, fs_remove);
        assert_eq!(counts.len(), 2);
        assert!(failed.is_empty());
        let first = parent.join("2026-10-31");
        let second = parent.join("2026-11-01");
        assert_eq!(names(&first), ["a.ARW", "a.ARW.dop", "a.xmp"]);
        assert_eq!(names(&second), ["a.NEF", "a.xmp"]);
        assert_eq!(read(&first.join("a.xmp")), b"shared");
        assert_eq!(read(&second.join("a.xmp")), b"shared");
        assert!(names(&dir).is_empty());
    }

    #[test]
    fn a_dated_mate_gets_a_copy_and_the_undated_keeps_the_original() {
        let dir = xmp_folder("shared-undated", &["a.ARW", "a.NEF", "b.ARW"]);
        let parent = dir.parent().unwrap();
        let groups = [
            group("2026-10-31", vec![dir.join("a.ARW")]),
            group("2026-11-01", vec![dir.join("b.ARW")]),
        ];
        let (_, failed, _) = split(&dir, parent, &groups, fs_apply, fs_remove);
        assert!(failed.is_empty());
        let first = parent.join("2026-10-31");
        assert_eq!(names(&first), ["a.ARW", "a.xmp"]);
        assert_eq!(read(&first.join("a.xmp")), b"shared");
        assert_eq!(names(&dir), ["a.NEF", "a.xmp"]);
        assert_eq!(read(&dir.join("a.xmp")), b"shared");
    }

    #[test]
    fn mates_of_one_date_end_with_one_xmp() {
        let dir = xmp_folder("shared-same", &["a.ARW", "a.NEF", "b.ARW"]);
        let parent = dir.parent().unwrap();
        let groups = [
            group("2026-10-31", vec![dir.join("a.ARW"), dir.join("a.NEF")]),
            group("2026-11-01", vec![dir.join("b.ARW")]),
        ];
        let (counts, failed, _) = split(&dir, parent, &groups, fs_apply, fs_remove);
        assert!(failed.is_empty());
        assert_eq!(
            counts,
            vec![("2026-10-31".to_string(), 2), ("2026-11-01".to_string(), 1)]
        );
        assert_eq!(
            names(&parent.join("2026-10-31")),
            ["a.ARW", "a.NEF", "a.xmp"]
        );
        assert!(names(&dir).is_empty());
        assert_eq!(remove_if_empty(&dir), (true, Vec::new()));
    }

    #[test]
    fn three_mates_over_two_dates_each_get_the_shared_xmp() {
        let dir = xmp_folder("shared-three", &["a.ARW", "a.CR3", "a.NEF"]);
        let parent = dir.parent().unwrap();
        let groups = [
            group("2026-10-31", vec![dir.join("a.ARW"), dir.join("a.NEF")]),
            group("2026-11-01", vec![dir.join("a.CR3")]),
        ];
        let (_, failed, moves) = split(&dir, parent, &groups, fs_apply, fs_remove);
        assert!(failed.is_empty());
        assert_eq!(moves.len(), 3);
        assert_eq!(
            names(&parent.join("2026-10-31")),
            ["a.ARW", "a.NEF", "a.xmp"]
        );
        assert_eq!(names(&parent.join("2026-11-01")), ["a.CR3", "a.xmp"]);
        assert!(names(&dir).is_empty());
    }

    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn mates_whose_stems_differ_in_case_each_get_the_shared_xmp() {
        let dir = xmp_folder("shared-case", &["a.ARW", "A.NEF"]);
        let parent = dir.parent().unwrap();
        let groups = [
            group("2026-10-31", vec![dir.join("a.ARW")]),
            group("2026-11-01", vec![dir.join("A.NEF")]),
        ];
        let (_, failed, _) = split(&dir, parent, &groups, fs_apply, fs_remove);
        assert!(failed.is_empty());
        assert_eq!(read(&parent.join("2026-10-31").join("a.xmp")), b"shared");
        assert_eq!(read(&parent.join("2026-11-01").join("A.xmp")), b"shared");
        assert!(names(&dir).is_empty());
    }

    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn mates_whose_stems_differ_in_case_split_into_one_date_folder() {
        let dir = xmp_folder("shared-case-same", &["a.ARW", "A.NEF"]);
        let parent = dir.parent().unwrap();
        let groups = [group(
            "2026-10-31",
            vec![dir.join("a.ARW"), dir.join("A.NEF")],
        )];
        let (counts, failed, _) = split(&dir, parent, &groups, fs_apply, fs_remove);
        assert!(failed.is_empty());
        assert_eq!(counts, vec![("2026-10-31".to_string(), 2)]);
        let xmps = names(&parent.join("2026-10-31"))
            .iter()
            .filter(|n| n.to_lowercase().ends_with(".xmp"))
            .count();
        assert_eq!(xmps, 1);
        assert!(names(&dir).is_empty());
    }

    #[test]
    fn a_failing_step_after_the_copy_deletes_it_and_puts_the_raw_back() {
        let dir = xmp_folder("shared-rollback", &["a.ARW", "a.ARW.dop", "a.NEF"]);
        let parent = dir.parent().unwrap();
        let groups = [
            group("2026-10-31", vec![dir.join("a.ARW")]),
            group("2026-11-01", vec![dir.join("a.NEF")]),
        ];
        let refuse = |op: Op, from: &Path, to: &Path| {
            if from.file_name().is_some_and(|n| n == "a.ARW.dop") {
                return Err("refused".to_string());
            }
            fs_apply(op, from, to)
        };
        let mut removed = Vec::new();
        let (counts, failed, _) = split(&dir, parent, &groups, refuse, |path| {
            removed.push(path.to_path_buf());
            fs_remove(path)
        });
        let first = parent.join("2026-10-31");
        assert_eq!(removed, [first.join("a.xmp")]);
        assert_eq!(counts, vec![("2026-11-01".to_string(), 1)]);
        assert_eq!(failed.len(), 1);
        assert!(!first.exists());
        assert_eq!(names(&parent.join("2026-11-01")), ["a.NEF", "a.xmp"]);
        assert_eq!(names(&dir), ["a.ARW", "a.ARW.dop", "a.xmp"]);
    }

    #[test]
    fn a_split_of_mates_keeps_both_judgments_and_removes_the_folder() {
        let dir = xmp_folder("shared-index", &["a.ARW", "a.NEF"]);
        let parent = dir.parent().unwrap().to_path_buf();
        let caller = dir.to_string_lossy().into_owned();
        let canonical = canonicalize(&caller);
        let files = [
            file(Path::new(&canonical), "a.ARW", Some("2026-10-31")),
            file(Path::new(&canonical), "a.NEF", Some("2026-11-01")),
        ];
        let plan = plan(Path::new(&canonical), &files).unwrap();
        let index = Mutex::new(Index::open(&parent.join("index.sqlite")).unwrap());
        let key = |name: &str| {
            Path::new(&canonical)
                .join(name)
                .to_string_lossy()
                .into_owned()
        };
        for (name, rating) in [("a.ARW", 3), ("a.NEF", 5)] {
            index::lock(&index)
                .set_rating(
                    &canonical,
                    &key(name),
                    Some(rating),
                    handpic_core::Flag::Pick,
                    None,
                    true,
                )
                .unwrap();
        }
        let watch = crate::watch::Watch::spawn(|_| {});
        let trees = crate::treewatch::TreeWatch::spawn(|_| {});
        let runs = crate::trash::Runs::default();
        let cx = Context {
            watch: &watch,
            trees: &trees,
            index: Some(&index),
            library: None,
            runs: &runs,
        };

        let split = split_folder(&cx, &canonical, &caller, &plan).unwrap();

        assert!(split.removed);
        assert_eq!(split.warning, None);
        for (date, name, rating) in [("2026-10-31", "a.ARW", 3), ("2026-11-01", "a.NEF", 5)] {
            let to_dir = canonicalize(&parent.join(date).to_string_lossy());
            let to = Path::new(&to_dir).join(name).to_string_lossy().into_owned();
            let rows = index::lock(&index).rows_of(&to_dir).unwrap();
            assert_eq!(
                rows,
                [(to, Some(rating), handpic_core::Flag::Pick, None, true)]
            );
            assert_eq!(names(&parent.join(date)), [name, "a.xmp"]);
        }
    }
}
