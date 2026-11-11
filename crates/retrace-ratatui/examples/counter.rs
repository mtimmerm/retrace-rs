//! A counter: a number with buttons to change it.
//!
//! The count is the application's own state: no control holds it.  It is kept in a
//! `Mutex` and locked with `refresh_lock`, so that changing it during a build asks for
//! another build, which shows the new count.
//!
//! Run with `cargo run -p retrace-ratatui --example counter`.  Tab (or the arrow keys)
//! moves between the buttons, Enter or Space presses the focused one, the mouse works
//! too, and Escape exits.

use std::error::Error;
use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use ratatui::crossterm::event::{KeyCode, KeyModifiers};
use retrace::components::{BuildResult, ComponentBase, ComponentImpl, ComponentImplDelegate};
use retrace::core::ChildPosition;
use retrace::element::RetracePanelHandler;
use retrace::flex::ErrorReporter;
use retrace::mutex_refresh::refresh_lock;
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
        // The count is shown above the buttons that change it.  Changing it through
        // this lock asks for another build when the lock is dropped, at the end of this
        // one, so the text above shows the new count.
        let mut count = refresh_lock(&self.count, target.context());
        let ds = &self.ds;
        let stack = target.fragment();
        let window = ds.container(stack.next(), "col");
        window.init_prop("width", ",80,1".into());
        window.init_prop("height", ",,1".into());
        window.init_prop("justify", "end".into());
        window.init_prop("align", "center".into());
        let dialog = ds.container(window.content(), "col");
        dialog.init_prop("width", ",40,1".into());
        let col = dialog.content().fragment();
        col.next().text(&format!("Count: {}", *count));

        let buttons = ds.container(col.next(), "row");
        buttons.init_prop("gap", 1.into());
        buttons.init_prop("margins", "1,0".into());
        buttons.init_prop("justify", "center".into());
        let cells = buttons.content().fragment();

        let up = ds.button(cells.next(), "primary", "up");
        up.label().text("Up");
        if up.is_clicked() {
            *count.as_changed() += 1;
        }

        let down = ds.button(cells.next(), "secondary", "down");
        down.label().text("Down");
        if down.is_clicked() {
            *count.as_changed() -= 1;
        }

        col.next()
            .text("Tab moves between the buttons; Escape exits.");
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
