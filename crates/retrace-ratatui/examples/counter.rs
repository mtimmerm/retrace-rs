//! A counter: a number with buttons to change it.
//!
//! Run with `cargo run -p retrace-ratatui --example counter`.  Tab (or the arrow keys)
//! moves between the buttons, Enter or Space presses the focused one, the mouse works
//! too, and Escape exits.

use std::error::Error;
use std::sync::{Arc, Mutex};

use delegate_trait::delegate_trait;
use ratatui::crossterm::event::{KeyCode, KeyModifiers};
use retrace::components::{BuildResult, ComponentBase, ComponentImpl, ComponentImplDelegate};
use retrace::core::ChildPosition;
use retrace::element::RetracePanelHandler;
use retrace::flex::ErrorReporter;
use retrace::protocol::ElementUiHost;
use retrace::standard_controls::StandardDS;
use retrace::standard_elements::StandardElementDS;
use retrace_ratatui::{RatatuiUiHost, register_default_widgets};

/// The counter: its count, and the design system it draws itself with.
#[delegate_trait(ComponentImplDelegate)]
struct Counter {
    base: ComponentBase,
    ds: StandardElementDS,
    count: Mutex<i64>,
}

impl ComponentImpl for Counter {
    fn base(&self) -> &ComponentBase {
        &self.base
    }

    fn build(&self, target: &dyn ChildPosition) -> BuildResult {
        let mut count = self.count.lock().unwrap();
        let ds = &self.ds;
        let stack = target.fragment();
        let window = ds.container(stack.next(), "col");
        window.set_prop("width", ",80,1".into());
        window.set_prop("height", ",,1".into());
        window.set_prop("justify", "end".into());
        window.set_prop("align", "center".into());
        let dialog = ds.container(window.content(), "col");
        dialog.set_prop("width", ",40,1".into());
        let col = dialog.content().fragment();
        col.next().text(&format!("Count: {count}"));

        let buttons = self.ds.container(col.next(), "row");
        buttons.set_prop("gap", 1.into());
        buttons.set_prop("margins", "1,0".into());
        buttons.set_prop("justify", "center".into());
        let cells = buttons.content().fragment();
        let up = self.ds.button(cells.next(), "primary", "up");
        up.label().text("Up");
        let down = self.ds.button(cells.next(), "secondary", "down");
        down.label().text("Down");

        col.next()
            .text("Tab moves between the buttons; Escape exits.");

        // A click changes the count, which the text above the buttons has already been
        // built from: ask for another build to show the new count.
        let change = i64::from(up.is_clicked()) - i64::from(down.is_clicked());
        if change != 0 {
            *count += change;
            (target.context().refresh_proc())();
        }
        Ok(())
    }
}

fn main() {
    let errors: Arc<dyn ErrorReporter> =
        Arc::new(|context: &str, error: &dyn Error| eprintln!("{context}: {error}"));
    let ds = StandardElementDS::new();
    let root = move |site: &dyn ChildPosition| {
        site.set(Counter {
            base: ComponentBase::new(site.context().clone()),
            ds: ds.clone(),
            count: Mutex::new(0),
        });
    };
    // The panel root is a column; the counter's content goes in its main slot.
    let handler = RetracePanelHandler::new(Arc::new(root), "container", "col", errors.clone());
    let mut host = RatatuiUiHost::new(errors);
    register_default_widgets(&mut host);
    host.close_on(KeyCode::Esc, KeyModifiers::NONE);
    host.run(Box::new(handler));
}
