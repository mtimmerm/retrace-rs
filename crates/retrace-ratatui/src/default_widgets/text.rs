//! Helpers for the text in slots: labels, help, errors, and the like, which the default
//! widgets show as text.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use crate::constraints::{SizeConstraint, text_width, wrap_text};
use crate::widget::{ElementWidgetBase, SlotItem};

/// The text in the named slot: its runs of text joined, with any child elements left
/// out.
pub fn slot_text(base: &ElementWidgetBase, slot: &str) -> String {
    base.slot_items(slot)
        .iter()
        .filter_map(|item| match item {
            SlotItem::Text(text) => Some(&**text),
            SlotItem::Element(_) => None,
        })
        .collect()
}

/// The width of a string in cells.
pub fn width_of(text: &str) -> u16 {
    u16::try_from(text.chars().count()).unwrap_or(u16::MAX)
}

/// The width of the longest line of `text`, in cells.
pub fn longest_line(text: &str) -> u16 {
    text.lines().map(width_of).max().unwrap_or(0)
}

/// The number of rows `text` takes when wrapped to `width` columns: none if it is
/// empty.
pub fn wrapped_height(text: &str, width: u16) -> u16 {
    if text.is_empty() {
        0
    } else {
        u16::try_from(wrap_text(text, width).len()).unwrap_or(u16::MAX)
    }
}

/// The width constraint of `text` as a wrappable run: nothing if it is empty.
pub fn wrapped_width(text: &str) -> SizeConstraint {
    if text.is_empty() {
        SizeConstraint::fixed(0)
    } else {
        text_width(text)
    }
}

/// Draw `text` wrapped into `area`, in `style`.
pub fn render_wrapped(text: &str, area: Rect, buf: &mut Buffer, style: Style) {
    if area.is_empty() {
        return;
    }
    for (row, line) in wrap_text(text, area.width).iter().enumerate() {
        let Ok(row) = u16::try_from(row) else {
            break;
        };
        if row >= area.height {
            break;
        }
        buf.set_stringn(area.x, area.y + row, line, usize::from(area.width), style);
    }
}

/// Draw `text` on one line into `area`, cut to the width, in `style`.
pub fn render_line(text: &str, area: Rect, buf: &mut Buffer, style: Style) {
    if area.is_empty() {
        return;
    }
    buf.set_stringn(area.x, area.y, text, usize::from(area.width), style);
}
