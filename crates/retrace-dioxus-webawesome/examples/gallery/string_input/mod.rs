//! Text inputs: `<wa-input>`, in a style for each of its types, and `<wa-textarea>`, in
//! the `multiline` style.
//!
//! One input of the chosen style, whose content and properties can be changed, shows
//! what the user types.  The input holds its own value, so the demo needs no state.

use std::sync::Arc;

use retrace::{
    ChildPosition, DisplayControlExt, EncapsulatedComponent, SelectionControlExt, StandardDS,
};
use retrace_dioxus_webawesome::{
    INPUT_PROP_APPEARANCE, INPUT_PROP_PASSWORD_TOGGLE, INPUT_PROP_PILL, INPUT_PROP_SIZE,
    INPUT_PROP_WITH_CLEAR, INPUT_STYLES, STRING_INPUT_STYLE_MULTILINE, TEXTAREA_PROP_APPEARANCE,
    TEXTAREA_PROP_SIZE,
};

use crate::common::GalleryDS;

/// Web Awesome's appearances of a text input.
const APPEARANCES: [&str; 3] = ["outlined", "filled", "filled-outlined"];

pub struct StringInputDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl StringInputDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for StringInputDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = ds.column(site, 16.0);
        ds.note(
            column.next(),
            "A text input holds a string that the user types.  Its style is its type, \
             like text or password, or multiline for a text area.",
        );
        let showcase = ds.section(column.next(), "The input");

        let props = ds.section(column.next(), "Properties");
        let mut styles = INPUT_STYLES.to_vec();
        styles.push(STRING_INPUT_STYLE_MULTILINE);
        let style = ds.choice_field(props.next(), "style", "Style", &styles, "text");
        let row = ds.row(props.next(), 16.0);
        let label = ds.text_field(row.next(), "label", "Label", "Name");
        let placeholder = ds.text_field(row.next(), "placeholder", "Placeholder", "Ada Lovelace");
        let row = ds.row(props.next(), 16.0);
        let help = ds.text_field(row.next(), "help", "Help", "Your full name");
        let error = ds.text_field(row.next(), "error", "Error", "");
        let description = ds.text_field(
            props.next(),
            "description",
            "Description (a tooltip, for assistive technologies)",
            "The name to address you by",
        );
        let appearance = ds.choice_field(
            props.next(),
            "appearance",
            "Appearance",
            &APPEARANCES,
            "outlined",
        );
        let size = ds.choice_field(props.next(), "size", "Size", &["s", "m", "l"], "m");
        let row = ds.row(props.next(), 24.0);
        let pill = ds.checkbox_field(row.next(), "pill", "Pill", false);
        let clear = ds.checkbox_field(row.next(), "clear", "Clear button", false);
        let required = ds.checkbox_field(row.next(), "required", "Required", false);
        let enabled = ds.checkbox_field(row.next(), "enabled", "Enabled", true);

        let style = style.first_chosen(&styles).unwrap_or("text");
        let appearance = appearance.first_chosen(&APPEARANCES).unwrap_or("outlined");
        let size = size.first_chosen(&["s", "m", "l"]).unwrap_or("m");

        // The input.  Choosing another style replaces it, and the new one starts with
        // the default value again: a standard control is only reused at its site if its
        // style is the same ("Identity is the site").  So is changing whether it is
        // required, which is fixed when it is made.
        let input = ds.string_input(
            showcase.next(),
            style,
            "name",
            required.value() == Some(true),
            "",
        );
        label.with_value(&mut |label| input.label().text(label));
        // An empty slot is blanked, since a slot keeps its content ("Slots keep their
        // content").  The placeholder and description are slots too: the widget shows
        // their text as the component's attributes.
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
        if style == STRING_INPUT_STYLE_MULTILINE {
            input.set_str(TEXTAREA_PROP_APPEARANCE, appearance);
            input.set_str(TEXTAREA_PROP_SIZE, size);
        } else {
            input.set_str(INPUT_PROP_APPEARANCE, appearance);
            input.set_str(INPUT_PROP_SIZE, size);
            input.set_bool(INPUT_PROP_PILL, pill.value() == Some(true));
            input.set_bool(INPUT_PROP_WITH_CLEAR, clear.value() == Some(true));
            input.set_bool(INPUT_PROP_PASSWORD_TOGGLE, true);
        }

        // Asking whether the user changed it is what makes the presenter report what
        // they type ("Asking is listening"); the value is the input's own state.
        input.is_changed();
        let row = ds.row(showcase.next(), 8.0);
        let clear_value = ds.sec_button(row.next(), "reset", "Clear").is_clicked();
        if clear_value {
            // The application sets the value; the input shows it.
            input.set_value(String::new());
        }
        input.with_value(&mut |value| {
            ds.note(row.next(), &format!("Value: {value:?}"));
        });
    }
}
