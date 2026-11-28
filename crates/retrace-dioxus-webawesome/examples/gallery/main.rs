//! A gallery of the widgets that `retrace-dioxus-webawesome` ships with, and the
//! containers that the Dioxus presenter has of its own.
//!
//! Run it on the desktop with
//! `cargo run -p retrace-dioxus-webawesome --example gallery --features desktop`.  Pick
//! a widget in the navigation to see its styles, change their properties with the
//! controls below them, and try the input controls for real.  The switch in the header
//! turns Web Awesome's dark mode on and off.
//!
//! The gallery is put together like any Retrace app (the `hello_world` example is the
//! smallest): a design system, which holds the app's state and offers its components;
//! the app's component; and the entry point, which runs the app.  This file walks
//! through them.
//!
//! The demos are organized by widget: the demo for buttons is in `button/mod.rs`, and so
//! on.  Each is a small, self-contained example of using the widget through the standard
//! design system.  `common.rs` has what they share, and explains the *immediate input*
//! style they are written in: read the controls, then build what depends on them,
//! keeping state of your own only when no control holds it.  If you know React, start
//! with its "Retrace for React developers" section: the comments in the demos refer back
//! to it by name.
//!
//! `cargo run -p retrace-dioxus-webawesome --example gallery --features desktop -- --html`
//! prints every demo as HTML instead of running, with any errors reported, which is how
//! the demos are checked without a window.

mod accordion;
mod animation;
mod badge;
mod boolean_input;
mod breadcrumb;
mod button;
mod callout;
mod card;
mod common;
mod details;
mod divider;
mod feedback;
mod icon;
mod layout;
mod number_input;
mod pagination;
mod qr_code;
mod scroller;
mod selection;
mod string_input;
mod tabs;
mod typography;

use std::error::Error;
use std::sync::{Arc, Mutex};

use delegate_trait::delegate_trait;
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;
use retrace_core::{
    BuildContext, BuildResult, ComponentBase, ComponentImpl, ComponentImplDelegate,
    DisplayControlExt, ElementUiHost, EncapsulatedComponent, ErrorReporter, Observable, PROP_TITLE,
    PropValue, RetraceElementAppHandler, SiteRef, StandardDS, WindowControl,
};
use retrace_dioxus::{
    AppSession, DioxusAppRegistration, DioxusAppUiHost, PROP_ALIGN, PROP_CLASS, PROP_JUSTIFY,
    PROP_SIZE, RetraceElement,
};
use retrace_dioxus_webawesome::{
    BOOLEAN_INPUT_STYLE_SWITCH, CONTAINER_STYLE_PAGE, PAGE_PROP_MAX_WIDTH, PAGE_SLOT_HEADER,
    PAGE_SLOT_NAVIGATION, SEGMENTED_GROUP_PROP_ORIENTATION, SELECTION_GROUP_STYLE_SEGMENTED,
    register_widgets,
};

use crate::common::GalleryDS;

//== STEP 1 ===========================================================================
// The design system: `GalleryDS`, in `common.rs`.  It holds the app's state, and the
// components the app builds with, including the app's own component function,
// `GalleryDS::app`, which places the component below.

//== STEP 2 ===========================================================================
// The app's component: an *instance*, holding the app's state that belongs to it, and
// its build procedure, which builds the app's window.

/// The demos, in navigation order, each with its name and the component that builds
/// it with the design system `ds`.  Components are objects so that they can be given
/// what they need, like the design system, when they are made, rather than finding it
/// in a context (see "Components are objects" in `common.rs`).
fn demos(ds: &Arc<GalleryDS>) -> Vec<(&'static str, Arc<dyn EncapsulatedComponent>)> {
    let ds = || ds.clone();
    vec![
        ("Button", Arc::new(button::ButtonDemo::new(ds()))),
        (
            "Text input",
            Arc::new(string_input::StringInputDemo::new(ds())),
        ),
        (
            "Checkbox and switch",
            Arc::new(boolean_input::BooleanInputDemo::new(ds())),
        ),
        (
            "Number input and slider",
            Arc::new(number_input::NumberInputDemo::new(ds())),
        ),
        ("Radio group", Arc::new(selection::SelectionDemo::new(ds()))),
        ("Tabs", Arc::new(tabs::TabsDemo::new(ds()))),
        (
            "Pagination",
            Arc::new(pagination::PaginationDemo::new(ds())),
        ),
        ("Accordion", Arc::new(accordion::AccordionDemo::new(ds()))),
        (
            "Details, dialog, and drawer",
            Arc::new(details::DetailsDemo::new(ds())),
        ),
        ("Card", Arc::new(card::CardDemo::new(ds()))),
        ("Badge", Arc::new(badge::BadgeDemo::new(ds()))),
        (
            "Breadcrumb",
            Arc::new(breadcrumb::BreadcrumbDemo::new(ds())),
        ),
        ("Callout", Arc::new(callout::CalloutDemo::new(ds()))),
        ("Animation", Arc::new(animation::AnimationDemo::new(ds()))),
        ("Scroller", Arc::new(scroller::ScrollerDemo::new(ds()))),
        ("Divider", Arc::new(divider::DividerDemo::new(ds()))),
        ("QR code", Arc::new(qr_code::QrCodeDemo::new(ds()))),
        (
            "Skeleton and spinner",
            Arc::new(feedback::FeedbackDemo::new(ds())),
        ),
        ("Icon", Arc::new(icon::IconDemo::new(ds()))),
        (
            "Typography",
            Arc::new(typography::TypographyDemo::new(ds())),
        ),
        ("Layout", Arc::new(layout::LayoutDemo::new(ds()))),
    ]
}

