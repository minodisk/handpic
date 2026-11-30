//! The strip's `Move to Trash…` and `Delete Permanently…`, kept pure: the
//! confirmation dialog's text and flow, which keys and clicks it takes, and
//! what the pane says during the run and once it comes back, and what an
//! undo of a run brings back into the open folder. A port of the Tauri app's
//! `trash.ts`; the window draws the dialog and runs the engine's
//! `trash::trash_listed`, `trash::delete_listed`, `trash::undo_run` or
//! `trash::redo_run`.

use std::collections::{HashMap, HashSet};

use handpic_engine::trash::{RUN_GONE, Restored, Summary, UNDONE_GONE};

use crate::context::shown_path;
use crate::judgment::State;
use crate::tree::{self, Relation};

/// What the dialog asks, and what a progress message reports on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Trash,
    Delete,
}

impl Mode {
    /// The idle gate's label of a held run (`idle::cancels_scan`).
    pub fn label(self) -> &'static str {
        match self {
            Mode::Trash => "Move to Trash",
            Mode::Delete => "Delete Permanently",
        }
    }

    /// What the pane's notes say of a file that failed.
    pub fn failure(self) -> &'static str {
        match self {
            Mode::Trash => "could not move to the Trash",
            Mode::Delete => "could not delete",
        }
    }
}

fn files(count: usize) -> &'static str {
    if count == 1 { "file" } else { "files" }
}

/// What a recorded run moved: RAWs with their sidecars or JPEGs (`Move to
/// Trash…`), or sidecars alone (`Delete Sidecars…`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum What {
    #[default]
    Files,
    Sidecars,
}

impl What {
    /// The idle gate's labels of a held undo and redo of such a run.
    pub fn step_labels(self) -> (&'static str, &'static str) {
        match self {
            What::Files => ("Undo Move to Trash", "Redo Move to Trash"),
            What::Sidecars => ("Undo Delete Sidecars", "Redo Delete Sidecars"),
        }
    }
}

