//! The crate has every file that the widgets install: the vendored copy of Web Awesome
//! has what they install from it.

use std::path::Path;

use retrace_dioxus::{DioxusAppRegistration, DioxusRetraceRenderer};
use retrace_dioxus_webawesome::{register_widgets, webawesome_base_url};

/// Collects the URLs of what the widgets install.
#[derive(Default)]
struct Installed(Vec<String>);

impl DioxusAppRegistration for Installed {
    fn register(&mut self, _iface: &str, _style: &str, _renderer: DioxusRetraceRenderer) {}

    fn install_stylesheet(&mut self, href: &str) {
        self.0.push(href.to_owned());
    }

    fn install_script(&mut self, src: &str, _module: bool) {
        self.0.push(src.to_owned());
    }
}

/// Run the `update_webawesome` example when this fails for a file of Web Awesome's: a
/// widget installs a file that isn't vendored.
#[test]
fn every_installed_file_is_in_the_crate() {
    let mut installed = Installed::default();
    register_widgets(&mut installed);
    let base = webawesome_base_url();
    assert!(installed.0.iter().any(|url| url.starts_with(&base)));
    for url in &installed.0 {
        assert!(Path::new(url).is_file(), "{url} isn't in the crate");
    }
}
