//! A Retrace app on Dioxus, styled with Bulma: a gallery of its design system's
//! widgets, put together the way a Retrace app should be, to grow from.
//!
//! An app has three parts:
//!
//! 1. Its *design system*, [`AppDS`], in `design_system/mod.rs`: the app's composition
//!    root, which holds the app's shared state, [`AppState`], from `app_state.rs`, and
//!    offers the components that the app is built with; and the widgets that present
//!    them, which it registers with the presenter.
//! 2. Its *app component*, [`AppInstance`](app::AppInstance), in `app.rs`, which the
//!    design system's [`app`](AppDS::app) component function places: it builds the
//!    app's UI, the gallery, with the demos in `gallery`.
//! 3. Its entry point, [`main`], below, which makes the design system, describes the
//!    app's root with a renderer, and runs it on the Dioxus presenter.
//!
//! Run it with `dx serve` (on the desktop, by default, or with `--platform web`, say).
//! It runs with `cargo run -p retrace-dioxus-bulma-example` too, but unstyled: Bulma's
//! Sass is compiled by the Dioxus CLI.

mod app;
mod app_state;
mod design_system;
mod gallery;

use std::error::Error;
use std::sync::Arc;

use retrace_core::{
    BuildContext, DisplayControlExt, ElementUiHost, ErrorReporter, Observable, PROP_TITLE,
    RetraceElementAppHandler, WindowControl,
};
use retrace_dioxus::{DioxusAppUiHost, PROP_CLASS};

use crate::app_state::AppState;
use crate::design_system::AppDS;

fn main() {
    // Errors that Retrace catches, rather than letting them stop the app, are reported
    // here.
    let errors: Arc<dyn ErrorReporter> =
        Arc::new(|context: &str, error: &dyn Error| eprintln!("{context}: {error}"));

    // The design system, and with it, the app's shared state.
    let ds = AppDS::new();

    // The app's root renderer: the build procedure of the app's root, which runs again
    // whenever something it read changes.  Returning false would close the app.
    let renderer = move |ctx: &dyn BuildContext, root: &dyn WindowControl| {
        // The window's title never changes, so it is only set when the root is new.
        root.init_prop(PROP_TITLE, "Retrace Bulma example".into());
        // The root's class is Bulma's theme, for everything in the app.  Reading the
        // state with the root's refresh listener builds the root again when it changes,
        // wherever it is changed from.
        let dark = *ds.state.dark_mode.lock_read(Some(&ctx.refresh_listener()));
        root.set_str(PROP_CLASS, if dark { "theme-dark" } else { "theme-light" });
        // The root's content is the app's windows, which the app component makes.
        ds.app(root.content());
        true
    };

    // The renderer as an app of the element protocol, which any presenter can run, and
    // the presenter: Dioxus.
    let handler = RetraceElementAppHandler::new(Arc::new(renderer), errors.clone());
    let mut host = DioxusAppUiHost::new(errors);
    // The widgets that present the design system's elements.
    design_system::register(&mut host);
    host.run(Box::new(handler));
}
