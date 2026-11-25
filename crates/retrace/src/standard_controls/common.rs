//! What the standard controls' element-based implementations share: the standard
//! properties, slots, and messages, and helpers.
//!
//! See the crate documentation for an overview.

use std::sync::Arc;

use crate::core::ChildPosition;
use crate::element::{DisplayOnlyElementNode, ElementNodeImpl};
use crate::prop_value::PropValue;

/// Property: the ID of an interactive component.
pub const PROP_ID: &str = "id";
/// Property: the value of a formatter or input.
pub const PROP_VALUE: &str = "value";
/// Property: the source or identifier of an image.
pub const PROP_SRC: &str = "src";
/// Property: whether an interactive component is enabled.
pub const PROP_ENABLED: &str = "enabled";
/// Property: whether an input requires a value.
pub const PROP_REQUIRED: &str = "required";
/// Property: the smallest value a number input can hold.
pub const PROP_MIN_VALUE: &str = "minValue";
/// Property: the largest value a number input can hold.
pub const PROP_MAX_VALUE: &str = "maxValue";
/// Property: the number of pages of a page component.
pub const PROP_PAGE_COUNT: &str = "pageCount";
/// Property: the current (zero-based) page number of a page component.
pub const PROP_PAGE_NUMBER: &str = "pageNumber";
/// Property: whether an expander's content is shown.
pub const PROP_EXPANDED: &str = "expanded";
/// Property: a window's title.  Containers with titles use [`SLOT_TITLE`] instead.
pub const PROP_TITLE: &str = "title";
/// Slot: the title for content.
pub const SLOT_TITLE: &str = "title";
/// Slot: a description for assistive technologies, captions, and tool tips.
pub const SLOT_DESCRIPTION: &str = "description";
/// Slot: an image's alternative content.
pub const SLOT_ALT: &str = "alt";
/// Slot: the current page of a page component.
pub const SLOT_CURRENT_PAGE: &str = "currentPage";
/// Slot: the previous page of a page component.
pub const SLOT_PREV_PAGE: &str = "prevPage";
/// Slot: the next page of a page component.
pub const SLOT_NEXT_PAGE: &str = "nextPage";
/// Slot: the label of a button, expander, or input.
pub const SLOT_LABEL: &str = "label";
/// Slot: a button's badge.
pub const SLOT_BADGE: &str = "badge";
/// Slot: a button's icon.
pub const SLOT_ICON: &str = "icon";
/// Slot: an input's help text.
pub const SLOT_HELP: &str = "help";
/// Slot: an input's error message.
pub const SLOT_ERROR: &str = "error";
/// Slot: a string input's placeholder.
pub const SLOT_PLACEHOLDER: &str = "placeholder";
/// Input message name for key press events.  The associated value is defined
/// by the presenter, but unless there's a good reason to use something different,
/// It should be a sequence of one or more W3C "key atttribute values" separated
/// by `+`.  First zero or more different modifiers in W3C KeyboardEvent property
/// order, followed by a single non-modifier key.
pub const MSG_KEY: &str = "key";
/// Control message that asks an element to take the input focus.  It has no value.
///
/// A window takes it by activating the window that contains it, if it isn't the main
/// window and the presenter can, and giving the focus to the appropriate control in
/// its content: typically, the control in the window that already has the focus keeps
/// it, and otherwise the first control in the tab order takes it.  Other elements take
/// the focus themselves.  See [`WindowControl::take_focus`](crate::WindowControl::take_focus),
/// [`ButtonControl::take_focus`](crate::ButtonControl::take_focus), and
/// [`InputControl::take_focus`](crate::InputControl::take_focus).
pub const MSG_FOCUS: &str = "focus";

/// Place a [`DisplayOnlyElementNode`] with the given interface and style at `site`,
/// reusing the one already there if it matches; `None` if `site` is ignored.
pub(super) fn display_only(
    site: &dyn ChildPosition,
    iface: &'static str,
    style: &'static str,
) -> Option<Arc<DisplayOnlyElementNode>> {
    site.check(
        |old: &DisplayOnlyElementNode| {
            let base = old.base();
            if base.iface() == iface && base.style() == style {
                base.reset();
                true
            } else {
                false
            }
        },
        |ctx| DisplayOnlyElementNode::new(ctx.clone(), iface, style),
    )
}

/// A page count or number as a protocol value.
pub(super) fn number(n: usize) -> PropValue<'static> {
    PropValue::Number(n as f64)
}
