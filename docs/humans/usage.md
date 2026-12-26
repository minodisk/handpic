<p align="center">English | <a href="./usage.ja.md">日本語</a></p>

# Using Handpic

The detailed behavior of Handpic. For a quick start, see [README.md](../../README.md).

## Features

Open a folder from the picker, drop a folder or any file in it onto the
window, or name it on the command line (`handpic <folder>`); without one,
Handpic reopens the folder open when it last quit, at the file you were on,
in a window placed where it was. Handpic lists the RAW files (ARW, CR3, DNG, NEF, ORF and RAF) in it and
pages through their embedded previews, rotated by each file's Orientation. With no folder open the
viewer shows a prompt in its center; click it to open the folder picker.
The settings open with `CmdOrCtrl+,` or the gear at the right end of the
title bar, as a window of pages (`Sidecar`, `Culling`, `Keyboard Shortcuts`,
`Cache`, `Import`, `MCP`, `Appearance`, `Updates`) with a search field; `Escape` or its
`×` closes it. `q` quits.

- **Folders**: the left pane is a folder tree rooted at the home folder and
  the mounted volumes (`/Volumes/*` on macOS, the drive letters on Windows,
  `/mnt/*`, `/media/*/*` and `/run/media/*/*` on Linux; the list of these
  root volumes is read again each time the window gains focus, so one
  mounted after launch appears once you switch back to Handpic). A folder's
  arrow lists its subfolders (but for one already at the top level, so home
  is not repeated under the volume it lives on), and an expanded folder
  follows the disk: a subfolder created, deleted or renamed under it, by
  the file manager, another app or Handpic itself, appears or goes within
  about a second (a folder the app cannot watch, a network share say, is
  re-listed only when it is expanded again). On
  Windows, while a folder is expanded, the file manager cannot rename the
  folders that hold it or move them to the Recycle Bin (the folder itself
  and those under it stay free); collapse it first. An expanded
  folder shows how many RAW files it holds itself, or, for a folder with no
  RAW file, how many JPEGs (see **JPEG-only folders**). Clicking a folder's name
  opens it. The `open` key, the empty-state hint and a drop still open
  anything the tree does not reach. The open folder
  is highlighted, and the tree expands down to it whenever a folder opens,
  however it was opened; one on a volume the tree does not list (a network
  share, say) adds that volume to the top level for the session.
  A click in the tree also gives it the keyboard, with a cursor on the open
  folder: `ArrowUp` / `ArrowDown` / `Home` / `End` move the cursor without
  opening anything, `Space` expands or collapses the cursor's folder,
  `Enter` opens it as a click does, and typing the start of a name jumps to
  the folder it matches (see the fixed keys under [Keys](#keys)).
  `ArrowLeft` / `ArrowRight` are not tree keys: they page the strip as
  usual. While the tree has the keyboard the other culling keys are off:
  only the `open` key, the strip's previous / next, the pane toggles
  (`Alt+Cmd+Arrow` / `Ctrl+Alt+Arrow` and `Tab` by default) and
  `CmdOrCtrl+,` (the settings) still run,
  until `Escape`, a click elsewhere or hiding the left pane hands the keys
  back.
  Right-clicking a folder opens a menu whose first item shows the folder
  selected in its parent in the OS file manager: `Reveal in Finder` on
  macOS, `Reveal in File Explorer` on Windows, `Open Containing Folder` on
  Linux. Below it, `Copy Path` puts the folder's absolute path, unquoted,
  on the clipboard and `Copy Folder Name` its name as the tree shows it;
  a refused clipboard write shows its error in the status line. Then
  `Refresh` lists the folder's subfolders and RAW count again, expanded or
  not, keeping the folders open under it, and retries the tree's folder
  watches; it is for a folder whose watch could not be set (a network share,
  a refused permission), which otherwise does not follow the disk, and a
  folder that can no longer be listed shows its error. On the open folder
  itself (not a folder above or below it), `Refresh` also lists its files
  again (see **Folder changes**). Then the color labels, `Red` to `Purple`
  and `No label`, set or clear the folder's own (see **Folder color
  labels**). Then
  `Rename…` (not offered on home or a volume at the top level) turns the
  folder's name into a text box, its name selected; a slow second click on
  the open folder's name (a click, then another about half a second later,
  not a double-click) does the same, and that click does not reopen the
  folder. `Enter` renames, `Escape` cancels, and a click anywhere else
  renames too; an empty or unchanged name just ends the edit, and while
  the edit is live every key goes to the text box. A rename confirmed
  while a scan runs stops the scan and happens as soon as it has stopped,
  the scan then picking up the remaining files. In that short wait the
  status line says so and the row shows the new name, muted and italic,
  after a clock icon ("Renames when the scan finishes"), and still opens
  the folder at its old path. Renaming it again edits the waiting
  name: a different name replaces it, the original name cancels the
  rename, and `Escape` or the unchanged name keeps it. Opening another
  folder, or another operation pressed during the scan, drops the waiting
  rename, the name going back and the status line saying
  `Rename… was canceled`, as it does when you cancel it yourself. A name
  that is invalid, already taken or refused by the OS shows its error in
  the status line with the folder left as it was. The folder index, ratings, flags, labels and the remembered file
  follow the folder, so nothing is re-extracted; the tree keeps its
  expansion; and when the open folder is the renamed one or under it, it
  reopens under its new path at the file it was on (a reopen, so the undo
  history and the selection start over). Then `Rename by Capture Date…`
  (not offered on home or a volume at the top level either) renames the
  folder after its photos' capture date, or splits it into one sibling
  folder per date when they span several (see **Rename by Capture
  Date…**). Then `Expand All` expands the
  folder and every folder below it, listing each in turn (a folder that
  fails to list shows its error and the rest still expand; a symlinked or
  junctioned folder is not descended into, since it can loop back on an
  ancestor), and
  `Collapse All` collapses every folder below it, leaving the folder itself
  open or closed as it was; neither is offered on home or a volume at the
  top level. Then `Rewrite Sidecars from Index…` writes
  the judgments Handpic holds for that folder back into its sidecars, and
  `Delete Sidecars…` moves its sidecars to the Trash (see
  **Rewrite Sidecars from Index… and Delete Sidecars…**). Then
  `Sequence JPEG Timestamps…` previews and sequences the capture times of
  the JPEGs in that folder (see
  **Sequence JPEG Timestamps…**). Last, `Import…`, offered on every folder,
  copies the photos under it into date folders (see **Import…**). The right-click neither opens the folder nor gives the tree the
  keyboard (or takes it away); `Escape` or a click elsewhere closes the menu.
- **Folder color labels**: give a folder a color label to tell shoots apart
  at a glance (to cull, done, delivered, or whatever the colors mean to you).
  Right-click it in the folder tree, home and the volumes included, and choose
  `Red`, `Orange`, `Yellow`, `Green`, `Blue`, `Pink` or `Purple`; the folder's
  current one is checked, and `No label` clears it. The row then shows a dot
  in that color to the right of the name. A folder's label is separate from
  its photos' labels, is not written to any sidecar, and is not a step of the
  undo history. It survives a restart and a **Clear Cache**. It follows the
  folder, and the labels of the folders below it follow too, through
  `Rename…` and `Rename by Capture Date…`; when that splits the folder, each
  date folder gets its label. A folder renamed or moved outside Handpic loses
  its label.
