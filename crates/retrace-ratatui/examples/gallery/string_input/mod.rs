//! The `stringInput` interface: `text`, `password`, and `multiline`.
//!
//! Each style edits its own text, which is echoed below as it is typed.  The inputs
//! hold their own text, so the demo needs no state.

use std::sync::Arc;

use retrace::components::EncapsulatedComponent;
use retrace::core::ChildPosition;
use retrace::standard_controls::{DisplayControlExt, SelectionControlExt, StandardDS};

use crate::common::GalleryDS;

const LABEL_POSITIONS: [&str; 3] = ["top", "left", "right"];
const DEFAULT_LABEL_POS: &str = "top";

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
        let column = site.fragment();
        ds.note(
            column.next(),
            "A string input edits text; the cursor shows where typing goes.",
        );
        let showcase = ds.section(column.next(), "Styles");
        // Reserve places for the inputs, which are built after the controls that
        // configure them and the buttons that change them.
        let single_line = ds.row(showcase.next(), 2);
        let multi_line = showcase.next().fragment();

        let row = ds.row(showcase.next(), 2);
        let fill = ds
            .sec_button(row.next(), "fill", "Fill in samples")
            .is_clicked();
        let clear = ds.sec_button(row.next(), "clear", "Clear all").is_clicked();

        let props = ds.section(column.next(), "Properties");
        let label_pos = ds.choice_field(
            props.next(),
            "label_pos",
            "Label position",
            &LABEL_POSITIONS,
            DEFAULT_LABEL_POS,
        );
        let placeholder = ds.text_field(props.next(), "placeholder", "Placeholder", "Type here");
        let row = ds.row(props.next(), 3);
        let required = ds.checkbox_field(row.next(), "required", "Required", false);
        let enabled = ds.checkbox_field(row.next(), "enabled", "Enabled", true);

        // The inputs.
        let required = required.value() == Some(true);
        let text = ds.string_input(single_line.next(), "text", "text", required, "");
        text.label().text("Text");
        placeholder.with_value(&mut |placeholder| text.placeholder().text(placeholder));
        let password = ds.string_input(single_line.next(), "password", "password", required, "");
        password.label().text("Password");
        password.placeholder().text("Secret");
        let notes = ds.string_input(
            multi_line.next(),
            "multiline",
            "notes",
            required,
            "Roses are red,\nviolets are blue.",
        );
        notes.label().text("Notes");
        notes.init_number("height", 6.0);
        let samples = ["Sample text", "hunter2", "One line.\nAnother line."];
        for (input, sample) in [&text, &password, &notes].into_iter().zip(samples) {
            input.set_enabled(enabled.value() == Some(true));
            let pos = label_pos
                .first_chosen(&LABEL_POSITIONS)
                .unwrap_or(DEFAULT_LABEL_POS);
            input.set_str("label_pos", pos);
            // The default value only applied when the input was made; from the
            // application's side, the text is changed with `set_value`.
            if fill {
                input.set_value(sample.to_owned());
            } else if clear {
                input.set_value(String::new());
            }
        }

        // Measure the password and notes in place, rather than cloning their text.
        let (mut characters, mut lines) = (0, 0);
        password.with_value(&mut |password| characters = password.chars().count());
        notes.with_value(&mut |notes| lines = notes.lines().count());
        ds.note(
            showcase.next(),
            &format!(
                "Text {:?}, password of {characters} characters, notes of {lines} lines",
                text.value(),
            ),
        );
    }
}
