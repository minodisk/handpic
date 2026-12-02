//! Whether `previous` / `next` wrap at the ends of the strip
//! (`wrapAtEnds`): always, never, or, by default, at once on a fresh press
//! but only after `HOLD` of a held key's repeats at the end, so a held key
//! stops at the end first. The pager itself always wraps; this rule sits in
//! front of it and only decides whether a move at an end happens.

use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Hold,
    Always,
    Never,
}

impl Mode {
    pub fn setting(self) -> &'static str {
        match self {
            Self::Hold => "hold",
            Self::Always => "always",
            Self::Never => "never",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        MODES
            .iter()
            .map(|&(mode, _)| mode)
            .find(|mode| mode.setting() == value)
    }

    /// The stored value, a missing or invalid one `Hold`.
    pub fn from_setting(value: Option<&str>) -> Self {
        value.and_then(Self::parse).unwrap_or_default()
    }
}

/// The Culling page's radios.
pub const MODES: [(Mode, &str); 3] = [
    (Mode::Hold, "Hold to wrap"),
    (Mode::Always, "Always"),
    (Mode::Never, "Never"),
];

/// The setting a click on `chosen` asks for, none when it is the mode in
/// force.
pub fn mode_change(current: Mode, chosen: Mode) -> Option<Mode> {
    (chosen != current).then_some(chosen)
}

/// How long a held key's repeats stay at an end before it wraps.
pub const HOLD: Duration = Duration::from_millis(600);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Previous,
    Next,
}

/// Whether the file at `current` of `len` is `direction`'s end.
pub fn at_end(direction: Direction, current: usize, len: usize) -> bool {
    len > 0
        && match direction {
            Direction::Previous => current == 0,
            Direction::Next => current + 1 >= len,
        }
}

/// Since when a held key's repeats have found its direction's end.
#[derive(Default)]
pub struct Wrap {
    since: Option<(Direction, Instant)>,
}

impl Wrap {
    /// Whether a `previous` / `next` press (`held` for a repeat) moves.
    pub fn moves(
        &mut self,
        mode: Mode,
        direction: Direction,
        at_end: bool,
        held: bool,
        now: Instant,
    ) -> bool {
        let moves = if !at_end {
            true
        } else {
            match mode {
                Mode::Always => true,
                Mode::Never => false,
                Mode::Hold if !held => true,
                Mode::Hold => match self.since {
                    Some((d, since)) if d == direction => now.duration_since(since) >= HOLD,
                    _ => {
                        self.since = Some((direction, now));
                        false
                    }
                },
            }
        };
        if moves {
            self.release();
        }
        moves
    }

    /// A key went up, or its release may never arrive: the next repeat at
    /// an end starts a new count.
    pub fn release(&mut self) {
        self.since = None;
    }
}

#[cfg(test)]
mod tests {
    use super::{Direction, HOLD, MODES, Mode, Wrap, at_end, mode_change};
    use std::time::{Duration, Instant};

    const NEXT: Direction = Direction::Next;
    const PREVIOUS: Direction = Direction::Previous;

    #[test]
    fn the_ends_are_the_first_file_and_the_last() {
        assert!(at_end(PREVIOUS, 0, 3));
        assert!(!at_end(PREVIOUS, 1, 3));
        assert!(at_end(NEXT, 2, 3));
        assert!(!at_end(NEXT, 1, 3));
        assert!(at_end(NEXT, 0, 1) && at_end(PREVIOUS, 0, 1));
        assert!(!at_end(NEXT, 0, 0) && !at_end(PREVIOUS, 0, 0));
    }

    #[test]
    fn the_stored_value_is_read_and_a_missing_or_invalid_one_is_hold() {
        for (mode, _) in MODES {
            assert_eq!(Mode::from_setting(Some(mode.setting())), mode);
        }
        assert_eq!(Mode::from_setting(Some("sometimes")), Mode::Hold);
        assert_eq!(Mode::from_setting(None), Mode::Hold);
        assert_eq!(Mode::default(), Mode::Hold);
    }

    #[test]
    fn the_radios_are_labelled_and_the_mode_in_force_changes_nothing() {
        let labels: Vec<_> = MODES.iter().map(|(_, label)| *label).collect();
        assert_eq!(labels, ["Hold to wrap", "Always", "Never"]);
        assert_eq!(mode_change(Mode::Hold, Mode::Hold), None);
        assert_eq!(mode_change(Mode::Hold, Mode::Never), Some(Mode::Never));
    }

    #[test]
    fn away_from_the_ends_every_mode_moves() {
        let now = Instant::now();
        for (mode, _) in MODES {
            let mut wrap = Wrap::default();
            assert!(wrap.moves(mode, NEXT, false, false, now));
            assert!(wrap.moves(mode, PREVIOUS, false, true, now));
        }
    }