/// An instance of the gallery app: a page with a header, the navigation of the demos,
/// and the selected demo.  [`GalleryDS::app`] places it.
///
/// `#[delegate_trait(ComponentImplDelegate)]` is a promise to implement
/// [`ComponentImpl`], whose [`base`](ComponentImpl::base) is the [`ComponentBase`] that
/// does the hard part of being a node, and in return the instance is a node: it can be
/// placed at a site, and is built again when what it read changes.
#[delegate_trait(ComponentImplDelegate)]
struct GalleryAppInstance {
    base: ComponentBase,
    /// The design system, which the instance builds with.  Most of an app's component
    /// instances hold it, and through it, the app's state.
    ds: Arc<GalleryDS>,
    /// The demos: each one's name, shown in the navigation, and the component that
    /// builds it.
    demos: Vec<(&'static str, Arc<dyn EncapsulatedComponent>)>,
    /// The index of the demo shown when the gallery starts.  Which demo is shown after
    /// that is the state of the navigation, so the gallery has no state of its own.
    initial: usize,
}

impl ComponentImpl for GalleryAppInstance {
    fn base(&self) -> &ComponentBase {
        &self.base
    }

    fn build(&self, target: SiteRef) -> BuildResult {
        let ds = &*self.ds;

        // The gallery is the root's content, so what it puts at its site is the app's
        // windows: it has one, a Web Awesome page layout, which fills the window.  A
        // dialog would be a second window, on top of it.
        let page = ds.container(target, CONTAINER_STYLE_PAGE);
        // No wider than is comfortable to read: a wider window centers it.  It never
        // changes, so it only needs setting when the page is created.
        page.init_str(PAGE_PROP_MAX_WIDTH, "90rem");

        // The header: the gallery's name, and the dark mode switch, at either end.
        let header = ds.container(page.slot(PAGE_SLOT_HEADER), "row");
        header.init_str(PROP_JUSTIFY, "space-between");
        header.init_str(PROP_ALIGN, "center");
        let ends = header.content().fragment();
        ds.container(ends.next(), "h1")
            .content()
            .text("Retrace gallery");
        // The switch shows the app's state, and changes it.  The state is the design
        // system's, since the root renderer reads it too ("Your own state, and when to
        // refresh"): changing it builds the root again.
        let dark = ds.boolean_input(
            ends.next(),
            BOOLEAN_INPUT_STYLE_SWITCH,
            "dark",
            false,
            Some(*ds.dark.lock_read(None)),
        );
        dark.label().text("Dark mode");
        if dark.is_changed() {
            *ds.dark.lock_change() = dark.value() == Some(true);
        }

        // The navigation: a column of buttons, one for each demo, of which one is
        // selected.  The group keeps track of which demo is picked; the initial one
        // starts selected.  One demo at a time: selecting one turns the previous one
        // off.
        let nav = ds.selection(
            page.slot(PAGE_SLOT_NAVIGATION),
            SELECTION_GROUP_STYLE_SEGMENTED,
            "nav",
            false,
        );
        nav.init_str(SEGMENTED_GROUP_PROP_ORIENTATION, "vertical");
        nav.init_str(PROP_CLASS, "gallery-nav");

        // The demo, in a column in the page's main area: its name, and the demo itself.
        let demo = ds.container(page.content(), "col");
        demo.init_str(PROP_CLASS, "gallery-demo");
        let column = demo.content().fragment();
        let title = ds.container(column.next(), "h2");
        let mut did_select = false;

        // Each option is read as soon as it is made, and the demo it selects is put in
        // the panel, which was made above: the panel is rendered beside the navigation
        // whatever order they are built in ("Build order isn't render order").  The
        // option for the initial demo starts selected; after that, the options keep
        // their own state ("Defaults only apply once").
        for (i, (name, component)) in self.demos.iter().enumerate() {
            let option = nav.add_option(name, i == self.initial);
            option.label().text(name);
            // Asking whether the user changed it is what makes it live ("Asking is
            // listening").
            option.is_changed();
            if option.value() && !did_select {
                title.content().text(name);
                // `select` shows the site for this demo, and keeps the sites of the
                // others, with their state, for when they are shown again ("Hidden
                // isn't unmounted").
                component.at(column.next().select(name));
                did_select = true;
            }
        }
        if !did_select {
            // Nothing is chosen.  The user can't turn a radio button off, but an
            // application could: show nothing, but keep the demos' state.
            title.content().blank();
            column.next().select("").blank();
        }
        Ok(())
    }
}

//== STEP 3 ===========================================================================
// The entry point: make the design system, and with it the app's state; describe the
// app's root with a renderer; and run it on a presenter.

/// The app's root renderer, which builds the app's root, a [`WindowControl`], with the
/// gallery showing demo number `initial` first.  It is the build procedure of the root,
/// so it runs whenever something it read changes.
fn renderer(
    ds: Arc<GalleryDS>,
    initial: usize,
) -> impl Fn(&dyn BuildContext, &dyn WindowControl) -> bool + Send + Sync {
    move |ctx: &dyn BuildContext, root: &dyn WindowControl| {
        // The title and the window's size never change, so they only need setting when
        // the root is new.
        root.init_prop(PROP_TITLE, "Retrace gallery".into());
        root.init_prop(PROP_SIZE, PropValue::Coords((1200.0, 800.0)));

        // The root's classes are for styles of the whole app: Web Awesome's `wa-dark`
        // puts everything in its dark mode.  Reading the state with the root's refresh
        // listener builds the root again when it changes, wherever it is changed from.
        let dark = *ds.dark.lock_read(Some(&ctx.refresh_listener()));
        root.set_str(PROP_CLASS, if dark { "wa-dark" } else { "" });

        // The root's content is the app's windows, which the gallery makes.  This runs
        // every time the root is built, and the gallery instance is reused each time.
        ds.app(root.content(), initial);

        // Returning false would close the app; the window's own close button closes it.
        true
    }
}

/// Register the presenter's widgets: Web Awesome's, and the gallery's stylesheet.
fn register(host: &mut DioxusAppUiHost) {
    register_widgets(host);
    host.install_stylesheet(&asset!("/examples/gallery/gallery.css").to_string());
}

fn main() {
    let errors: Arc<dyn ErrorReporter> =
        Arc::new(|context: &str, error: &dyn Error| eprintln!("{context}: {error}"));

    if std::env::args().any(|arg| arg == "--html") {
        print_html();
        return;
    }

    // The presenter: Dioxus, with the Web Awesome widgets for the standard elements,
    // besides the containers it has of its own.
    let mut host = DioxusAppUiHost::new(errors.clone());
    register(&mut host);

    // The element protocol is separate from the Retrace framework itself:
    // `RetraceElementAppHandler` makes the renderer an app that any presenter of the
    // protocol can run, and the presenter runs it until it closes.
    let handler = RetraceElementAppHandler::new(Arc::new(renderer(GalleryDS::new(), 0)), errors);
    host.run(Box::new(handler));
}

/// Renders the app's root, for [`print_html`].
#[component]
fn HtmlRoot(session: AppSession) -> Element {
    rsx! {
        RetraceElement { element: session.root() }
    }
}

/// Render each demo to HTML, with `dioxus-ssr`, and print it, with the errors reported
/// while it was built and rendered.  Each is a new app, with its own design system and
/// state.
fn print_html() {
    let names: Vec<&str> = demos(&GalleryDS::new())
        .iter()
        .map(|(name, _)| *name)
        .collect();
    for (i, name) in names.iter().enumerate() {
        let reported = Arc::new(Mutex::new(Vec::new()));
        let collect = reported.clone();
        let errors: Arc<dyn ErrorReporter> = Arc::new(move |context: &str, error: &dyn Error| {
            collect
                .lock()
                .expect("the errors are never poisoned")
                .push(format!("{context}: {error}"));
        });
        let mut host = DioxusAppUiHost::new(errors.clone());
        register(&mut host);
        let handler =
            RetraceElementAppHandler::new(Arc::new(renderer(GalleryDS::new(), i)), errors);
        let session = host.session(Box::new(handler));
        session.create(None);
        let mut dom = VirtualDom::new_with_props(HtmlRoot, HtmlRootProps { session });
        dom.rebuild_in_place();
        dom.render_immediate(&mut NoOpMutations);
        println!("==== {name} ====");
        println!("{}", dioxus_ssr::render(&dom));
        for error in reported
            .lock()
            .expect("the errors are never poisoned")
            .iter()
        {
            println!("ERROR: {error}");
        }
    }
}
