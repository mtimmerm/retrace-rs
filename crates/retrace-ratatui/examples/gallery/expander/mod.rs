//! The `expander` interface: `section`.
//!
//! An expander hides or shows its content; buttons do the same from the application's
//! side.  The expander holds its own state, so the demo needs none.

use std::sync::Arc;

use retrace::components::EncapsulatedComponent;
use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::GalleryDS;

pub struct ExpanderDemo {
    /// The design system the demo is built with.
    ds: Arc<GalleryDS>,
}

impl ExpanderDemo {
    pub fn new(ds: Arc<GalleryDS>) -> Self {
        Self { ds }
    }
}

impl EncapsulatedComponent for ExpanderDemo {
    fn at(&self, site: &dyn ChildPosition) {
        let ds = &*self.ds;
        let column = site.fragment();
        ds.note(
            column.next(),
            "An expander is a header that shows or hides the content under it.",
        );
        let showcase = ds.section(column.next(), "Style: section");
        // Reserve the expander's place; it is built after the buttons below it.
        let place = ds.column(showcase.next(), 0);

        let row = ds.row(showcase.next(), 2);
        let expand = ds.sec_button(row.next(), "expand", "Expand").is_clicked();
        let collapse = ds
            .sec_button(row.next(), "collapse", "Collapse")
            .is_clicked();

        let props = ds.section(column.next(), "Properties");
        let label = ds.text_field(props.next(), "label", "Label", "Advanced settings");
        let enabled = ds.checkbox_field(props.next(), "enabled", "Enabled", true);

        let expander = ds.expander(place.next(), "section", "advanced");
        label.with_value(&mut |label| expander.label().text(label));
        expander.set_enabled(enabled.value() == Some(true));
        // Whether the content is shown is the expander's own state: the user changes
        // it, and the application can too.
        if expand {
            expander.set_expanded(true);
        } else if collapse {
            expander.set_expanded(false);
        }
        // Asking whether the user changed it is what makes the header live.
        expander.is_changed();
        // The content is built whether or not it is shown; the presenter hides it.
        // Building it anyway keeps its controls, and their state, while it is hidden.
        let content = expander.content().fragment();
        ds.text(content.next(), "These settings are for experts.");
        ds.checkbox_field(content.next(), "verbose", "Verbose logging", false);

        let state = if expander.is_expanded() {
            "Expanded"
        } else {
            "Collapsed"
        };
        ds.note(showcase.next(), state);
    }
}