    #[test]
    fn hold_wraps_a_fresh_press_at_the_end_at_once() {
        let now = Instant::now();
        let mut wrap = Wrap::default();
        assert!(wrap.moves(Mode::Hold, NEXT, false, false, now));
        assert!(wrap.moves(Mode::Hold, NEXT, true, false, now));
        assert!(wrap.moves(Mode::Hold, PREVIOUS, true, false, now));
    }

    #[test]
    fn hold_wraps_a_held_key_only_once_it_has_stayed_at_the_end() {
        let t0 = Instant::now();
        let mut wrap = Wrap::default();
        assert!(wrap.moves(Mode::Hold, NEXT, false, true, t0));
        assert!(!wrap.moves(Mode::Hold, NEXT, true, true, t0));
        let t1 = t0 + Duration::from_millis(30);
        assert!(!wrap.moves(Mode::Hold, NEXT, true, true, t1));
        assert!(!wrap.moves(Mode::Hold, NEXT, true, true, t1 + HOLD / 2));
        assert!(!wrap.moves(
            Mode::Hold,
            NEXT,
            true,
            true,
            t0 + HOLD - Duration::from_millis(1)
        ));
        assert!(wrap.moves(Mode::Hold, NEXT, true, true, t0 + HOLD));
    }

    #[test]
    fn hold_counts_again_after_a_release() {
        let t0 = Instant::now();
        let mut wrap = Wrap::default();
        assert!(!wrap.moves(Mode::Hold, NEXT, true, true, t0));
        wrap.release();
        let t1 = t0 + HOLD;
        assert!(!wrap.moves(Mode::Hold, NEXT, true, true, t1));
        assert!(!wrap.moves(Mode::Hold, NEXT, true, true, t1 + HOLD / 2));
        assert!(wrap.moves(Mode::Hold, NEXT, true, true, t1 + HOLD));
    }

    #[test]
    fn hold_counts_again_after_a_wrap_so_a_held_key_stops_at_the_far_end() {
        let t0 = Instant::now();
        let mut wrap = Wrap::default();
        assert!(!wrap.moves(Mode::Hold, NEXT, true, true, t0));
        assert!(wrap.moves(Mode::Hold, NEXT, true, true, t0 + HOLD));
        let t1 = t0 + HOLD + Duration::from_millis(30);
        assert!(wrap.moves(Mode::Hold, NEXT, false, true, t1));
        let t2 = t1 + Duration::from_millis(30);
        assert!(!wrap.moves(Mode::Hold, NEXT, true, true, t2));
        assert!(!wrap.moves(Mode::Hold, NEXT, true, true, t2 + HOLD / 2));
        assert!(wrap.moves(Mode::Hold, NEXT, true, true, t2 + HOLD));
        // A list of one file is at both ends: the wrap itself restarts it.
        let mut one = Wrap::default();
        assert!(!one.moves(Mode::Hold, NEXT, true, true, t0));
        assert!(one.moves(Mode::Hold, NEXT, true, true, t0 + HOLD));
        assert!(!one.moves(Mode::Hold, NEXT, true, true, t0 + HOLD * 3 / 2));
    }

    #[test]
    fn hold_counts_again_for_the_other_direction() {
        let t0 = Instant::now();
        let mut wrap = Wrap::default();
        assert!(!wrap.moves(Mode::Hold, NEXT, true, true, t0));
        let t1 = t0 + HOLD;
        assert!(!wrap.moves(Mode::Hold, PREVIOUS, true, true, t1));
        assert!(wrap.moves(Mode::Hold, PREVIOUS, true, true, t1 + HOLD));
    }

    #[test]
    fn always_wraps_a_press_and_a_repeat_at_once() {
        let now = Instant::now();
        let mut wrap = Wrap::default();
        assert!(wrap.moves(Mode::Always, NEXT, true, false, now));
        assert!(wrap.moves(Mode::Always, NEXT, true, true, now));
        assert!(wrap.moves(Mode::Always, PREVIOUS, true, true, now));
    }

    #[test]
    fn never_wraps_however_long_a_key_is_held() {
        let t0 = Instant::now();
        let mut wrap = Wrap::default();
        assert!(!wrap.moves(Mode::Never, NEXT, true, false, t0));
        for step in 0..10 {
            let now = t0 + HOLD * step;
            assert!(!wrap.moves(Mode::Never, NEXT, true, true, now));
            assert!(!wrap.moves(Mode::Never, PREVIOUS, true, true, now));
        }
    }
}
