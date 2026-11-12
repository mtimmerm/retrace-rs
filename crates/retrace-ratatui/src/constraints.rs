//! Layout constraints, and the division of shared space according to them.
//!
//! Every element reports a [`SizeConstraint`] for each dimension: a minimum, a maximum,
//! and a growth factor.  A container combines its children's constraints into its own
//! with [`sum`] or [`covering`], and decides with [`allocate_space`] how much of the
//! space it shares among its children each one gets.  The items of a slot are elements
//! or runs of text; [`item_width`] and [`item_height`] give the constraints of either,
//! with text wrapped by [`wrap_text`].  An application can also specify an element's
//! constraints in its `width` and `height` properties, in the form parsed by
//! [`parse_size_constraint`], and space around it or around its content in its
//! `margins` and `padding` properties, in the form parsed by [`parse_insets`].  A
//! property that is simply a number of cells, such as a container's `gap`, is parsed by
//! [`parse_cells`].  Each of these accepts a number as well as a string specification.
//! How a container places its children in a direction is a [`Justify`], parsed by
//! [`parse_justify`] from its `justify` and `align` properties.

use ratatui::layout::Rect;
use retrace::prop_value::PropValue;

use crate::widget::{SlotItem, TerminalMetrics};

/// How an element wants to be sized in one dimension, when the space in that dimension
/// is shared among siblings: at least `min`, at most `max`, and a share of whatever
/// remains in proportion to `grow`.
///
/// A container allocates its space along its layout direction by first giving each
/// child its minimum, and then dividing what remains among the children in proportion
/// to their growth factors, never giving a child more than its maximum.  A child whose
/// factor is `0.0` stays at its minimum.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SizeConstraint {
    /// The least the element should be given.
    pub min: u16,
    /// The most the element should be given.  [`u16::MAX`] for no limit.
    pub max: u16,
    /// The element's share of the space left over once every sibling has its minimum,
    /// relative to its siblings' factors.  `0.0` means the element doesn't grow.
    pub grow: f32,
}

impl SizeConstraint {
    /// A constraint with the given minimum, maximum, and growth factor.
    pub const fn new(min: u16, max: u16, grow: f32) -> Self {
        Self { min, max, grow }
    }

    /// Exactly `size`, never more or less.
    pub const fn fixed(size: u16) -> Self {
        Self::new(size, size, 0.0)
    }

    /// At least `min`, and a share `grow` of what is left over.
    pub const fn at_least(min: u16, grow: f32) -> Self {
        Self::new(min, u16::MAX, grow)
    }

    /// Nothing required, and a share `grow` of what is left over.
    pub const fn fill(grow: f32) -> Self {
        Self::new(0, u16::MAX, grow)
    }

    /// This constraint with `start` cells of margin before and `end` after whatever it
    /// constrains: the minimum and maximum grow by the margin (the maximum saturating
    /// at no limit), and the growth factor stays the same.
    pub fn with_margin(&self, start: u16, end: u16) -> SizeConstraint {
        let margin = start.saturating_add(end);
        SizeConstraint::new(
            self.min.saturating_add(margin),
            self.max.saturating_add(margin),
            self.grow,
        )
    }

    /// The size this constraint settles on when it is the only one, given `available`
    /// space: the maximum it can grow to, or its minimum if it doesn't grow.
    pub fn alone(&self, available: u16) -> u16 {
        if self.grow <= 0.0 {
            self.min.min(available)
        } else {
            available.clamp(self.min.min(available), self.max)
        }
    }
}

/// The constraint of a container that lays `items` out end to end: it needs the sum
/// of their minimums, can take at most the sum of their maximums, and grows as much as
/// the fastest-growing one.
pub fn sum(items: &[SizeConstraint]) -> SizeConstraint {
    let mut total = SizeConstraint::new(0, 0, 0.0);
    for c in items {
        total.min = total.min.saturating_add(c.min);
        total.max = total.max.saturating_add(c.max);
        total.grow = total.grow.max(c.grow);
    }
    total
}