fn noun(count: usize, what: What) -> &'static str {
    match what {
        What::Files => files(count),
        What::Sidecars if count == 1 => "sidecar",
        What::Sidecars => "sidecars",
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Text {
    pub title: &'static str,
    pub line: String,
    pub run: &'static str,
}

/// The dialog's title, line and run button: a move asks with the count
/// alone, a delete in the plainest words, since it has no way back.
pub fn dialog_text(mode: Mode, count: usize) -> Text {
    match mode {
        Mode::Trash => Text {
            title: "Move to Trash",
            line: format!("Move {count} {} to the Trash?", files(count)),
            run: "Move to Trash",
        },
        Mode::Delete => Text {
            title: "Delete Permanently",
            line: if count == 1 {
                "Permanently delete 1 file and its sidecars (a .xmp shared with a file you keep stays)? It is not moved to the Trash and this cannot be undone.".to_owned()
            } else {
                format!(
                    "Permanently delete {count} files and their sidecars (a .xmp shared with a file you keep stays)? They are not moved to the Trash and this cannot be undone."
                )
            },
            run: "Delete Permanently",
        },
    }
}

fn presses(key: &str) -> bool {
    let base = key.rsplit_once('+').map_or(key, |(_, base)| base);
    // A lone `+` names the plus key, not a modifier's separator.
    key != "+" && (base == "enter" || base == "space")
}

/// The keys the delete dialog swallows, so only a mouse click confirms:
/// Enter and Space, with or without a modifier, and any key `held` from
/// before the dialog opened. `key` is `keys::key_name`'s name.
pub fn swallowed_by_delete(key: &str, held: bool) -> bool {
    held || presses(key)
}

/// Whether a click on the run button confirms a delete: only a single mouse
/// click. 0 is a key, and 2 or more the rest of a double-click that opened
/// the dialog from the menu item under the pointer.
pub fn confirms_delete(click_count: usize) -> bool {
    click_count == 1
}

/// The pane's note while a run is under way.
pub fn progress_status(mode: Mode, done: usize, total: usize) -> String {
    let label = match mode {
        Mode::Trash => "moving to Trash",
        Mode::Delete => "deleting",
    };
    format!("{label} {done} / {total}")
}

/// What the toast says once a run came back.
pub fn trashed_status(mode: Mode, what: What, summary: &Summary) -> String {
    let count = summary.moved.len();
    let went = match mode {
        Mode::Trash => format!("Moved {count} {} to the Trash", noun(count, what)),
        Mode::Delete => format!("Deleted {count} {}", noun(count, what)),
    };
    if summary.failed.is_empty() {
        went
    } else {
        format!("{went}, {} failed", summary.failed.len())
    }
}

/// How many of the files of a run of `what` that moved `count` came back:
/// the RAWs and JPEGs `restored` lists, or, for a run of sidecars, which it
/// never lists, those that did not fail.
pub fn restored_count(restored: &Restored, what: What, count: usize) -> usize {
    match what {
        What::Files => restored.restored.len(),
        What::Sidecars => count.saturating_sub(restored.failed.len()),
    }
}

/// What the pane says once an undo of a run of `what` that moved `count`
/// came back: the files that came back, and how many failed, a RAW with its
/// sidecars counting as one.
pub fn restored_status(restored: &Restored, what: What, count: usize) -> String {
    let count = restored_count(restored, what, count);
    let back = format!("Restored {count} {} from the Trash", noun(count, what));
    if restored.failed_items == 0 {
        back
    } else {
        format!("{back}, {} failed", restored.failed_items)
    }
}

/// The restored files that sit directly in `open_dir`, not yet in `all`.
/// The engine spells them canonically (with the verbatim prefix on
/// Windows), as the listing spells `all`, while `open_dir` may lack it.
pub fn restored_into(
    open_dir: &str,
    restored: &[String],
    all: &[String],
    ignore_case: bool,
) -> Vec<String> {
    let open = shown_path(open_dir);
    restored
        .iter()
        .filter(|path| {
            let parent = path.rfind(['/', '\\']).map_or("", |at| &path[..at]);
            tree::relation(&shown_path(parent), &open, ignore_case) == Some(Relation::Same)
                && !all.contains(path)
        })
        .cloned()
        .collect()
}

/// Whether the engine still holds a run it refused to undo or redo: any
/// failure but its "no longer" answers leaves the run undoable or redoable
/// later.
pub fn still_held(err: &str) -> bool {
    err != RUN_GONE && err != UNDONE_GONE
}

/// Whether `open_dir` is one of `dirs`.
pub fn opens_target(open_dir: &str, dirs: &[String], ignore_case: bool) -> bool {
    dirs.iter()
        .any(|dir| tree::relation(open_dir, dir, ignore_case) == Some(Relation::Same))
}

/// The files of the folder `dir` the dialog asks about, by their listed
/// paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub dir: String,
    pub paths: Vec<String>,
    pub mode: Mode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Run,
    Cancel,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    Asking,
    Running,
}

/// What a key pressed in the dialog does. Tab and Shift+Tab never get here:
/// `Root`'s focus trap moves the focus between the buttons.
#[derive(Debug, PartialEq, Eq)]
pub enum Key {
    /// Escape: the question closes.
    Dismiss,
    /// Enter or Space, left to the focused button, which presses itself.
    Press,
    /// Nothing; the key stops there.
    Swallow,
}

/// One trashing or delete, from the menu item through the dialog to the
/// run's end. A second start while one is under way does nothing; the dialog
/// is open while asking and while running, and a running move cannot be
/// canceled.
#[derive(Default)]
pub struct TrashFlow {
    phase: Phase,
    target: Option<Target>,
}

impl TrashFlow {
    pub fn busy(&self) -> bool {
        self.phase != Phase::Idle
    }

    pub fn running(&self) -> bool {
        self.phase == Phase::Running
    }

    /// The files asked about or being moved.
    pub fn target(&self) -> Option<&Target> {
        self.target.as_ref()
    }

    /// The button the dialog opens on: a move on its run button, a delete
    /// on Cancel. `None` when nothing is being asked.
    pub fn initial_focus(&self) -> Option<Button> {
        self.target.as_ref().map(|target| match target.mode {
            Mode::Trash => Button::Run,
            Mode::Delete => Button::Cancel,
        })
    }

    /// Ask about `target`. False while one is under way.
    pub fn start(&mut self, target: Target) -> bool {
        if self.busy() {
            return false;
        }
        self.phase = Phase::Asking;
        self.target = Some(target);
        true
    }

    /// The files to move, or `None` when nothing is being asked.
    pub fn run(&mut self) -> Option<Target> {
        if self.phase != Phase::Asking {
            return None;
        }
        self.phase = Phase::Running;
        self.target.clone()
    }

