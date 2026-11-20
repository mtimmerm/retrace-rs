//! A gallery of the widgets that `retrace-ratatui` ships with.
//!
//! Run it with `cargo run -p retrace-ratatui --example gallery`.  Pick an interface
//! in the sidebar to see its styles, change their properties with the controls below
//! them, and try the input controls for real.  Tab and Shift+Tab move the focus,
//! Enter and Space activate, the arrow keys move within a control and otherwise between
//! controls, the mouse works too, and Escape quits.
//!
//! The source is organized by interface: the demo for `button` is in `button/mod.rs`,
//! and so on.  Each is a small, self-contained example of using that interface through
//! the standard design system.  `common.rs` has what they share, and explains the
//! *immediate input* style they are written in: read the controls, then build what
//! depends on them, keeping state of your own only when no control holds it.  If you
//! know React, start with its "Retrace for React developers" section: the comments in
//! the demos refer back to it by name.
//!
//! `cargo run -p retrace-ratatui --example gallery -- --screenshot` prints every demo
//! as text instead of running, which is how the demos are checked without a terminal.

mod boolean_input;
mod button;
mod common;
mod container;
mod display;
mod expander;
mod icon;
mod image;
mod list;
mod number_formatter;
mod number_input;
mod page;
mod selection;
mod string_formatter;
mod string_input;

use std::error::Error;
use std::sync::Arc;

use delegate_trait::delegate_trait;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use retrace::{
    BuildContext, BuildResult, ChildPosition, ComponentBase, ComponentImpl, ComponentImplDelegate,
    DisplayControlExt, ElementUiHost, EncapsulatedComponent, ErrorReporter, MSG_KEY, PROP_TITLE,
    RetraceElementAppHandler, StandardDS, WindowControl,
};
use retrace_ratatui::RatatuiUiHost;
use retrace_ratatui::default_widgets::register_default_widgets;

use crate::common::GalleryDS;

/// The demos, in sidebar order, each built with the design system `ds`.  Components
/// are objects so that they can be given what they need, like the design system, when
/// they are made, rather than finding it in a context (see "Components are objects"
/// in `common.rs`).
fn demos(ds: &Arc<GalleryDS>) -> Vec<(&'static str, Arc<dyn EncapsulatedComponent>)> {
    vec![
        ("button", Arc::new(button::ButtonDemo::new(ds.clone()))),
        (
            "booleanInput",
            Arc::new(boolean_input::BooleanInputDemo::new(ds.clone())),
        ),
        (
            "stringInput",
            Arc::new(string_input::StringInputDemo::new(ds.clone())),
        ),
        (
            "numberInput",
            Arc::new(number_input::NumberInputDemo::new(ds.clone())),
        ),
        (
            "selectionGroup",
            Arc::new(selection::SelectionDemo::new(ds.clone())),
        ),
        (
            "container",
            Arc::new(container::ContainerDemo::new(ds.clone())),
        ),
        ("list", Arc::new(list::ListDemo::new(ds.clone()))),
        ("page", Arc::new(page::PageDemo::new(ds.clone()))),
        (
            "expander",
            Arc::new(expander::ExpanderDemo::new(ds.clone())),
        ),
        (
            "stringFormatter",
            Arc::new(string_formatter::StringFormatterDemo::new(ds.clone())),
        ),
        (
            "numberFormatter",
            Arc::new(number_formatter::NumberFormatterDemo::new(ds.clone())),
        ),
        ("display", Arc::new(display::DisplayDemo::new(ds.clone()))),
        ("icon", Arc::new(icon::IconDemo::new(ds.clone()))),
        ("image", Arc::new(image::ImageDemo::new(ds.clone()))),
    ]
}

/// The gallery: a sidebar of demos, the selected demo, and a line of key hints.
#[delegate_trait(ComponentImplDelegate)]
struct Gallery {
    base: ComponentBase,
    ds: Arc<GalleryDS>,
    /// The demos: each one's name, shown in the sidebar, and the component that builds
    /// it.
    demos: Vec<(&'static str, Arc<dyn EncapsulatedComponent>)>,
    /// The index of the demo shown when the gallery starts.  Which demo is shown after
    /// that is the state of the sidebar, so the gallery has no state of its own.
    initial: usize,
}

impl ComponentImpl for Gallery {
    fn base(&self) -> &ComponentBase {
        &self.base
    }

