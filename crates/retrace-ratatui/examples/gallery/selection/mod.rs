//! The `selectionGroup` and `selectionOption` interfaces: `radio`, `checklist`,
//! `tabs`, and `segmented`.
//!
//! Each style has the same three options; what is selected in each is shown below.
//! Only the check list allows more than one selection: in the others, the presenter
//! turns the previous selection off.

use std::sync::Mutex;

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, GalleryDS};

const STYLES: [&str; 4] = ["radio", "checklist", "tabs", "segmented"];
const OPTIONS: [&str; 3] = ["Apple", "Banana", "Cherry"];

struct State {
    /// The `gap` property as typed; blank leaves each style's default.
    gap: String,
    enabled: bool,
}

pub struct SelectionDemo {
    state: Mutex<State>,
}

impl Default for SelectionDemo {
    fn default() -> Self {
        Self {
            state: Mutex::new(State {
                gap: String::new(),
                enabled: true,
            }),
        }
    }
}

impl Demo for SelectionDemo {
    fn iface(&self) -> &'static str {
        "selectionGroup"
    }

    fn blurb(&self) -> &'static str {
        "A selection group offers options; the user picks one, or several in a check list."
    }

    fn build(&self, ds: &GalleryDS, site: &dyn ChildPosition) {
        let mut st = self.state.lock().unwrap();
        let column = site.fragment();

        let showcase = ds.section(column.next(), "Styles");
        let mut selections = Vec::new();
        for style in STYLES {
            let group = ds.selection(showcase.next(), style, style);
            group.label().text(&format!("The {style}"));
            group.set_prop("gap", GalleryDS::prop(&st.gap));
            for value in OPTIONS {
                // The group remembers what is selected; the option reports changes.
                let option = group.add_option(value);
                option.label().text(value);
                option.set_enabled(st.enabled);
                option.is_changed();
            }
            selections.push(format!("{style} {:?}", group.get_selection()));
        }
        ds.note(
            showcase.next(),
            &format!("Selected: {}", selections.join(", ")),
        );

        let props = ds.section(column.next(), "Properties");
        let mut changed = false;
        changed |= ds.text_prop(
            props.next(),
            "gap",
            "Gap (blank for each style's default)",
            &mut st.gap,
        );
        changed |= ds.bool_prop(props.next(), "enabled", "Enabled", &mut st.enabled);
        if changed {
            GalleryDS::refresh(site);
        }
    }
}