    /// True when the dialog should close: Cancel or Escape on the question.
    pub fn dismiss(&mut self) -> bool {
        if self.phase != Phase::Asking {
            return false;
        }
        self.end();
        true
    }

    /// The run came back, or was held for a scan's end.
    pub fn end(&mut self) {
        self.phase = Phase::Idle;
        self.target = None;
    }

    /// A key pressed in the dialog, `key` as `keys::key_name` names it
    /// (`None` for a lone modifier) and `held` a repeat: Escape closes the
    /// question and Enter or Space press the focused button, except in the
    /// delete dialog, which swallows them and any repeat. While running, the
    /// buttons are disabled and nothing happens.
    pub fn key(&self, key: Option<&str>, held: bool) -> Key {
        let Some(key) = key else { return Key::Swallow };
        if self.phase != Phase::Asking {
            return Key::Swallow;
        }
        let delete = self.target.as_ref().is_some_and(|t| t.mode == Mode::Delete);
        if delete && swallowed_by_delete(key, held) {
            return Key::Swallow;
        }
        match key {
            "escape" => Key::Dismiss,
            "enter" | "space" => Key::Press,
            _ => Key::Swallow,
        }
    }
}

/// Lay the state stashed at a move to the Trash over a fresh listing's
/// `judgments` and `seen`, for the stashed paths still listed that the fresh
/// entries lack (a restored file has no `files` row until pass 1 extracts
/// it). A stash entry the fresh entries now have is dropped; one for a path
/// not listed stays.
pub fn carry_stash(
    stash: &mut HashMap<String, (Option<State>, bool)>,
    all: &[String],
    judgments: &mut HashMap<String, State>,
    seen: &mut HashSet<String>,
) {
    let listed: HashSet<&String> = all.iter().collect();
    stash.retain(|path, (state, was_seen)| {
        if !listed.contains(path) {
            return true;
        }
        if seen.contains(path) || judgments.contains_key(path) {
            return false;
        }
        if let Some(state) = state {
            judgments.insert(path.clone(), state.clone());
        }
        if *was_seen {
            seen.insert(path.clone());
        }
        true
    });
}

/// Where a failure line comes from: a failure of a trash-family run (a
/// move to the Trash, a delete, or the undo or redo of a run), or anything
/// else (a judgment that failed to be stored or written, a folder
/// operation's failure).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Trash,
    Other,
}

/// The failure lines of the failed writes and runs, which the task popover
/// lists, one per path and origin, the newest message replacing the older.
/// The next trash-family run's start drops the `Trash` lines; the others stay
/// until a folder open clears them all or the popover dismisses them.
#[derive(Debug, Default)]
pub struct Failures(Vec<(Origin, String, String)>);

impl Failures {
    pub fn push(&mut self, origin: Origin, path: String, message: String) {
        match self
            .0
            .iter_mut()
            .find(|(o, p, _)| *o == origin && *p == path)
        {
            Some(entry) => entry.2 = message,
            None => self.0.push((origin, path, message)),
        }
    }

    pub fn run_started(&mut self) {
        self.0.retain(|(origin, _, _)| *origin != Origin::Trash);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// Drop the first line whose path and message `matches`; none matching,
    /// nothing.
    pub fn remove_matching(&mut self, matches: impl Fn(&str, &str) -> bool) {
        if let Some(at) = self.0.iter().position(|(_, p, m)| matches(p, m)) {
            self.0.remove(at);
        }
    }

    /// Each line's path and message, in the order they first failed.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0
            .iter()
            .map(|(_, path, message)| (path.as_str(), message.as_str()))
    }
}

#[cfg(test)]
mod tests {
    use handpic_engine::trash::{Failure, Summary};

    use super::*;

    #[test]
    fn carry_stash_keeps_a_listed_path_absent_from_the_fresh_entries() {
        let state = State {
            rating: Some(3),
            ..State::default()
        };
        let mut stash = HashMap::from([
            ("/a".to_owned(), (Some(state.clone()), true)),
            ("/b".to_owned(), (Some(state.clone()), true)),
            ("/c".to_owned(), (Some(state.clone()), true)),
        ]);
        let all = vec!["/a".to_owned(), "/b".to_owned()];
        let mut judgments = HashMap::from([("/b".to_owned(), State::default())]);
        let mut seen = HashSet::from(["/b".to_owned()]);
        carry_stash(&mut stash, &all, &mut judgments, &mut seen);
        assert_eq!(judgments.get("/a"), Some(&state));
        assert!(seen.contains("/a"));
        assert_eq!(judgments.get("/b"), Some(&State::default()));
        assert!(stash.contains_key("/a"));
        assert!(!stash.contains_key("/b"));
        assert!(stash.contains_key("/c"));
        assert!(!judgments.contains_key("/c"));
    }

