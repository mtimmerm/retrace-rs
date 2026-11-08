//! How every default widget applies the standard size properties: the `width` and
//! `height` properties override the calculated constraints and include the padding,
//! the `margins` are added on top, and both margins and padding are kept clear when
//! rendering.

use ratatui::layout::Rect;

use crate::constraints::SizeConstraint;
use crate::widget::ElementWidgetBase;

/// The element's width constraint around content with constraint `content`: the
/// `width` property if it is set, otherwise the content plus the padding; plus the
/// margins either way.
pub fn outer_width(base: &ElementWidgetBase, content: SizeConstraint) -> SizeConstraint {
    let padding = base.padding();
    let margins = base.margins();
    base.get_width_prop()
        .unwrap_or_else(|| content.with_margin(padding.left, padding.right))
        .with_margin(margins.left, margins.right)
}

/// The element's height constraint around content with constraint `content`: the
/// `height` property if it is set, otherwise the content plus the padding; plus the
/// margins either way.
pub fn outer_height(base: &ElementWidgetBase, content: SizeConstraint) -> SizeConstraint {
    let padding = base.padding();
    let margins = base.margins();
    base.get_height_prop()
        .unwrap_or_else(|| content.with_margin(padding.top, padding.bottom))
        .with_margin(margins.top, margins.bottom)
}

/// The columns the content gets when the element is `width` wide: less the margins
/// and padding.
pub fn inner_width(base: &ElementWidgetBase, width: u16) -> u16 {
    width
        .saturating_sub(base.margins().horizontal())
        .saturating_sub(base.padding().horizontal())
}

/// The area the content gets when the element is rendered into `area`: inside the
/// margins and padding.
pub fn inner_area(base: &ElementWidgetBase, area: Rect) -> Rect {
    base.padding().inset(base.margins().inset(area))
}
