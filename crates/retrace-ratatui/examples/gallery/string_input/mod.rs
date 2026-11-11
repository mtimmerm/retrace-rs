//! The `stringInput` interface: `text`, `password`, and `multiline`.
//!
//! Each style edits its own text, which is echoed below as it is typed.  The inputs
//! hold their own text, so the demo needs no state.

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, GalleryDS};

const LABEL_POSITIONS: [&str; 3] = ["top", "left", "right"];

pub struct StringInputDemo;

impl Demo for StringInputDemo {
    fn iface(&self) -> &'static str {
        "stringInput"
    }

    fn blurb(&self) -> &'static str {
        "A string input edits text; the cursor shows where typing goes."
    }

    fn build(&self, ds: &GalleryDS, site: &dyn ChildPosition) {
        let column = site.fragment();
        let showcase = ds.section(column.next(), "Styles");
        // Reserve places for the inputs, which are built after the controls that
        // configure them and the buttons that change them.
        let single_line = ds.row(showcase.next(), 2);
        let multi_line = showcase.next().fragment();

        let row = ds.row(showcase.next(), 2);
        let fill = ds.sec_button(row.next(), "fill", "Fill in samples");
        let clear = ds.sec_button(row.next(), "clear", "Clear all");

        let props = ds.section(column.next(), "Properties");
        let label_pos = ds.choice_field(
            props.next(),
            "label_pos",
            "Label position",
            &LABEL_POSITIONS,
            "top",
        );
        let placeholder = ds.text_field(props.next(), "placeholder", "Placeholder", "Type here");
        let row = ds.row(props.next(), 3);
        let required = ds.checkbox_field(row.next(), "required", "Required", false);
        let enabled = ds.checkbox_field(row.next(), "enabled", "Enabled", true);

        // The inputs.
        let required = required.value() == Some(true);
        let text = ds.string_input(single_line.next(), "text", "text", required, "");
        text.label().text("Text");
        text.placeholder().text(&placeholder.value());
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
        notes.init_prop("height", 6.into());
        let samples = ["Sample text", "hunter2", "One line.\nAnother line."];
        for (input, sample) in [&text, &password, &notes].into_iter().zip(samples) {
            input.set_enabled(enabled.value() == Some(true));
            let pos = GalleryDS::chosen(&*label_pos, &LABEL_POSITIONS);
            input.set_prop("label_pos", pos.into());
            if fill {
                input.set_value(sample.to_owned());
            } else if clear {
                input.set_value(String::new());
            }
        }

        ds.note(
            showcase.next(),
            &format!(
                "Text {:?}, password of {} characters, notes of {} lines",
                text.value(),
                password.value().chars().count(),
                notes.value().lines().count()
            ),
        );
    }
}