    fn summary(moved: &[&str], failed: usize) -> Summary {
        Summary {
            moved: moved.iter().map(|p| (*p).to_owned()).collect(),
            failed: (0..failed)
                .map(|i| Failure {
                    path: format!("/f{i}.ARW"),
                    message: "denied".to_owned(),
                })
                .collect(),
            run_id: None,
        }
    }

    #[test]
    fn progress_status_counts_the_move_and_the_delete() {
        assert_eq!(
            progress_status(Mode::Trash, 0, 2677),
            "moving to Trash 0 / 2677"
        );
        assert_eq!(
            progress_status(Mode::Trash, 12, 2677),
            "moving to Trash 12 / 2677"
        );
        assert_eq!(
            progress_status(Mode::Delete, 12, 2677),
            "deleting 12 / 2677"
        );
    }

    #[test]
    fn trashed_status_counts_the_files_it_moved_and_appends_the_failures() {
        assert_eq!(
            trashed_status(Mode::Trash, What::Files, &summary(&["/a.ARW"], 0)),
            "Moved 1 file to the Trash"
        );
        assert_eq!(
            trashed_status(
                Mode::Trash,
                What::Files,
                &summary(&["/a.ARW", "/b.ARW", "/c.ARW"], 0)
            ),
            "Moved 3 files to the Trash"
        );
        assert_eq!(
            trashed_status(Mode::Trash, What::Files, &summary(&["/b.ARW", "/c.ARW"], 1)),
            "Moved 2 files to the Trash, 1 failed"
        );
    }

    #[test]
    fn trashed_status_of_a_delete_says_the_files_were_deleted() {
        assert_eq!(
            trashed_status(
                Mode::Delete,
                What::Files,
                &summary(&["/a.ARW", "/b.ARW"], 0)
            ),
            "Deleted 2 files"
        );
        assert_eq!(
            trashed_status(Mode::Delete, What::Files, &summary(&["/a.ARW"], 0)),
            "Deleted 1 file"
        );
        assert_eq!(
            trashed_status(
                Mode::Delete,
                What::Files,
                &summary(&["/a.ARW", "/b.ARW"], 1)
            ),
            "Deleted 2 files, 1 failed"
        );
    }

    fn restored(restored: &[&str], failed: usize) -> Restored {
        Restored {
            restored: restored.iter().map(|p| (*p).to_owned()).collect(),
            failed: (0..failed)
                .map(|i| Failure {
                    path: format!("/a{i}.xmp"),
                    message: "already exists at the original location".to_owned(),
                })
                .collect(),
            back: Vec::new(),
            failed_items: failed,
        }
    }

    fn strings(paths: &[&str]) -> Vec<String> {
        paths.iter().map(|p| (*p).to_owned()).collect()
    }

    #[test]
    fn restored_status_counts_the_files_that_came_back() {
        assert_eq!(
            restored_status(&restored(&["/a.ARW"], 0), What::Files, 0),
            "Restored 1 file from the Trash"
        );
        assert_eq!(
            restored_status(&restored(&["/a.ARW", "/b.ARW"], 0), What::Files, 0),
            "Restored 2 files from the Trash"
        );
    }

    /// `trash.test.ts`'s `sidecar runs` cases.
    #[test]
    fn trashed_status_counts_the_sidecars_moved() {
        assert_eq!(
            trashed_status(
                Mode::Trash,
                What::Sidecars,
                &summary(&["/a.xmp", "/b.xmp"], 0)
            ),
            "Moved 2 sidecars to the Trash"
        );
        assert_eq!(
            trashed_status(Mode::Trash, What::Sidecars, &summary(&["/a.xmp"], 0)),
            "Moved 1 sidecar to the Trash"
        );
        assert_eq!(
            trashed_status(
                Mode::Trash,
                What::Sidecars,
                &summary(&["/a.xmp", "/b.xmp"], 1)
            ),
            "Moved 2 sidecars to the Trash, 1 failed"
        );
    }

