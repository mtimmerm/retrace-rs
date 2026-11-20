//! Loading Web Awesome: its stylesheet and the script that defines its components.
//!
//! See the crate documentation for an overview.

use dioxus::prelude::*;

/// The version of Web Awesome that the widgets are written against, and load.
pub const WEBAWESOME_VERSION: &str = "3.15.0";

/// The default theme's stylesheet, from Web Awesome's CDN.
pub const WEBAWESOME_THEME_URL: &str =
    "https://ka-f.webawesome.com/webawesome@3.15.0/styles/themes/default.css";

/// The autoloader, from Web Awesome's CDN: it defines each Web Awesome component the
/// first time the page uses it.
pub const WEBAWESOME_LOADER_URL: &str =
    "https://ka-f.webawesome.com/webawesome@3.15.0/webawesome.loader.js";

/// Web Awesome's stylesheet and autoloader, in the document's head.
///
/// Every widget renders this along with itself, so that whatever uses a widget has Web
/// Awesome loaded, however the app was launched.  Dioxus puts each stylesheet and
/// script in the head once, however many widgets render it.
pub fn webawesome_assets() -> Element {
    rsx! {
        document::Stylesheet { href: WEBAWESOME_THEME_URL }
        document::Script { r#type: "module", src: WEBAWESOME_LOADER_URL }
    }
}