/// The constraint of a container that gives all of `items` its full extent: it needs
/// the largest of their minimums, can take at most the largest of their maximums, and
/// grows as much as the fastest-growing one.
pub fn covering(items: &[SizeConstraint]) -> SizeConstraint {
    let mut covering = SizeConstraint::new(0, 0, 0.0);
    for c in items {
        covering.min = covering.min.max(c.min);
        covering.max = covering.max.max(c.max);
        covering.grow = covering.grow.max(c.grow);
    }
    covering
}

/// Divide `total` cells among items with the given constraints: each gets its minimum
/// (in order, as far as the space goes), and what is left is shared in proportion to
/// the growth factors, never beyond an item's maximum.
pub fn allocate_space(total: u16, constraints: &[SizeConstraint]) -> Vec<u16> {
    let mut sizes = Vec::with_capacity(constraints.len());
    let mut remaining = total;
    for constraint in constraints {
        let size = constraint.min.min(remaining);
        sizes.push(size);
        remaining -= size;
    }
    // Share the rest, repeating while the maximums leave some of it unspent.
    while remaining > 0 {
        let growing: Vec<usize> = (0..constraints.len())
            .filter(|&i| constraints[i].grow > 0.0 && sizes[i] < constraints[i].max)
            .collect();
        let total_grow: f32 = growing.iter().map(|&i| constraints[i].grow).sum();
        if total_grow <= 0.0 {
            break;
        }
        let pool = remaining;
        for &i in &growing {
            let share = (f32::from(pool) * constraints[i].grow / total_grow).floor() as u16;
            let extra = share.min(constraints[i].max - sizes[i]).min(remaining);
            sizes[i] += extra;
            remaining -= extra;
        }
        // Rounding can leave a few cells unspent: hand them out one at a time.
        let mut handed_out = false;
        for &i in &growing {
            if remaining > 0 && sizes[i] < constraints[i].max {
                sizes[i] += 1;
                remaining -= 1;
                handed_out = true;
            }
        }
        if !handed_out {
            break;
        }
    }
    sizes
}

//=============================================================================
// Specifications
//=============================================================================

/// Parse a size constraint, as given in an element's `width` or `height` property.
///
/// A number is a fixed size, rounded to the nearest integer.  A string is a
/// specification of one, two, or three comma-separated units; whitespace around the
/// units is ignored:
///
/// - One unit, a decimal integer: both the minimum and the maximum, with no growth
///   (`"10"`).
/// - Two units, the minimum and the maximum, with a growth factor of `1`.  Either can be
///   left out: the minimum defaults to `0` and the maximum to no limit (`"4,"`, `",20"`,
///   `"4,20"`).
/// - Three units, the minimum, the maximum, and the growth factor, a decimal number.
///   The minimum and maximum can be left out as above; the factor is required
///   (`",,2"`, `"4,,0.5"`).
///
/// Anything else, including null, a negative or non-numeric growth factor, or a number
/// that doesn't fit a `u16`, is an error.  There is nothing to say about an invalid value
/// beyond that it is one, so the error type is `()`.
#[allow(clippy::result_unit_err)]
pub fn parse_size_constraint(value: &PropValue<'_>) -> Result<SizeConstraint, ()> {
    if let PropValue::Number(n) = value {
        return Ok(SizeConstraint::fixed(round_cells(*n)?));
    }
    let spec = value.as_str().ok_or(())?;
    let bound = |unit: &str| -> Result<Option<u16>, ()> {
        let unit = unit.trim();
        if unit.is_empty() {
            Ok(None)
        } else {
            unit.parse().map(Some).map_err(|_| ())
        }
    };
    let mut units = spec.split(',');
    let first = units.next().ok_or(())?;
    let Some(second) = units.next() else {
        let size = bound(first)?.ok_or(())?;
        return Ok(SizeConstraint::fixed(size));
    };
    let min = bound(first)?.unwrap_or(0);
    let max = bound(second)?.unwrap_or(u16::MAX);
    let grow = match units.next() {
        None => 1.0,
        Some(third) => {
            let grow: f32 = third.trim().parse().map_err(|_| ())?;
            if !grow.is_finite() || grow < 0.0 {
                return Err(());
            }
            grow
        }
    };
    if units.next().is_some() {
        return Err(());
    }
    Ok(SizeConstraint::new(min, max, grow))
}