    #[test]
    fn restored_status_counts_the_sidecars_that_did_not_fail() {
        assert_eq!(
            restored_status(&restored(&[], 0), What::Sidecars, 3),
            "Restored 3 sidecars from the Trash"
        );
        assert_eq!(
            restored_status(&restored(&[], 1), What::Sidecars, 3),
            "Restored 2 sidecars from the Trash, 1 failed"
        );
        assert_eq!(
            restored_status(&restored(&[], 0), What::Sidecars, 1),
            "Restored 1 sidecar from the Trash"
        );
    }

    #[test]
    fn restored_status_appends_the_failures() {
        assert_eq!(
            restored_status(&restored(&["/b.ARW"], 2), What::Files, 0),
            "Restored 1 file from the Trash, 2 failed"
        );
    }

    #[test]
    fn restored_status_counts_a_raw_with_its_sidecars_as_one_failure() {
        let gone = Restored {
            failed_items: 1,
            ..restored(&[], 3)
        };
        assert_eq!(
            restored_status(&gone, What::Files, 1),
            "Restored 0 files from the Trash, 1 failed"
        );
        assert_eq!(gone.failed.len(), 3);
        let sidecars_failed = Restored {
            failed_items: 1,
            ..restored(&["/a.ARW"], 2)
        };
        assert_eq!(
            restored_status(&sidecars_failed, What::Files, 1),
            "Restored 1 file from the Trash, 1 failed"
        );
    }

    #[test]
    fn restored_into_keeps_the_raws_directly_in_the_open_folder_not_listed_yet() {
        assert_eq!(
            restored_into(
                "/photos/a",
                &strings(&[
                    "/photos/a/1.ARW",
                    "/photos/a/2.ARW",
                    "/photos/a/sub/3.ARW",
                    "/photos/b/4.ARW"
                ]),
                &strings(&["/photos/a/2.ARW"]),
                false,
            ),
            strings(&["/photos/a/1.ARW"])
        );
    }

    #[test]
    fn restored_into_compares_windows_paths_the_way_the_folder_tree_does() {
        assert_eq!(
            restored_into(r"C:\photos", &strings(&[r"c:\photos\1.ARW"]), &[], false),
            strings(&[r"c:\photos\1.ARW"])
        );
    }

    #[test]
    fn restored_into_matches_a_canonical_path_against_an_open_folder_without_the_prefix() {
        assert_eq!(
            restored_into(
                r"C:\photos",
                &strings(&[r"\\?\C:\photos\1.ARW"]),
                &[],
                false
            ),
            strings(&[r"\\?\C:\photos\1.ARW"])
        );
        assert_eq!(
            restored_into(
                r"\\?\C:\photos",
                &strings(&[r"\\?\C:\photos\1.ARW"]),
                &strings(&[r"\\?\C:\photos\1.ARW"]),
                false,
            ),
            Vec::<String>::new()
        );
    }

    #[test]
    fn restored_into_matches_another_case_only_when_the_case_is_ignored() {
        assert_eq!(
            restored_into(r"c:\Photos", &strings(&[r"C:\photos\1.ARW"]), &[], true),
            strings(&[r"C:\photos\1.ARW"])
        );
        assert_eq!(
            restored_into(r"c:\Photos", &strings(&[r"C:\photos\1.ARW"]), &[], false),
            Vec::<String>::new()
        );
    }

    #[test]
    fn still_held_keeps_a_run_refused_for_another_reason() {
        assert!(still_held("a scan is running; wait for it to finish"));
    }

    #[test]
    fn still_held_drops_a_run_the_backend_no_longer_holds() {
        assert!(!still_held("this run can no longer be undone"));
        assert!(!still_held("this run can no longer be redone"));
    }

    #[test]
    fn opens_target_holds_for_a_target_equal_to_the_open_folder_however_spelled() {
        assert!(opens_target(
            "/photos/2026",
            &strings(&["/other", "/photos/2026"]),
            false
        ));
        assert!(opens_target(
            r"C:\Photos\2026",
            &strings(&["c:/Photos/2026/"]),
            false
        ));
    }

