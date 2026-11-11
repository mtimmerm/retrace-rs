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
//! depends on them, keeping state of your own only when no control holds it.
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
use ratatui::crossterm::event::{KeyCode, KeyModifiers};
use retrace::components::{BuildResult, ComponentBase, ComponentImpl, ComponentImplDelegate};
use retrace::core::ChildPosition;
use retrace::element::RetracePanelHandler;
use retrace::flex::ErrorReporter;
use retrace::protocol::ElementUiHost;
use retrace::standard_controls::StandardDS;
use retrace_ratatui::{RatatuiUiHost, register_default_widgets};

use crate::common::{Demo, GalleryDS};

/// The demos, in sidebar order.
fn demos() -> Vec<Box<dyn Demo>> {
    vec![
        Box::new(button::ButtonDemo::default()),
        Box::new(boolean_input::BooleanInputDemo),
        Box::new(string_input::StringInputDemo),
        Box::new(number_input::NumberInputDemo::default()),
        Box::new(selection::SelectionDemo),
        Box::new(container::ContainerDemo),
        Box::new(list::ListDemo),
        Box::new(page::PageDemo::default()),
        Box::new(expander::ExpanderDemo),
        Box::new(string_formatter::StringFormatterDemo),
        Box::new(number_formatter::NumberFormatterDemo),
        Box::new(display::DisplayDemo),
        Box::new(icon::IconDemo),
        Box::new(image::ImageDemo),
    ]
}

/// The gallery: a sidebar of demos, the selected demo, and a line of key hints.
#[delegate_trait(ComponentImplDelegate)]
struct Gallery {
    base: ComponentBase,
    ds: GalleryDS,
    demos: Vec<Box<dyn Demo>>,
    /// The index of the demo shown when the gallery starts.  Which demo is shown after
    /// that is the state of the sidebar, so the gallery has no state of its own.
    initial: usize,
}

impl ComponentImpl for Gallery {
    fn base(&self) -> &ComponentBase {
        &self.base
    }

    fn build(&self, target: &dyn ChildPosition) -> BuildResult {
        let ds = &self.ds;

        // The root element is a column: the sidebar and the demo side by side, and
        // the key hints below them.  Layout properties that never change only need
        // setting when an element is created, hence `init_prop`.
        let column = target.fragment();
        let body = ds.container(column.next(), "row");
        body.init_prop("gap", 1.into());
        body.init_prop("height", ",".into()); // Take all the height there is.
        let cells = body.content().fragment();

        // The sidebar: a radio group of the demos.  The group keeps track of which
        // demo is picked; the initial one starts selected.
        let sidebar = ds.container(cells.next(), "box");
        sidebar.title().text("Gallery");
        sidebar.init_prop("width", 24.into());
        sidebar.init_prop("height", ",".into());
        sidebar.init_prop("padding", "0,1".into());
        let nav = ds.selection(sidebar.content(), "radio", "nav");
        for (i, demo) in self.demos.iter().enumerate() {
            let option = nav.add_option(demo.iface(), i == self.initial);
            option.label().text(demo.iface());
        }
        let selected = self
            .demos
            .iter()
            .position(|demo| nav.has_selection(demo.iface()))
            .unwrap_or(self.initial);

        // The demo, in a panel that fills the rest of the row.
        let demo = &self.demos[selected];
        let panel = ds.container(cells.next(), "panel");
        panel.title().text(demo.iface());
        panel.init_prop("padding", "0,1".into());
        panel.init_prop("gap", 1.into());
        let content = panel.content().fragment();
        ds.string_formatter(content.next(), "dim", demo.blurb());
        demo.build(ds, content.next());

        ds.string_formatter(
            column.next(),
            "dim",
            "Tab / Shift+Tab: move focus · Enter / Space: activate · Esc: quit",
        );
        Ok(())
    }
}

/// The root component: a [`Gallery`] showing demo number `initial` first.
fn gallery(initial: usize) -> impl Fn(&dyn ChildPosition) + Send + Sync {
    move |site: &dyn ChildPosition| {
        site.set(Gallery {
            base: ComponentBase::new(site.context().clone()),
            ds: GalleryDS::new(),
            demos: demos(),
            initial,
        });
    }
}

fn main() {
    let errors: Arc<dyn ErrorReporter> =
        Arc::new(|context: &str, error: &dyn Error| eprintln!("{context}: {error}"));
    let mut host = RatatuiUiHost::new(errors.clone());
    register_default_widgets(&mut host);
    host.close_on(KeyCode::Esc, KeyModifiers::NONE);

    if std::env::args().any(|arg| arg == "--screenshot") {
        screenshots(&host, &errors);
        return;
    }
    // The panel's root element is a column; the gallery builds its content.
    let handler = RetracePanelHandler::new(Arc::new(gallery(0)), "container", "col", errors);
    host.run(Box::new(handler));
}

/// Draw each demo on an in-memory terminal and print it.
fn screenshots(host: &RatatuiUiHost, errors: &Arc<dyn ErrorReporter>) {
    for (i, demo) in demos().iter().enumerate() {
        let handler =
            RetracePanelHandler::new(Arc::new(gallery(i)), "container", "col", errors.clone());
        let terminal = Terminal::new(TestBackend::new(100, 36)).expect("a test terminal");
        let (mut session, _receiver) = host.session(terminal, Box::new(handler));
        session.draw().expect("drawing on a test terminal");
        println!("==== {} ====", demo.iface());
        let buffer = session.terminal().backend().buffer();
        for y in 0..buffer.area.height {
            let row: String = (0..buffer.area.width)
                .map(|x| buffer[(x, y)].symbol())
                .collect();
            println!("{}", row.trim_end());
        }
    }
}
