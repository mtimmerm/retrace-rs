//! The `expander` interface: `section`.
//!
//! An expander hides or shows its content; buttons do the same from the application's
//! side.

use std::sync::Mutex;

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, GalleryDS};

struct State {
    expanded: bool,
    label: String,
    enabled: bool,
}

pub struct ExpanderDemo {
    state: Mutex<State>,
}

impl Default for ExpanderDemo {
    fn default() -> Self {
        Self {
            state: Mutex::new(State {
                expanded: false,
                label: "Advanced settings".to_owned(),
                enabled: true,
            }),
        }
    }
}

impl Demo for ExpanderDemo {
    fn iface(&self) -> &'static str {
        "expander"
    }

    fn blurb(&self) -> &'static str {
        "An expander is a header that shows or hides the content under it."
    }

    fn build(&self, ds: &GalleryDS, site: &dyn ChildPosition) {
        let mut st = self.state.lock().unwrap();
        let column = site.fragment();

        let showcase = ds.section(column.next(), "Style: section");
        let expander = ds.expander(showcase.next(), "section", "advanced");
        expander.label().text(&st.label);
        expander.set_enabled(st.enabled);
        if expander.is_changed() {
            st.expanded = expander.is_expanded();
        } else {
            expander.set_expanded(st.expanded);
        }
        // The content is built whether or not it is shown; the presenter hides it.
        let content = expander.content().fragment();
        ds.text(content.next(), "These settings are for experts.");
        let verbose = ds.boolean_input(content.next(), "checkbox", "verbose", false, Some(false));
        verbose.label().text("Verbose logging");
        verbose.is_changed();
        ds.note(
            showcase.next(),
            if st.expanded { "Expanded" } else { "Collapsed" },
        );
        let row = ds.row(showcase.next(), 2);
        if ds.sec_button(row.next(), "expand", "Expand") {
            st.expanded = true;
        }
        if ds.sec_button(row.next(), "collapse", "Collapse") {
            st.expanded = false;
        }

        let props = ds.section(column.next(), "Properties");
        let mut changed = false;
        changed |= ds.text_prop(props.next(), "label", "Label", &mut st.label);
        changed |= ds.bool_prop(props.next(), "enabled", "Enabled", &mut st.enabled);
        if changed {
            GalleryDS::refresh(site);
        }
    }
}
