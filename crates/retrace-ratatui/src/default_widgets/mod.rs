//! The widgets that ship with the crate, for the standard element interfaces.
//!
//! [`register_default_widgets`] registers a factory for each `iface`/`style` below, so
//! that an application written against the standard design system
//! ([`StandardElementDS`](retrace_core::StandardElementDS)) can use them all by choosing a
//! style, and tune them with properties set through
//! [`init_prop`](retrace_core::DisplayControl::init_prop).  Every widget honours the standard
//! layout properties (`width`, `height`, `margins`, and `padding`; see
//! [below](#layout-properties)), and the containers the `gap`, `justify`, and `align`
//! properties.
//!
//! | Interface | Styles | Widget |
//! |---|---|---|
//! | `icon` | the names in [`ICONS`] | [`Icon`] |
//! | `display` | `rule`, `vrule`, `spacer` | [`Display`] |
//! | `stringFormatter` | `text`, `heading`, `dim`, `code` | [`StringFormatter`] |
//! | `numberFormatter` | `integer`, `decimal`, `percent`, `gauge` | [`NumberFormatter`] |
//! | `window` | `panel`, `layer`, `popup` | [`Window`] |
//! | `container` | `box`, `panel` (`row`, `col`, and `stack` come with the host) | [`BoxContainer`] |
//! | `image` | `alt` | [`Image`] |
//! | `list` | `plain`, `bullets`, `numbered` | [`List`] |
//! | `pagenum` | `pager`, `dots` | [`PageNum`] |
//! | `expander` | `section` | [`Expander`] |
//! | `button` | `primary`, `secondary`, `bare`, `link` | [`Button`] |
//! | `booleanInput` | `checkbox`, `switch`, `toggle` | [`BooleanInput`] |
//! | `numberInput` | `field`, `spinner`, `slider` | [`NumberInput`] |
//! | `stringInput` | `text`, `password`, `multiline` | [`StringInput`] |
//! | `selection+`, `selection` | `radio`, `checklist`, `tabs`, `segmented` | [`SelectionGroup`], [`SelectionOption`] |
//!
//! The widgets share a [`Theme`] for their styles and symbols, the input widgets a
//! [field frame](#the-field-frame) for their label, help, and error text, and the
//! interactive ones the [`Control`] conventions: a control takes the focus when it is
//! enabled and the application listens for something from it, Enter or Space activates
//! it, and a left mouse press focuses and activates it.  Printable keys type into text
//! inputs (edited with a [`TextEdit`]), and the arrow keys move within a widget that uses
//! them (an editor, a spinner, a slider, or a pager) and the focus otherwise.
//!
//! The `gallery` example (`cargo run -p retrace-ratatui --example gallery`) shows every
//! style of every interface, with its source organized by interface.
//!
//! # Layout properties
//!
//! How every default widget applies the standard size properties: the `width` and
//! `height` properties override the calculated constraints and include the padding,
//! the `margins` are added on top, and both margins and padding are kept clear when
//! rendering.
//!
//! # The field frame
//!
//! Every input widget (Boolean, number, string, and selection option) has the same
//! slots around its control: a [`label`](retrace_core::SLOT_LABEL), [`help`](retrace_core::SLOT_HELP) text, and an
//! [`error`](retrace_core::SLOT_ERROR) message, shown as text.  [`FieldParts`] gathers them, with the
//! element's [`required`](retrace_core::PROP_REQUIRED) flag, and lays them out around the control
//! according to the element's `label_pos` property.
//!
//! # Selection groups
//!
//! A group and its options are separate elements: the options are the children of the
//! group's main slot, each a [`SelectionOption`] whose look follows the group's style
//! (the element layer gives the options the group's style).  Whether only one option
//! may be selected is up to the element layer: when it is, the
//! [standard elements](retrace_core#standard-elements) turn the other options off after the
//! user selects one, and set their values like any other.  The widgets only show the
//! options' values and report the user's changes to them.
//!

pub(crate) mod boolean_input;
pub(crate) mod button;
pub(crate) mod containers;
pub(crate) mod control;
pub(crate) mod display;
pub(crate) mod expander;
pub(crate) mod field;
pub(crate) mod icon;
pub(crate) mod image;
pub(crate) mod list;
pub(crate) mod number_formatter;
pub(crate) mod number_input;
pub(crate) mod page_num;
pub(crate) mod selection;
pub(crate) mod spacing;
pub(crate) mod string_formatter;
pub(crate) mod string_input;
pub(crate) mod text;
pub(crate) mod text_edit;
pub(crate) mod theme;
pub(crate) mod window;

use std::sync::Arc;

use crate::host::RatatuiUiHost;
pub use boolean_input::*;
pub use button::*;
pub use containers::*;
pub use control::*;
pub use display::*;
pub use expander::*;
pub use field::*;
pub use icon::*;
pub use image::*;
pub use list::*;
pub use number_formatter::*;
pub use number_input::*;
pub use page_num::*;
pub use selection::*;
pub use spacing::*;
pub use string_formatter::*;
pub use string_input::*;
pub use text::*;
pub use text_edit::*;
pub use theme::*;
pub use window::*;

/// Register the default widgets with `host`, in the default [`Theme`].
pub fn register_default_widgets(host: &mut RatatuiUiHost) {
    register_default_widgets_with_theme(host, Arc::new(Theme::default()));
}

/// Register the default widgets with `host`, drawn in `theme`.
pub fn register_default_widgets_with_theme(host: &mut RatatuiUiHost, theme: Arc<Theme>) {
    icon::register(host, &theme);
    display::register(host, &theme);
    string_formatter::register(host, &theme);
    number_formatter::register(host, &theme);
    containers::register(host, &theme);
    window::register(host, &theme);
    image::register(host, &theme);
    list::register(host, &theme);
    page_num::register(host, &theme);
    expander::register(host, &theme);
    button::register(host, &theme);
    boolean_input::register(host, &theme);
    number_input::register(host, &theme);
    string_input::register(host, &theme);
    selection::register(host, &theme);
}
