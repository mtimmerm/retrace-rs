//! The `button` interface: `primary`, `secondary`, `bare`, and `link`.
//!
//! Shows the four styles with the same content, counts their clicks, and lets the
//! content and properties be changed.

use std::sync::Mutex;

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, Ui};

const STYLES: [&str; 4] = ["primary", "secondary", "bare", "link"];

/// What the demo remembers between builds.
struct State {
    label: String,
    badge: String,
    icon: bool,
    enabled: bool,
    padding: String,
    /// How often each style's button was clicked.
    clicks: [usize; 4],
}

pub struct ButtonDemo {
    state: Mutex<State>,
}

impl Default for ButtonDemo {
    fn default() -> Self {
        Self {
            state: Mutex::new(State {
                label: "Save".to_owned(),
                badge: String::new(),
                icon: false,
                enabled: true,
                padding: String::new(),
                clicks: [0; 4],
            }),
        }
    }
}

impl Demo for ButtonDemo {
    fn iface(&self) -> &'static str {
        "button"
    }

    fn blurb(&self) -> &'static str {
        "A button has a label, an optional icon and badge, and reports clicks."
    }

    fn build(&self, ui: &Ui, site: &dyn ChildPosition) {
        let ds = &ui.ds;
        let mut st = self.state.lock().unwrap();
        let column = site.fragment();

        // One button of each style, side by side.
        let showcase = ui.section(column.next(), "Styles");
        let row = ui.row(showcase.next(), 2);
        for (i, style) in STYLES.iter().enumerate() {
            let button = ds.button(row.next(), style, style);
            button.label().text(&st.label);
            // A slot keeps its content until the build changes it, so an unwanted
            // badge or icon has to be blanked, not just left out.
            if st.badge.is_empty() {
                button.badge().blank();
            } else {
                button.badge().text(&st.badge);
            }
            if st.icon {
                ds.icon(button.icon(), "star");
            } else {
                button.icon().blank();
            }
            button.set_enabled(st.enabled);
            button.set_prop("padding", Ui::prop(&st.padding));
            // `is_clicked` is true in the build that follows a click.  Asking is also
            // what tells the presenter the button is live.
            if button.is_clicked() {
                st.clicks[i] += 1;
            }
        }
        let counts: Vec<String> = STYLES
            .iter()
            .zip(st.clicks)
            .map(|(style, count)| format!("{style} {count}"))
            .collect();
        ui.note(showcase.next(), &format!("Clicks: {}", counts.join(", ")));

        // The controls that change the buttons above.  They were built with the old
        // values, so a change asks for another build.
        let props = ui.section(column.next(), "Properties");
        let mut changed = false;
        changed |= ui.text_prop(props.next(), "label", "Label", &mut st.label);
        changed |= ui.text_prop(props.next(), "badge", "Badge", &mut st.badge);
        let row = ui.row(props.next(), 3);
        changed |= ui.bool_prop(row.next(), "icon", "Star icon", &mut st.icon);
        changed |= ui.bool_prop(row.next(), "enabled", "Enabled", &mut st.enabled);
        changed |= ui.text_prop(
            props.next(),
            "padding",
            "Padding (top,right,bottom,left; try 0,2)",
            &mut st.padding,
        );
        if changed {
            Ui::refresh(site);
        }
    }
}
