//! The stylesheets and scripts that a host installs in every app it presents.
//!
//! See [`DioxusAppRegistration::install_stylesheet`](crate::DioxusAppRegistration::install_stylesheet).

use std::sync::Arc;

use dioxus::prelude::*;

use crate::app_root::APP_ROOT_CLASS;
use crate::focus::take_focus_script;

/// The class of the element that an app is rendered in, in each of its documents: it is
/// hidden until the installed stylesheets and modules have loaded.
pub(crate) const APP_CLASS: &str = "retrace-app";

/// The style of an [`APP_CLASS`] element, which fills its container: hidden, until the
/// assets have loaded.
pub(crate) const APP_STYLE: &str =
    "position: absolute; inset: 0; overflow: hidden; visibility: hidden;";

/// The URL that an app's document loads the asset `asset` from: a Dioxus [`Asset`]'s
/// string, say, or any URL.
///
/// An app built with the Dioxus CLI gets its assets' URLs from it.  An app run with
/// `cargo run` gets their paths in the filesystem instead, which the desktop platform
/// serves as they are: on Windows, a path like `C:\app\assets\style.css`, which isn't a
/// URL, so it is made one, `/C:/app/assets/style.css`, which the desktop platform serves
/// from the same file.  Anything else is a URL already, and is returned as it is.
///
/// [`DioxusAppUiHost`](crate::DioxusAppUiHost) installs stylesheets and scripts by
/// their URLs; a component library uses this for the URLs it renders itself, like an
/// image's.
pub fn asset_url(asset: impl std::fmt::Display) -> String {
    let asset = asset.to_string();
    let bytes = asset.as_bytes();
    let windows_path = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/');
    if !windows_path {
        return asset;
    }
    // The characters of the path that mean something else in a URL are escaped, which
    // the desktop platform decodes.
    let mut url = String::with_capacity(asset.len() + 1);
    url.push('/');
    for c in asset.chars() {
        match c {
            '\\' => url.push('/'),
            '%' => url.push_str("%25"),
            '#' => url.push_str("%23"),
            '?' => url.push_str("%3F"),
            c => url.push(c),
        }
    }
    url
}

/// The stylesheets and scripts installed in a host, in the order they were installed.
#[derive(Clone, Default, PartialEq)]
pub(crate) struct InstalledAssets {
    stylesheets: Vec<String>,
    /// Each script's URL, and whether it is an ES module.
    scripts: Vec<(String, bool)>,
}

impl InstalledAssets {
    /// Add a stylesheet, unless it is installed already, by its [`asset_url`].
    pub(crate) fn add_stylesheet(&mut self, href: &str) {
        let href = asset_url(href);
        if !self.stylesheets.contains(&href) {
            self.stylesheets.push(href);
        }
    }

    /// Add a script, unless it is installed already, by its [`asset_url`].
    pub(crate) fn add_script(&mut self, src: &str, module: bool) {
        let src = asset_url(src);
        if !self.scripts.iter().any(|(s, _)| *s == src) {
            self.scripts.push((src, module));
        }
    }

    /// Put the stylesheets and scripts in the document's head, followed by a script that
    /// reveals the document's apps once they have loaded: every
    /// [`APP_CLASS`] element, which is hidden until then, so that nothing shows unstyled.
    pub(crate) fn render(&self) -> Element {
        rsx! {
            for href in self.stylesheets.iter() {
                document::Stylesheet { key: "{href}", href: href.clone() }
            }
            for (src , module) in self.scripts.iter() {
                document::Script {
                    key: "{src}",
                    src: src.clone(),
                    r#type: module.then(|| "module".to_owned()),
                }
            }
            document::Script { r#type: "module", {self.reveal_script()} }
        }
    }

    /// The module that reveals the apps: it waits for the installed modules, by
    /// importing them (which doesn't run them again), and for the document's stylesheets
    /// (a link has its `sheet` once its stylesheet has loaded), then makes the apps
    /// visible.  A module or stylesheet that fails to load doesn't keep them hidden;
    /// classic scripts aren't waited for.  Then it defines the function that takes the
    /// focus as the application asks (see
    /// [`take_focus_on_request`](crate::take_focus_on_request)), which couldn't be done
    /// while the app was hidden, and in the next frame, it calls it, if an element has
    /// asked for the focus, or otherwise gives the app root the focus, unless something
    /// in the app has it.
    fn reveal_script(&self) -> String {
        let modules: Vec<String> = self
            .scripts
            .iter()
            .filter(|(_, module)| *module)
            .map(|(src, _)| format!("{src:?}"))
            .collect();
        format!(
            r#"await Promise.all([{modules}].map((src) =>
  import(new URL(src, document.baseURI)).catch(() => {{}})));
await Promise.all([...document.querySelectorAll("link[rel=stylesheet]")].map((link) =>
  link.sheet || new Promise((done) => {{ link.onload = link.onerror = done; }})));
for (const app of document.querySelectorAll(".{APP_CLASS}")) app.style.visibility = "";
{take_focus}
requestAnimationFrame(() => {{
  if (window._RETRACE_FOCUS_TARGET !== undefined) {{
    window._RETRACE_TAKE_FOCUS();
    return;
  }}
  const root = document.querySelector(".{APP_ROOT_CLASS}");
  if (root && !root.contains(document.activeElement)) root.focus();
}});"#,
            modules = modules.join(", "),
            take_focus = take_focus_script(),
        )
    }
}

/// A shared reference to a host's [`InstalledAssets`], which [`AppView`](crate::AppView)
/// provides as context, for the other documents an app opens, like desktop popups'.
/// References are equal when they refer to the same assets.
#[derive(Clone, Default)]
pub(crate) struct AssetsRef(pub(crate) Arc<InstalledAssets>);

impl PartialEq for AssetsRef {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_paths_are_made_urls() {
        assert_eq!(
            asset_url(r"D:\proj\app\vendor\a b#1.css"),
            "/D:/proj/app/vendor/a b%231.css"
        );
        assert_eq!(asset_url("C:/app/x.js"), "/C:/app/x.js");
        for url in [
            "/assets/style-abc123.css",
            "/home/me/app/style.css",
            "https://example.com/a.css",
            "style.css",
        ] {
            assert_eq!(asset_url(url), url);
        }
    }

    #[test]
    fn each_asset_is_installed_once_in_order() {
        let mut assets = InstalledAssets::default();
        assets.add_stylesheet("a.css");
        assets.add_script("a.js", true);
        assets.add_stylesheet("b.css");
        assets.add_stylesheet("a.css");
        assets.add_script("b.js", false);
        assets.add_script("a.js", false);
        assert_eq!(assets.stylesheets, ["a.css", "b.css"]);
        assert_eq!(
            assets.scripts,
            [("a.js".to_owned(), true), ("b.js".to_owned(), false)]
        );
    }
}
