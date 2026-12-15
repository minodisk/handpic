//! The library store: what the user said about their folders, over one SQLite
//! file of its own (so far each folder's color label, `folder_labels`).
//!
//! Like the settings store and unlike the index, which is a cache, the library
//! is never deleted or recreated, and neither Clear Cache nor the eviction
//! touches it: a file that is not a database, or one written by a newer schema
//! version, is an error and is left as it was.
//!
//! A row is keyed by the folder tree's spelling of the path and compared by
//! `folders::fold`, the tree's own rule, so another spelling of a stored folder
//! finds its row and a write under it replaces that row. The rows are few (one
//! per labeled folder), so they are compared over the loaded rows rather than
//! in SQL.

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use rusqlite::{params, Connection, Transaction, TransactionBehavior};

use crate::folders::fold;

/// Stored in `PRAGMA user_version`; `0` is a library with no schema yet.
const SCHEMA_VERSION: i64 = 1;

/// The color labels a folder can take, by the names the photos' labels use.
pub const COLORS: [&str; 7] = ["Red", "Orange", "Yellow", "Green", "Blue", "Pink", "Purple"];

/// The color label named `name`, `None` for any other name.
pub fn color(name: &str) -> Option<&'static str> {
    COLORS.into_iter().find(|color| *color == name)
}

pub struct Library {
    conn: Connection,
    ignore_case: bool,
}

impl Library {
    /// Open the library at `path`, creating it and its parent folder when
    /// missing; `ignore_case` is how its keys compare (the folder tree's
    /// `IGNORE_CASE`).
    pub fn open(path: &Path, ignore_case: bool) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let mut conn = Connection::open(path).map_err(|e| e.to_string())?;
        conn.busy_timeout(Duration::from_secs(1))
            .map_err(|e| e.to_string())?;
        // Checked before the journal mode is set, so a newer library's header
        // is not touched.
        check_version(user_version(&conn)?)?;
        conn.pragma_update(None, "journal_mode", "WAL")
            .map_err(|e| e.to_string())?;
        conn.pragma_update(None, "synchronous", "NORMAL")
            .map_err(|e| e.to_string())?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        if check_version(user_version(&tx)?)? == 0 {
            tx.execute_batch(
                "CREATE TABLE folder_labels (folder TEXT PRIMARY KEY, color TEXT NOT NULL)",
            )
            .map_err(|e| e.to_string())?;
            tx.pragma_update(None, "user_version", SCHEMA_VERSION)
                .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(Self { conn, ignore_case })
    }

    /// Every stored label as `(folder, color)`, in `folder` order.
    pub fn labels(&self) -> Result<Vec<(String, String)>, String> {
        rows(&self.conn)
    }

    /// The label of `folder` in any spelling, `None` when it has none.
    pub fn label(&self, folder: &str) -> Result<Option<String>, String> {
        let key = fold(folder, self.ignore_case);
        Ok(rows(&self.conn)?
            .into_iter()
            .find(|(stored, _)| fold(stored, self.ignore_case) == key)
            .map(|(_, color)| color))
    }

    /// The label of each of `folders` in any spelling, in their order.
    pub fn labels_of(&self, folders: &[&str]) -> Result<Vec<Option<String>>, String> {
        let stored: HashMap<String, String> = rows(&self.conn)?
            .into_iter()
            .map(|(folder, color)| (fold(&folder, self.ignore_case), color))
            .collect();
        Ok(folders
            .iter()
            .map(|folder| stored.get(&fold(folder, self.ignore_case)).cloned())
            .collect())
    }

    /// Give `folder` the label `color`, or clear it with `None`. The row of
    /// any other spelling of the folder goes, so one row is left at most.
    pub fn set_label(&mut self, folder: &str, color: Option<&str>) -> Result<(), String> {
        if let Some(color) = color {
            check_color(color)?;
        }
        let ignore_case = self.ignore_case;
        let tx = self.transaction()?;
        put(&tx, folder, color, ignore_case)?;
        tx.commit().map_err(|e| e.to_string())
    }

