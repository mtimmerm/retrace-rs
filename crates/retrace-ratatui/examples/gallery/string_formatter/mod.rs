//! The `stringFormatter` interface: `text`, `heading`, `dim`, and `code`.
//!
//! The four styles show the same text, which can be edited.

use std::sync::Mutex;

use retrace::core::ChildPosition;
use retrace::standard_controls::StandardDS;

use crate::common::{Demo, Ui};

const STYLES: [&str; 4] = ["text", "heading", "dim", "code"];

struct State {
    text: String,
}

pub struct StringFormatterDemo {
    state: Mutex<State>,
}

impl Default for StringFormatterDemo {
    fn default() -> Self {
        Self {
            state: Mutex::new(State {
                text: "The quick brown fox jumps over the lazy dog.".to_owned(),
            }),
        }
    }
}

impl Demo for StringFormatterDemo {
    fn iface(&self) -> &'static str {
        "stringFormatter"
    }

    fn blurb(&self) -> &'static str {
        "A string formatter shows a string in a style; long text wraps."
    }

    fn build(&self, ui: &Ui, site: &dyn ChildPosition) {
        let ds = &ui.ds;
        let mut st = self.state.lock().unwrap();
        let column = site.fragment();

        let showcase = ui.section(column.next(), "Styles");
        for style in STYLES {
            let row = ui.row(showcase.next(), 2);
            let name = ds.string_formatter(row.next(), "dim", &format!("{style:>8}"));
            let _ = name;
            ds.string_formatter(row.next(), style, &st.text);
        }

        let props = ui.section(column.next(), "Properties");
        if ui.text_prop(props.next(), "text", "Text", &mut st.text) {
            Ui::refresh(site);
        }
    }
}
