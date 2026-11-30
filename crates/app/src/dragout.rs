//! A strip cell dragged out of the window: the files the platform's native
//! file drag carries once GPUI promotes the drag at the window's edge.

use std::path::PathBuf;

use gpui_kit::{Context, IntoElement, Render, Window};

use crate::{
    context::shown_path,
    selection::{self, Selection},
};

/// The drag value of a strip cell, and its dragged item, drawn as nothing.
#[derive(Clone, Copy)]
pub struct FileDrag;

impl Render for FileDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui_kit::Empty
    }
}

/// The `FileDragPaths` entries of a drag: the selection's targets in `files`
/// order, each as the shell knows it (no verbatim prefix), none a directory.
pub fn entries(selection: &Selection, files: &[String], focused: usize) -> Vec<(PathBuf, bool)> {
    selection::targets(selection, files, focused)
        .iter()
        .map(|path| (PathBuf::from(shown_path(path)), false))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::entries;
    use crate::selection::{Selection, single};
    use std::path::PathBuf;

    fn listed() -> Vec<String> {
        [
            r"\\?\D:\Photos\a.ARW",
            r"\\?\UNC\server\share\b.ARW",
            "/Users/me/c.ARW",
        ]
        .map(String::from)
        .to_vec()
    }

    fn paths(entries: Vec<(PathBuf, bool)>) -> Vec<(String, bool)> {
        entries
            .into_iter()
            .map(|(path, dir)| (path.to_string_lossy().into_owned(), dir))
            .collect()
    }

    #[test]
    fn one_target_carries_the_focused_file() {
        let files = listed();
        assert_eq!(
            paths(entries(&single(Some(&files[2])), &files, 2)),
            [("/Users/me/c.ARW".to_owned(), false)]
        );
    }

    #[test]
    fn a_multi_selection_goes_in_strip_order_without_the_verbatim_prefixes() {
        let files = listed();
        let selection = Selection {
            selected: files.iter().cloned().collect(),
            anchor: Some(files[2].clone()),
        };
        assert_eq!(
            paths(entries(&selection, &files, 2)),
            [
                (r"D:\Photos\a.ARW".to_owned(), false),
                (r"\\server\share\b.ARW".to_owned(), false),
                ("/Users/me/c.ARW".to_owned(), false),
            ]
        );
    }
}