    #[test]
    fn opens_target_does_not_hold_for_an_unrelated_folder_or_a_sibling_sharing_a_prefix() {
        assert!(!opens_target(
            "/photos/2025",
            &strings(&["/photos/2026"]),
            false
        ));
        assert!(!opens_target(
            "/photos/2026b",
            &strings(&["/photos/2026"]),
            false
        ));
    }

    #[test]
    fn opens_target_does_not_hold_for_a_folder_above_or_below_a_target() {
        assert!(!opens_target("/photos", &strings(&["/photos/2026"]), false));
        assert!(!opens_target(
            "/photos/2026/0101",
            &strings(&["/photos/2026"]),
            false
        ));
    }

    #[test]
    fn opens_target_holds_for_another_case_only_when_the_case_is_ignored() {
        assert!(opens_target(
            r"d:\photos\2026",
            &strings(&[r"D:\Photos\2026"]),
            true
        ));
        assert!(!opens_target(
            r"d:\photos\2026",
            &strings(&[r"D:\Photos\2026"]),
            false
        ));
    }

    #[test]
    fn dialog_text_asks_a_move_with_the_count_alone() {
        assert_eq!(
            dialog_text(Mode::Trash, 3),
            Text {
                title: "Move to Trash",
                line: "Move 3 files to the Trash?".to_owned(),
                run: "Move to Trash",
            }
        );
        assert_eq!(
            dialog_text(Mode::Trash, 1).line,
            "Move 1 file to the Trash?"
        );
        assert_eq!(
            dialog_text(Mode::Trash, 12).line,
            "Move 12 files to the Trash?"
        );
    }

    #[test]
    fn dialog_text_says_a_delete_is_permanent_singular_for_one_file() {
        assert_eq!(
            dialog_text(Mode::Delete, 3),
            Text {
                title: "Delete Permanently",
                line: "Permanently delete 3 files and their sidecars (a .xmp shared with a file you keep stays)? They are not moved to the Trash and this cannot be undone.".to_owned(),
                run: "Delete Permanently",
            }
        );
        assert_eq!(
            dialog_text(Mode::Delete, 1).line,
            "Permanently delete 1 file and its sidecars (a .xmp shared with a file you keep stays)? It is not moved to the Trash and this cannot be undone."
        );
    }

    #[test]
    fn swallowed_by_delete_takes_the_keys_that_click_a_button_and_any_repeat() {
        assert!(swallowed_by_delete("enter", false));
        assert!(swallowed_by_delete("space", false));
        assert!(swallowed_by_delete("shift+enter", false));
        assert!(swallowed_by_delete("ctrl+space", false));
        assert!(swallowed_by_delete("escape", true));
        assert!(swallowed_by_delete("tab", true));
    }

    #[test]
    fn swallowed_by_delete_leaves_escape_and_tab_to_the_dialog() {
        assert!(!swallowed_by_delete("escape", false));
        assert!(!swallowed_by_delete("tab", false));
        assert!(!swallowed_by_delete("+", false));
    }

    #[test]
    fn confirms_delete_takes_a_single_mouse_click_only() {
        assert!(confirms_delete(1));
        assert!(!confirms_delete(0));
        assert!(!confirms_delete(2));
        assert!(!confirms_delete(3));
    }

    fn target(mode: Mode) -> Target {
        Target {
            dir: "/photos".to_owned(),
            paths: vec!["/photos/a.ARW".to_owned()],
            mode,
        }
    }

    #[test]
    fn the_flow_refuses_a_second_start_while_one_is_under_way() {
        let mut flow = TrashFlow::default();
        assert!(flow.start(target(Mode::Trash)));
        assert!(!flow.start(target(Mode::Trash)));
        assert!(flow.busy());
        assert_eq!(flow.run(), Some(target(Mode::Trash)));
        assert!(!flow.start(target(Mode::Trash)));
        flow.end();
        assert!(!flow.busy());
        assert!(flow.start(target(Mode::Trash)));
    }

    #[test]
    fn the_flow_closes_the_question_on_dismiss_but_not_a_running_move() {
        let mut flow = TrashFlow::default();
        flow.start(target(Mode::Trash));
        assert!(flow.dismiss());
        assert_eq!(flow.run(), None);
        flow.start(target(Mode::Trash));
        flow.run();
        assert!(!flow.dismiss());
        assert!(flow.busy());
    }