    /// Move the rows of the folder `old` and of the folders under it to
    /// `new`, in one transaction, each row's rest kept in its own spelling.
    /// Rows already stored at `new` or under it are dropped first. A sibling
    /// whose name only starts with `old`'s is not under it.
    pub fn rename_folder(&mut self, old: &str, new: &str) -> Result<(), String> {
        let ignore_case = self.ignore_case;
        let tx = self.transaction()?;
        let stored = rows(&tx)?;
        let moved: Vec<(String, String)> = stored
            .iter()
            .filter_map(|(folder, color)| {
                rebase(folder, old, new, ignore_case).map(|to| (to, color.clone()))
            })
            .collect();
        for (folder, _) in &stored {
            if rebase(folder, old, new, ignore_case).is_some()
                || rebase(folder, new, new, ignore_case).is_some()
            {
                tx.execute(
                    "DELETE FROM folder_labels WHERE folder = ?1",
                    params![folder],
                )
                .map_err(|e| e.to_string())?;
            }
        }
        for (folder, color) in &moved {
            tx.execute(
                "INSERT INTO folder_labels (folder, color) VALUES (?1, ?2)",
                params![folder, color],
            )
            .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())
    }

    /// After a date split of `from` into the folders `into`: each of them
    /// takes `from`'s label, and `from`'s row goes when the folder was
    /// `removed`. A `from` with no label changes nothing.
    pub fn split_folder(
        &mut self,
        from: &str,
        into: &[String],
        removed: bool,
    ) -> Result<(), String> {
        let ignore_case = self.ignore_case;
        let tx = self.transaction()?;
        let key = fold(from, ignore_case);
        let Some(color) = rows(&tx)?
            .into_iter()
            .find(|(stored, _)| fold(stored, ignore_case) == key)
            .map(|(_, color)| color)
        else {
            return Ok(());
        };
        for folder in into {
            put(&tx, folder, Some(&color), ignore_case)?;
        }
        if removed {
            put(&tx, from, None, ignore_case)?;
        }
        tx.commit().map_err(|e| e.to_string())
    }

    fn transaction(&mut self) -> Result<Transaction<'_>, String> {
        self.conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())
    }
}

fn check_color(color: &str) -> Result<(), String> {
    if self::color(color).is_some() {
        Ok(())
    } else {
        Err(format!("not a color label: {color}"))
    }
}

fn rows(conn: &Connection) -> Result<Vec<(String, String)>, String> {
    let mut stmt = conn
        .prepare("SELECT folder, color FROM folder_labels ORDER BY folder")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<_>>()
        .map_err(|e| e.to_string())
}

