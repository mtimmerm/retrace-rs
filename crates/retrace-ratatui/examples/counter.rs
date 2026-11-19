//! A counter: a number with buttons to change it.
//!
//! The count is the application's own state: no control holds it.  It is kept in a
//! `Mutex` and locked with `refresh_lock`, so that changing it during a build asks for
//! another build, which shows the new count.
//!
//! Run with `cargo run -p retrace-ratatui --example counter`.  Tab (or the arrow keys)
//! moves between the buttons, Enter or Space presses the focused one, the mouse works
//! too, and Escape or Ctrl+C exits: the app's renderer listens for keys on the root,
//! and closes the app by returning `false`.

use std::error::Error;
use std::sync::Arc;

use delegate_trait::delegate_trait;
use parking_lot::Mutex;
use retrace::{
    BuildResult, ChildPosition, ComponentBase, ComponentImpl, ComponentImplDelegate,
    DisplayControlExt, ElementUiHost, ErrorReporter, MSG_KEY, PROP_TITLE, RetraceElementAppHandler,
    StandardDS, StandardElementDS, WindowControl, refresh_lock,
};
use retrace_ratatui::RatatuiUiHost;
use retrace_ratatui::default_widgets::register_default_widgets;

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
        // The app's one window: whatever is at the root site is the app's windows.
        let window = ds.container(target, "col");
        window.init_str("width", ",80,1");
        window.init_str("height", ",,1");
        window.init_str("justify", "end");
        window.init_str("align", "center");
        let dialog = ds.container(window.content(), "col");
        dialog.init_str("width", ",40,1");
        let col = dialog.content().fragment();
        col.next().text(&format!("Count: {}", *count));

        let buttons = ds.container(col.next(), "row");
        buttons.init_number("gap", 1.0);
        buttons.init_str("margins", "1,0");
        buttons.init_str("justify", "center");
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
    // The app's root: the counter is its content, its only window.  The renderer runs
    // whenever the root is refreshed, so the counter is reused, keeping its count.
    let renderer = move |root: &dyn WindowControl| {
        root.init_prop(PROP_TITLE, "Counter".into());
        root.content().reuse_or_set(
            |old: &Counter| {
                old.base().reset();
                true
            },
            |ctx| Counter {
                base: ComponentBase::new(ctx.clone()),
                ds: ds.clone(),
                count: Mutex::new(0),
            },
        );
        // Escape or Ctrl+C, which nothing in the window consumes, closes the app.
        let quit = root
            .take_message(&[MSG_KEY])
            .is_some_and(|(_, key)| matches!(key.as_str(), Some("Escape" | "Control+c")));
        !quit
    };
    let handler = RetraceElementAppHandler::new(Arc::new(renderer), errors.clone());
    let mut host = RatatuiUiHost::new(errors);
    register_default_widgets(&mut host);
    host.run(Box::new(handler));
}
