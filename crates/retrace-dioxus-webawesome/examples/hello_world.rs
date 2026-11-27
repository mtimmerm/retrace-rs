//! Hello, world: the smallest Retrace app on Dioxus, with a Web Awesome button that
//! closes it.
//!
//! Run it on the desktop with
//! `cargo run -p retrace-dioxus-webawesome --example hello_world --features desktop`.

use std::error::Error;
use std::sync::Arc;

use retrace_core::{
    BuildContext, DisplayControlExt, ElementUiHost, ErrorReporter, PROP_TITLE, PropValue,
    RetraceElementAppHandler, StandardDS, StandardElementDS, WindowControl,
};
use retrace_dioxus::{DioxusAppUiHost, PROP_CLASS, PROP_SIZE};
use retrace_dioxus_webawesome::{BUTTON_STYLE_BRAND_M, register_widgets};

fn main() {
    // Errors that Retrace catches, rather than letting them stop the app, are reported
    // here.
    let errors: Arc<dyn ErrorReporter> =
        Arc::new(|context: &str, error: &dyn Error| eprintln!("{context}: {error}"));

    // The design system: the components the app is built with.  The standard element
    // design system makes the standard elements, which the presenter shows with the
    // widgets registered for them below.  A bigger app makes a design system of its own
    // around it (see the ratatui `counter` and `gallery` examples).
    let ds = StandardElementDS::new();

    // The app's root renderer: the build procedure of the app's root, which runs again
    // whenever something it read changes, or input arrives for something it built.
    // Returning false closes the app.
    let renderer = move |_ctx: &dyn BuildContext, root: &dyn WindowControl| {
        // The window's title and the app's classes never change, so they are only set
        // when the root is new.  Web Awesome's `wa-dark` class puts everything in the
        // app in its dark mode.
        root.init_prop(PROP_TITLE, "Hello, world".into());
        root.init_prop(PROP_CLASS, "wa-dark".into());
        root.init_prop(PROP_SIZE, PropValue::Coords((400.0, 300.0)));

        // The root's content is the app's windows.  This app has one: a column, with
        // its content in the middle.
        let window = ds.container(root.content(), "col");
        window.init_str("justify", "center");
        window.init_str("align", "center");
        window.init_number("gap", 16.0);
        let column = window.content().fragment();
        column.next().text("Hello, world!");

        // A Web Awesome button, in the style with that name: brand-colored, medium.
        let close = ds.button(column.next(), BUTTON_STYLE_BRAND_M, "close");
        close.label().text("Close");

        // Retrace is "immediate input": a click isn't a callback, it's something the
        // button reports in the build after it happened.  Asking is also what makes the
        // button clickable at all.  When it was clicked, the app closes.
        !close.is_clicked()
    };

    // The renderer as an app of the element protocol, which any presenter can run...
    let handler = RetraceElementAppHandler::new(Arc::new(renderer), errors.clone());

    // ... and the presenter: Dioxus, with the Web Awesome widgets.
    let mut host = DioxusAppUiHost::new(errors);
    register_widgets(&mut host);
    host.run(Box::new(handler));
}
