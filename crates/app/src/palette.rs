//! Every mark color and label color the app paints, the strip's and the
//! menus' alike, so one judgment or one state is one color wherever it shows.
//!
//! The rule: each color is a step of one of gpui-component's `ColorName`
//! scales. A color label is its `ColorName` at `LABEL_SCALE` under the fixed
//! `LABEL_NAME`, on the strip's name band and in the menus' Tags, in every
//! theme. A chromatic mark (the stars, the pick and reject dots, a good
//! photo's face icon, the closed-eyes mark) is its `ColorName` at
//! `MARK_SCALE` over the photo and on a dark surface, and at
//! `MARK_LIGHT_SCALE` on a surface `theme::is_light` calls light. A low
//! photo's face icon is the achromatic `Neutral` at `MARK_SCALE` everywhere,
//! a neutral one white, and the burst badge `BADGE`. Every mark over the
//! photo is painted over one `SHADOW` copy.

use gpui_kit::component::ColorName;
use gpui_kit::{Hsla, rgb};

use crate::{mark::MarkState, strip::Tint};

/// A label's step, dark enough for `LABEL_NAME` on it.
pub const LABEL_SCALE: usize = 600;
/// A chromatic mark's step over the photo and on a dark surface.
pub const MARK_SCALE: usize = 400;
/// A chromatic mark's step on a light surface, green's `#15803d`, about
/// 5.0:1 on white.
pub const MARK_LIGHT_SCALE: usize = 700;
/// The name on a label's band and in its Tag.
const LABEL_NAME: u32 = 0xfafafa;
/// A burst badge's text, over the photo on its dark copy.
const BADGE: u32 = 0xfafafa;
/// The dark copy under every mark over the photo.
const SHADOW: u32 = 0x000000;

/// A color label's `ColorName`, the Lightroom colors and a gray for any
/// other name.
pub fn label_name(tint: Tint) -> ColorName {
    match tint {
        Tint::Red => ColorName::Red,
        Tint::Orange => ColorName::Orange,
        Tint::Yellow => ColorName::Yellow,
        Tint::Green => ColorName::Green,
        Tint::Blue => ColorName::Blue,
        Tint::Pink => ColorName::Pink,
        Tint::Purple => ColorName::Purple,
        Tint::Other => ColorName::Gray,
    }
}

/// A color label's background and the name on it, the strip's band and the
/// menus' Tag both.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Label {
    pub background: Hsla,
    pub name: Hsla,
}

pub fn label(tint: Tint) -> Label {
    Label {
        background: label_name(tint).scale(LABEL_SCALE),
        name: rgb(LABEL_NAME).into(),
    }
}

/// A chromatic mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Stars,
    Pick,
    Reject,
    Good,
    ClosedEyes,
}

impl Mark {
    pub fn name(self) -> ColorName {
        match self {
            Mark::Stars => ColorName::Amber,
            Mark::Pick | Mark::Good => ColorName::Green,
            Mark::Reject => ColorName::Red,
            Mark::ClosedEyes => ColorName::Orange,
        }
    }
}

/// `mark`'s color, over the photo and on a dark surface, or on a light one.
pub fn mark(mark: Mark, light_surface: bool) -> Hsla {
    let scale = if light_surface {
        MARK_LIGHT_SCALE
    } else {
        MARK_SCALE
    };
    mark.name().scale(scale)
}

/// The face focus icon's and the `f` overlay's AF mark's color of `state`.
pub fn face(state: MarkState, light_surface: bool) -> Hsla {
    match state {
        MarkState::Good => mark(Mark::Good, light_surface),
        MarkState::Low => ColorName::Neutral.scale(MARK_SCALE),
        MarkState::Neutral => rgb(0xffffff).into(),
    }
}

pub fn badge() -> Hsla {
    rgb(BADGE).into()
}

pub fn shadow() -> Hsla {
    rgb(SHADOW).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Mark; 5] = [
        Mark::Stars,
        Mark::Pick,
        Mark::Reject,
        Mark::Good,
        Mark::ClosedEyes,
    ];

    fn hex(color: Hsla) -> u32 {
        let rgb = color.to_rgb();
        let channel = |c: f32| (c * 255.).round() as u32;
        channel(rgb.r) << 16 | channel(rgb.g) << 8 | channel(rgb.b)
    }

    #[test]
    fn each_tint_has_its_color_name() {
        for (tint, name) in [
            (Tint::Red, ColorName::Red),
            (Tint::Orange, ColorName::Orange),
            (Tint::Yellow, ColorName::Yellow),
            (Tint::Green, ColorName::Green),
            (Tint::Blue, ColorName::Blue),
            (Tint::Pink, ColorName::Pink),
            (Tint::Purple, ColorName::Purple),
            (Tint::Other, ColorName::Gray),
        ] {
            assert_eq!(label_name(tint), name);
        }
    }

    #[test]
    fn a_label_is_its_name_at_the_label_step_under_the_fixed_name() {
        for tint in [Tint::Red, Tint::Green, Tint::Purple, Tint::Other] {
            let label = label(tint);
            assert_eq!(label.background, label_name(tint).scale(LABEL_SCALE));
            assert_eq!(hex(label.name), 0xfafafa);
        }
    }

    #[test]
    fn every_chromatic_mark_is_the_same_step_of_its_name() {
        for m in ALL {
            assert_eq!(mark(m, false), m.name().scale(MARK_SCALE));
        }
        assert_eq!(Mark::Stars.name(), ColorName::Amber);
        assert_eq!(Mark::Pick.name(), ColorName::Green);
        assert_eq!(Mark::Reject.name(), ColorName::Red);
        assert_eq!(Mark::Good.name(), ColorName::Green);
        assert_eq!(Mark::ClosedEyes.name(), ColorName::Orange);
    }

    #[test]
    fn a_light_surface_takes_the_darker_step_of_every_chromatic_mark() {
        for m in ALL {
            assert_eq!(mark(m, true), m.name().scale(MARK_LIGHT_SCALE));
        }
        assert_eq!(hex(mark(Mark::Good, true)), 0x15803d);
    }

    #[test]
    fn the_face_states_are_good_green_low_neutral_gray_and_white() {
        for light in [false, true] {
            assert_eq!(face(MarkState::Good, light), mark(Mark::Good, light));
            assert_eq!(
                face(MarkState::Low, light),
                ColorName::Neutral.scale(MARK_SCALE)
            );
            assert_eq!(hex(face(MarkState::Neutral, light)), 0xffffff);
        }
    }
}
