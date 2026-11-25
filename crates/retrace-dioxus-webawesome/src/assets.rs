//! Loading Web Awesome, from the copy of it that comes with the crate: the theme, and
//! the module of each component that a widget uses; and the crate's own stylesheet,
//! which gives the app the theme's look.
//!
//! See the crate documentation for an overview.

use dioxus::prelude::*;
use retrace_dioxus::DioxusAppRegistration;

/// The version of Web Awesome that the widgets are written against, and that comes with
/// the crate.
pub const WEBAWESOME_VERSION: &str = "3.15.0";

/// The files of Web Awesome's browser build that the widgets use, vendored in the crate
/// by the `update_webawesome` example, as a folder asset.  The folder is served as it
/// is: each module finds the modules it imports beside it, by their relative paths.
///
/// An app built with the Dioxus CLI (`dx serve`, `dx bundle`) gets the folder in its
/// bundle, on any platform.  An app run with `cargo run`, on the desktop, gets it from
/// the crate's own directory.
const WEBAWESOME: Asset = asset!("/vendor/webawesome", AssetOptions::folder());

/// The crate's own stylesheet, which isn't Web Awesome's: it styles the app's root
/// element, and desktop popups' windows, with the theme's surface, text, and font, and
/// layers with the same surface.
const APP_STYLESHEET: Asset = asset!("/assets/app.css");

/// The crate's own script, which reports the Web Awesome events that widgets report, but
/// that Dioxus can't read, like an accordion item's expanding or a `<wa-input>`'s value,
/// through the presenter's [DOM event channel](retrace_dioxus::dom_events).
const EVENTS_SCRIPT: Asset = asset!("/assets/events.js");

/// The URL of the folder that Web Awesome's files are served from, as the widgets
/// install them: each file's URL is its path in Web Awesome's browser build, appended
/// to this.  When the app is run with `cargo run`, it is the path of the folder in the
/// crate's directory.
pub fn webawesome_base_url() -> String {
    WEBAWESOME.to_string()
}

/// Install the stylesheet at `path` in Web Awesome's browser build.
fn install_stylesheet(registration: &mut dyn DioxusAppRegistration, path: &str) {
    registration.install_stylesheet(&format!("{WEBAWESOME}/{path}"));
}

/// Install the ES module at `path` in Web Awesome's browser build.
fn install_module(registration: &mut dyn DioxusAppRegistration, path: &str) {
    registration.install_script(&format!("{WEBAWESOME}/{path}"), true);
}

/// Install Web Awesome's native styles, which style HTML's own elements, like the
/// [typographic containers](retrace_dioxus#the-typographic-containers)' headings,
/// paragraphs, and links, in the theme; its default theme, which every widget is styled
/// with; and the crate's stylesheet, which gives the app the theme's look around the
/// widgets.
pub(crate) fn install_theme(registration: &mut dyn DioxusAppRegistration) {
    install_stylesheet(registration, "styles/native.css");
    install_stylesheet(registration, "styles/themes/default.css");
    registration.install_stylesheet(&APP_STYLESHEET.to_string());
}

/// Install the crate's script that reports the Web Awesome events that widgets report
/// through the presenter's [DOM event channel](retrace_dioxus::dom_events).
pub(crate) fn install_events(registration: &mut dyn DioxusAppRegistration) {
    registration.install_script(&EVENTS_SCRIPT.to_string(), false);
}

/// Install the module of the Web Awesome component `name`, which defines its element,
/// `<wa-name>`: a widget made of the component installs it as it registers.
pub(crate) fn install_component(registration: &mut dyn DioxusAppRegistration, name: &str) {
    install_module(registration, &format!("components/{name}/{name}.js"));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without the Dioxus CLI, the folder is the vendored one in the crate's directory.
    #[test]
    fn the_folder_is_the_vendored_one() {
        let folder = std::path::PathBuf::from(webawesome_base_url());
        assert!(folder.ends_with("vendor/webawesome"), "{folder:?}");
        assert!(
            folder.join("styles/themes/default.css").is_file(),
            "{folder:?}"
        );
    }
}
