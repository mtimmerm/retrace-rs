//! The `button` interface: `primary`, `secondary`, `bare`, and `link`.
//!
//! Shows the four styles with the same content, counts their clicks, and lets the
//! content and properties be changed.

use parking_lot::Mutex;
use retrace::core::ChildPosition;
use retrace::mutex_refresh::refresh_lock;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, GalleryDS};

const STYLES: [&str; 4] = ["primary", "secondary", "bare", "link"];

/// The demo's own state: how often each style's button was clicked.  No control holds
/// that, so the demo has to.
#[derive(Default)]
pub struct ButtonDemo {
    clicks: Mutex<[usize; 4]>,
}

impl Demo for ButtonDemo {
    fn iface(&self) -> &'static str {
        "button"
    }

    fn blurb(&self) -> &'static str {
        "A button has a label, an optional icon and badge, and reports clicks."
    }

    fn build(&self, ds: &GalleryDS, site: &dyn ChildPosition) {
        let column = site.fragment();
        // Reserve the showcase's place first; it is filled in once the controls below
        // it have been read.
        let showcase = ds.section(column.next(), "Styles");

        let props = ds.section(column.next(), "Properties");
        let label = ds.text_field(props.next(), "label", "Label", "Save");
        let badge = ds.text_field(props.next(), "badge", "Badge", "");
        let row = ds.row(props.next(), 3);
        let icon = ds.checkbox_field(row.next(), "icon", "Star icon", false);
        let enabled = ds.checkbox_field(row.next(), "enabled", "Enabled", true);
        let padding = ds.text_field(
            props.next(),
            "padding",
            "Padding (top,right,bottom,left; try 0,2)",
            "",
        );

        // One button of each style, side by side.  Locking the click counts with
        // `refresh_lock` means that changing them asks for another build, so anything
        // built from the old counts is brought up to date.
        let mut clicks = refresh_lock(&self.clicks, site.context());
        let row = ds.row(showcase.next(), 2);
        for (i, style) in STYLES.iter().enumerate() {
            let button = ds.button(row.next(), style, style);
            button.label().text(&label.value());
            // A slot keeps its content until the build changes it, so an unwanted
            // badge or icon has to be blanked, not just left out.
            let badge = badge.value();
            if badge.is_empty() {
                button.badge().blank();
            } else {
                button.badge().text(&badge);
            }
            if icon.value() == Some(true) {
                ds.icon(button.icon(), "star");
            } else {
                button.icon().blank();
            }
            button.set_enabled(enabled.value() == Some(true));
            button.set_prop("padding", GalleryDS::prop(&padding.value()));
            // `is_clicked` is true in the build that follows a click.  Asking is also
            // what tells the presenter the button is live.
            if button.is_clicked() {
                clicks.as_changed()[i] += 1;
            }
        }
        let counts: Vec<String> = STYLES
            .iter()
            .zip(*clicks)
            .map(|(style, count)| format!("{style} {count}"))
            .collect();
        ds.note(showcase.next(), &format!("Clicks: {}", counts.join(", ")));
    }
}