    #[test]
    fn a_move_opens_on_its_run_button_and_enter_or_space_press_the_focused_one() {
        let mut flow = TrashFlow::default();
        assert_eq!(flow.initial_focus(), None);
        flow.start(target(Mode::Trash));
        assert_eq!(flow.initial_focus(), Some(Button::Run));
        assert_eq!(flow.key(Some("enter"), false), Key::Press);
        assert_eq!(flow.key(Some("space"), false), Key::Press);
        assert_eq!(flow.key(Some("enter"), true), Key::Press);
        assert_eq!(flow.key(Some("shift+enter"), false), Key::Swallow);
        assert_eq!(flow.key(Some("escape"), false), Key::Dismiss);
        assert_eq!(flow.key(Some("p"), false), Key::Swallow);
        assert_eq!(flow.key(None, false), Key::Swallow);
    }

    #[test]
    fn a_delete_opens_on_cancel_and_takes_no_key_as_a_yes() {
        let mut flow = TrashFlow::default();
        flow.start(target(Mode::Delete));
        assert_eq!(flow.initial_focus(), Some(Button::Cancel));
        assert_eq!(flow.key(Some("enter"), false), Key::Swallow);
        assert_eq!(flow.key(Some("space"), false), Key::Swallow);
        assert_eq!(flow.key(Some("ctrl+enter"), false), Key::Swallow);
        assert_eq!(flow.key(Some("escape"), true), Key::Swallow);
        assert_eq!(flow.key(Some("escape"), false), Key::Dismiss);
    }

    #[test]
    fn a_running_flow_takes_no_key() {
        let mut flow = TrashFlow::default();
        flow.start(target(Mode::Trash));
        flow.run();
        assert_eq!(flow.key(Some("escape"), false), Key::Swallow);
        assert_eq!(flow.key(Some("enter"), false), Key::Swallow);
        assert!(flow.running());
    }

    fn lines(failures: &Failures) -> Vec<(&str, &str)> {
        failures.iter().collect()
    }

    #[test]
    fn a_new_run_drops_the_earlier_trash_failures_and_keeps_the_judgment_lines() {
        let mut failures = Failures::default();
        failures.push(Origin::Other, "/a".into(), "store failed".into());
        failures.push(
            Origin::Trash,
            "/a".into(),
            "could not move to the Trash: x".into(),
        );
        failures.push(
            Origin::Trash,
            "/b".into(),
            "could not restore from the Trash: y".into(),
        );
        failures.push(Origin::Other, "/c".into(), "sidecar failed".into());
        assert_eq!(
            lines(&failures),
            [
                ("/a", "store failed"),
                ("/a", "could not move to the Trash: x"),
                ("/b", "could not restore from the Trash: y"),
                ("/c", "sidecar failed"),
            ]
        );
        failures.run_started();
        assert_eq!(
            lines(&failures),
            [("/a", "store failed"), ("/c", "sidecar failed")]
        );
        failures.push(Origin::Trash, "/d".into(), "could not delete: z".into());
        assert_eq!(
            lines(&failures),
            [
                ("/a", "store failed"),
                ("/c", "sidecar failed"),
                ("/d", "could not delete: z"),
            ]
        );
        failures.clear();
        assert!(lines(&failures).is_empty());
    }

    #[test]
    fn a_removed_line_is_found_by_content_and_leaves_the_others_in_order() {
        let mut failures = Failures::default();
        failures.push(Origin::Other, "/a".into(), "store failed".into());
        failures.push(Origin::Trash, "/b".into(), "could not delete: z".into());
        failures.push(Origin::Other, "/c".into(), "sidecar failed".into());
        failures.remove_matching(|path, message| path == "/b" && message == "could not delete: z");
        assert_eq!(
            lines(&failures),
            [("/a", "store failed"), ("/c", "sidecar failed")]
        );
        // The list changed since the click's frame: nothing matches, nothing goes.
        failures.remove_matching(|path, _| path == "/b");
        assert_eq!(lines(&failures).len(), 2);
    }

    #[test]
    fn a_newer_failure_of_the_same_path_and_origin_replaces_the_older() {
        let mut failures = Failures::default();
        failures.push(Origin::Other, "/a".into(), "first".into());
        failures.push(Origin::Other, "/a".into(), "second".into());
        failures.push(Origin::Trash, "/a".into(), "run".into());
        assert_eq!(lines(&failures), [("/a", "second"), ("/a", "run")]);
    }
}
