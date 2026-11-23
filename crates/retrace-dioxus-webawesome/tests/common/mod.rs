//! What the widget tests share: rendering an app built with the Web Awesome widgets to
//! HTML, with `dioxus-ssr`.

use std::error::Error;
use std::sync::{Arc, Mutex};

use dioxus::core::NoOpMutations;
use dioxus::prelude::*;
use retrace::{
    BuildContext, ChildPosition, ErrorReporter, RetraceElementAppHandler, WindowControl,
};
use retrace_dioxus::{AppSession, DioxusAppUiHost, RetraceElement};
use retrace_dioxus_webawesome::register_widgets;

/// Collects the errors reported.
#[derive(Default)]
struct Errors(Mutex<Vec<String>>);

impl ErrorReporter for Errors {
    fn report(&self, context_message: &str, error: &dyn Error) {
        self.0
            .lock()
            .unwrap()
            .push(format!("{context_message}: {error}"));
    }
}

/// Renders the app's root.
#[component]
fn TestRoot(session: AppSession) -> Element {
    rsx! {
        RetraceElement { element: session.root() }
    }
}

/// The HTML of an app whose root holds what `build` builds, with the Web Awesome
/// widgets registered, and the errors reported.
pub fn render(build: impl Fn(&dyn ChildPosition) + Send + Sync + 'static) -> (String, Vec<String>) {
    render_with(|_| {}, build)
}

/// Like [`render`], with the host configured by `configure` after the widgets are
/// registered: to register more icons, say.
#[allow(dead_code)]
pub fn render_with(
    configure: impl FnOnce(&mut DioxusAppUiHost),
    build: impl Fn(&dyn ChildPosition) + Send + Sync + 'static,
) -> (String, Vec<String>) {
    let errors = Arc::new(Errors::default());
    let mut host = DioxusAppUiHost::new(errors.clone());
    register_widgets(&mut host);
    configure(&mut host);
    let renderer = move |_: &dyn BuildContext, root: &dyn WindowControl| {
        build(root.content());
        true
    };
    let handler = RetraceElementAppHandler::new(Arc::new(renderer), errors.clone());
    let session = host.session(Box::new(handler));
    session.create(None);
    let mut dom = VirtualDom::new_with_props(TestRoot, TestRootProps { session });
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);
    let html = dioxus_ssr::render(&dom);
    let errors = errors.0.lock().unwrap().clone();
    (html, errors)
}
