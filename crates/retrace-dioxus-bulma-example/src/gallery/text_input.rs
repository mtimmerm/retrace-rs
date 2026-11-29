//! Text inputs: a native `<input>` with Bulma's `input` class, in a style for each of
//! its types, and a native `<textarea>` with Bulma's `textarea` class, in the
//! `multiline` style.
//!
//! One input of the chosen style, whose slots and properties can be changed, shows what
//! the user types.  The input holds its own value, so the demo needs no state.

use std::sync::Arc;

use retrace_core::{
    DisplayControlExt, EncapsulatedComponent, SelectionControlExt, SiteRef, StandardDS,
};

use crate::design_system::{
    AppDS, INPUT_PROP_ROUNDED, INPUT_PROP_SIZE, INPUT_STYLES, STRING_STYLE_MULTILINE,
    TEXTAREA_PROP_FIXED_SIZE, TEXTAREA_PROP_ROWS, TEXTAREA_PROP_SIZE,
};

/// Bulma's sizes of a text input.
const SIZES: [&str; 4] = ["small", "normal", "medium", "large"];

/// The text input demo.
pub struct TextInputDemo {
    /// The design system the demo is built with.
    ds: Arc<AppDS>,
}

impl TextInputDemo {
    /// A text input demo, built with the design system `ds`.
    pub fn new(ds: Arc<AppDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for TextInputDemo {
    fn at(&self, site: SiteRef) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A text input holds a string that the user types.  Its style is its type, \
             like text or password, or multiline for a text area.",
        );
        // Reserve the showcase's place first; it is filled in once the controls below
        // it have been read.
        let showcase = ds.section(column.next(), "The input");

        // Each of the input's slots has a field of its own.
        let slots = ds.section(column.next(), "Slots");
        let row = ds.row(slots.next(), 16.0);
        let label = ds.text_field(row.next(), "label", "Label", "Name");
        let placeholder = ds.text_field(row.next(), "placeholder", "Placeholder", "Ada Lovelace");
        let row = ds.row(slots.next(), 16.0);
        let help = ds.text_field(row.next(), "help", "Help", "Your full name");
        let error = ds.text_field(row.next(), "error", "Error", "");
        let description = ds.text_field(
            slots.next(),
            "description",
            "Description (a tooltip, for assistive technologies)",
            "The name to address you by",
        );

        let props = ds.section(column.next(), "Properties");
        let mut styles = INPUT_STYLES.to_vec();
        styles.push(STRING_STYLE_MULTILINE);
        let style = ds.choice_field(props.next(), "style", "Style", &styles, "text");
        let size = ds.choice_field(props.next(), "size", "Size", &SIZES, "normal");
        let row = ds.row(props.next(), 24.0);
        let rounded = ds.checkbox_field(row.next(), "rounded", "Rounded (an input)", false);
        let fixed = ds.checkbox_field(row.next(), "fixed", "Fixed size (a text area)", false);
        let required = ds.checkbox_field(row.next(), "required", "Required", false);
        let enabled = ds.checkbox_field(row.next(), "enabled", "Enabled", true);

        // A choice group always has a choice, but falling back to the default costs
        // nothing.
        let style = style.first_chosen(&styles).unwrap_or("text");
        let size = size.first_chosen(&SIZES).unwrap_or("normal");

        // The input.  Choosing another style replaces it, and the new one starts with
        // the default value again: a standard control is only reused at its site if its
        // style is the same.  So does changing whether it is required, which is fixed
        // when it is made.
        let input = ds.string_input(
            showcase.next(),
            style,
            "name",
            required.value() == Some(true),
            "",
        );
        label.with_value(&mut |label| input.label().text(label));
        // An empty slot is blanked, since a slot keeps its content until the build
        // changes it.  The placeholder and description are slots too: the widget shows
        // their text as the HTML element's attributes.
        for (field, slot) in [
            (&placeholder, input.placeholder()),
            (&description, input.description()),
            (&help, input.help()),
            (&error, input.error()),
        ] {
            field.with_value(&mut |text| {
                if text.is_empty() {
                    slot.blank();
                } else {
                    slot.text(text);
                }
            });
        }
        input.set_enabled(enabled.value() == Some(true));
        // The text area and the input have properties of their own, with constants of
        // their own, even where they have the same names.
        if style == STRING_STYLE_MULTILINE {
            input.set_str(TEXTAREA_PROP_SIZE, size);
            input.set_bool(TEXTAREA_PROP_FIXED_SIZE, fixed.value() == Some(true));
            input.init_number(TEXTAREA_PROP_ROWS, 4.0);
        } else {
            input.set_str(INPUT_PROP_SIZE, size);
            input.set_bool(INPUT_PROP_ROUNDED, rounded.value() == Some(true));
        }

        // Asking whether the user changed it is what makes the presenter report what
        // they type; the value is the input's own state.
        input.is_changed();
        let row = ds.row(showcase.next(), 8.0);
        if ds.sec_button(row.next(), "clear", "Clear").is_clicked() {
            // The application sets the value; the input shows it.
            input.set_value(String::new());
        }
        input.with_value(&mut |value| {
            ds.note(row.next(), &format!("Value: {value:?}"));
        });
    }
}
