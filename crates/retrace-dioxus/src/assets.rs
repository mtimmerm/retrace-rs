//! The stylesheets and scripts that a host installs in every app it presents.
//!
//! See [`DioxusAppRegistration::install_stylesheet`](crate::DioxusAppRegistration::install_stylesheet).

use std::sync::Arc;

use dioxus::prelude::*;

/// The stylesheets and scripts installed in a host, in the order they were installed.
#[derive(Clone, Default, PartialEq)]
pub(crate) struct InstalledAssets {
    stylesheets: Vec<String>,
    /// Each script's URL, and whether it is an ES module.
    scripts: Vec<(String, bool)>,
}

impl InstalledAssets {
    /// Add a stylesheet, unless it is installed already.
    pub(crate) fn add_stylesheet(&mut self, href: &str) {
        if !self.stylesheets.iter().any(|s| s == href) {
            self.stylesheets.push(href.to_owned());
        }
    }

    /// Add a script, unless it is installed already.
    pub(crate) fn add_script(&mut self, src: &str, module: bool) {
        if !self.scripts.iter().any(|(s, _)| s == src) {
            self.scripts.push((src.to_owned(), module));
        }
    }

    /// Put the stylesheets and scripts in the document's head.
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
        }
    }
}

/// A shared reference to a host's [`InstalledAssets`], which [`AppView`](crate::AppView)
/// provides as context, for the other documents an app opens, like desktop popups'.
/// References are equal when they refer to the same assets.
#[derive(Clone)]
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
