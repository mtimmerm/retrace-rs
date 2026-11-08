//! The `stringInput` interface: `text`, `password`, and `multiline`.
//!
//! Each style edits its own text, which is echoed below as it is typed.

use std::sync::Mutex;

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, GalleryDS};

struct State {
    text: String,
    password: String,
    notes: String,
    label_pos: &'static str,
    placeholder: String,
    required: bool,
    enabled: bool,
}

pub struct StringInputDemo {
    state: Mutex<State>,
}

impl Default for StringInputDemo {
    fn default() -> Self {
        Self {
            state: Mutex::new(State {
                text: String::new(),
                password: String::new(),
                notes: "Roses are red,\nviolets are blue.".to_owned(),
                label_pos: "top",
                placeholder: "Type here".to_owned(),
                required: false,
                enabled: true,
            }),
        }
    }
}

impl Demo for StringInputDemo {
    fn iface(&self) -> &'static str {
        "stringInput"
    }

    fn blurb(&self) -> &'static str {
        "A string input edits text; the cursor shows where typing goes."
    }

    fn build(&self, ds: &GalleryDS, site: &dyn ChildPosition) {
        let mut st = self.state.lock().unwrap();
        let column = site.fragment();

        let showcase = ds.section(column.next(), "Styles");
        // The single-line styles side by side, the multi-line editor below.
        let row = ds.row(showcase.next(), 2);
        let text = ds.string_input(row.next(), "text", "text", st.required, &st.text);
        text.label().text("Text");
        text.placeholder().text(&st.placeholder);
        let password = ds.string_input(
            row.next(),
            "password",
            "password",
            st.required,
            &st.password,
        );
        password.label().text("Password");
        password.placeholder().text("Secret");
        let notes = ds.string_input(
            showcase.next(),
            "multiline",
            "notes",
            st.required,
            &st.notes,
        );
        notes.label().text("Notes");
        notes.set_prop("height", 6.into());
        // The same handling for each; `st` is reborrowed as a plain reference so that
        // its fields can be borrowed separately.
        let st = &mut *st;
        let (enabled, label_pos) = (st.enabled, st.label_pos);
        for (input, value) in [
            (&text, &mut st.text),
            (&password, &mut st.password),
            (&notes, &mut st.notes),
        ] {
            input.set_enabled(enabled);
            input.set_prop("label_pos", label_pos.into());
            if input.is_changed() {
                *value = input.value();
            } else {
                input.set_value(value.clone());
            }
        }
        ds.note(
            showcase.next(),
            &format!(
                "Text {:?}, password of {} characters, notes of {} lines",
                st.text,
                st.password.chars().count(),
                st.notes.lines().count()
            ),
        );
        let row = ds.row(showcase.next(), 2);
        if ds.sec_button(row.next(), "fill", "Fill in samples") {
            st.text = "Sample text".to_owned();
            st.password = "hunter2".to_owned();
            st.notes = "One line.\nAnother line.".to_owned();
        }
        if ds.sec_button(row.next(), "clear", "Clear all") {
            st.text.clear();
            st.password.clear();
            st.notes.clear();
        }

        let props = ds.section(column.next(), "Properties");
        let mut changed = false;
        changed |= ds.choice_prop(
            props.next(),
            "label_pos",
            "Label position",
            &["top", "left", "right"],
            &mut st.label_pos,
        );
        changed |= ds.text_prop(
            props.next(),
            "placeholder",
            "Placeholder",
            &mut st.placeholder,
        );
        let row = ds.row(props.next(), 3);
        changed |= ds.bool_prop(row.next(), "required", "Required", &mut st.required);
        changed |= ds.bool_prop(row.next(), "enabled", "Enabled", &mut st.enabled);
        if changed {
            GalleryDS::refresh(site);
        }
    }
}