/// Space kept clear on the four sides of something: an element's *margins* (outside
/// it, within the area it is given) or its *padding* (inside its border, around its
/// content).  An element adds its margins to its constraints and its padding to the
/// constraints it calculates from its content, and keeps both clear when rendering.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Insets {
    /// The rows kept clear at the top.
    pub top: u16,
    /// The columns kept clear on the right.
    pub right: u16,
    /// The rows kept clear at the bottom.
    pub bottom: u16,
    /// The columns kept clear on the left.
    pub left: u16,
}

impl Insets {
    /// The left and right insets together.
    pub fn horizontal(&self) -> u16 {
        self.left.saturating_add(self.right)
    }

    /// The top and bottom insets together.
    pub fn vertical(&self) -> u16 {
        self.top.saturating_add(self.bottom)
    }

    /// The part of `area` inside the insets (empty if they don't fit).
    pub fn inset(&self, area: Rect) -> Rect {
        let width = area.width.saturating_sub(self.horizontal());
        let height = area.height.saturating_sub(self.vertical());
        if width == 0 || height == 0 {
            return Rect::default();
        }
        Rect::new(area.x + self.left, area.y + self.top, width, height)
    }
}

/// Parse insets, as given in an element's `margins` or `padding` property.
///
/// A number is the same inset on all four sides, rounded to the nearest integer.  A
/// string is a specification of one to four comma-separated units, each a decimal
/// integer or left out (which means `0`), with whitespace around the units ignored:
///
/// - One unit, which is required: all four sides (`"1"`).
/// - Two units: top and bottom, then left and right (`"1,2"`, `",2"`).
/// - Three units: top, then left and right, then bottom (`"1,2,3"`).
/// - Four units: top, right, bottom, left (`"1,2,3,4"`), as in CSS.
///
/// Null, or a string that is empty or all whitespace, is no value: `Ok(None)`.  Anything
/// else, including a number that doesn't fit a `u16`, is an error.  There is nothing
/// to say about an invalid value beyond that it is one, so the error type is `()`.
#[allow(clippy::result_unit_err)]
pub fn parse_insets(value: &PropValue<'_>) -> Result<Option<Insets>, ()> {
    if let PropValue::Number(n) = value {
        let all = round_cells(*n)?;
        return Ok(Some(Insets {
            top: all,
            right: all,
            bottom: all,
            left: all,
        }));
    }
    if is_blank(value) {
        return Ok(None);
    }
    let spec = value.as_str().ok_or(())?;
    let unit = |unit: &str| -> Result<Option<u16>, ()> {
        let unit = unit.trim();
        if unit.is_empty() {
            Ok(None)
        } else {
            unit.parse().map(Some).map_err(|_| ())
        }
    };
    let mut units = [None; 4];
    let mut count = 0;
    for (i, text) in spec.split(',').enumerate() {
        if i >= 4 {
            return Err(());
        }
        units[i] = unit(text)?;
        count = i + 1;
    }
    let u = |i: usize| units[i].unwrap_or(0);
    let (top, right, bottom, left) = match count {
        1 => {
            let all = units[0].ok_or(())?;
            (all, all, all, all)
        }
        2 => (u(0), u(1), u(0), u(1)),
        3 => (u(0), u(1), u(2), u(1)),
        4 => (u(0), u(1), u(2), u(3)),
        _ => return Err(()),
    };
    Ok(Some(Insets {
        top,
        right,
        bottom,
        left,
    }))
}