- **Filmstrip**: thumbnails run along the bottom, under the viewer and the
  folder tree, follow paging and show the file you click. The mouse wheel
  scrolls it sideways, as does its scrollbar along the bottom. Its header row
  holds the `Sort ▾` and `Filter ▾` menus at its right end; dragging the
  header's top edge sets the strip's height, remembered across launches. The
  status row along the window's bottom shows the position, `n / N`, followed
  while a filter is on by how many files the folder lists in parentheses and,
  while more than one file is selected, by `· K selected`. At the row's
  right end, one indicator per kind of running work (the scan, a Move to
  Trash or Delete Permanently or its undo, a folder operation, the update's
  download) shows its icon beside a circle that fills with its progress,
  dimmed and spinning while it waits for the scan or its size is not known;
  hovering one says what it is doing. A red warning sign joins them while a
  failure is kept. A click on any of them opens the task list above them:
  everything running with a bar and its count (`waiting` while it is held
  for the scan), `Cancel` on a `Sequence JPEG Timestamps…` or import run, the operation that
  just ended for a few seconds, and the failures, each with a close button
  that dismisses it, and `Clear All`. `Escape` or a click elsewhere closes
  the list. A one-off message, such as how many files a Move to Trash moved
  or its undo restored, a folder operation's or an import's result, or why
  an operation was refused (what this guide says the status line shows),
  appears for a few seconds as a notification at the window's top right,
  the next one replacing it.
  Hovering a cell's name band shows its color label's name, and hovering a
  cell whose file failed to scan shows the error. While a folder is scanned (`scanning N / M`, then
  `analyzing N / M`, then, on a folder with frames of more than one face,
  `checking faces N / M`), the scan takes the shown file and the strip's visible
  cells first, following paging and scrolling, so their thumbnails, then
  their focus marks, arrive before the rest. The third pass runs only on the
  frames where the second counted at least two confident faces of about the
  judged face's size, the judged face and one more (the number is a
  setting, see **Group photos**), and
  checks the eyes of every face of those frames; a
  folder without such a frame has no third pass. All passes
  run below normal OS priority, the second and the third lower still, so the
  viewer and the rest of the machine come first when they compete for the CPU.
  Several files can be selected: `Cmd+click` (`Ctrl+click` on Windows and
  Linux) adds or removes one file without changing the file shown (the shown
  file itself always stays selected), `Shift+click` selects every file from the
  last clicked one (the anchor) to the clicked one and shows the clicked file,
  and `Shift+ArrowLeft` / `Shift+ArrowRight` grow or shrink that range one file at
  a time. `CmdOrCtrl+A` or the right-click menu's
  `Select All` selects every file the strip shows (the filter's result); the
  shown file stays shown and becomes the anchor. A plain click, or any key that moves to another file (arrows, burst
  jumps), collapses the selection to the new file. A right-click on a cell outside
  the selection collapses it to that cell; one inside keeps it, so the context
  menu items act on the whole selection. Files the filter hides leave the
  selection.
  Below `Select All` in the right-click menu come the reveal item, which
  shows the right-clicked file selected in the OS file manager
  (`Reveal in Finder` on macOS, `Reveal in File Explorer` on Windows,
  `Open Containing Folder` on Linux), then `Copy Path` and
  `Copy File Name` (the name with its extension), which copy the
  right-clicked file's full path or name, or, on a selection, every selected
  file's, one per line. All three are offered in a view-only JPEG folder too.
  Then come the judgments (not offered in a view-only JPEG folder): the
  flags (`Pick`, `Unflag`, `Reject`), the stars (five down to none) and the
  color labels (the seven colors and `No label`), each with its key and
  checked when the shown file has it; choosing one does what its key does,
  on the whole selection. The menu ends with `Move to Trash…` (`Move N Files to Trash…` when
  the right-clicked file is in a selection of N), offered in a view-only
  JPEG folder too, which moves the right-clicked file, or the whole
  selection, to the Trash (see **Move to Trash…**), and `Delete Permanently…`
  (`Delete N Files Permanently…`), offered there too, which deletes them
  instead (see **Delete Permanently…**).
  Dragging a cell out of the window hands its files to the app you drop
  them on: a file manager window copies them there, and a browser's upload
  page (Google Photos, for one) uploads them. A selected cell carries the
  whole selection, in strip order; an unselected cell carries its file
  alone. A plain press on a selected cell keeps the selection until the
  release, so `Select All` then a drag carries every file the strip shows,
  while a plain click still collapses the selection to that cell. Only the
  photo files go, the RAW files (the JPEGs in a view-only JPEG folder),
  never their `.xmp` or `.dop` sidecars. On macOS and Windows the drag
  offers only a copy, so the photos stay where they are; on Wayland it also
  offers a move, which a file manager can take (with its move modifier, for
  one). A Linux session under X11 has no drag-out; there the drag does
  nothing.
- **Panels**: `Alt+Cmd+ArrowLeft` on macOS (`Ctrl+Alt+ArrowLeft` on
  Windows and Linux) hides and shows the left pane (the folder tree),
  `…ArrowRight` the right pane (the metadata), `…ArrowDown` the filmstrip,
  and `Tab` both side panes at once (hiding both when either is shown, as
  Lightroom does), so the viewer can take the whole height a landscape frame
  needs. The filmstrip's header bar goes with it, so the filter and sort
  menus are hidden while the strip is. Which panels
  are hidden is remembered across restarts. Dragging the edge between a side
  pane and the viewer sets that pane's width (220 px by default), also
  remembered; while the window is too narrow for both panes and the viewer,
  the panes are drawn narrower.
- **Focus mark**: `f` draws a crosshair at the camera's recorded focus point,
  inside a rectangle of the AF frame the camera used on Sony bodies that
  record it (hidden by default). A body that records only the point, such as
  the SIGMA BF, shows the crosshair alone; cameras that record none, such as
  the M11-P, and manual-focus shots show no mark (see
  [What the camera records](./cameras.md)). The mark's color says how the
  judged face came out: the face nearest the AF point, or, on a frame with no
  AF point or in manual focus, the largest face Handpic finds anywhere on the
  preview, so such a frame can be bright green or gray although it shows no crosshair
  (the strip's icon, the meta pane and the filter carry its state; a group
  photo without an AF point is judged on that one face). Bright green marks a good photo, a
  frame that is likely not a miss: the AF eyes in focus, the eyes open and
  the face toward the camera, all at once. The cuts: the eyes' sharpness on
  the file's full-size embedded JPEG, which shows softness the smaller
  preview hides (the meta pane's `Eye focus` row), is 0.162 or more;
  the eyes' openness (the meta
  pane's `Eyes` row) is 41 or more; the head is turned no more than 35° left
  or right; and it is tilted no more than 45° up or down (the roll is not
  looked at). A frame whose face mesh sits off the face (as on a face
  rotated far in-plane, such as a baby lying down) or whose face the frame's
  edge cuts is never good. A file with no JPEG larger than the preview (RAF,
  ORF, an HDR PQ CR3, and the Sony bodies whose largest embedded JPEG is the
  preview: the α9 II, α7R IV, α7R IVA, α7C, α6400, α6600 and ZV-E10) has no
  full-size sharpness and is never bright green or gray: measured on the
  preview, the sharpness reads about half the full-size value and would turn
  most such frames gray. The sharpness is taken on a square crop around each
  eye, and the sharper of the two eyes counts. Both thresholds come from one
  body (ILCE-7M5). The good one was checked on three folders and on a
  separate hand-labeled set, where the author judged 5 of the 145 good frames
  sharp under it (a few sharp frames can leave good), and at high ISO it
  misses soft frames. It is selective by design, so most frames get no
  bright green: on 281 frames the author rated for whether the focus plane is
  on the eyes (3 stars on the eyes, 1 star visibly off, 2 between), 29 of the
  154 3-star frames are under the sharpness cut alone. Bright green means
  good only. Gray means a face was judged and its eyes are clearly soft at
  full size: their sharpness there is under 0.110, the value under which 3
  of those 154 3-star frames fall, and 13 of the 88 1-star ones, so gray
  catches clearly soft frames, not every miss. On those 281 frames the
  full-size sharpness told the 3-star frames from the rest better than the
  preview-based in-focus probability it replaced (AUC 0.69 against 0.62;
  0.74 against 0.64 on 58 frames of a folder rated afterwards). White is
  everything else: a judged face at 0.110 or more that misses a good cut
  (under 0.162, or the eyes, the pose, the mesh or the frame's edge), a file
  with no full-size sharpness, no face found (near the AF point when there
  is one, anywhere on the preview when there is none), or not computed yet. A frame with no face found stays white rather
  than being judged on the sharpness score: on the author's 4361 face-free
  frames the score barely told picks from the rest (AUC 0.58). A frame with no face found or with a face
  under about 60 pixels on the embedded preview is never good,
  and neither is a strongly turned face, even when the turn was intended.
  The camera's face tracking no longer colors the mark: a Sony eye-AF frame
  is judged by the faces Handpic detects like any other. The state is computed
  in a second pass that starts right after the thumbnails and metadata of the
  folder are in, so the marks turn from white to their color, the files on
  screen first, while the status shows `analyzing N / M`. The strip marks
  each bright green or gray frame with an icon in the mark's color at the cell's
  bottom-left, above the file name, filling in as the pass runs: a smiling
  face (Lucide's `scan-face`) on a good frame and the same face with its mouth
  turned down on a gray one, both ISC license,
  text in `crates/app/LICENSE-lucide`; white frames get none. A frame whose
  judged face (nearest the AF point, else the largest confident face of the
  whole preview) the pass stored with closed eyes (the `Closed` of the meta
  pane's `Eyes` row and of the filter's `Eyes` section) also gets an amber
  Lucide `eye-off` right of that icon's place, which stays put whether or
  not the face icon is drawn. On a frame whose `Similar faces` count
  reached the `Faces in a group photo` number (see **Group photos**; by
  default any frame with a second face of about the judged face's size),
  the same mark also shows once the third pass (`checking faces`) has found
  closed eyes on any face of the frame, filling in as that pass runs and
  following the number when you change it. On a frame under the number it
  judges the one face only: a blinking bystander gets no mark. Either way a
  face under about 60 pixels on the embedded preview is not judged, and on
  a frame the third pass checks neither is a face the detector scores under 0.6 (0.8 on a frame
  with an AF point) or one past the eight largest, so a frame without the mark is not proof that nobody
  blinked. A profile or a downcast look can
  read as closed, as the `Eyes` row can. It is a
  cue, not a verdict: AF on a person in the
  background gives a sharp face and a false good, and the back of a
  head or an upturned face finds no face and stays white. The mark also
  draws the faces Handpic detects near the AF point (anywhere on the preview
  when there is no AF point) as a cyan box with a cyan dot on each eye, the
  nose tip and the mouth corners, and a label beside the box with the
  detection score, the box size and the distance between the eyes, both in
  preview pixels (`0.93  212×254  eyes 61`). They
  appear a moment after `f`, because the detection runs when the frame is
  shown and is kept until the folder is listed again. The 1:1 view draws no
  faces. The eyes of the judged face are also judged again when the frame is
  shown, and that face gets the outline of the face parts the judgment looked
  at (face oval, eyes, brows, nose, lips) and, when the eyes are judged open,
  the irises as rings with a dot at each center, drawn as thin magenta lines
  a moment after the boxes. Whether they are open, and how open, as the scan
  stored it shows in the meta pane's `Eyes` row (see **Meta pane**).
- **1:1 focus check**: `z` shows the full-resolution image at one pixel per
  screen pixel, centered on the focus point (or the frame center without one).
  Paging while zoomed stays zoomed and moves to the next file's focus point.
  There is no panning or free zoom.
- **Grayscale preview**: holding `g` shows the viewed image in grayscale to
  judge composition; releasing it restores color. It is momentary and
  display-only: nothing is written or remembered.
- **Focus peaking**: `e` lights the strong edges of the viewed image in red,
  in the fitted view and in the 1:1 focus check, so the in-focus plane stands
  out; pressing it again removes them. The edges are measured at the size the
  image is drawn, a moment after it appears. It is off at launch and not
  remembered. Holding `g` keeps the red.
- **Focus mask**: `m` tints the sharp areas of the viewed image in
  semi-transparent green, in the fitted view and in the 1:1 focus check, so
  the extent of the in-focus range reads as an area rather than as thin edge
  lines; pressing it again removes it. Like peaking, it is measured at the
  size the image is drawn, a moment after it appears, so the fitted view's
  mask comes from the preview, not the full-size image, and a slightly soft
  area can still be tinted there; the 1:1 focus check's mask is the precise
  one. It is off at launch, not remembered and independent of `e`: with both
  on, peaking's red is drawn over the mask. Holding `g` keeps the mask green.
- **Performance graph**: `d` shows a graph along the bottom of the viewer
  with the last 60 seconds of five series: a red bar per file switch, its
  height the time from the key or click to the preview being drawn (on a ms
  scale at the right of the legend, at least 500 ms tall), stacked from the
  bottom in shades of red by stage: `wait`, `read`, `decode`, `orient`,
  `hop`, `frameWait`, `paint` and `present` (a preview already read ahead
  has no `read`, `decode` or `orient`: the
  files on both sides of the current one, the next in the paging direction
  first, are read and decoded ahead while no scan runs, so turning to one
  draws at once); Handpic's own CPU
  usage (the thick solid blue line) and the whole system's (the thin dashed
  blue line), both 0–100 % of all cores; Handpic's own reads (the thick solid
  green line, on an MB/s scale at the right of the legend, at least 10 MB/s
  tall); and how busy the busiest of the system's disks is (the thin dashed green
  line, 0–100 % of the time). When the bars grow, look at the lines: Handpic's CPU
  line high means Handpic itself is busy (a running scan, including its
  analysis pass, counts as Handpic's CPU); the system CPU line pegged while
  Handpic's stays low means another process is taking the CPU; both CPU lines
  low while the disk lines rise means the preview is waiting on the disk,
  often behind a scan reading RAW files. On Windows Handpic's read line counts
  every read Handpic makes, not only from disk, so it never sits quite at
  zero. The disk busy line is absent on macOS. Everything is sampled only
  while the graph is shown, so it starts empty each time; `d` again hides it,
  and the overlay is off at every launch.
- **Judgments**: stars, a pick / reject flag and a color label, shown on
  the strip cell (the label tints the file-name band along the cell's bottom
  edge) and written to a sidecar; see
  [Ratings and sidecars](#ratings-and-sidecars).
  With several files selected, a judgment sets the same value, decided from
  the shown file, on every selected file; fields the judgment does not touch
  keep each file's own value (a star key leaves each label as it was, and a
  pick replaces a reject on every selected file but leaves each file's stars
  as they were). Hidden files
  are never judged.
- **Meta pane**: grouped by where each value comes from, in three groups.
  **EXIF** lists what the camera wrote in the standard tags (aperture,
  shutter, ISO, focal length, exposure, camera, lens and capture time).
  **Maker note** lists what it wrote in its vendor MakerNote: on Sony, the
  shutter type, the focus mode, the AF area (ILCE, NEX and ZV bodies only;
  not the FX cinema bodies, the compacts, or the A-mount bodies), the AF tracking, such as `Face
  tracking` or `Lock On AF`, the
  drive (the release mode, with the frame number within a burst, as in
  `Continuous, frame 2`), the stabilization, the exposure mode, the metering,
  the creative style (on current bodies the Creative Look, which may show as
  a two-letter code such as `ST`), the DRO and the RAW type; on Leica, the
  focus distance. The focus mode and AF tracking are left out on the older
  RX and HX compacts, where ExifTool reads them as not applying. The Sony
  MakerNote does not record the recognized subject type (human, animal, bird
  or vehicle) or whether the AF sat on an eye or a face, so Handpic does not
  show them, and enciphered values (shutter count, picture profile) are not
  read. After `AF tracking` come Handpic's reading of the AF point
  (`AF point`, in sensor pixels, as in `3120, 2080 of 8640 × 5760`) and,
  when the camera recorded one, the AF frame's size (`AF frame`). When a lens reports no f-number (the M11-P with an M-mount
  lens), the aperture is the camera's estimate, marked `(est.)`. **Analysis**
  holds what the scan computed itself: `Eye focus`, the sharpness of
  the eyes of the judged face (nearest the AF point; without an AF point or
  in manual focus, the largest face Handpic is confident of) on the file's
  full-size embedded JPEG, as in `Sharp · 0.214` or `Soft · 0.143`; `Soft`
  is the verdict that takes a frame out of good, and the `Face focus` state
  is decided from it. It comes from the scan's second pass, so it appears a
  little after the file's thumbnail on a folder's first scan, and it is left
  out when nothing was measured (for example a file with no JPEG larger than
  the preview).
  `Eyes` says whether the eyes of the face nearest the AF point (without an
  AF point, the largest face Handpic is confident of) are open or closed and
  how open they are, from 0 to 100, as in `Open · 82` or `Closed · 0`. The
  openness is read from the eye aspect ratio (the eyelid gap over the eye's
  width) of the more closed eye: 0 at the ratio Handpic counts as closed and
  below, 100 at a wide-open eye (the 90th percentile of the author's faces)
  and above, linear between. It says how open the eyes are, not how sure the
  judgment is; an eye just past the closed point shows `Open · 0`. It is
  stored by the scan's second pass, along with the rows below, so a file the
  pass has not reached shows none yet. It comes from the eyelid
  points of the bundled
  [MediaPipe Face Landmarker](https://ai.google.dev/edge/mediapipe/solutions/vision/face_landmarker)
  face mesh (Apache-2.0, text and provenance in
  `crates/core/models/LICENSE-mediapipe`, run locally with no network
  access). It is left out when
  there is no face, when the face is under about 60 pixels on the embedded
  preview (too small to judge), for a side face whose face mesh the model
  itself doubts (the detector's two eye points close together and the mesh's
  face presence low: such a mesh is usually fitted off the face, so its eye
  rows, pose, mesh eye offset, edge gap and `Eye focus` are all left out),
  when the mesh's face presence is very low on any face (the eye rows and the
  pose are left out, the rest kept), and for JPEG files. A downcast eye shows no
  iris either, so it counts as closed like a blink. `Eyes closed` is the
  probability that the eyes are closed, and `Eye aspect ratio` the ratio the
  openness is read from. `Yaw`, `Pitch` and `Roll`
  are the head pose of that same face in whole degrees: yaw is positive when the
  face turns toward the image's right, pitch when it tilts up, and roll when
  the head tilts clockwise on screen. They come from the same face mesh, fitted
  onto a canonical face the way MediaPipe's face geometry does it (Apache-2.0,
  provenance in `crates/core/models/LICENSE-mediapipe`), and are left out
  whenever `Eyes` is, and also when the fit fails. Read them as a rough
  direction: on hand-labeled local faces the sign was right on about 94% of
  them for yaw and pitch, but a 15-25° turn still looks frontal to the eye,
  and far profiles (past about 70°, a yaw can read past 90°) and sports
  sunglasses are rough. `Mesh eye offset` and `Edge gap` are the values
  behind two of the good photo's cuts: how far the face mesh's eyes sit from
  the eye points the face detector found, and how close the face and its
  eyes come to the frame's edge. `Sharpness` is the preview's sharpness score (see
  **Sharpness score**). `Similar faces` is the second pass's count of
  confident faces whose size is within half to twice the judged face's, that
  face included, shown on every frame that has one so you can choose the
  `Faces in a group photo` number (see **Group photos**). On a frame whose
  count reached that number, the third pass's counts follow: `Faces judged`
  (the judged face and the other faces of 60 pixels or more with a detection
  score of 0.6 or more, 0.8 on a frame with an AF point, where lower scores
  were as often a jersey number or a hand as a face, at most eight, whose
  face mesh fits), `Faces with
  closed eyes` and `Faces with soft eyes` (eyes under 0.110 on the full-size
  JPEG; left out for a file with no JPEG larger than the preview). Each is
  left out until the pass reaches the frame, and all three are on a frame
  under the number.
- **Filter menu**: narrows the strip by pick flag, stars, color label,
  orientation (`Portrait` / `Landscape`), the focus mark's state (the
  `Face focus` section, each item with the strip's icon of its state: `Good`
  for a good photo, the bright green mark and face icon, a full-size eye
  sharpness of 0.162 or more among its cuts; `Neutral` for white, everything
  else: a judged face at 0.110 or more that misses a good cut, a file with no
  JPEG larger than the preview, no face found, a JPEG, and files the second
  pass has not reached; and `Low` for gray, a judged face whose full-size eye
  sharpness is under 0.110, a frame with no AF point included; each file falls under exactly one of them,
  checking several shows the files in any of them, and the strip refills as
  the pass runs), the stored eye state of the judged face (the
  `Eyes` section: `Open`, `Closed`, or `Unknown` for a file with no stored
  state, such as one with no face found, with a face under about 60 pixels,
  with a side face whose face mesh is not believed or a face mesh of very low
  face presence, or not reached by the second pass yet; and `Anyone closed`
  and `Anyone soft`, the frames where the third pass counted at least one face
  with closed eyes, or with soft eyes, among all the faces it judged, which a
  frame under the group number (by default one with no second face of about
  the judged face's size) never is, nor one the third pass has not
  reached yet; checked with `Open`, `Closed` or `Unknown`, a frame matching
  any of them shows), whether the file was exported
  (the `Output` section, described below),
  camera, lens, aperture, shutter speed, ISO and focal length (grouped into
  ranges such as `24–35 mm`). The color
  label group lists the seven colors and `No label`; a label outside those
  seven colors matches no color item (nor `No label`). The orientation is
  decided by the file's EXIF Orientation — a quarter turn is portrait, so a
  frame the camera did not tag as rotated counts as landscape.
  The `Output` section has `Output` and `No output`, so that the RAW files
  you never exported can be narrowed down and moved to the Trash with
  `Select All` and `Move to Trash…`. It shows while the open folder has an
  `Output` or `Output-sequenced` subfolder directly inside it, in any case:
  the folders PhotoLab exports to by default and **Sequence JPEG
  Timestamps…** writes. A file counts as exported when the stem (the name
  without its extension, compared case-insensitively) of a file directly in
  either folder equals the file's own stem, adds `_<n>` or `-<n>` to it (a
  PhotoLab virtual copy, such as `DSC0001_1.jpg` for `DSC0001.ARW`), or
  starts with its stem plus `-DxO` (a DeepPRIME DNG: `L1002140-DxO_DeepPRIME
  3.jpg` counts for that DNG and for the original `L1002140.DNG`). An
  empty export folder still shows the section, with every file as
  `No output`. With no export folder the section is hidden, and with one
  that cannot be read it is hidden too and the status line says why; the
  section's checks clear then, so a file is never shown as `No output`
  without its folder having been read. The folder watcher does not watch the
  export folders: an export made while the folder is open shows up when the
  folder is listed again, on the tree's `Refresh` of the open folder, after
  a change in the folder itself or when the folder is reopened.
  The EXIF groups list only values present in the folder. Checks within a group
  are OR-ed, groups are AND-ed, and `Reset` clears them all. A judgment that drops
  the current file out of the filter hides it at once and moves to the next
  passing file after it, else the last one before it, else the empty view.
  The flag, star, label, orientation, `Face focus` and `Eyes` checks are
  remembered across restarts and apply to every folder; the EXIF checks are
  not, and clear whenever a folder opens. The `Output` checks last until the
  app quits or the section is hidden. `Reset` clears the remembered filter
  too.
- **Sort menu**: orders the strip by capture time, file name or rating;
  paging and `n / N` follow the chosen order. Capture time breaks ties by
  sub-second then file name, and files without a capture time come last.
  Rating puts higher stars first, then unrated files, then rejects, with file
  name breaking ties.
  The order settles while a folder is scanned for the first time, and the
  choice is remembered across launches.
- **Open Folder**: the `open` key (`CmdOrCtrl+O` by default) opens the
  folder picker, as a click on the empty-state hint does.
- **Folder changes**: the open folder keeps up with the disk on its own: a file
  copied in or deleted outside Handpic shows up in the strip about a second
  later. On volumes that send no change notifications, such as network shares,
  right-click the open folder in the tree and choose `Refresh` to do the
  same. Only what changed is read again; the stars,
  flags and color labels already given, the current file and the strip's
  position all stay as they were.
- **Move to Trash…**: right-click a file in the filmstrip and choose
  `Move to Trash…` to move it to the OS Trash, or, when it is part of a
  multi-selection, `Move N Files to Trash…` to move every selected file.
  Since `Select All` selects exactly what the filter shows, filtering to the
  rejects, pressing `CmdOrCtrl+A` and choosing it moves the folder's
  rejects. Each RAW goes with the sidecars sitting next to it — both `.xmp`
  and `.ARW.dop` when both are there, no matter which format is currently
  selected; in a view-only JPEG folder each JPEG goes alone. A `.xmp` that
  another RAW of the same name (`FOO.ARW` and `FOO.DNG` sharing `FOO.xmp`)
  still uses stays in the folder: it goes only when every RAW sharing it
  goes in the same move, and the undo of a move that left it brings back
  only the RAW and its `.ARW.dop`. It asks first
  with the count alone ("Move 3 files to the Trash?"): `Move to Trash` moves
  them, `Cancel` or `Escape` leaves everything untouched. While they go,
  the status line counts them (`moving to Trash 12 / 300`; on Windows it
  moves up to 100 at a time, so the count goes in steps), the line stays
  if a folder is opened meanwhile, and the menu item is greyed out until the
  move ends. Once they went, the strip shows the neighbour of the shown file, the gone files leave the
  selection, and the status line says how many went ("Moved 3 files to the
  Trash", with how many failed); whatever could not be moved is listed as
  an error and stays in the folder. Nothing is deleted: the file and its
  sidecars all go to the Trash, so restoring them brings back the stars,
  the flag and the color label. Confirmed while a scan runs, it stops the
  scan, the status line saying it waits for it, moves the files as soon as
  the scan has stopped, and then scans the files left; opening another
  folder meanwhile drops it. One press of the `undo` key
  (`CmdOrCtrl+Z`) takes the whole move back, whichever folder is open (none
  at all included): every file and sidecar it moved goes back where it came
  from, the status line says how many came back ("Restored 3 files from the
  Trash", with how many failed, a file and its sidecars counting as one),
  and when the open folder is the one it
  moved from, the strip shows the files again with their judgments.
  Nothing is overwritten: a file with the same name back at the original
  location, a Trash emptied since, or a file already put back by hand is
  listed as an error and left as it is, and the sidecars of a file that
  could not come back stay in the Trash too. The move stays undoable after
  another folder opens; like the move, the undo waits for a running scan.
  The `redo` key (`CmdOrCtrl+Shift+Z`) then moves the files that came back,
  with their sidecars, to the Trash again without the dialog (a file that
  could not come back is not touched, and one gone from its place since is
  listed as an error), and that move is undoable in turn.
- **Delete Permanently…**: the item below `Move to Trash…` in the strip's
  right-click menu (`Delete N Files Permanently…` for a selection of N) deletes
  the same files, each RAW with the sidecars next to it and a JPEG alone (a
  `.xmp` shared with a RAW that stays is kept, as for a move),
  without going through the Trash, so the disk space comes back at once. It
  cannot be undone: nothing goes to the Trash and the undo history has no step for
  it. The dialog says so and opens on `Cancel`, and neither `Enter` nor `Space`
  confirms, so only a mouse click on `Delete Permanently` goes ahead; `Cancel`
  or `Escape` leaves everything untouched. The status line counts the files
  (`deleting 12 / 300`) and then says how many went ("Deleted 3 files", with
  how many failed); a file that could not be deleted is listed as an error and
  stays in the folder with its sidecars. A read-only file is deleted like any
  other. On macOS a locked file (Finder's `Locked` box) is listed as an error
  and stays until you unlock it; Handpic does not unlock it. A camera's
  protect flag on a memory card can show up on macOS as such a lock. Like a
  move, it stops a running scan, runs as soon as the scan has stopped and then
  scans the files left; opening another folder meanwhile drops it. The two are
  refused while either runs.
- **Import…**: right-click a folder in the folder tree and choose `Import…`
  to copy the photos under it, at any depth, into one folder per capture date
  under a destination root, skipping what is already there. It is offered on
  every folder, a volume at the top level included, since that is what a
  memory card is: `E:\DCIM\10061024\` lands in `D:\Photos\2026\2026-10-24\`
  with no file manager copy and no rename by hand. The date is the
  `DateTimeOriginal` the camera wrote, its local date with no time-zone
  handling, so a shoot across midnight goes to two folders. The source is only
  read: nothing on the card is changed or deleted.
  - **Settings**: the `Import` page of the settings
    holds two values, both
    remembered across launches. `Destination root` is the folder imports go
    under, set with `Choose…`; until it is set, the dialog says so and `Run`
    is disabled. `Folder pattern` is the path under the root, in chrono's
    strftime syntax, `%Y/%F` by default: `%Y` the year (`2026`), `%y` its two
    digits (`26`), `%m` the month (`10`), `%d` the day (`24`), `%b` / `%B` the
    month's short / full name (`Oct` / `October`), `%a` / `%A` the weekday's
    short / full name (`Sat` / `Saturday`), `%j` the day of the year (`297`),
    `%F` the same as `%Y-%m-%d` (`2026-10-24`), and `/` separates folders.
    Other text is kept as it is. The page lists these and offers `%Y/%F`, `%F`,
    `%Y/%m/%d` and `%Y/%m` as examples to click; when a pattern puts several
    dates in one folder, as `%Y/%m` does, they share it.
  - **Valid patterns**: the pattern is date-only. A time, zone or timestamp
    specifier (`%H`, `%M`, `%S`, `%z`, `%s` and the like) is refused, and so
    is an unknown specifier, a lone `%` and any folder name Windows or macOS
    could not hold: empty, `.`, `..`, with one of `< > : " | ? * \` or a
    control character, or ending in a space or a dot. The line under the input
    shows where today's photos would go, or the reason in red, in which case
    the stored pattern stays. Reserved names such as `CON` are not checked;
    one fails when the folder is created, with the OS's error.
  - **What is copied**: the RAW files Handpic supports and the JPEGs in the
    folder and every folder below it, hidden folders left out, and each RAW's
    existing `.xmp` and `.dop` sidecars. Videos and everything else stay
    behind. A JPEG next to a RAW is copied as a file of its own; the strip
    of the date folder then shows the RAW only, as in any folder of RAW and
    JPEG files. A file without a readable capture date is undated: the dialog
    lists it and it is not copied.
  - **Preview**: the status line shows `reading <folder>…` while every file's
    head is read, then a dialog shows the source, the total and one row per
    destination folder, in date order, with the files and bytes to copy and
    the number skipped, followed by the colliding and the undated names in
    lists of their own. The counts include the sidecars. `Run` is enabled
    when at least one file is to be copied, whatever the lists hold; else a
    note says why there is nothing to do. `Cancel` or `Escape` closes the
    dialog with nothing changed.
  - **Existing folders**: a date folder that already exists gets only what is
    missing. A file with the same name and the same size there counts as
    imported and is skipped, so a second import of the same card copies
    nothing. A file with the same name and another size is a collision: it is
    listed and skipped, and the file there is never overwritten. So is the
    second of two files with one name bound for one folder, as when the
    camera's numbering wraps across `100MSDCF` and `101MSDCF`. Only name and size are
    compared, with no hash, so a file edited in place to the same length
    counts as imported. A sidecar follows its RAW: next to a colliding RAW it
    collides too, and next to a skipped RAW it is copied when missing and left
    alone otherwise, whatever its size, since Handpic has likely rewritten it.
    The check is repeated just before each file is written: a file that
    appeared since the preview is skipped at the planned size, else that file
    fails, and either way what is there stays.
  - **Partial files**: each file is written to `<name>.handpic-tmp` in its date
    folder, flushed, given the source's modified time and only then renamed to
    its name, so neither the strip nor a scan ever sees a partial file.
  - **Cull while importing**: `Run` creates the date folders and opens the
    first one to receive files, the earliest, at once, even when another
    folder was open, whose scan stops; the folder tree reveals it. It starts
    with whatever the folder already holds (empty for a new one) and fills as
    files land: the strip grows, the current file stays
    current and the judgments made so far stay. Files landing in the other
    date folders leave the strip alone.
  - **Progress and cancel**: the dialog steps aside once the run starts, and
    the status line shows `importing N / M`. Choosing `Import…` again, on any
    folder, brings the dialog back rather than starting another import. The
    dialog's `Cancel` or the task list's `Cancel` stops the run at once, dropping the file in flight (the next
    import copies it): the files copied so far stay, and the next import skips
    them. `Escape` just steps the dialog aside and
    the run goes on. At the end the status line shows
    `Imported N files (X MB)` (`X GB` from 1 GB up), or `Import canceled, N files copied`, followed
    by `, K already there` and `, J failed` when there are any. When the run
    ends while the Handpic window is not active, an OS notification titled
    `Import finished` (or `Import canceled`) shows the same summary, and a
    click on it brings the window forward; on Windows and macOS the next import's notification
    replaces it. A file that
    fails is listed as `name: reason` among the failures of the status row's
    task list (see **Filmstrip**), and the others are still copied. An import has no undo: its
    copies go like any other file, with `Move to Trash…`.
  - **While importing**: flags, ratings and color labels work, in the date
    folder as anywhere, except that a date folder holding only JPEGs is
    view-only (see **JPEG-only folders**), so they apply once it holds a RAW
    file. `Move to Trash…`, `Delete Permanently…`, Settings,
    `Rename by Capture Date…`, `Rewrite Sidecars from Index…`,
    `Delete Sidecars…` and `Sequence JPEG Timestamps…` are refused until the
    run ends. `Rename…` works on the folders the import does not use, another
    date folder included. It is refused for the folders the import copies
    into and the folders above them, and for the source folder, the folders
    above it and the folders in it, with
    `Rename… is unavailable for a folder the running import uses` on the
    status line. Until the import has created its date folders, every rename
    is refused with `Rename… is unavailable while an import runs`.
  - **Throughput**: every run writes one line to `Handpic.log` (see
    **Log file**) with the throughput, MB being 10^6 bytes:
    `import: files=120 bytes=5280000000 mb_per_s=41.2 skipped=3 failed=0 canceled=false source=E:\DCIM root=D:\Photos in 128155ms`.
    Handpic does not claim to copy faster than the file manager; see
    [Copying from a memory card](./performance.md#copying-from-a-memory-card)
    for what was measured and how to compare the two.
- **Rename by Capture Date…**: right-click a folder in the folder tree (not
  home or a volume at the top level) and choose `Rename by Capture Date…` to
  name it after the capture date of its photos, the way a card's `100MSDCF`
  is usually renamed by hand before culling. The date is the
  `DateTimeOriginal` the camera wrote, its local date as `YYYY-MM-DD` (e.g.
  `2026-10-31`) with no time-zone handling, so a shoot across midnight spans
  two dates. Only the files directly in the folder count, its RAW files or,
  in a JPEG-only folder, its JPEGs; subfolders are not searched. A file
  without a readable capture date is undated. It asks first in a dialog:
  `Run` carries it out, `Cancel` or `Escape` leaves everything untouched,
  and the buttons are disabled while the files move.
  - **One date**: the dialog asks `Rename <name> to 2026-10-31?` with the
    file count, and `Run` renames the folder exactly as `Rename…` does: the
    undated files and the subfolders come along, and the index, the
    judgments and the remembered file follow it.
  - **Several dates**: the dialog lists one row per date folder with its
    file count. `Run` creates those folders next to the original folder, in
    its parent, and moves each dated file into its date's folder, a RAW
    file with its `.xmp` and `.dop` sidecars (whichever exist) and a JPEG
    alone. A `.xmp` that RAW files of one name share (`a.ARW` and `a.NEF`
    with one `a.xmp`) ends up beside each of them: it is copied into a date
    folder while another of those RAW files stays behind, and moved with the
    last one. Its stars, flag, color label, thumbnail and metadata follow
    it, so nothing is re-extracted. The undated files stay in the original
    folder, and the dialog lists them; the subfolders stay too. A file that
    fails to move stays where it was, its error listed, and the others
    still move. When the original folder ends up empty it is removed, and
    if it was the open folder the first date folder opens instead;
    otherwise it is kept, and the status line says how many entries
    (files and subfolders) were left in it
    (`Split <name> into 2026-10-31 (120), 2026-11-01 (45); <name> kept (2 left)`).
  - **Refusals**: nothing is ever merged. When a folder or file with a
    target name already exists next to the folder, the dialog shows it in
    red and `Run` is disabled, as it is when the folder already bears its
    one date. In a split, a target named like the folder itself counts as
    taken too, so a folder `2026-10-31` holding photos of two dates is not
    split. A folder with no dated photo is refused on the status line, and
    so is the item chosen while a scan runs, with the scan message; choose
    it again once the scan ends. After a partial split, running it again on
    the kept folder is refused, since its date folders now exist.
  - **Undo**: the rename or split itself cannot be undone. A
    `Move to Trash…` made before a split still undoes, but its files go
    back to the original folder rather than their date folders, and when
    the original folder was removed the undo fails and lists them as errors,
    leaving them in the Trash.
- **Rewrite Sidecars from Index… and Delete Sidecars…**: right-click a
  folder in the folder tree to push Handpic's judgments of its files back out to their
  sidecars, or to remove the sidecars altogether, for instance after a write
  that failed, a sidecar another program overwrote, or a switch of sidecar
  format. Both act only on the sidecars of the currently selected format
  (both kinds under `Both (.xmp and .dop)`) next to the folder's RAW files, not on
  its subfolders, and both ask first in a dialog: `Cancel` or `Escape`
  leaves everything untouched, and the buttons are disabled while the run
  goes on. A JPEG-only folder is refused on the status line. Chosen while a
  scan runs, either waits for the scan, the status line saying so, and asks
  when the scan ends.
  - `Rewrite Sidecars from Index…` writes what the folder index holds, so
    the folder must have been opened in Handpic once; on one never opened
    (or one whose RAW files the index holds nothing for yet) the status
    line says `No judgments indexed for <name>`. The dialog counts the files with a judgment, those without one
    (whose existing sidecar is cleared to unrated, unflagged and unlabeled;
    none is created for them) and the RAW files skipped: those with no
    judgment on record (never judged in Handpic and with no sidecar read at
    a folder open) and those with a sidecar of the selected format larger
    than 4 MiB, which a folder open never reads and the rewrite leaves
    untouched (under `Both (.xmp and .dop)`, either kind that large skips
    the file). It asks `Rewrite the XMP sidecars of N files in
    <name>?`. An existing sidecar is patched, not regenerated: only the
    rating, the pick / reject flag and the color label (and the `.dop`'s
    two timestamps) change, so Lightroom's develop settings and PhotoLab's
    corrections are kept byte for byte; a file with a judgment and no
    sidecar gets a new one. The status line then says `Rewrote the
    sidecars of N files in <name>`, with how many were skipped and how many
    failed; a failed write is
    listed among the task list's failures and retried the next time the
    folder opens. The strip does not change, since it already shows the index.
  - `Delete Sidecars…` works on any folder, opened or not. The dialog lists
    the sidecars per kind with their size (`12 XMP sidecars (48 KB)`) and
    asks `Move N sidecars (size) of <name> to the Trash?`; `Move to Trash`
    moves them to the OS Trash and the status line says `Moved N sidecars
    to the Trash`, with how many failed (each failure is listed among the
    task list's failures under its RAW file). A sidecar whose RAW file is gone is
    left alone. Handpic forgets the judgments of those files, so when the
    folder is open the strip drops their stars, flags and color labels at
    once. When the folder holds no sidecar of the format the status line
    says so (`No XMP sidecars in <name>`). Like **Move to Trash…**,
    one press of the `undo` key puts the sidecars back (`Restored N sidecars from the
    Trash`) and, when the folder is open, the judgments come back with
    them; the `redo` key moves them to the Trash again.
- **Sequence JPEG Timestamps…**: right-click a folder in the folder tree and
  choose `Sequence JPEG Timestamps…` to make the capture times of the exported
  JPEGs in it unique at second granularity, so Google Photos, which ignores
  `SubSecTimeOriginal`, keeps a burst in shooting order. Cull in Handpic,
  export the keepers as JPEGs from your RAW developer, then right-click the
  export folder in the tree (derived from
  [lapse](https://github.com/minodisk/lapse) v0.4.0).
  - **Files**: the `.jpg` / `.jpeg` files (any case) directly in the folder;
    subfolders are not searched. A folder without any is an error, shown on
    the status line.
  - **Order**: by `DateTimeOriginal`, then `SubSecTimeOriginal` (compared as
    a fraction, so `5` is later than `12`; a missing or malformed value counts
    as 0, so it sorts first within its second), then natural file name order
    (`DSC2` before `DSC10`). A folder exported from two bodies, or a Sony
    series that rolled over from `9999` to `0001`, therefore comes out in
    shooting order.
  - **New times**: the first file keeps its time; every next one gets
    `max(its own time, the previous file's new time + 1 s)`. Only frames
    collapsed into the same second are pushed, and a later scene keeps its
    time once the pushed times have caught up.
  - **Tags**: `DateTimeOriginal` (0x9003) is rewritten, and
    `DateTimeDigitized` (0x9004) and `DateTime` (0x0132) are set to the same
    time when the file has them; no tag is ever created. The 19-byte values
    are overwritten in place, so every other byte, including the image data,
    stays identical.
  - **Preview**: a dialog lists every file in the computed order as
    `old -> new`, the changed part of a new `DateTimeOriginal` in green and
    the files whose `DateTimeOriginal` stays dimmed, then two lines: how many
    files will be written to the output folder (every file that could be
    read, e.g. `247 files will be written to Output-sequenced`) and how many
    of them get a new capture time, the green ones (e.g. `68 of them get a
    new capture time`), then the files that could not be read and the output
    folder. When
    `<folder>-sequenced/` already exists, a notice says it will be rebuilt:
    its JPEG files are replaced. `Run` writes; `Cancel` or `Escape` closes
    without touching anything.
  - **Output**: the source files are never written. Every file is written
    into `<folder>-sequenced/`, the sibling of the right-clicked folder, under its
    own name, the unchanged ones too, so the output is a complete copy; each
    file is written to a temporary file and renamed into place. Running it
    again rebuilds the output from the original times: the `.jpg` / `.jpeg`
    files directly in `<folder>-sequenced/` are deleted first (other files and
    subfolders are left alone), so it always mirrors the source after files
    were added, removed or renamed. The run is refused when the output folder
    resolves to the source folder, for instance through a link. The copies do
    not keep the source's modification time or permissions.
  - **Progress and cancel**: the status line shows `sequencing done / total`
    while it runs. `Cancel` or `Escape` stops before the next file; the output
    folder then holds only the complete files written so far, and the next
    run rebuilds it. At the end the status line shows
    `Wrote N of M files to <folder>-sequenced`, or `canceled, N of M written`
    after a cancel, followed by `, K failed` when some files failed. After a
    run that wrote files, `<folder>-sequenced` is revealed in the OS file
    manager, selected in its parent folder like the folder tree's reveal item;
    nothing is revealed after a cancel or when no file was written.
  - **Failures**: a file whose `DateTimeOriginal` cannot be read gets no new
    time and no copy; the preview lists it below the order with the reason,
    as `name: reason`, and `Run` is disabled when no file could be read. A
    file that fails during the run, because it could not be read or written,
    is listed as `name: reason` among the task list's failures once the
    dialog closes, and the other files are still written.
- **JPEG-only folders**: a folder that holds only JPEGs, such as a
  `<folder>-sequenced/` output of **Sequence JPEG Timestamps…**, opens in the
  strip view-only, so its order and capture times can be checked without
  another app.
  - **Which folders**: the `.jpg` / `.jpeg` files (any case) directly in the
    folder are listed only when it holds no RAW file at all; a folder with
    any RAW file lists the RAW files only, so a RAW+JPEG shooting folder does
    not double its strip. The folder tree's count follows the same rule: a
    JPEG-only folder shows how many JPEGs it holds.
  - **What shows**: the thumbnails, the preview (the whole JPEG, turned by
    its EXIF Orientation), `z` 1:1 and the meta pane's **EXIF**
    rows read from the JPEG's Exif. There is no **Maker note** row, no
    sharpness score, and no focus mark or face detection:
    `f` draws nothing. The filmstrip's header shows a
    `JPEG folder: view only` badge at its left end for as long as the folder
    is open.
  - **Order**: always capture time (the sort menu's capture-time order:
    sub-second, then file name, break ties), and a JPEG without Exif or a
    capture time comes last by file name. The sort menu is disabled; the
    order chosen for RAW folders is neither applied nor changed, so the next
    RAW folder opens in it.
  - **What is off**: the star, flag and color label keys, `c` (clear all),
    `Shift+x` (reject the rest of a burst) and `Undo` / `Redo` of a judgment
    do nothing (a `Move to Trash…` and its undo and redo still work), and
    the strip's right-click menu holds only `Select All`, the reveal item,
    `Copy Path`, `Copy File Name`, `Move to Trash…` and
    `Delete Permanently…`. Navigation,
    selection, the filter menu and the panel toggles keep working, and the
    folder reopens at its last viewed file like any other. The MCP
    `set_judgment` tool is refused with
    `culling does not apply to a JPEG folder`; the other tools keep working.
  - **Sidecars**: none is read or written. A `foo.xmp` or `foo.jpg.dop` next
    to `foo.jpg` is ignored, and nothing is ever written next to a JPEG.
- **Undo**: the `undo` key (`CmdOrCtrl+Z` by default) restores the rating, flag and color
  label the last judged file had before, writes that to its sidecar and returns
  to the file (unless the filter now hides it, which the status line says).
  Repeated presses walk further back. A judgment on several selected files
  is undone as one. A reject-rest (`Shift+x`) is undone as
  one, restoring every frame it rejected and staying on the current file. The judgment history belongs to the open folder
  and is cleared when another folder opens, the sidecar format changes or the
  cache is cleared. A
  `Move to Trash…` is one step of the same
  history and outlives a folder switch: undoing it restores the files from the Trash (see
  **Move to Trash…**), after which further presses reach the
  judgments made before it.
- **Redo**: the `redo` key (`CmdOrCtrl+Shift+Z`) re-applies the most recently
  undone judgment, the same way round. After an undone
  `Move to Trash…` it moves the files that came back to the Trash
  again, without the dialog. The redo history is forgotten as soon as you
  judge a file again, and like the undo history its judgments are cleared
  when another folder opens or the sidecar format changes.
- **Log file**: Handpic writes its log to `Handpic.log` (capped at 1 MB; on
  rotation the previous contents are discarded, not kept as a separate file),
  in `%LOCALAPPDATA%\dev.minodisk.handpic\logs\` on Windows,
  `~/Library/Logs/dev.minodisk.handpic/` on macOS and
  `~/.local/share/dev.minodisk.handpic/logs/` on Linux, unless `--log <path>`
  names another file.
- **Auto-advance**: when `Auto-advance after a star, reject or pick` is on
  on the settings' `Culling` page (on by default), `1`-`5`, reject, pick and un-reject / un-pick move to the
  next file, also when the file already has the value pressed (which leaves
  it as it is and writes nothing), so a run of files that are already right
  can be confirmed with the same key. The last file stays selected. A file the judgment
  drops out of the active filter already hands the cursor to the next file, so
  it is not skipped twice. A judgment on more than one selected
  file does not advance.
- **Wrap at the ends**: `Wrap at the ends` on the settings' `Culling` page,
  under the auto-advance switch, decides whether `ArrowLeft` / `ArrowRight`
  go from the first file to the last and from the last to the first.
  `Hold to wrap` (the default) stops a held arrow key on the end file, so
  holding it does not fly past the end of the folder, and wraps once the key
  is kept held there for about 0.6 s; a single press at the end wraps at
  once. `Always` wraps on every press, held or not, and `Never` stays on the
  end file. The choice applies at once and is kept across restarts.
- **Group photos**: `Faces in a group photo` on the settings' `Culling`
  page, under the auto-advance switch and the wrap choices, is how many confident faces of about
  the judged face's size, that face included, a frame needs for the third
  pass to check the eyes of every face on it: a whole number from 2 to 20,
  2 by default, so every frame with a second face of that size is checked
  (raise it if the third pass takes too long on your folders). It applies when you press Enter, leave the field or press
  its `-` / `+`; a value outside 2 to 20 is refused and the one in force
  stays. Lowering it checks the open folder's frames that now qualify (a
  re-scan in which only the third pass has work, after the scan under way
  if one is) and every other folder's at its next open; raising it starts
  nothing. The meta pane's count rows and the strip's closed-eyes mark
  follow the number at once: raising it hides the counts of the frames now
  under it.
  The second pass stores that count for every frame either way, so a change
  never re-runs it.
- **Clear Cache**: the `Cache` page of the settings shows how much disk
  the folder index takes, and `Clear Cache` empties it after a confirmation. It
  removes the cached thumbnails and metadata of every folder ever opened; your
  judgments are not touched, because they live in the sidecars, and the
  folders' color labels are kept. The size is in
  the same units your file manager uses (decimal on macOS, binary on Windows
  and Linux). A press while a scan is running waits for it: a note says the
  cache is cleared as soon as the scan finishes, and the clear then runs by
  itself. Closing the settings cancels a held clear, so it only runs while
  they stay open until the scan ends. The size figure refreshes each time a
  scan ends. The open folder is listed again afterwards. Without a clear, the
  cache drops a folder not opened for a month, unless it holds a file you
  viewed (on screen for about half a second) or a reject, and past its 1 GB
  size limit the folders opened longest ago go first.
- **Sharpness score**: Handpic scores each RAW file's sharpness from the embedded
  preview on the camera's eye-AF frame when the camera recorded face
  tracking, else around the AF focus point when the camera recorded one, even
  when a face is found elsewhere in the frame. Only when there is no AF point
  (manual focus, or a camera that records none) does it use the eyes of a
  detected face, or, failing that, the sharpest region of the frame. Faces
  and eyes are found by the bundled
  [YuNet](https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet)
  model (MIT license, text in `crates/core/models/LICENSE`), run locally with
  no network access. The score is computed in the same second pass as the
  focus mark's state, shows as the meta pane's `Sharpness` row and reaches
  MCP clients (`get_view` and `get_photo`). It colors nothing, since it
  follows the texture under
  the AF point rather than the subject's focus. On the author's 1717 bursts
  that hold a good frame (the focus mark's bright green), the sharpest frame
  was a good one 47.6% of the time, a random frame 45.8% and the first frame
  55.0%. See
  [What the camera records](./cameras.md). `get_view` ranks the frames of
  the current photo's burst by eye sharpness: the frames whose eyes the
  second pass measured on the full JPEG by that, sharper first, then the
  frames without it by this score, higher first (the two scores are never
  compared), equal scores in capture order, and a frame with neither score
  unranked. It is a rank by eye sharpness, not a pick of the frame to keep.
- **Bursts**: frames shot within 1 s of the previous frame form a burst. The
  grouping follows capture order whatever the chosen sort, and files from a
  camera that records no sub-second capture time are grouped by whole
  seconds. The grouping deliberately follows time rather than the camera's
  own per-press sequence numbering: a burst is one moment, and one moment
  often spans several presses, such as pre-capture frames followed by the
  full press, or a quick re-press. A tinted band behind the strip cells
  joins the frames of a burst of two or more. Every
  cell of the band shows the frame's position in the burst and the burst's
  size (`3/7`), counted over the whole burst in capture order, so a filter or
  sort that hides or separates frames leaves the numbers as they are. `ArrowDown` jumps to the first frame of the next burst and
  `ArrowUp` to the first frame of the current one, or of the previous one
  when already there. `Alt+ArrowLeft` / `Alt+ArrowRight` (`Option` on macOS) move
  one frame at a time within the current burst and stop at its first and last
  displayed frame. `Shift+x` rejects every other frame of the current burst,
  including frames the filter hides, and one undo restores them all.
  See [What the camera records](./cameras.md).

## Keys

| Key | Action |
|-----|--------|
| `ArrowLeft` | previous file (from the first, the last, by `Wrap at the ends`) |
| `ArrowRight` | next file (from the last, the first, by `Wrap at the ends`) |
| `Shift+ArrowLeft` | extend the selection to the previous file (or shrink it back towards the anchor) |
| `Shift+ArrowRight` | extend the selection to the next file (or shrink it back towards the anchor) |
| `CmdOrCtrl+A` | select every file in the strip |
| `ArrowUp` | first frame of the current burst, or of the previous burst when already on it |
| `ArrowDown` | first frame of the next burst |
| `Alt+ArrowLeft` | previous frame in the current burst (stops at its first frame) |
| `Alt+ArrowRight` | next frame in the current burst (stops at its last frame) |
| `l` | the file after the last judged one (stars, a flag or a color label) among the shown files, to resume culling; the last file when that one is last, the first when none is judged |
| `Cmd+O` / `Ctrl+O` | open a folder |
| `f` | toggle the focus mark |
| `z` | toggle the 1:1 focus check |
| `e` | toggle focus peaking |
| `m` | toggle the focus mask |
| `g` (hold) | grayscale preview |
| `d` | toggle the performance graph |
| `1`-`5` | rate the current file that many stars |
| `x` | reject the current file (replaces a pick, keeps the stars) |
| `Shift+x` | reject every other frame of the current burst, including frames the filter hides (replaces their picks) |
| `p` | pick the current file (replaces a reject, keeps the stars) |
| `u` | un-reject or un-pick the current file |
| `0` | clear the stars |
| `c` | clear every flag of the current file: stars, reject, pick and color label |
| `CmdOrCtrl+Z` | undo the last judgment or `Move to Trash…` |
| `CmdOrCtrl+Shift+Z` | redo the last undone judgment or `Move to Trash…` |
| `Alt+Cmd+ArrowLeft` / `Ctrl+Alt+ArrowLeft` | show / hide the folder tree |
| `Alt+Cmd+ArrowRight` / `Ctrl+Alt+ArrowRight` | show / hide the metadata pane |
| `Alt+Cmd+ArrowDown` / `Ctrl+Alt+ArrowDown` | show / hide the filmstrip |
| `Tab` | show / hide both side panes |

Pressing the key of the label the file already has clears it; the stars, the
flag and `0` leave the label alone, while `c` clears it along with
everything else.

| Label | Key |
|-------|-----|
| red | `Ctrl+Alt+1` |
| orange | `Ctrl+Alt+2` |
| yellow | `Ctrl+Alt+3` |
| green | `Ctrl+Alt+4` |
| blue | `Ctrl+Alt+5` |
| pink | `Ctrl+Alt+6` |
| purple | `Ctrl+Alt+7` |
| clear the label | `Ctrl+Alt+0` |

Keys can be changed on the settings' `Keyboard Shortcuts` page, where the
actions are grouped under `Filmstrip`, `Judgment`, `Preview`, `Panes` and
`General`: click a row's `+` and press a key to add it (`Escape` cancels), or
click the `×` on a key to remove it. Removing an action's last key leaves
it `Unassigned`: it has no key until you give it one (or use the row's
`Reset`). Pressing a key another action already uses asks
"`<key>` is bound to `<other action>`. Move it to `<this action>`?" in the row:
`Move` (or `Enter`) takes the key from the other action, which is left
`Unassigned` if that was its only key, and `Cancel` (or `Escape`) changes
nothing. A modifier pressed alone is ignored. Any combination of
Ctrl, Alt (Option), Shift and Cmd (Windows / Super) can be bound; it is stored
as `ctrl+alt+shift+meta+` with only the modifiers held, and the key named from
its physical key, so `ctrl+alt+1` stays `1` though Option changes the typed
character on macOS. Shift counts, so Shift+J is a different key from J.
Combinations the system or the app already use (`Cmd+Q`, `Cmd+,`,
`Cmd+Tab`, `Ctrl+C` on Windows, any Windows-key combination, ...) are refused,
and so are `Home`, `End` and `q`, the app's own keys below.
`Reset all` restores the defaults. A change applies at once and is
remembered across launches. A key you bound stays yours when a later version
makes it another action's default; that action is then left without a key
until you give it one.

While the folder tree has the keyboard, only `open`, `previous`, `next`,
`toggleStrip`, `toggleLeft`, `toggleRight` and `toggleSides` (by default
`Cmd+O` / `Ctrl+O`, `ArrowLeft` / `ArrowRight`, `Alt+Cmd+Arrow` /
`Ctrl+Alt+Arrow` and `Tab`) still run, whatever keys they are bound
to, and `CmdOrCtrl+,` still opens the settings; every other action is
ignored until the tree lets go of the keyboard.
The tree's own keys below come first, and every printable character is
type-ahead there, so one of those actions rebound to a plain character
(`l`, say) does not fire while the tree has the keyboard.

These keys are fixed and cannot be changed:

| Key | Action |
|-----|--------|
| `Home` / `End` | first / last file |
| `q` | quit Handpic |
| `CmdOrCtrl+,` | open the settings (as the title bar's gear does) |
| `Escape` | close the filter, sort or right-click menu; in the settings, cancel adding a key, or close the settings; in the folder tree, hand the keyboard back to culling |
| `Tab` / `Shift+Tab` | while the settings are open, move between their controls (otherwise `Tab` is the side-pane toggle above, which can be rebound) |
| `ArrowUp` / `ArrowDown` / `Home` / `End` | in the folder tree, move the cursor to the previous / next / first / last visible folder (without opening it) |
| `Space` | in the folder tree, expand or collapse the cursor's folder |
| `Enter` | in the folder tree, open the cursor's folder |
| typing (type-ahead) | in the folder tree, jump to the folder whose name starts with the typed characters, case-insensitively and wrapping around; the characters add up until a half-second pause, and repeating one character cycles through the folders starting with it |

## Ratings and sidecars

The RAW file is never written. Judgments go into a sidecar next to it, in one
of two formats or in both, chosen on the settings' `Sidecar` page
(Lightroom (XMP) until you choose):

- **Lightroom (XMP)**: `FOO.ARW` gets `FOO.xmp`, holding `xmp:Rating` (`0`-`5`),
  the pick / reject flag as `xmpDM:good` (`True` for a pick, `False` for a
  reject, absent for neither), and the color label as both
  `photoshop:LabelColor` and `xmp:Label`, the way Lightroom writes them.
  `xmp:Label` carries the name configured for the color in the settings
  (English by default: `Red`, `Yellow`, `Green`, `Blue`, `Purple`) and
  `photoshop:LabelColor` the lowercase English color (`red`, ...). The
  names are edited on the same page, and its `Lightroom language` list sets
  them to the defaults of the language Lightroom's menus are in (`レッド`
  ... `パープル` for Japanese); it shows the language whose names are in
  force. A sidecar
  whose `xmp:Label` matches a configured name or the English name is shown in
  that color.
- **PhotoLab (.dop)**: `FOO.ARW` gets `FOO.ARW.dop` (and `FOO.NEF`
  `FOO.NEF.dop`, `FOO.ORF` `FOO.ORF.dop`, `FOO.RAF` `FOO.RAF.dop`, keeping
  the RAW extension),
  holding the stars, the pick / reject flag and the `ColorLabel` line (`Red`,
  `Orange`, `Yellow`, `Green`, `Blue`, `Pink`, `Purple`), which PhotoLab 10
  reads. A frame with a picked PhotoLab virtual copy counts as a pick, and the
  pick / reject flag is written to the master and to each of its virtual
  copies; the stars and the label are the master's.
- **Both**: every judgment is written to `FOO.xmp` and to `FOO.ARW.dop`, each
  as above. When a folder opens, the one of the two modified last is read
  back (on a tie, the XMP), so an edit made later in either Lightroom or
  PhotoLab wins. A judgment made without knowing the file's label keeps the
  label of that newest sidecar and writes it to both. The two files are each
  written atomically, but not together: if one write fails, an in-session
  retry writes the judgment into both again; after every failed attempt, the
  sidecar that did get written is remembered, so a folder open during the
  retries or once they are exhausted still writes the judgment into both
  instead of mistaking that earlier write for an external edit.

Clearing a label removes `photoshop:LabelColor` and `xmp:Label`, or the
`ColorLabel` line; no label is the field being absent. The label is kept as
the exact string the sidecar holds: a name from the other tool's vocabulary is
written back unchanged and shown in its color, and any other name (say, a
custom Lightroom label) is shown gray.

A sidecar written by another tool is edited in place: only the rating, the
flag and the label change, and everything else — develop settings, keywords —
is kept byte for byte. Clearing a file that has no sidecar creates none.

Writes happen in the background and are atomic, so a crash never leaves a
half-written sidecar, and quitting finishes any pending write. A judgment that
could not be written (say, on a locked card) is retried a few times over the
next half minute, and if it still fails it is kept and retried the next time
the folder is opened; the error is listed among the failures of the status
row's task list (see **Filmstrip**) until another folder opens or it is
dismissed, and so is any sidecar the app cannot read when a folder opens
(damaged, or larger than 4 MiB). Sidecars edited by another tool are picked up the next
time the folder is opened; when both changed, the other tool's edit wins.
Switching the format keeps unwritten judgments and writes them in the new
format (or both); the files of a format no longer selected are left alone,
and switching to Both rewrites nothing, so a file's two sidecars can disagree
until it is judged again.

The folder index is a cache, but it also holds unwritten judgments, so a new
index schema migrates the previous ones in place instead of discarding them;
only a version it cannot migrate is dropped and rebuilt from the sidecars.

## MCP companion

Handpic can serve an [MCP](https://modelcontextprotocol.io/) (Model Context
Protocol) endpoint, so an MCP client, such as an AI assistant, can follow
along while you cull: see what Handpic shows, look at a small preview, move the
view, record judgments and start the operations of the menus. It is off by
default: `Let MCP clients connect`, on the settings' `MCP` page, starts the
server when you turn it on and stops it when you turn it off, without a
restart, and while it is on the server also starts at every launch. No MCP
client can change it.

- **Endpoint**: `http://127.0.0.1:41917/mcp`, served over Streamable HTTP.
  The `MCP` page shows this address, which you can select and copy, and
  whether the server is running, stopped or could not start. When it cannot
  start (say, another program holds port 41917), the page says why, the
  switch stays on so the next launch tries again, and Handpic itself keeps
  running; turn the switch off and on to try again at once.
- **Local only**: the server listens on the loopback address, so only programs
  on this computer reach it, and it refuses any request carrying an `Origin`
  header, which is what a web page's request would carry. There is no token:
  anything running as you on this computer can connect while it is on.
- **You confirm what cannot be taken back lightly**: a move to the Trash, the
  redo of one, a folder operation (rewriting or deleting sidecars,
  sequencing, importing, renaming by capture date), a folder rename and a
  cache clear asked for by a client open Handpic's own dialog (for a folder
  rename, the tree's rename field with the name filled in) for you to
  confirm. With `Let MCP clients run destructive operations without asking`
  on, on the settings' `MCP` page (off by default), the client instead gets
  the preview the dialog would show and runs it with a second, confirming
  call. A permanent delete always waits for your click, and no client can
  change that setting. The RAW files are never written.
- **The main window answers**: every tool reads or changes the state of the
  main window, so a folder has to be open there for most of them to be
  useful, and a call fails if the window does not answer within 5 seconds
  (`wait_for_idle` waits up to its own timeout).

| Tool | What it does |
|------|--------------|
| `get_view` | What Handpic is showing: the open folder, how many photos the filter leaves, the current photo and its position, the selection, the view mode (`normal` or `zoom`), the sort, the filter's checks and what it offers for the folder, the panes and overlays shown, the current photo's burst in capture order with each frame's sharpness score, its `eye_sharpness` (the eyes' sharpness on the full JPEG, null when the second pass measured none), its `rank` by eye sharpness (the frames with an `eye_sharpness` by it, then the others by the sharpness score, each higher first, ties in capture order, null with neither score; the ranks move while the second pass is still filling the scores, so call `wait_for_idle` first for settled ranks), stars, flag and label, the current photo's `photo_tier`: `good` when it is a good photo (the bright green focus mark), else null, also before the scan's second pass reaches it (call `wait_for_idle` first to tell the two apart) and for a JPEG, and the current photo's `eyes`: whether its eyes are open or closed, the probability they are closed (0 to 1), their openness (the integer 0 to 100 the meta pane's `Eyes` row shows), and the head pose (yaw, pitch and roll in degrees, signed as the meta pane's `Yaw`, `Pitch` and `Roll`, null when it could not be fitted); `eyes` is there once the scan's second pass has stored it, or, before that or when that pass judged no face, once the `f` overlay has judged the shown photo; it is null when the overlay's judgment found no face to judge, and absent until one of the two has judged the photo (never in a JPEG-only folder), so a photo with no face has no `eyes` while the overlay is off |
| `get_photo` | One photo's stars, flag and label, sharpness score, AF point and frame, manual focus, orientation, capture time and shooting settings (camera, lens, aperture, shutter, ISO, focal length, exposure bias, focus distance); the current photo when no path is given |
| `get_preview` | A small upright JPEG of one photo, scaled from the embedded preview (never the RAW) to a long edge of 1024 pixels, or of the requested size from 256 to 1616 |
| `show_photo` | Show one photo, as clicking it in the filmstrip does |
| `select_photos` | Select a list of photos; the first one is shown |
| `navigate` | Move to the previous / next, first / last photo, by burst or burst frame, or to the photo after the last judged one (`last_judged`, as `l` does), as the paging keys do (each `previous` / `next` a single press, so at the end it wraps unless `Wrap at the ends` is `Never`) |
| `select_all` | Select every photo the filter shows |
| `set_view` | Switch between the fitted view and the 1:1 focus check, as `z` does |
| `set_judgment` | Set the stars (`0` clears them), the flag (`none`, `pick` or `reject`) and the color label (`Red`, `Orange`, `Yellow`, `Green`, `Blue`, `Pink`, `Purple`, or null to clear) of the given photos, or of the selection when none are given |
| `reject_rest` | Reject the other frames of the current photo's burst, as `Shift+x` does |
| `undo` / `redo` | Undo or redo the newest change, as the keys do (a redo of a move to the Trash is confirmed as above) |
| `set_sort` / `set_filter` | Set the strip's order or the filter's checks, as the menus do |
| `set_panes` / `set_overlays` | Show or hide the panes, or turn the focus mark, focus peaking, the focus mask, the performance graph and the grayscale view on or off |
| `set_folder_label` | Set the color label of a folder the tree shows (`Red`, `Orange`, `Yellow`, `Green`, `Blue`, `Pink` or `Purple`), or clear it with null |
| `list_folders` / `open_folder` / `tree_folder` / `reveal` | List the tree's roots or a folder's subfolders, each with its color label, open a folder, expand, collapse or refresh a tree row, and show a folder or photo in the file manager |
| `get_status` / `wait_for_idle` | What the status row, its task list and the notifications say, the operation under way or last ended, and a pending preview; or wait until nothing is under way |
| `trash_photos` | Move the given photos, or the selection, to the Trash, or delete them permanently |
| `rewrite_sidecars` / `delete_sidecars` / `sequence_timestamps` / `import_folder` / `rename_by_capture_date` / `rename_folder` | The folder tree's operations of those names |
| `cancel_operation` | What the dialog's `Cancel` does, or stop a sequencing or import run |
| `get_settings` / `set_settings` | Read or change the settings as the settings window does (never the destructive-operations switch) |
| `clear_cache` | The `Cache` page's `Clear Cache` |

A photo has to be in the open folder, and the tools that show, select or
judge photos refuse one the filter hides. `set_judgment` goes through the
same path as the judgment keys: fields it is not given keep each photo's own
value, the strip updates at once, the change is one step for the undo key,
and the sidecar is written as a key press writes it. Auto-advance does not
apply to it. The server's instructions ask the assistant to suggest
judgments and to write them only when you ask. Asking for a file rename is
refused: this app does not have it.

Any client that speaks MCP over Streamable HTTP connects to the endpoint
above. Two examples:

- **Claude Code**:
  `claude mcp add --transport http handpic http://127.0.0.1:41917/mcp`
- **Claude Desktop**: add the following to `claude_desktop_config.json`. It
  relays through `npx -y mcp-remote`, so it needs Node.js; whether Claude
  Desktop takes a direct `url` entry for a local server has not been
  verified.

  ```json
  {
    "mcpServers": {
      "handpic": {
        "command": "npx",
        "args": ["-y", "mcp-remote", "http://127.0.0.1:41917/mcp"]
      }
    }
  }
  ```

## Installing

The quickest install is one line in a terminal. It takes the latest release
from GitHub, checks the download against that release's `SHA256SUMS`
before it changes anything, and installs Handpic for your user where it
updates itself:

- **macOS and Linux**:

  ```sh
  curl -fsSL https://raw.githubusercontent.com/minodisk/handpic/main/install.sh | sh
  ```

  On macOS (Apple Silicon or Intel) it installs `/Applications/Handpic.app`
  from `Handpic-<version>-macos-<arch>.tar.gz`, after checking the app's
  signature. `/Applications` must be writable by your user; the script does
  not use `sudo`. On Linux (x86_64) it downloads
  `Handpic-<version>-linux-x64.tar.gz` and the release's `install.sh`, and
  runs that to install `~/.local/bin/handpic` as below; it needs Python 3,
  not root. This `install.sh`, at the root of the repository, is not the
  release's `install.sh` asset, which installs one Linux `.tar.gz` you
  already downloaded.
- **Windows**, in PowerShell:

  ```powershell
  irm https://raw.githubusercontent.com/minodisk/handpic/main/install.ps1 | iex
  ```

  It downloads `Handpic-<version>-windows-x64-setup.exe` and runs it
  silently, which installs as the installer below does.

A copy installed this way needs no first-launch permission (see below):
`curl` and PowerShell do not mark what they download as coming from the
internet, as a browser does. The digest check catches a broken or cut-short
download; the files themselves come from GitHub over HTTPS. Running the line
again reinstalls the latest release over the one you have.

To install a file by hand instead, take it from the
[Releases page](https://github.com/minodisk/handpic/releases), from 2.0.0
on. Take the files of the latest release; each release also carries
`SHA256SUMS`, the SHA-256 digest of every file in it. To build Handpic from
source instead, see [CONTRIBUTING.md](../../CONTRIBUTING.md).

- **macOS**: `Handpic-<version>-macos-arm64.dmg` for Apple Silicon,
  `Handpic-<version>-macos-x86_64.dmg` for Intel. Open the disk image and
  drag `Handpic.app` onto `Applications`. Keep it in `/Applications`, or
  another folder you can write to: an update replaces the whole app, which
  it cannot do in the disk image or in Downloads.
- **Windows, the installer**: `Handpic-<version>-windows-x64-setup.exe`.
  It installs for your user only, into `%LOCALAPPDATA%\Programs\Handpic`,
  without an administrator prompt.
- **Windows, the portable ZIP**: `Handpic-<version>-windows-x64.zip`.
  Unpack it into a folder you can write to and run `Handpic.exe`, keeping
  the `licenses` folder beside it.
- **Linux, the `.tar.gz`**: download `Handpic-<version>-linux-x64.tar.gz`,
  `install.sh` and `SHA256SUMS` of the same release into one folder and run
  there:

  ```sh
  sh install.sh Handpic-<version>-linux-x64.tar.gz \
    "$(awk '$2 == "Handpic-<version>-linux-x64.tar.gz" { print $1 }' SHA256SUMS)"
  ```

  `install.sh` checks the archive against that digest before it changes
  anything, then installs `~/.local/bin/handpic`, the desktop entry and the
  icon under `~/.local/share` for your user. It needs Python 3, not root.
- **Linux, the `.deb`**: `handpic_<version>_amd64.deb`, installed with
  `sudo apt install ./handpic_<version>_amd64.deb`. It does not update
  itself (see [Updating](#updating)).

Handpic is not signed by Apple or Microsoft (no notarization, no
Authenticode), so the first launch of a file downloaded with a browser needs
one extra step:

- **macOS**: Gatekeeper blocks the first launch. On macOS 15 and later,
  after that blocked attempt, open System Settings → Privacy & Security →
  Open Anyway. On macOS 14 and earlier, right-click `Handpic.app` → Open. On
  any version you can instead run
  `xattr -d com.apple.quarantine /Applications/Handpic.app`.
- **Windows**: SmartScreen warns about the setup, or about `Handpic.exe`
  unpacked from a downloaded ZIP. Choose More info → Run anyway.
- **Linux**: nothing extra.

**Release candidates**: a version such as `2.0.0-rc.1` is a GitHub
prerelease, published for testing and never marked as the latest release.
A copy installed from a final release is never offered one; install a
release candidate only to test it (see "Prereleases" under
[Updating](#updating)).

### From the earlier app

The earlier app (up to 1.10.0, when Handpic was still called Riffle) does
not update to this one. Install Handpic as above. The two are separate
installs, and the earlier one stays until you remove it the way you
installed it; on Windows the installer's Handpic sits beside it.

What a new install picks up from an earlier one, and what it does not:

- **Settings**: the settings are kept in `settings.sqlite` under
  `dev.minodisk.handpic` in the OS's config folder
  (`%APPDATA%` on Windows, `~/Library/Application Support` on macOS,
  `~/.config` on Linux). A new install starts from the defaults; the earlier
  app's settings are not taken over.
- **Judgments**: they live in the sidecars next to the RAW files, so they
  come back as each folder is opened.
- **The folder index**: it is a cache, kept in `index.sqlite` under
  `dev.minodisk.handpic` in the OS's cache folder, and a new install builds
  it again as folders are opened.

## Updating

A packaged copy of Handpic updates itself from the project's releases on
GitHub. A copy built from source is not updated: it only says when a newer
version exists.

- **When it checks**: at launch and then about every hour while Handpic
  stays open, at most once an hour either way (the time of the last check is
  kept with the settings), and whenever you press
  `Check for Updates` on the settings' `Updates` page. The page shows the
  running version, how this copy was installed, and where the update stands:
  checking, downloading with its percentage, verifying, ready to restart, or
  failed with the reason. A failed check or download leaves Handpic as it
  was; press `Check for Updates` to try again.
- **Without asking**: when a newer version is offered, Handpic downloads,
  verifies and installs it on its own, then waits for a restart. A
  notification at the window's top right, which stays until you close it,
  and the `Updates` page say so, and `Restart Now` on either restarts into
  the new version. Nothing restarts by itself, and a restart
  quits as any quit does, so every judgment is in its sidecar before the
  new version starts.
- **By how it was installed**:
  - **Windows, the portable ZIP**: `Handpic.exe` in its folder is replaced
    while Handpic runs, and `Restart Now` starts the new one. Only the
    executable is replaced; the `licenses` folder stays as you unpacked it.
    A 2.0.0 portable copy (its exe named `handpic.exe`) cannot update itself
    to a later release: replace it with a fresh download of the ZIP.
  - **Windows, the installer**: the new version's setup is downloaded in the
    background and runs silently when Handpic quits, for your user only and
    without an administrator prompt. `Restart Now` quits, lets it install and
    starts the new version; a plain quit installs it and starts nothing.
  - **macOS, `Handpic.app`**: the whole app is replaced, never a file inside
    it. The new app is unpacked next to the old one and its signature
    checked before the two are swapped, and `Restart Now` opens it. This
    needs `Handpic.app` in a folder you can write to, such as
    `/Applications`: opened from the disk image, or straight from Downloads,
    the update fails with a message to move it to `/Applications`.
  - **Linux, the `.tar.gz` installed with `install.sh`**:
    `~/.local/bin/handpic` is replaced, as for the portable ZIP; the icon
    and the desktop entry stay as installed.
  - **Linux, the `.deb`**: nothing is installed. The `Updates` page says
    which version is available, and `Open Release Page` opens its release,
    whose `.deb` you install as the first one
    (`sudo apt install ./handpic_<version>_amd64.deb`).
- **Verification**: every download Handpic installs is checked against the
  release's `SHA256SUMS` and against a signature made with the project's own
  key, whose public half is built into Handpic. A download failing either
  check is not installed. Handpic is not signed by Apple or Microsoft, so
  this key is what shows that an update comes from the project.
- **Prereleases**: a version with a prerelease part, such as `2.0.0-rc.1`,
  is offered only to a copy that is a prerelease itself. A prerelease copy is
  offered every newer version, later prereleases and the final release alike,
  and once it has updated to a final release it gets final releases only. A
  copy of a final release is never offered a prerelease.
