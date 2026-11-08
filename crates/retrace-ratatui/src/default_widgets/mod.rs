//! The widgets that ship with the crate, for the standard element interfaces.
//!
//! [`register_default_widgets`] registers a factory for each `iface`/`style` below, so
//! that an application written against the standard design system
//! ([`StandardElementDS`](retrace::standard_elements::StandardElementDS)) can use them
//! all by choosing a style, and tune them with properties set through
//! [`init_prop`](retrace::standard_controls::DisplayControl::init_prop).  Every widget
//! honours the standard layout properties (`width`, `height`, `margins`, and
//! `padding`; see the [widget module](crate::widget)), and the containers the `gap`,
//! `justify`, and `align` properties.
//!
//! | Interface | Styles | Module |
//! |---|---|---|
//! | `icon` | the names in [`icon::ICONS`] | [`icon`] |
//! | `display` | `rule`, `vrule`, `spacer` | [`display`] |
//! | `stringFormatter` | `text`, `heading`, `dim`, `code` | [`string_formatter`] |
//! | `numberFormatter` | `integer`, `decimal`, `percent`, `gauge` | [`number_formatter`] |
//! | `container` | `box`, `panel` (`row`, `col`, and `stack` come with the host) | [`containers`] |
//! | `image` | `alt` | [`image`] |
//! | `list` | `plain`, `bullets`, `numbered` | [`list`] |
//! | `page` | `pager`, `dots` | [`page`] |
//! | `expander` | `section` | [`expander`] |
//! | `button` | `primary`, `secondary`, `bare`, `link` | [`button`] |
//! | `booleanInput` | `checkbox`, `switch`, `toggle` | [`boolean_input`] |
//! | `numberInput` | `field`, `spinner`, `slider` | [`number_input`] |
//! | `stringInput` | `text`, `password`, `multiline` | [`string_input`] |
//! | `selectionGroup`, `selectionOption` | `radio`, `checklist`, `tabs`, `segmented` | [`selection`] |
//!
//! The widgets share a [`Theme`] for their styles and symbols, the input widgets a
//! [`field`] frame for their label, help, and error text (placed by the `label_pos`
//! property), and the interactive ones the [`control`] conventions: a control takes
//! the focus when it is enabled and the application listens for something from it,
//! Enter or Space activates it, and a left mouse press focuses and activates it.
//! Printable keys type into text inputs, and the arrow keys move within a widget that
//! uses them (an editor, a spinner, a slider, or a pager) and the focus otherwise.
//!
//! The `gallery` example (`cargo run -p retrace-ratatui --example gallery`) shows every
//! style of every interface, with its source organized by interface.

pub mod boolean_input;
pub mod button;
pub mod containers;
pub mod control;
pub mod display;
pub mod expander;
pub mod field;
pub mod icon;
pub mod image;
pub mod list;
pub mod number_formatter;
pub mod number_input;
pub mod page;
pub mod selection;
pub mod spacing;
pub mod string_formatter;
pub mod string_input;
pub mod text;
pub mod text_edit;
pub mod theme;

use std::sync::Arc;

use crate::host::RatatuiUiHost;
pub use theme::{Symbols, Theme};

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
    image::register(host, &theme);
    list::register(host, &theme);
    page::register(host, &theme);
    expander::register(host, &theme);
    button::register(host, &theme);
    boolean_input::register(host, &theme);
    number_input::register(host, &theme);
    string_input::register(host, &theme);
    selection::register(host, &theme);
}