    fn build(&self, target: &dyn ChildPosition) -> BuildResult {
        let ds = &*self.ds;

        // What the gallery puts at its site is the app's windows: it has one, a column
        // that fills the terminal.  A dialog would be a second window, on top of it.
        // Layout properties that never change only need setting when an element is
        // created, hence `init_*`.
        let window = ds.container(target, "col");
        window.init_str("width", ",");
        window.init_str("height", ",");

        // The window holds the sidebar and the demo side by side, and the key hints
        // below them.
        let column = window.content().fragment();
        let body = ds.container(column.next(), "row");
        body.init_number("gap", 1.0);
        body.init_str("height", ","); // Take all the height there is.
        let cells = body.content().fragment();

        // The sidebar: a radio group of the demos.  The group keeps track of which
        // demo is picked; the initial one starts selected.
        let sidebar = ds.container(cells.next(), "box");
        sidebar.title().text("Gallery");
        sidebar.init_number("width", 24.0);
        sidebar.init_str("height", ",");
        sidebar.init_str("padding", "0,1");

        // The nav selector that chooses the demo to show.
        // One demo at a time: selecting one turns the previous one off.
        let nav = ds.selection(sidebar.content(), "radio", "nav", false);

        // The demo, in a panel that fills the rest of the row.
        let panel = ds.container(cells.next(), "panel");
        panel.init_str("padding", "0,1");
        panel.init_number("gap", 1.0);
        let mut did_select = false;

        // Each option is read as soon as it is made, and the demo it selects is put in
        // the panel, which was made above: the panel is rendered beside the sidebar
        // whatever order they are built in ("Build order isn't render order").  The
        // option for the initial demo starts selected; after that, the options keep
        // their own state ("Defaults only apply once").
        for (i, (name, demo)) in self.demos.iter().enumerate() {
            let option = nav.add_option(name, i == self.initial);
            option.label().text(name);
            if option.value() && !did_select {
                panel.title().text(name);
                // `select` shows the site for this demo, and keeps the sites of the
                // others, with their state, for when they are shown again ("Hidden
                // isn't unmounted").
                demo.at(&*panel.content().select(name));
                did_select = true;
            }
        }
        if !did_select {
            // Nothing is chosen.  The user can't turn a radio button off, but an
            // application could: show nothing, but keep the demos' state.
            panel.title().blank();
            panel.content().select("");
        }

        ds.string_formatter(
            column.next(),
            "dim",
            "Tab / Shift+Tab: move focus · Enter / Space: activate · Esc: quit",
        );
        Ok(())
    }
}

/// The app's root renderer: a [`Gallery`] showing demo number `initial` first, as the
/// root's content, its only window.  It runs whenever the root is refreshed, so the
/// gallery is reused, keeping its state.  Escape or Ctrl+C, which nothing in the
/// gallery consumes, closes the app.
fn gallery(initial: usize) -> impl Fn(&dyn BuildContext, &dyn WindowControl) -> bool + Send + Sync {
    move |_ctx: &dyn BuildContext, root: &dyn WindowControl| {
        root.set_prop(PROP_TITLE, "Retrace gallery".into());
        root.content().reuse_or_set(
            |old: &Gallery| {
                old.base().reset();
                true
            },
            |ctx| {
                let ds = Arc::new(GalleryDS::new());
                Gallery {
                    base: ComponentBase::new(ctx.clone()),
                    demos: demos(&ds),
                    ds,
                    initial,
                }
            },
        );
        let quit = root
            .take_message(&[MSG_KEY])
            .is_some_and(|(_, key)| matches!(key.as_str(), Some("Escape" | "Control+c")));
        !quit
    }
}

fn main() {
    let errors: Arc<dyn ErrorReporter> =
        Arc::new(|context: &str, error: &dyn Error| eprintln!("{context}: {error}"));
    let mut host = RatatuiUiHost::new(errors.clone());
    register_default_widgets(&mut host);

    if std::env::args().any(|arg| arg == "--screenshot") {
        screenshots(&host, &errors);
        return;
    }
    let handler = RetraceElementAppHandler::new(Arc::new(gallery(0)), errors);
    host.run(Box::new(handler));
}

/// Draw each demo on an in-memory terminal and print it.
fn screenshots(host: &RatatuiUiHost, errors: &Arc<dyn ErrorReporter>) {
    let names: Vec<&str> = demos(&Arc::new(GalleryDS::new()))
        .iter()
        .map(|(name, _)| *name)
        .collect();
    for (i, name) in names.iter().enumerate() {
        let handler = RetraceElementAppHandler::new(Arc::new(gallery(i)), errors.clone());
        let terminal = Terminal::new(TestBackend::new(100, 36)).expect("a test terminal");
        let (mut session, _receiver) = host.session(terminal, Box::new(handler));
        session.draw().expect("drawing on a test terminal");
        println!("==== {name} ====");
        let buffer = session.terminal().backend().buffer();
        for y in 0..buffer.area.height {
            let row: String = (0..buffer.area.width)
                .map(|x| buffer[(x, y)].symbol())
                .collect();
            println!("{}", row.trim_end());
        }
    }
}
