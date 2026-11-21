//! A gallery of the widgets that `retrace-ratatui` ships with.
//!
//! Run it with `cargo run -p retrace-ratatui --example gallery`.  Pick an interface
//! in the sidebar to see its styles, change their properties with the controls below
//! them, and try the input controls for real.  Tab and Shift+Tab move the focus,
//! Enter and Space activate, the arrow keys move within a control and otherwise between
//! controls, the mouse works too, and Escape or Ctrl+C quits.
//!
//! The gallery is put together like any Retrace app (the `counter` example is the
//! smallest): a design system, which holds the app's state and offers its components;
//! the app's component; and the entry point, which runs the app.  This file walks
//! through them.
//!
//! The demos are organized by interface: the demo for `button` is in `button/mod.rs`,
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
    DisplayControlExt, ElementUiHost, EncapsulatedComponent, ErrorReporter, MSG_KEY, Observable,
    PROP_TITLE, RetraceElementAppHandler, SLOT_TITLE, StandardDS, WindowControl,
};
use retrace_ratatui::RatatuiUiHost;
use retrace_ratatui::default_widgets::register_default_widgets;

use crate::common::GalleryDS;

//== STEP 1 ===========================================================================
// The design system: `GalleryDS`, in `common.rs`.  It holds the app's state, and the
// components the app builds with, including the app's own component function,
// `GalleryDS::app`, which places the component below.

//== STEP 2 ===========================================================================
// The app's component: an *instance*, holding the app's state that belongs to it, and
// its build procedure, which builds the app's window.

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

/// An instance of the gallery app: a sidebar of demos, the selected demo, and a line of
/// key hints.  [`GalleryDS::app`] places it.
///
/// `#[delegate_trait(ComponentImplDelegate)]` is a promise to implement
/// [`ComponentImpl`], whose [`base`](ComponentImpl::base) is the [`ComponentBase`] that
/// does the hard part of being a node, and in return the instance is a node: it can be
/// placed at a site, and is built again when what it read changes.
#[delegate_trait(ComponentImplDelegate)]
struct GalleryAppInstance {
    base: ComponentBase,
    /// The design system, which the instance builds with.  Most of an app's component
    /// instances hold it, and through it, the app's state.
    ds: Arc<GalleryDS>,
    /// The demos: each one's name, shown in the sidebar, and the component that builds
    /// it.
    demos: Vec<(&'static str, Arc<dyn EncapsulatedComponent>)>,
    /// The index of the demo shown when the gallery starts.  Which demo is shown after
    /// that is the state of the sidebar, so the gallery has no state of its own.
    initial: usize,
}

impl ComponentImpl for GalleryAppInstance {
    fn base(&self) -> &ComponentBase {
        &self.base
    }

    fn build(&self, target: &dyn ChildPosition) -> BuildResult {
        let ds = &*self.ds;

        // The gallery is the root's content, so what it puts at its site is the app's
        // windows: it has one, a column that fills the terminal.  A dialog would be a
        // second window, on top of it.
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
        sidebar.slot(SLOT_TITLE).text("Gallery");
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
                panel.slot(SLOT_TITLE).text(name);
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
            panel.slot(SLOT_TITLE).blank();
            panel.content().select("");
        }

        ds.string_formatter(
            column.next(),
            "dim",
            "Tab / Shift+Tab: move focus · Enter / Space: activate · Esc / Ctrl+C: quit",
        );
        Ok(())
    }
}

//== STEP 3 ===========================================================================
// The entry point: make the design system, and with it the app's state; describe the
// app's root with a renderer; and run it on a presenter.

/// The app's root renderer, which builds the app's root, a [`WindowControl`], with the
/// gallery showing demo number `initial` first.  It is the build procedure of the root,
/// so it runs whenever something it read changes.
fn renderer(
    ds: Arc<GalleryDS>,
    initial: usize,
) -> impl Fn(&dyn BuildContext, &dyn WindowControl) -> bool + Send + Sync {
    move |ctx: &dyn BuildContext, root: &dyn WindowControl| {
        // The title never changes, so it only needs setting when the root is new.
        root.init_prop(PROP_TITLE, "Retrace gallery".into());

        // The root's content is the app's windows, which the gallery makes.  This runs
        // every time the root is built, and the gallery instance is reused each time.
        ds.app(root.content(), initial);

        // The root gets the input that nothing in its windows consumes.  Asking for key
        // messages is also what makes the presenter send them ("Asking is listening",
        // in `common.rs`).  Escape and Ctrl+C close the app, through the app state,
        // which any component could set too.
        let key = root.take_message(&[MSG_KEY]);
        if key.is_some_and(|(_, key)| matches!(key.as_str(), Some("Escape" | "Control+c"))) {
            *ds.shutdown.lock_change() = true;
        }

        // Returning false closes the app.  Reading the state with the root's refresh
        // listener builds the root again when it changes, wherever it is changed from.
        !*ds.shutdown.lock_read(Some(&ctx.refresh_listener()))
    }
}

fn main() {
    let errors: Arc<dyn ErrorReporter> =
        Arc::new(|context: &str, error: &dyn Error| eprintln!("{context}: {error}"));

    // The presenter: here, the terminal, with the widgets that ship with
    // `retrace-ratatui` for the standard elements.
    let mut host = RatatuiUiHost::new(errors.clone());
    register_default_widgets(&mut host);

    if std::env::args().any(|arg| arg == "--screenshot") {
        screenshots(&host, &errors);
        return;
    }

    // The element protocol is separate from the Retrace framework itself:
    // `RetraceElementAppHandler` makes the renderer an app that any presenter of the
    // protocol can run, and the presenter runs it until it closes.
    let ds = GalleryDS::new();
    let handler = RetraceElementAppHandler::new(Arc::new(renderer(ds, 0)), errors);
    host.run(Box::new(handler));
}

/// Draw each demo on an in-memory terminal and print it.  Each is a new app, with its
/// own design system and state.
fn screenshots(host: &RatatuiUiHost, errors: &Arc<dyn ErrorReporter>) {
    let names: Vec<&str> = demos(&GalleryDS::new())
        .iter()
        .map(|(name, _)| *name)
        .collect();
    for (i, name) in names.iter().enumerate() {
        let renderer = renderer(GalleryDS::new(), i);
        let handler = RetraceElementAppHandler::new(Arc::new(renderer), errors.clone());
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