/// Drop every row of `folder` in any spelling, then store `color` under
/// `folder` as spelled.
fn put(
    conn: &Connection,
    folder: &str,
    color: Option<&str>,
    ignore_case: bool,
) -> Result<(), String> {
    let key = fold(folder, ignore_case);
    for (stored, _) in rows(conn)? {
        if fold(&stored, ignore_case) == key {
            conn.execute(
                "DELETE FROM folder_labels WHERE folder = ?1",
                params![stored],
            )
            .map_err(|e| e.to_string())?;
        }
    }
    if let Some(color) = color {
        conn.execute(
            "INSERT INTO folder_labels (folder, color) VALUES (?1, ?2)",
            params![folder, color],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// `folder` moved from under `old` to under `new`: `new` for `old` itself,
/// `new` and the rest of `folder` in its own spelling for a folder under it,
/// `None` for any other.
fn rebase(folder: &str, old: &str, new: &str, ignore_case: bool) -> Option<String> {
    let key = fold(folder, ignore_case);
    let prefix = fold(old, ignore_case);
    if key == prefix {
        return Some(new.to_owned());
    }
    if !key.starts_with(&format!("{prefix}/")) {
        return None;
    }
    let depth = prefix.split('/').count();
    let (rest, _) = folder.match_indices(['/', '\\']).nth(depth - 1)?;
    Some(format!("{new}{}", &folder[rest..]))
}

fn user_version(conn: &Connection) -> Result<i64, String> {
    conn.pragma_query_value(None, "user_version", |r| r.get(0))
        .map_err(|e| e.to_string())
}

fn check_version(version: i64) -> Result<i64, String> {
    if version > SCHEMA_VERSION {
        return Err(format!(
            "library schema version {version} is newer than {SCHEMA_VERSION}"
        ));
    }
    Ok(version)
}

#[cfg(test)]
mod tests {
    use super::{Library, COLORS, SCHEMA_VERSION};
    use crate::folders::fold;
    use crate::index::{EvictPolicy, Index};
    use rusqlite::Connection;
    use std::path::PathBuf;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("handpic-library-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn pairs(rows: &[(&str, &str)]) -> Vec<(String, String)> {
        rows.iter()
            .map(|(f, c)| (f.to_string(), c.to_string()))
            .collect()
    }

    #[test]
    fn a_missing_file_gets_the_schema_and_a_reopen_gives_back_what_was_written() {
        let dir = temp_dir("round-trip");
        let path = dir.join("sub").join("library.sqlite");
        let mut library = Library::open(&path, false).unwrap();
        assert!(library.labels().unwrap().is_empty());
        library.set_label("/p/b", Some("Blue")).unwrap();
        library.set_label("/p/a", Some("Red")).unwrap();
        drop(library);
        let library = Library::open(&path, false).unwrap();
        assert_eq!(
            library.labels().unwrap(),
            pairs(&[("/p/a", "Red"), ("/p/b", "Blue")])
        );
        assert_eq!(library.label("/p/a").unwrap().as_deref(), Some("Red"));
        assert_eq!(library.label("/p/c").unwrap(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_zero_byte_file_gets_the_schema() {
        let dir = temp_dir("zero");
        let path = dir.join("library.sqlite");
        std::fs::write(&path, b"").unwrap();
        let mut library = Library::open(&path, false).unwrap();
        library.set_label("/p", Some("Green")).unwrap();
        assert_eq!(library.labels().unwrap(), pairs(&[("/p", "Green")]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_is_not_a_database_is_an_error_and_left_unchanged() {
        let dir = temp_dir("not-db");
        let path = dir.join("library.sqlite");
        let bytes = br#"{"folder":"/p","color":"Red"}"#;
        std::fs::write(&path, bytes).unwrap();
        assert!(Library::open(&path, false).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_newer_schema_version_is_refused_and_left_unchanged() {
        let dir = temp_dir("newer");
        let path = dir.join("library.sqlite");
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(
            "CREATE TABLE folder_labels (folder TEXT PRIMARY KEY, color TEXT NOT NULL)",
        )
        .unwrap();
        conn.pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        drop(conn);
        let bytes = std::fs::read(&path).unwrap();
        assert!(Library::open(&path, false).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_set_replaces_the_color_and_a_clear_deletes_the_row() {
        let dir = temp_dir("set-clear");
        let mut library = Library::open(&dir.join("library.sqlite"), false).unwrap();
        library.set_label("/p", Some("Red")).unwrap();
        library.set_label("/p", Some("Purple")).unwrap();
        assert_eq!(library.labels().unwrap(), pairs(&[("/p", "Purple")]));
        library.set_label("/p", None).unwrap();
        assert!(library.labels().unwrap().is_empty());
        library.set_label("/never", None).unwrap();
        assert!(library.labels().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_color_outside_the_seven_is_refused() {
        let dir = temp_dir("colors");
        let mut library = Library::open(&dir.join("library.sqlite"), false).unwrap();
        for color in COLORS {
            library.set_label("/p", Some(color)).unwrap();
        }
        for color in ["red", "Gray", "", "Violet"] {
            assert!(library.set_label("/p", Some(color)).is_err(), "{color:?}");
        }
        assert_eq!(library.labels().unwrap(), pairs(&[("/p", "Purple")]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_key_rule_folds_separators_and_the_drive_letter_and_case_only_when_asked() {
        let (a, b, c) = (r"C:\Photos", "c:/Photos/", r"C:\PHOTOS");
        assert_eq!(fold(a, true), fold(b, true));
        assert_eq!(fold(a, true), fold(c, true));
        assert_eq!(fold(a, false), fold(b, false));
        assert_ne!(fold(a, false), fold(c, false));
        assert_ne!(fold("c:/photos", false), fold(a, false));
    }

    #[test]
    fn a_set_under_another_spelling_replaces_the_stored_row() {
        let dir = temp_dir("spelling");
        for ignore_case in [true, false] {
            let path = dir.join(format!("library-{ignore_case}.sqlite"));
            let mut library = Library::open(&path, ignore_case).unwrap();
            library.set_label(r"C:\Photos", Some("Red")).unwrap();
            assert_eq!(library.label("c:/Photos/").unwrap().as_deref(), Some("Red"));
            assert_eq!(library.label(r"C:\PHOTOS").unwrap().is_some(), ignore_case);
            library.set_label("c:/Photos/", Some("Blue")).unwrap();
            assert_eq!(library.labels().unwrap(), pairs(&[("c:/Photos/", "Blue")]));
            library.set_label(r"C:\PHOTOS", Some("Green")).unwrap();
            if ignore_case {
                assert_eq!(library.labels().unwrap(), pairs(&[(r"C:\PHOTOS", "Green")]));
            } else {
                assert_eq!(
                    library.labels().unwrap(),
                    pairs(&[(r"C:\PHOTOS", "Green"), ("c:/Photos/", "Blue")])
                );
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_labels_of_several_folders_come_in_their_order_by_the_key_rule() {
        let dir = temp_dir("labels-of");
        for ignore_case in [true, false] {
            let path = dir.join(format!("library-{ignore_case}.sqlite"));
            let mut library = Library::open(&path, ignore_case).unwrap();
            library.set_label(r"C:\Photos", Some("Red")).unwrap();
            library.set_label(r"C:\b", Some("Blue")).unwrap();
            assert_eq!(
                library
                    .labels_of(&["c:/b/", "c:/none", r"C:\PHOTOS"])
                    .unwrap(),
                [
                    Some("Blue".to_owned()),
                    None,
                    ignore_case.then(|| "Red".to_owned())
                ]
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_rename_moves_the_folder_and_the_folders_under_it() {
        let dir = temp_dir("rename");
        for ignore_case in [true, false] {
            let path = dir.join(format!("library-{ignore_case}.sqlite"));
            let mut library = Library::open(&path, ignore_case).unwrap();
            for (folder, color) in [
                (r"C:\p\a", "Red"),
                (r"C:\p\a\Sub", "Blue"),
                (r"C:\p\a2", "Green"),
                (r"C:\p\b", "Pink"),
                (r"C:\p\b\x", "Yellow"),
            ] {
                library.set_label(folder, Some(color)).unwrap();
            }
            library.rename_folder(r"C:\p\a", r"C:\p\b").unwrap();
            assert_eq!(
                library.labels().unwrap(),
                pairs(&[
                    (r"C:\p\a2", "Green"),
                    (r"C:\p\b", "Red"),
                    (r"C:\p\b\Sub", "Blue"),
                ])
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_case_only_rename_keeps_the_labels_under_the_new_spelling() {
        let dir = temp_dir("rename-case");
        let mut library = Library::open(&dir.join("library.sqlite"), true).unwrap();
        library.set_label("/p/a", Some("Red")).unwrap();
        library.set_label("/p/a/s", Some("Blue")).unwrap();
        library.rename_folder("/p/a", "/p/A").unwrap();
        assert_eq!(
            library.labels().unwrap(),
            pairs(&[("/p/A", "Red"), ("/p/A/s", "Blue")])
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_split_gives_the_date_folders_the_label_and_drops_a_removed_original() {
        let dir = temp_dir("split");
        let mut library = Library::open(&dir.join("library.sqlite"), false).unwrap();
        library.set_label("/p/a", Some("Red")).unwrap();
        library.set_label("/p/d1", Some("Blue")).unwrap();
        let into = ["/p/d1".to_string(), "/p/d2".to_string()];
        library.split_folder("/p/a", &into, false).unwrap();
        assert_eq!(
            library.labels().unwrap(),
            pairs(&[("/p/a", "Red"), ("/p/d1", "Red"), ("/p/d2", "Red")])
        );
        library.set_label("/p/b", Some("Pink")).unwrap();
        library
            .split_folder("/p/b", &["/p/d3".to_string()], true)
            .unwrap();
        assert_eq!(library.label("/p/b").unwrap(), None);
        assert_eq!(library.label("/p/d3").unwrap().as_deref(), Some("Pink"));
        library
            .split_folder("/p/none", &["/p/d4".to_string()], true)
            .unwrap();
        assert_eq!(library.label("/p/d4").unwrap(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn clearing_and_evicting_the_index_leave_the_labels_alone() {
        let dir = temp_dir("index");
        let path = dir.join("library.sqlite");
        let folder = dir.join("photos").to_string_lossy().into_owned();
        let mut library = Library::open(&path, false).unwrap();
        library.set_label(&folder, Some("Orange")).unwrap();
        let mut index = Index::open(&dir.join("index.sqlite")).unwrap();
        index.set_folder_counts(&[(folder.clone(), 3)]).unwrap();
        let everything = EvictPolicy {
            max_age_secs: 0,
            max_bytes: 0,
        };
        index.evict(i64::MAX / 2, everything).unwrap();
        index.clear().unwrap();
        assert!(index.folder_counts().unwrap().is_empty());
        drop(index);
        assert_eq!(library.labels().unwrap(), pairs(&[(&folder, "Orange")]));
        drop(library);
        assert_eq!(
            Library::open(&path, false).unwrap().labels().unwrap(),
            pairs(&[(&folder, "Orange")])
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
