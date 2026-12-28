//! Text along a ring: what counts as one drawn unit, which names may be
//! bent at all, and how a name is cut to its measured room.

use crate::sunburst::{fit, GLYPH};
use unicode_bidi::BidiClass;
use unicode_segmentation::UnicodeSegmentation;

/// The units of `s` that are placed and measured one by one: grapheme
/// clusters, so a letter with its combining marks, a variation selector or
/// a joined emoji sequence is never pulled apart.
pub fn clusters(s: &str) -> impl Iterator<Item = &str> {
    s.graphemes(true)
}

/// Whether `s` has a right-to-left letter (Hebrew, Arabic and the like).
/// Such text reads in a different order and joins its letters, so it is
/// never laid out one unit at a time along an arc.
pub fn has_rtl(s: &str) -> bool {
    s.chars()
        .any(|c| matches!(unicode_bidi::bidi_class(c), BidiClass::R | BidiClass::AL))
}

/// `s` cut like [`fit`] until the summed advance of its clusters, from
/// `advance`, is at most `width`.
pub fn fit_measured(
    s: &str,
    width: f32,
    size: f32,
    advance: impl Fn(&str) -> f32,
) -> Option<String> {
    let mut room = width;
    loop {
        let cut = fit(s, room, size)?;
        if fits(&cut, width, &advance) {
            return Some(cut);
        }
        room -= size * GLYPH;
    }
}

/// Whether `s` is at most `room` wide, measured by cluster.
pub fn fits(s: &str, room: f32, advance: impl Fn(&str) -> f32) -> bool {
    total(s, &advance) <= room
}

/// The summed advance of the clusters of `s`.
pub fn total(s: &str, advance: &impl Fn(&str) -> f32) -> f32 {
    clusters(s).map(advance).sum()
}
