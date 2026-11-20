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
//! Each widget loads Web Awesome as it renders (see [`webawesome_assets`]): its default
//! theme and the autoloader that defines its components, version
//! [`WEBAWESOME_VERSION`], from Web Awesome's CDN.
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

use retrace_dioxus::DioxusAppUiHost;

/// Register every widget in the crate with `host`, for all of its styles.
pub fn register_widgets(host: &mut DioxusAppUiHost) {
    button::register(host);
}
