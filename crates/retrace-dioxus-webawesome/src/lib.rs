//! # Web Awesome widgets for Retrace on Dioxus
//!
//! This crate presents the standard Retrace elements with [Web Awesome]'s web
//! components, for the Dioxus presenter, [`retrace_dioxus`].  The presenter itself has
//! no opinion about how elements look: an app chooses a widget library, like this one,
//! and registers its widgets with its host.
//!
//! ```no_run
//! # use std::sync::Arc;
//! # use retrace::ErrorReporter;
//! # use retrace_dioxus::DioxusAppUiHost;
//! # fn host(errors: Arc<dyn ErrorReporter>) {
//! let mut host = DioxusAppUiHost::new(errors);
//! retrace_dioxus_webawesome::register_widgets(&mut host);
//! # }
//! ```
//!
//! The `hello_world` example is a complete app; run it on the desktop with
//! `cargo run -p retrace-dioxus-webawesome --example hello_world --features desktop`.
//! The crate's `desktop` feature turns on Dioxus's desktop platform, which the examples
//! need; an app enables its own platform instead.
//!
//! [`register_widgets`] also installs the parts of Web Awesome that the widgets use in
//! the host, which puts them in every app the host presents: its default theme, and the
//! module of each Web Awesome component that a widget is made of.  With them, it
//! installs a stylesheet of the crate's own, which gives the app's root element (and
//! desktop popups' windows) the theme's surface, text color, and font, and gives layers
//! the same surface, to hide what's behind them, so the whole app has Web Awesome's
//! look.  Web Awesome's classes for the whole page, like `wa-dark` for
//! its dark mode, go in the root's [`class`](retrace_dioxus::PROP_CLASS) property.
//!
//! Those files come with
//! the crate (Web Awesome version [`WEBAWESOME_VERSION`], under its MIT license), as a
//! Dioxus asset, so apps don't load anything from the web.  An app built with the
//! Dioxus CLI bundles them, on any platform; one run with `cargo run`, on the desktop,
//! loads them from the crate's directory.
//!
//! The `update_webawesome` example vendors them: it collects what [`register_widgets`]
//! installs, and copies those files, and every file they import, from Web Awesome's
//! package.  A widget that needs another component installs it as it registers, and
//! running the example again vendors it.
//!
//! # The widgets
//!
//! Each widget is a [renderer](retrace_dioxus::DioxusRetraceRenderer) of one element
//! interface, registered for each of the styles it supports.  The styles are named for
//! Web Awesome's own options, so that an app chooses them directly, and each has a
//! constant.
//!
//! | Interface | Styles | Renderer |
//! |---|---|---|
//! | `button` | [`BUTTON_STYLES`]: each of the [`BUTTON_VARIANTS`] in each of the [`BUTTON_SIZES`], as in `neutral-xs` ([`BUTTON_STYLE_NEUTRAL_XS`]) | [`render_button`] |
//!
//! [Web Awesome]: https://webawesome.com

mod assets;
mod button;

pub use assets::*;
pub use button::*;

use retrace_dioxus::DioxusAppRegistration;

/// Register every widget in the crate, for all of its styles, with `registration` (a
/// [`DioxusAppUiHost`](retrace_dioxus::DioxusAppUiHost), say), and install the parts of
/// Web Awesome that they use: its theme, and each widget's component, with the crate's
/// stylesheet for the app around them.
pub fn register_widgets(registration: &mut dyn DioxusAppRegistration) {
    assets::install_theme(registration);
    button::register(registration);
}