/// Whether `value` is no value: null, or a string that is empty or all whitespace.
fn is_blank(value: &PropValue<'_>) -> bool {
    value.is_null() || value.as_str().is_some_and(|s| s.trim().is_empty())
}

/// Parse a property whose value is a number of cells, such as a container's `gap`.
///
/// The value may be a number, which is rounded to the nearest integer, or a string
/// holding a decimal integer, with whitespace before and after it ignored.  Null, or a
/// string that is empty or all whitespace, is no value: `Ok(None)`.  Anything else,
/// including a negative number or one too large for a `u16`, is an error.  There is
/// nothing to say about an invalid value beyond that it is one, so the error type is
/// `()`.
#[allow(clippy::result_unit_err)]
pub fn parse_cells(value: &PropValue<'_>) -> Result<Option<u16>, ()> {
    match value {
        _ if is_blank(value) => Ok(None),
        PropValue::Number(n) => round_cells(*n).map(Some),
        _ => value
            .as_str()
            .ok_or(())?
            .trim()
            .parse()
            .map(Some)
            .map_err(|_| ()),
    }
}

/// How a container places its children in a direction, as specified in its `justify`
/// property (along its layout direction) or its `align` property (across it).
///
/// Extra space always goes first to the children with growth factors, in proportion
/// to them and up to their maximums (see [`allocate_space`]).  The justification says
/// where the children go when that doesn't fill the space.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Justify {
    /// Packed at the start (the top or the left).
    #[default]
    Start,
    /// Packed at the end (the bottom or the right).
    End,
    /// Packed in the middle.
    Center,
}

impl Justify {
    /// Where something of `size` cells goes within `extent` cells: the offset of its
    /// start, which puts the free space after it, before it, or around it.
    pub fn offset(self, extent: u16, size: u16) -> u16 {
        let free = extent.saturating_sub(size);
        match self {
            Justify::Start => 0,
            Justify::End => free,
            Justify::Center => free / 2,
        }
    }

    /// Place something with `constraint` within `extent` cells: the offset it starts
    /// at, and the size it gets.  It gets its minimum (as far as the extent goes) and,
    /// if it has a growth factor, the rest up to its maximum; the free space goes where
    /// this says.
    pub fn place(self, extent: u16, constraint: &SizeConstraint) -> (u16, u16) {
        let size = allocate_space(extent, std::slice::from_ref(constraint))[0];
        (self.offset(extent, size), size)
    }
}

/// Parse a justification, as given in a container's `justify` or `align` property: one
/// of the strings `start`, `end`, and `center`, with whitespace around it ignored.
///
/// Anything else, including null, is an error.  There is nothing to say about an
/// invalid value beyond that it is one, so the error type is `()`.
#[allow(clippy::result_unit_err)]
pub fn parse_justify(value: &PropValue<'_>) -> Result<Justify, ()> {
    match value.as_str().ok_or(())?.trim() {
        "start" => Ok(Justify::Start),
        "end" => Ok(Justify::End),
        "center" => Ok(Justify::Center),
        _ => Err(()),
    }
}

/// A number of cells given as a number: rounded to the nearest integer, which must fit
/// a `u16`.
fn round_cells(n: f64) -> Result<u16, ()> {
    let rounded = n.round();
    if rounded >= 0.0 && rounded <= f64::from(u16::MAX) {
        Ok(rounded as u16)
    } else {
        Err(())
    }
}

//=============================================================================
// Items
//=============================================================================

