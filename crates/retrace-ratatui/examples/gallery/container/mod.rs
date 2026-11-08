//! The `container` interface: `row`, `col`, `stack`, `box`, and `panel`.
//!
//! One container of the chosen style holds three children; its layout properties
//! (`gap`, `justify`, `align`, `padding`, and `margins`) can be changed to see what
//! each does.  The row, column, and stack come with the host; the box and panel are
//! default widgets.

use std::sync::Mutex;

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, Ui};

const STYLES: [&str; 5] = ["row", "col", "stack", "box", "panel"];
const PLACEMENTS: [&str; 3] = ["start", "center", "end"];

struct State {
    style: &'static str,
    gap: f64,
    justify: &'static str,
    align: &'static str,
    padding: String,
    margins: String,
    title: String,
}

pub struct ContainerDemo {
    state: Mutex<State>,
}

impl Default for ContainerDemo {
    fn default() -> Self {
        Self {
            state: Mutex::new(State {
                style: "row",
                gap: 1.0,
                justify: "start",
                align: "start",
                padding: String::new(),
                margins: String::new(),
                title: "Title".to_owned(),
            }),
        }
    }
}

impl Demo for ContainerDemo {
    fn iface(&self) -> &'static str {
        "container"
    }

    fn blurb(&self) -> &'static str {
        "A container lays its children out: in a row, a column, a stack, or a border."
    }

    fn build(&self, ui: &Ui, site: &dyn ChildPosition) {
        let ds = &ui.ds;
        let mut st = self.state.lock().unwrap();
        let column = site.fragment();

        // The container under demonstration, in a fixed-size frame so that there is
        // free space for the justification and alignment to place the children in.
        let showcase = ui.section(column.next(), "The container");
        let frame = ds.container(showcase.next(), "box");
        frame.set_prop("width", 50.into());
        frame.set_prop("height", 9.into());
        let container = ds.container(frame.content(), st.style);
        container.title().text(&st.title);
        container.set_prop("width", ",".into()); // Fill the frame, so that the
        container.set_prop("height", ",".into()); // properties have space to work in.
        container.set_prop("gap", st.gap.into());
        container.set_prop("justify", st.justify.into());
        container.set_prop("align", st.align.into());
        container.set_prop("padding", Ui::prop(&st.padding));
        container.set_prop("margins", Ui::prop(&st.margins));
        let children = container.content().fragment();
        for (i, label) in ["First", "Second", "Third"].iter().enumerate() {
            // Buttons, so that the children are easy to tell apart.
            let button = ds.button(children.next(), "secondary", &format!("child{i}"));
            button.label().text(label);
            button.is_clicked();
        }

        let props = ui.section(column.next(), "Properties");
        let mut changed = false;
        changed |= ui.choice_prop(props.next(), "style", "Style", &STYLES, &mut st.style);
        let row = ui.row(props.next(), 3);
        changed |= ui.choice_prop(
            row.next(),
            "justify",
            "Justify",
            &PLACEMENTS,
            &mut st.justify,
        );
        changed |= ui.choice_prop(row.next(), "align", "Align", &PLACEMENTS, &mut st.align);
        changed |= ui.number_prop(row.next(), "gap", "Gap", &mut st.gap, 0.0, 10.0);
        let row = ui.row(props.next(), 3);
        changed |= ui.text_prop(row.next(), "padding", "Padding", &mut st.padding);
        changed |= ui.text_prop(row.next(), "margins", "Margins", &mut st.margins);
        changed |= ui.text_prop(row.next(), "title", "Title (box and panel)", &mut st.title);
        if changed {
            Ui::refresh(site);
        }
    }
}
