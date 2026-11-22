//! Tests of the button, rendered to HTML with `dioxus-ssr`.

use std::error::Error;
use std::sync::{Arc, Mutex};

use dioxus::core::NoOpMutations;
use dioxus::prelude::*;
use retrace::{
    BuildContext, ChildPosition, ErrorReporter, RetraceElementAppHandler, StandardDS,
    StandardElementDS, WindowControl,
};
use retrace_dioxus::{AppSession, DioxusAppUiHost, PROP_CLASS, RetraceElement};
use retrace_dioxus_webawesome::{BUTTON_STYLES, register_widgets};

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
fn render(build: impl Fn(&dyn ChildPosition) + Send + Sync + 'static) -> (String, Vec<String>) {
    let errors = Arc::new(Errors::default());
    let mut host = DioxusAppUiHost::new(errors.clone());
    register_widgets(&mut host);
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

#[test]
fn a_button_is_a_wa_button_of_its_variant_and_size() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let button = ds.button(site, "brand-l", "ok");
        button.label().text("OK");
        button.set_prop("appearance", "outlined".into());
        button.set_prop("pill", true.into());
        button.is_clicked();
    });
    assert!(
        html.contains(
            "<wa-button data-retrace-id=\"1\" variant=\"brand\" size=\"l\" appearance=\"outlined\" pill=\"\">OK</wa-button>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_buttons_class_property_is_its_class() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let button = ds.button(site, "brand-m", "ok");
        button.label().text("OK");
        button.set_prop(PROP_CLASS, "wide".into());
        button.is_clicked();
    });
    assert!(
        html.contains("<wa-button class=\"wide\" data-retrace-id=\"1\" variant=\"brand\" size=\"m\">OK</wa-button>"),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn the_icon_and_badge_are_before_and_after_the_label_only_when_there_are_any() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let list = site.fragment();
        let plain = ds.button(list.next(), "neutral-m", "plain");
        plain.label().text("Plain");
        plain.is_clicked();
        let decorated = ds.button(list.next(), "neutral-m", "decorated");
        decorated.label().text("Decorated");
        decorated.icon().text("*");
        decorated.badge().text("3");
        decorated.is_clicked();
    });
    assert!(
        html.contains("size=\"m\">Plain</wa-button>"),
        "the empty slots are left out: {html}"
    );
    assert!(
        html.contains(
            "size=\"m\"><span slot=\"start\">*</span>Decorated<span slot=\"end\">3</span></wa-button>"
        ),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_button_is_disabled_unless_it_is_enabled_and_its_clicks_are_listened_for() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let list = site.fragment();
        let live = ds.button(list.next(), "success-s", "live");
        live.label().text("Live");
        live.is_clicked();
        let unread = ds.button(list.next(), "success-s", "unread");
        unread.label().text("Unread");
        let disabled = ds.button(list.next(), "success-s", "disabled");
        disabled.label().text("Disabled");
        disabled.set_enabled(false);
        disabled.is_clicked();
    });
    assert!(html.contains("size=\"s\">Live</wa-button>"), "{html}");
    assert!(
        html.contains("size=\"s\" disabled=true>Unread</wa-button>"),
        "{html}"
    );
    assert!(
        html.contains("size=\"s\" disabled=true>Disabled</wa-button>"),
        "{html}"
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn every_style_is_registered() {
    let ds = StandardElementDS::new();
    let (html, errors) = render(move |site| {
        let list = site.fragment();
        for style in BUTTON_STYLES {
            let button = ds.button(list.next(), style, style);
            button.label().text(style);
            button.is_clicked();
        }
    });
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(html.matches("<wa-button").count(), BUTTON_STYLES.len());
    assert!(html.contains("variant=\"danger\" size=\"xl\""), "{html}");
}
