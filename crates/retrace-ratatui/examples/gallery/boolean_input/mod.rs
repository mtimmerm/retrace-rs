//! The `booleanInput` interface: `checkbox`, `switch`, and `toggle`.
//!
//! Shows the three styles, each with its own value, with buttons that set the values
//! from the application's side.

use std::sync::Mutex;

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, GalleryDS};

const STYLES: [&str; 3] = ["checkbox", "switch", "toggle"];

struct State {
    /// The value of each style's input: `None` is "no value".
    values: [Option<bool>; 3],
    label_pos: &'static str,
    required: bool,
    enabled: bool,
    help: String,
    error: String,
}

pub struct BooleanInputDemo {
    state: Mutex<State>,
}

impl Default for BooleanInputDemo {
    fn default() -> Self {
        Self {
            state: Mutex::new(State {
                values: [Some(false), Some(true), None],
                label_pos: "right",
                required: false,
                enabled: true,
                help: "Help text goes below.".to_owned(),
                error: String::new(),
            }),
        }
    }
}

impl Demo for BooleanInputDemo {
    fn iface(&self) -> &'static str {
        "booleanInput"
    }

    fn blurb(&self) -> &'static str {
        "A Boolean input holds true, false, or no value at all."
    }

    fn build(&self, ds: &GalleryDS, site: &dyn ChildPosition) {
        let mut st = self.state.lock().unwrap();
        let column = site.fragment();

        let showcase = ds.section(column.next(), "Styles");
        for (i, style) in STYLES.iter().enumerate() {
            let input = ds.boolean_input(showcase.next(), style, style, st.required, st.values[i]);
            input.label().text(&format!("The {style}"));
            input.help().text(&st.help);
            input.error().text(&st.error);
            input.set_enabled(st.enabled);
            input.set_prop("label_pos", st.label_pos.into());
            // The controlled input pattern: take the value the user set, or push the
            // value the application has.
            if input.is_changed() {
                st.values[i] = input.value();
            } else {
                input.set_value(st.values[i]);
            }
        }
        let values: Vec<String> = STYLES
            .iter()
            .zip(st.values)
            .map(|(style, value)| format!("{style} {value:?}"))
            .collect();
        ds.note(showcase.next(), &format!("Values: {}", values.join(", ")));

        // Buttons that change the values from the application's side.
        let row = ds.row(showcase.next(), 2);
        if ds.sec_button(row.next(), "all-true", "All true") {
            st.values = [Some(true); 3];
        }
        if ds.sec_button(row.next(), "all-false", "All false") {
            st.values = [Some(false); 3];
        }
        if ds.sec_button(row.next(), "clear", "No values") {
            st.values = [None; 3];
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
        let row = ds.row(props.next(), 3);
        changed |= ds.bool_prop(row.next(), "required", "Required", &mut st.required);
        changed |= ds.bool_prop(row.next(), "enabled", "Enabled", &mut st.enabled);
        changed |= ds.text_prop(props.next(), "help", "Help text", &mut st.help);
        changed |= ds.text_prop(props.next(), "error", "Error text", &mut st.error);
        if changed {
            GalleryDS::refresh(site);
        }
    }
}