/// Break `text` into the lines it takes when rendered `width` columns wide: each of its
/// lines is wrapped at the spaces between words, and a word longer than the width is
/// broken across lines.  Runs of spaces between words collapse to one.
pub fn wrap_text(text: &str, width: u16) -> Vec<String> {
    let width = usize::from(width).max(1);
    let mut lines = Vec::new();
    for line in text.lines() {
        let mut current = String::new();
        let mut current_len = 0;
        for word in line.split_whitespace() {
            let word_len = word.chars().count();
            if current_len > 0 && current_len + 1 + word_len <= width {
                current.push(' ');
                current.push_str(word);
                current_len += 1 + word_len;
                continue;
            }
            if current_len > 0 {
                lines.push(std::mem::take(&mut current));
            }
            if word_len <= width {
                current.push_str(word);
                current_len = word_len;
            } else {
                // Break the word; the last piece starts the next line.
                let pieces: Vec<String> = word
                    .chars()
                    .collect::<Vec<_>>()
                    .chunks(width)
                    .map(|c| c.iter().collect())
                    .collect();
                let (last, full) = pieces.split_last().expect("at least one piece");
                lines.extend(full.iter().cloned());
                current_len = last.chars().count();
                current = last.clone();
            }
        }
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// The width constraint of a run of text: at least its longest word, at most its longest
/// line, and a share of what is left over, since it can wrap.
pub fn text_width(text: &str) -> SizeConstraint {
    let longest_word = text
        .split_whitespace()
        .map(|word| word.chars().count())
        .max()
        .unwrap_or(0) as u16;
    let longest_line = text
        .lines()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0) as u16;
    SizeConstraint::new(longest_word, longest_line, 1.0)
}

/// The width constraint of `item`: text takes its longest word to its longest line
/// (see [`wrap_text`]); an element reports its own.
pub fn item_width(item: &SlotItem, metrics: &TerminalMetrics) -> SizeConstraint {
    match item {
        SlotItem::Element(element) => element.layout_width(metrics),
        SlotItem::Text(text) => text_width(text),
    }
}

/// The height constraint of `item` when it is rendered `width` columns wide: text takes
/// exactly the lines it wraps to; an element reports its own.
pub fn item_height(item: &SlotItem, width: u16) -> SizeConstraint {
    match item {
        SlotItem::Element(element) => element.layout_height(width),
        SlotItem::Text(text) => SizeConstraint::fixed(wrap_text(text, width).len() as u16),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_parse_from_numbers_and_strings() {
        assert_eq!(parse_cells(&PropValue::Null), Ok(None));
        assert_eq!(parse_cells(&"".into()), Ok(None));
        assert_eq!(parse_cells(&"  ".into()), Ok(None));
        assert_eq!(parse_cells(&2.0.into()), Ok(Some(2)));
        assert_eq!(parse_cells(&2.5.into()), Ok(Some(3)));
        assert_eq!(parse_cells(&0.4.into()), Ok(Some(0)));
        assert_eq!(parse_cells(&" 7 ".into()), Ok(Some(7)));
        assert_eq!(parse_cells(&String::from("3").into()), Ok(Some(3)));
        assert_eq!(parse_cells(&(-1.0).into()), Err(()));
        assert_eq!(parse_cells(&70000.0.into()), Err(()));
        assert_eq!(parse_cells(&"1 2".into()), Err(()));
        assert_eq!(parse_cells(&"x".into()), Err(()));
        assert_eq!(parse_cells(&true.into()), Err(()));
    }

    #[test]
    fn justifications_place_within_an_extent() {
        let fixed = SizeConstraint::fixed(3);
        assert_eq!(Justify::Start.place(10, &fixed), (0, 3));
        assert_eq!(Justify::End.place(10, &fixed), (7, 3));
        assert_eq!(Justify::Center.place(10, &fixed), (3, 3));
        assert_eq!(Justify::Center.place(2, &fixed), (0, 2));
        // Something that grows takes the space, up to its maximum.
        assert_eq!(
            Justify::End.place(10, &SizeConstraint::new(3, 8, 1.0)),
            (2, 8)
        );
        assert_eq!(
            Justify::Center.place(10, &SizeConstraint::fill(1.0)),
            (0, 10)
        );
        assert_eq!(Justify::Start.offset(10, 4), 0);
        assert_eq!(Justify::End.offset(10, 4), 6);
        assert_eq!(Justify::Center.offset(10, 4), 3);
    }

    #[test]
    fn justifications_parse_from_their_names() {
        assert_eq!(parse_justify(&"start".into()), Ok(Justify::Start));
        assert_eq!(parse_justify(&" end ".into()), Ok(Justify::End));
        assert_eq!(
            parse_justify(&String::from("center").into()),
            Ok(Justify::Center)
        );
        for bad in ["", "middle", "Start", "stretch"] {
            assert_eq!(parse_justify(&bad.into()), Err(()), "{bad:?}");
        }
        assert_eq!(parse_justify(&PropValue::Null), Err(()));
        assert_eq!(parse_justify(&1.0.into()), Err(()));
    }

    #[test]
    fn insets_parse_in_their_four_forms_and_inset_an_area() {
        let m = |top, right, bottom, left| Insets {
            top,
            right,
            bottom,
            left,
        };
        let p = |value: PropValue<'_>| parse_insets(&value);
        assert_eq!(p("1".into()), Ok(Some(m(1, 1, 1, 1))));
        assert_eq!(p(" 1 , 2 ".into()), Ok(Some(m(1, 2, 1, 2))));
        assert_eq!(p(",2".into()), Ok(Some(m(0, 2, 0, 2))));
        assert_eq!(p("1,2,3".into()), Ok(Some(m(1, 2, 3, 2))));
        assert_eq!(p("1,2,3,4".into()), Ok(Some(m(1, 2, 3, 4))));
        assert_eq!(p(",,,".into()), Ok(Some(m(0, 0, 0, 0))));
        assert_eq!(p(2.4.into()), Ok(Some(m(2, 2, 2, 2))));
        // No value at all.
        assert_eq!(p(PropValue::Null), Ok(None));
        assert_eq!(p("".into()), Ok(None));
        assert_eq!(p(" ".into()), Ok(None));
        for bad in ["x", "1,2,3,4,5", "-1", "1 0"] {
            assert_eq!(parse_insets(&bad.into()), Err(()), "{bad:?}");
        }
        assert_eq!(parse_insets(&true.into()), Err(()));
        assert_eq!(parse_insets(&(-1.0).into()), Err(()));
        assert_eq!(
            m(1, 2, 3, 4).inset(Rect::new(0, 0, 10, 6)),
            Rect::new(4, 1, 4, 2)
        );
        assert_eq!(m(1, 2, 3, 4).inset(Rect::new(0, 0, 5, 6)), Rect::default());
    }

    #[test]
    fn specifications_parse_in_their_three_forms() {
        assert_eq!(
            parse_size_constraint(&"10".into()),
            Ok(SizeConstraint::fixed(10))
        );
        assert_eq!(
            parse_size_constraint(&9.5.into()),
            Ok(SizeConstraint::fixed(10))
        );
        assert_eq!(
            parse_size_constraint(&" 4 , 20 ".into()),
            Ok(SizeConstraint::new(4, 20, 1.0))
        );
        assert_eq!(
            parse_size_constraint(&"4,".into()),
            Ok(SizeConstraint::new(4, u16::MAX, 1.0))
        );
        assert_eq!(
            parse_size_constraint(&",20".into()),
            Ok(SizeConstraint::new(0, 20, 1.0))
        );
        assert_eq!(
            parse_size_constraint(&",,2".into()),
            Ok(SizeConstraint::new(0, u16::MAX, 2.0))
        );
        assert_eq!(
            parse_size_constraint(&"4,,0.5".into()),
            Ok(SizeConstraint::new(4, u16::MAX, 0.5))
        );
        assert_eq!(
            parse_size_constraint(&"4,20,0".into()),
            Ok(SizeConstraint::new(4, 20, 0.0))
        );
        assert_eq!(
            parse_size_constraint(&",".into()),
            Ok(SizeConstraint::fill(1.0))
        );
        for bad in [
            "", "x", "1 0", "1,2,", "1,2,-1", "1,2,nan", "1,2,3,4", "-1", "70000",
        ] {
            assert_eq!(parse_size_constraint(&bad.into()), Err(()), "{bad:?}");
        }
        assert_eq!(parse_size_constraint(&PropValue::Null), Err(()));
        assert_eq!(parse_size_constraint(&false.into()), Err(()));
        assert_eq!(parse_size_constraint(&70000.0.into()), Err(()));
    }

    #[test]
    fn text_wraps_between_words_and_breaks_long_ones() {
        assert_eq!(wrap_text("hello big world", 11), ["hello big", "world"]);
        assert_eq!(wrap_text("hello big world", 15), ["hello big world"]);
        assert_eq!(wrap_text("hello  world", 5), ["hello", "world"]);
        assert_eq!(wrap_text("abcdefgh ij", 3), ["abc", "def", "gh", "ij"]);
        assert_eq!(wrap_text("a\n\nb", 10), ["a", "", "b"]);
        assert_eq!(wrap_text("", 10), [""]);
    }

    #[test]
    fn text_items_can_narrow_to_their_longest_word_and_grow_in_height() {
        let item = SlotItem::Text("ab cdef\ngh".into());
        assert_eq!(
            item_width(&item, &TerminalMetrics::default()),
            SizeConstraint::new(4, 7, 1.0)
        );
        assert_eq!(item_height(&item, 80), SizeConstraint::fixed(2));
        assert_eq!(item_height(&item, 4), SizeConstraint::fixed(3));
    }

    #[test]
    fn minimums_come_first_in_order_as_far_as_the_space_goes() {
        let c = [
            SizeConstraint::fixed(3),
            SizeConstraint::fixed(4),
            SizeConstraint::fixed(5),
        ];
        assert_eq!(allocate_space(12, &c), [3, 4, 5]);
        assert_eq!(allocate_space(8, &c), [3, 4, 1]);
        assert_eq!(allocate_space(0, &c), [0, 0, 0]);
    }

    #[test]
    fn leftover_space_is_shared_in_proportion_to_growth() {
        let c = [
            SizeConstraint::fixed(2),
            SizeConstraint::fill(1.0),
            SizeConstraint::fill(3.0),
        ];
        assert_eq!(allocate_space(10, &c), [2, 2, 6]);
        assert_eq!(allocate_space(2, &c), [2, 0, 0]);
    }

    #[test]
    fn growth_stops_at_the_maximum_and_the_rest_goes_to_the_others() {
        let c = [SizeConstraint::new(0, 3, 1.0), SizeConstraint::fill(1.0)];
        assert_eq!(allocate_space(10, &c), [3, 7]);
        // Nothing left to grow: the space stays unused.
        let c = [SizeConstraint::new(1, 2, 1.0), SizeConstraint::fixed(1)];
        assert_eq!(allocate_space(10, &c), [2, 1]);
    }

    #[test]
    fn rounding_leftovers_are_handed_out_one_cell_at_a_time() {
        let c = [SizeConstraint::fill(1.0); 3];
        assert_eq!(allocate_space(10, &c), [4, 3, 3]);
        assert_eq!(allocate_space(11, &c), [4, 4, 3]);
    }

    #[test]
    fn a_margin_widens_the_bounds_but_not_the_growth() {
        assert_eq!(
            SizeConstraint::new(1, 4, 2.0).with_margin(1, 2),
            SizeConstraint::new(4, 7, 2.0)
        );
        assert_eq!(SizeConstraint::fill(1.0).with_margin(1, 1).max, u16::MAX);
    }

    #[test]
    fn sum_adds_and_covering_takes_the_largest() {
        let items = [
            SizeConstraint::new(1, 4, 1.0),
            SizeConstraint::new(2, 3, 2.0),
        ];
        assert_eq!(sum(&items), SizeConstraint::new(3, 7, 2.0));
        assert_eq!(covering(&items), SizeConstraint::new(2, 4, 2.0));
        assert_eq!(sum(&[SizeConstraint::fill(1.0); 2]).max, u16::MAX);
    }
}
