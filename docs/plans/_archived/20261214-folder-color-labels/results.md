# Results: the folder color labels in the running app on Linux (2026-12-16)

The agent's hands-on check of Step 2, driven only by the MCP companion's
tools, with the window captured through X11. No key press and no right-click.

## Setup

- Machine: WSL2 (Linux 6.18.58.1) with WSLg's display.
- Build: `7215a4f2` (main), the debug app with the `screenshot` feature.
- Launch: its own `--index`, `--settings`, `--library` and `--log` in a
  scratch folder, `--mcp-port 42917`, `mcpEnabled` and `mcpAllowDestructive`
  seeded through `--import-settings`, `HOME` pointed at the scratch folder so
  it is the tree's home root.
- Test folder: copies of four Sony DSC-RX100M6 sample ARWs in `shoots`, the
  same four in `shoots/day1` and two of them in `shoots/day2`.
- The `screenshot` tool fails on Linux (`render_to_image not implemented for
  this platform`). The second launch ran with `WAYLAND_DISPLAY` empty, so
  under XWayland, and its window alone was read with `XGetImage`.

## The label on the tree row, over MCP: PASS

- `set_folder_label` gave `shoots` (the open folder) Red, `day1` Green and
  `day2` Yellow; each reply and `list_folders` carried the label. An unknown
  color (`Teal`), a folder the tree does not show and a call without `label`
  were refused, each with its reason. `label: null` cleared a label.
- After the first instance was stopped and a second launched on the same
  `--library` with a fresh `--index`, `list_folders` reported the three labels
  and the rows drew them.
- On the Neutral light and the Neutral dark theme each dot was drawn right of
  the name, before the count on the row that had one, and could be told from
  the row on both, the selected row included.
- `rename_folder` of `day1` to `dayA`: Green on the row under the new name.
- `clear_cache`: the three labels stayed on the rows and in `list_folders`.
- `rename_by_capture_date` of `day2` (two files of one date): the folder
  became `2019-03-06` and was Yellow in `list_folders`.

Seen on the way: Yellow's dot is an amber, the step 600 color the strip's band
and the menus' Tags also use.

Not done: the other shipped themes, Windows and macOS, the
colors Orange, Blue, Pink and Purple, and a split into several date folders
(the engine's tests cover it).

## An open folder is re-listed about every 0.5 s: reproduced

The bug `learnings.md` records as a guess happens in the running app. With
`shoots` open and nothing writing to it, `Handpic.log` had a `resync: dir=`
line about every 0.5 s in both launches (the second: 56 lines between 16:27:55
and 16:28:26, some of them after the rename and the split), each followed by a
listing and a scan that found nothing to do. The cause was not traced:
`watch.rs`'s `triggers` looks only at an event's paths, not its kind.

## The label group of the tree's right-click menu: not run

It needs a right press and the user's eye.
