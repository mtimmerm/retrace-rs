//! Tests of sessions and element rendering, rendered to HTML with
//! `dioxus-ssr` and driven through the session.

use std::error::Error;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use delegate_trait::delegate_trait;
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;
use retrace_core::{
    BuildContext, BuildResult, ComponentBase, ComponentImpl, ComponentImplDelegate,
    EncapsulatedComponent, ErrorReporter, INPUT_CLICK, LayoutArea, Listener,
    RetraceElementAppHandler, SLOT_LABEL, SiteRef, StandardDS, StandardElementDS, TARGET_ID_ROOT,
    WindowControl,
};
use retrace_dioxus::{
    AppSession, BUTTON_STYLE_LINK, CONTAINER_STYLE_LINK, DioxusAppRegistration, DioxusAppUiHost,
    ElementRef, Message, PROP_CLASS, PROP_HREF, PROP_STYLE, RetraceElement, TYPOGRAPHY_STYLES,
};

// ---------------------------------------------------------------------------
// A Retrace application made of a closure
// ---------------------------------------------------------------------------

/// A shareable build procedure.
type BuildProc = Arc<dyn Fn(SiteRef) + Send + Sync>;

/// A component that runs a closure as its build procedure in the app's only window, a
/// column, so that refreshes re-run it.
#[delegate_trait(ComponentImplDelegate)]
struct Procedure {
    base: ComponentBase,
    build: BuildProc,
    /// Whether to build in a single window, or at the root, where each item is a
    /// window.
    in_window: bool,
}

impl ComponentImpl for Procedure {
    fn base(&self) -> &ComponentBase {
        &self.base
    }
    fn build(&self, target: SiteRef) -> BuildResult {
        if self.in_window {
            let window = StandardElementDS::new().container(target, "col");
            (self.build)(window.content());
        } else {
            (self.build)(target);
        }
        Ok(())
    }
}

/// A root component that places a [`Procedure`] at the root, building in a single
/// window if `in_window`.
fn procedure_root(build: BuildProc, in_window: bool) -> impl EncapsulatedComponent + 'static {
    move |site: SiteRef| {
        site.reuse_or_set(
            |old: &Procedure| {
                old.base().reset();
                true
            },
            |ctx| Procedure {
                base: ComponentBase::new(ctx.clone()),
                build: build.clone(),
                in_window,
            },
        );
    }
}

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

// ---------------------------------------------------------------------------
// Renderers
// ---------------------------------------------------------------------------

/// A button: its label in an HTML button, which reports clicks when they are listened
/// for.  A component of its own, which reads the element's signal.
#[component]
fn Button(element: ReadSignal<ElementRef>) -> Element {
    let element = element();
    let clicked = element.clone();
    rsx! {
        button {
            disabled: !element.listens_for(INPUT_CLICK),
            onclick: move |_| clicked.send_event(INPUT_CLICK),
            {element.slot(SLOT_LABEL).render()}
        }
    }
}

/// Renders a [`Button`].
fn render_button(_iface: &str, _style: &str, element: ReadSignal<ElementRef>) -> Element {
    rsx! {
        Button { element }
    }
}

/// Shows the control messages it was sent: rendered in the element's own component,
/// with a hook for what it heard.
fn render_echo(_iface: &str, _style: &str, element: ReadSignal<ElementRef>) -> Element {
    let heard = use_hook(|| Rc::new(std::cell::RefCell::new(Vec::<String>::new())));
    let mut heard = heard.borrow_mut();
    for (name, value) in element().take_messages() {
        let n = value.as_number().unwrap_or_default();
        heard.push(format!("{name}{n}"));
    }
    let heard = heard.join(" ");
    rsx! {
        output { "{heard}" }
    }
}

// ---------------------------------------------------------------------------
// The fixture
// ---------------------------------------------------------------------------

/// A session for `build`, created at 800 by 600 pixels, and a virtual DOM that renders
/// its root.
struct Fixture {
    session: AppSession,
    dom: VirtualDom,
    errors: Arc<Errors>,
}

#[component]
fn TestRoot(session: AppSession) -> Element {
    rsx! {
        RetraceElement { element: session.root() }
    }
}

impl Fixture {
    /// A fixture that builds in the app's only window.
    fn new(build: impl Fn(SiteRef) + Send + Sync + 'static) -> Self {
        Self::with_host(Arc::new(build), true, |_| {})
    }

    fn with_host(
        build: BuildProc,
        in_window: bool,
        configure: impl FnOnce(&mut DioxusAppUiHost),
    ) -> Self {
        let errors = Arc::new(Errors::default());
        let mut host = DioxusAppUiHost::new(errors.clone());
        host.register("button", "plain", Arc::new(render_button));
        host.register("icon", "echo", Arc::new(render_echo));
        configure(&mut host);
        let root = procedure_root(build, in_window);
        let renderer = move |_: &dyn BuildContext, window: &dyn WindowControl| {
            root.at(window.content());
            true
        };
        let handler = RetraceElementAppHandler::new(Arc::new(renderer), errors.clone());
        let session = host.session(Box::new(handler));
        session.create(Some(LayoutArea {
            width: 800.0,
            height: 600.0,
        }));
        let mut dom = VirtualDom::new_with_props(
            TestRoot,
            TestRootProps {
                session: session.clone(),
            },
        );
        dom.rebuild_in_place();
        Self {
            session,
            dom,
            errors,
        }
    }

    /// The HTML, once every element that changed is rendered again.
    fn html(&mut self) -> String {
        self.dom.process_events();
        self.dom.render_immediate(&mut NoOpMutations);
        dioxus_ssr::render(&self.dom)
    }

    fn errors(&self) -> Vec<String> {
        self.errors.0.lock().unwrap().clone()
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[test]
fn windows_are_layers_and_slots_render_in_place() {
    let ds = StandardElementDS::new();
    let mut f = Fixture::new(move |site| {
        let list = site.fragment();
        list.next().text("Hello");
        ds.button(list.next(), "plain", "ok").label().text("OK");
    });
    let html = f.html();
    assert!(html.contains("class=\"retrace-window\""), "{html}");
    assert!(
        html.contains("<div class=\"retrace-container retrace-col\" style=\"display: flex; flex-direction: column; \">Hello<button disabled=true>OK</button></div>"),
        "{html}"
    );
    assert!(f.errors().is_empty());
}

#[test]
fn input_reaches_the_application_and_changes_render_again() {
    let ds = StandardElementDS::new();
    let clicks = Arc::new(AtomicUsize::new(0));
    let c = clicks.clone();
    let mut f = Fixture::new(move |site| {
        let button = ds.button(site, "plain", "ok");
        let n = c.load(Ordering::Relaxed);
        if button.is_clicked() {
            c.store(n + 1, Ordering::Relaxed);
        }
        button
            .label()
            .text(&format!("clicked {}", c.load(Ordering::Relaxed)));
    });
    assert!(f.html().contains("<button>clicked 0</button>"));

    // The column is element 1, and the button 2.
    let button = f.session.element(2).unwrap();
    button.send_event(INPUT_CLICK);
    assert_eq!(clicks.load(Ordering::Relaxed), 1);
    assert!(
        f.html().contains("<button>clicked 1</button>"),
        "{}",
        f.html()
    );
    assert!(f.errors().is_empty());
}

#[test]
fn typographic_containers_wrap_their_content_in_their_elements() {
    let ds = StandardElementDS::new();
    let mut f = Fixture::new(move |site| {
        let list = site.fragment();
        for (style, _) in TYPOGRAPHY_STYLES {
            ds.container(list.next(), style).content().text(style);
        }
    });
    let html = f.html();
    for (style, tag) in TYPOGRAPHY_STYLES {
        let element = format!("<{tag}>{style}</{tag}>");
        assert!(html.contains(&element), "{element} in {html}");
    }
    assert!(f.errors().is_empty(), "{:?}", f.errors());
}

#[test]
fn typographic_containers_and_links_have_their_class_style_and_href() {
    let ds = StandardElementDS::new();
    let mut f = Fixture::new(move |site| {
        let list = site.fragment();
        let heading = ds.container(list.next(), "h2");
        heading.set_prop(PROP_CLASS, "title".into());
        heading.set_prop(PROP_STYLE, "color: red".into());
        heading.content().text("Heading");
        let link = ds.container(list.next(), CONTAINER_STYLE_LINK);
        link.set_prop(PROP_HREF, "https://example.com".into());
        link.content().text("Example");
    });
    let html = f.html();
    assert!(
        html.contains("<h2 class=\"title\" style=\"color: red\">Heading</h2>"),
        "{html}"
    );
    assert!(
        html.contains("<a href=\"https://example.com\">Example</a>"),
        "{html}"
    );
    assert!(f.errors().is_empty(), "{:?}", f.errors());
}

#[test]
fn a_link_button_is_an_a_that_acts_as_a_button() {
    let ds = StandardElementDS::new();
    let mut f = Fixture::new(move |site| {
        let list = site.fragment();
        let enabled = ds.button(list.next(), BUTTON_STYLE_LINK, "more");
        enabled.label().text("More");
        enabled.is_clicked();
        // A button whose clicks aren't listened for is disabled.
        ds.button(list.next(), BUTTON_STYLE_LINK, "less")
            .label()
            .text("Less");
    });
    let html = f.html();
    assert!(
        html.contains("<a data-retrace-id=\"2\" role=\"button\" href=\"#\">More</a>"),
        "{html}"
    );
    assert!(
        html.contains("<a data-retrace-id=\"3\" role=\"button\" aria-disabled=\"true\">Less</a>"),
        "{html}"
    );

    // Its clicks reach the application.
    let clicked = f.session.element(2).unwrap();
    assert!(clicked.listens_for(INPUT_CLICK));
    assert!(f.errors().is_empty(), "{:?}", f.errors());
}

#[test]
fn container_properties_are_css() {
    let ds = StandardElementDS::new();
    let mut f = Fixture::new(move |site| {
        let row = ds.container(site, "row");
        row.set_prop("gap", 4.into());
        row.set_prop("justify", "space-between".into());
        row.set_prop("align", "".into());
        row.content().text("x");
    });
    let html = f.html();
    assert!(
        html.contains("style=\"display: flex; flex-direction: row; gap: 4px; justify-content: space-between; \""),
        "{html}"
    );
}

#[test]
fn control_messages_reach_the_handler() {
    let ds = StandardElementDS::new();
    let listener = Arc::new(Mutex::new(None::<Arc<dyn Listener>>));
    let builds = Arc::new(AtomicUsize::new(0));
    let (l, b) = (listener.clone(), builds.clone());
    let mut f = Fixture::new(move |site| {
        *l.lock().unwrap() = Some(site.context().refresh_listener());
        let n = b.fetch_add(1, Ordering::Relaxed) as f64;
        let echo = ds.icon(site, "echo");
        echo.send_message("go", (2.0 * n + 1.0).into());
        echo.send_message("go", (2.0 * n + 2.0).into());
    });
    // Sent as the element was created, before its component rendered: kept for it.
    assert!(
        f.html().contains("<output>go1 go2</output>"),
        "{}",
        f.html()
    );

    // Sent later: the element renders again, and takes them.
    listener.lock().unwrap().clone().unwrap().fire();
    f.session.handle(Message::Ping(TARGET_ID_ROOT));
    assert!(
        f.html().contains("<output>go1 go2 go3 go4</output>"),
        "{}",
        f.html()
    );
}

#[test]
fn unsupported_elements_are_reported_and_render_nothing() {
    let ds = StandardElementDS::new();
    let mut f = Fixture::new(move |site| {
        ds.button(site, "fancy", "ok").label().text("OK");
    });
    assert!(!f.html().contains("OK"));
    assert_eq!(
        f.errors(),
        [
            "Creating an element: no renderer is registered for elements with iface \"button\" and style \"fancy\""
        ]
    );
}

#[test]
fn closing_drops_the_handler_and_clears_the_ui() {
    let closed = Arc::new(AtomicUsize::new(0));
    let c = closed.clone();
    let mut f = Fixture::with_host(
        Arc::new(|site: SiteRef| site.text("still here")),
        true,
        move |host| {
            host.on_close(move || {
                c.fetch_add(1, Ordering::Relaxed);
            })
        },
    );
    assert!(f.html().contains("still here"));
    f.session.handle(Message::Close);
    assert!(f.session.is_closed());
    assert!(!f.html().contains("still here"));
    assert_eq!(closed.load(Ordering::Relaxed), 1);
    // Closing again does nothing.
    f.session.close();
    assert_eq!(closed.load(Ordering::Relaxed), 1);
}

#[test]
fn pings_are_answered_with_pongs_that_process_refreshes() {
    let ds = StandardElementDS::new();
    let builds = Arc::new(AtomicUsize::new(0));
    let listener = Arc::new(Mutex::new(None::<Arc<dyn Listener>>));
    let (b, l) = (builds.clone(), listener.clone());
    let mut f = Fixture::new(move |site| {
        let n = b.fetch_add(1, Ordering::Relaxed) as f64;
        *l.lock().unwrap() = Some(site.context().refresh_listener());
        ds.button(site, "plain", "ok")
            .label()
            .text(&format!("build {n}"));
    });
    assert!(f.html().contains("build 0"));

    // A refresh requested from another thread: the application pings the root, and
    // processes the request when the pong arrives.
    let refresh = listener.lock().unwrap().clone().unwrap();
    std::thread::spawn(move || refresh.fire()).join().unwrap();
    assert_eq!(builds.load(Ordering::Relaxed), 1);
    f.session.handle(Message::Ping(TARGET_ID_ROOT));
    assert_eq!(builds.load(Ordering::Relaxed), 2);
    assert!(f.html().contains("build 1"));
    assert!(f.errors().is_empty(), "{:?}", f.errors());
}

#[test]
fn an_element_whose_id_is_reused_stays_in_place_and_its_input_is_dropped() {
    /// Creates button 1 in the root, then a new button 1 that it doesn't place, and
    /// counts the clicks it receives.
    struct Reuser(Arc<AtomicUsize>);
    impl retrace_core::ElementAppHandler for Reuser {
        fn handle_create(
            &mut self,
            _connection: Arc<dyn retrace_core::ElementAppConnection>,
            sink: &mut dyn retrace_core::ElementAppUpdateSink,
            _layout_area: &Option<LayoutArea>,
        ) {
            struct One;
            impl retrace_core::ElementContentProvider for One {
                fn get_element_content(&mut self, sink: &mut dyn retrace_core::ElementContentSink) {
                    sink.add_element(1);
                }
            }
            struct Text(&'static str);
            impl retrace_core::ElementContentProvider for Text {
                fn get_element_content(&mut self, sink: &mut dyn retrace_core::ElementContentSink) {
                    sink.add_text(self.0);
                }
            }
            sink.create_element(1, "button", "plain");
            sink.set_element_listeners(1, &[INPUT_CLICK]);
            sink.set_element_slot(1, SLOT_LABEL, &mut Text("old"));
            sink.set_element_slot(TARGET_ID_ROOT, retrace_core::SLOT_MAIN, &mut One);
            sink.create_element(1, "button", "plain");
            sink.set_element_slot(1, SLOT_LABEL, &mut Text("new"));
        }
        fn handle_input_event(
            &mut self,
            _target_id: retrace_core::ElementId,
            _sink: &mut dyn retrace_core::ElementAppUpdateSink,
            _name: &str,
        ) {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }

    thread_local! {
        /// The elements that [`Recording`] buttons rendered.
        static RENDERED: std::cell::RefCell<Vec<ElementRef>> = const {
            std::cell::RefCell::new(Vec::new())
        };
    }
    /// Renders a button, and records the element.
    fn render_recording(iface: &str, style: &str, element: ReadSignal<ElementRef>) -> Element {
        RENDERED.with_borrow_mut(|rendered| rendered.push(element()));
        render_button(iface, style, element)
    }

    let clicks = Arc::new(AtomicUsize::new(0));
    let errors = Arc::new(Errors::default());
    let mut host = DioxusAppUiHost::new(errors.clone());
    host.register("button", "plain", Arc::new(render_recording));
    let session = host.session(Box::new(Reuser(clicks.clone())));
    session.create(None);

    let mut dom = VirtualDom::new_with_props(
        TestRoot,
        TestRootProps {
            session: session.clone(),
        },
    );
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("<button>old</button>"), "{html}");

    // The old button is still in the root, but no longer element 1.
    let rendered = RENDERED.take();
    let [old] = &rendered[..] else {
        panic!("one button was rendered");
    };
    assert_ne!(*old, session.element(1).unwrap());
    assert!(old.is_detached());
    old.send_event(INPUT_CLICK);
    assert_eq!(clicks.load(Ordering::Relaxed), 0);
    session.element(1).unwrap().send_event(INPUT_CLICK);
    assert_eq!(clicks.load(Ordering::Relaxed), 1);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn windows_keep_their_components_when_a_window_below_is_removed() {
    let ds = StandardElementDS::new();
    let windows = Arc::new(Mutex::new(vec!["a", "b"]));
    let listener = Arc::new(Mutex::new(None::<Arc<dyn Listener>>));
    let mounts = Arc::new(AtomicUsize::new(0));
    let (w, l, m) = (windows.clone(), listener.clone(), mounts.clone());
    let mut f = Fixture::with_host(
        Arc::new(move |site: SiteRef| {
            *l.lock().unwrap() = Some(site.context().refresh_listener());
            let by_name = site.mapped();
            for name in w.lock().unwrap().iter() {
                ds.button(by_name.next(name), "counted", name)
                    .label()
                    .text(name);
            }
        }),
        false,
        move |host| {
            // Counts the components mounted for it.
            host.register(
                "button",
                "counted",
                Arc::new(move |_: &str, _: &str, element: ReadSignal<ElementRef>| {
                    use_hook(|| m.fetch_add(1, Ordering::Relaxed));
                    let label = element().slot(SLOT_LABEL).render();
                    rsx! {
                        section { {label} }
                    }
                }),
            )
        },
    );
    let html = f.html();
    assert!(html.contains("<section>a</section>") && html.contains("<section>b</section>"));
    assert_eq!(mounts.load(Ordering::Relaxed), 2);

    // Remove the bottom window: the top one keeps its component.
    windows.lock().unwrap().remove(0);
    let refresh = listener.lock().unwrap().clone().unwrap();
    refresh.fire();
    f.session.handle(Message::Ping(TARGET_ID_ROOT));
    let html = f.html();
    assert!(!html.contains("<section>a</section>") && html.contains("<section>b</section>"));
    assert_eq!(mounts.load(Ordering::Relaxed), 2);
    assert!(f.errors().is_empty(), "{:?}", f.errors());
}

#[test]
fn a_reused_id_gets_a_new_component_even_without_a_render_in_between() {
    let ds = StandardElementDS::new();
    let style = Arc::new(Mutex::new("x"));
    let listener = Arc::new(Mutex::new(None::<Arc<dyn Listener>>));
    let mounts = Arc::new(AtomicUsize::new(0));
    let (s, l, m) = (style.clone(), listener.clone(), mounts.clone());
    let mut f = Fixture::with_host(
        Arc::new(move |site: SiteRef| {
            *l.lock().unwrap() = Some(site.context().refresh_listener());
            ds.icon(site, *s.lock().unwrap());
        }),
        true,
        move |host| {
            // Counts the components mounted for it, and shows its style.
            let counted = Arc::new(
                move |_: &str, style: &str, _element: ReadSignal<ElementRef>| {
                    use_hook(|| m.fetch_add(1, Ordering::Relaxed));
                    rsx! {
                        section { "{style}" }
                    }
                },
            );
            host.register("icon", "x", counted.clone());
            host.register("icon", "y", counted);
        },
    );
    assert!(f.html().contains("<section>x</section>"));
    let first = f.session.element(2).unwrap();

    // Replace the icon twice, so that the second replacement reuses the first icon's
    // ID, without rendering in between.
    let refresh = listener.lock().unwrap().clone().unwrap();
    for next in ["y", "x"] {
        *style.lock().unwrap() = next;
        refresh.fire();
        f.session.handle(Message::Ping(TARGET_ID_ROOT));
    }
    // The first icon's ID now identifies the newest one.
    assert_ne!(f.session.element(first.id()).unwrap(), first);
    assert!(first.is_detached());
    assert!(f.html().contains("<section>x</section>"));
    // The new icon got a component of its own, rather than the old one's.
    assert_eq!(mounts.load(Ordering::Relaxed), 2);
    assert!(f.errors().is_empty(), "{:?}", f.errors());
}

#[test]
fn repeated_text_in_a_slot_renders_and_updates() {
    let label = Arc::new(Mutex::new("x"));
    let listener = Arc::new(Mutex::new(None::<Arc<dyn Listener>>));
    let (b, l) = (label.clone(), listener.clone());
    let mut f = Fixture::new(move |site| {
        *l.lock().unwrap() = Some(site.context().refresh_listener());
        let list = site.fragment();
        list.next().text("a");
        list.next().text(*b.lock().unwrap());
        list.next().text("a");
    });
    assert!(f.html().contains(">axa<"), "{}", f.html());

    // Rendering again diffs the siblings, whose keys must be distinct.
    *label.lock().unwrap() = "y";
    listener.lock().unwrap().clone().unwrap().fire();
    f.session.handle(Message::Ping(TARGET_ID_ROOT));
    assert!(f.html().contains(">aya<"), "{}", f.html());
    assert!(f.errors().is_empty(), "{:?}", f.errors());
}

#[test]
fn a_slot_of_text_and_elements_renders_again() {
    let ds = StandardElementDS::new();
    let label = Arc::new(Mutex::new("x"));
    let listener = Arc::new(Mutex::new(None::<Arc<dyn Listener>>));
    let (b, l) = (label.clone(), listener.clone());
    let mut f = Fixture::new(move |site| {
        *l.lock().unwrap() = Some(site.context().refresh_listener());
        let list = site.fragment();
        list.next().text(*b.lock().unwrap());
        ds.button(list.next(), "plain", "ok").label().text("OK");
    });
    assert!(f.html().contains(">x<button"), "{}", f.html());

    // Siblings must be all keyed or all unkeyed: the text is keyed like the button.
    *label.lock().unwrap() = "y";
    listener.lock().unwrap().clone().unwrap().fire();
    f.session.handle(Message::Ping(TARGET_ID_ROOT));
    assert!(f.html().contains(">y<button"), "{}", f.html());
    assert!(f.errors().is_empty(), "{:?}", f.errors());
}

#[test]
fn unkeyed_items_render_each_in_a_node_of_its_own() {
    /// A list: each item, unkeyed, in an `li` of its own.
    fn render_list(_iface: &str, _style: &str, element: ReadSignal<ElementRef>) -> Element {
        let items = element().slot(retrace_core::SLOT_MAIN);
        rsx! {
            ul {
                for (index , item) in items.iter_unkeyed().enumerate() {
                    li { key: "{index}", {item} }
                }
            }
        }
    }

    let ds = StandardElementDS::new();
    let label = Arc::new(Mutex::new("x"));
    let listener = Arc::new(Mutex::new(None::<Arc<dyn Listener>>));
    let (b, l) = (label.clone(), listener.clone());
    let mut f = Fixture::with_host(
        Arc::new(move |site: SiteRef| {
            *l.lock().unwrap() = Some(site.context().refresh_listener());
            let items = ds.list(site, "plain");
            items.next().text(*b.lock().unwrap());
            ds.button(items.next(), "plain", "ok").label().text("OK");
        }),
        true,
        |host| host.register("list", "plain", Arc::new(render_list)),
    );
    assert!(
        f.html()
            .contains("<ul><li>x</li><li><button disabled=true>OK</button></li></ul>"),
        "{}",
        f.html()
    );
    *label.lock().unwrap() = "y";
    listener.lock().unwrap().clone().unwrap().fire();
    f.session.handle(Message::Ping(TARGET_ID_ROOT));
    assert!(f.html().contains("<li>y</li>"), "{}", f.html());
    assert!(f.errors().is_empty(), "{:?}", f.errors());
}

#[test]
fn the_host_and_renderers_can_be_shared_between_threads() {
    fn shareable<T: Send + Sync>() {}
    shareable::<DioxusAppUiHost>();
    shareable::<retrace_dioxus::DioxusRetraceRenderer>();
}

#[test]
fn a_window_takes_the_focus_requests_it_is_sent() {
    let ds = StandardElementDS::new();
    let mut f = Fixture::new(move |site| {
        let window = ds.window(site, "panel", "Panel");
        window.content().text("in a panel");
        if window.is_new() {
            window.take_focus();
        }
    });
    let html = f.html();
    // The panel is element 2: its HTML element is identified for the focus script.
    assert!(html.contains("data-retrace-id=\"2\""), "{html}");
    // Rendering the panel took the request, and left nothing.
    let panel = f.session.element(2).unwrap();
    assert!(
        panel
            .take_messages_named(retrace_core::MSG_FOCUS)
            .is_empty()
    );
    assert!(panel.take_messages().is_empty());
    assert!(f.errors().is_empty(), "{:?}", f.errors());
}

#[test]
fn windows_are_panels_layers_and_popups() {
    let ds = StandardElementDS::new();
    let mut f = Fixture::new(move |site| {
        let list = site.fragment();
        ds.window(list.next(), "panel", "Panel")
            .content()
            .text("in a panel");
        ds.window(list.next(), "layer", "Layer")
            .content()
            .text("in a layer");
        ds.window(list.next(), "popup", "Popup")
            .content()
            .text("in a popup");
    });
    let html = f.html();
    // A panel shows its title above its content; a layer doesn't, but has it as its
    // tooltip.  Off the desktop, a popup is rendered exactly like a layer.
    let window = |title: &str| {
        let start = html.find(&format!("title=\"{title}\"")).unwrap();
        let start = html[..start].rfind("<div").unwrap();
        let window = &html[start..];
        window[..window.find("</div>").unwrap()].to_owned()
    };
    let panel = window("Panel");
    assert!(
        panel.contains("class=\"retrace-window retrace-panel\""),
        "{panel}"
    );
    assert!(panel.contains(">Panel"), "{panel}");
    let layer = window("Layer");
    assert!(
        layer.contains("class=\"retrace-window retrace-layer\""),
        "{layer}"
    );
    assert!(!layer.contains(">Layer"), "{layer}");
    // The popup is element 4, and the layer 3.
    let popup = window("Popup");
    assert_eq!(
        popup
            .replace("Popup", "Layer")
            .replace("in a popup", "in a layer")
            .replace("data-retrace-id=\"4\"", "data-retrace-id=\"3\""),
        layer
    );
    assert!(f.errors().is_empty(), "{:?}", f.errors());
}

#[test]
fn every_element_adds_its_class_property_to_its_renderers_classes() {
    let ds = StandardElementDS::new();
    let mut f = Fixture::new(move |site| {
        let list = site.fragment();
        for style in ["row", "col", "stack"] {
            let container = ds.container(list.next(), style);
            container.set_prop(PROP_CLASS, format!(" app-{style} ").as_str().into());
        }
        for style in ["panel", "layer", "popup"] {
            let window = ds.window(list.next(), style, style);
            window.set_prop(PROP_CLASS, format!("app-{style} big").as_str().into());
        }
        // An empty class adds nothing.
        ds.container(list.next(), "row")
            .set_prop(PROP_CLASS, "".into());
    });
    let html = f.html();
    for style in ["row", "col", "stack"] {
        let class = format!("class=\"retrace-container retrace-{style} app-{style}\"");
        assert!(html.contains(&class), "{class} in {html}");
    }
    // Off the desktop, a popup is rendered like a layer.
    for (style, base) in [("panel", "panel"), ("layer", "layer"), ("popup", "layer")] {
        let class = format!("class=\"retrace-window retrace-{base} app-{style} big\"");
        assert!(html.contains(&class), "{class} in {html}");
    }
    assert!(
        html.contains("class=\"retrace-container retrace-row\""),
        "{html}"
    );
    assert!(f.errors().is_empty(), "{:?}", f.errors());
}

#[test]
fn the_root_is_a_window_that_the_apps_renderer_controls() {
    let clicks = Arc::new(AtomicUsize::new(0));
    let c = clicks.clone();
    let renderer = move |_: &dyn BuildContext, root: &dyn WindowControl| {
        root.set_prop(retrace_core::PROP_TITLE, "App".into());
        root.set_prop(PROP_CLASS, " wa-dark ".into());
        root.content().text("window");
        if root.is_clicked() {
            c.fetch_add(1, Ordering::Relaxed);
        }
        true
    };
    let errors = Arc::new(Errors::default());
    let session = DioxusAppUiHost::new(errors.clone()).session(Box::new(
        RetraceElementAppHandler::new(Arc::new(renderer), errors.clone()),
    ));
    session.create(None);
    let mut dom = VirtualDom::new_with_props(
        TestRoot,
        TestRootProps {
            session: session.clone(),
        },
    );
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(
        html.contains("class=\"retrace-app-root wa-dark\""),
        "{html}"
    );
    assert!(html.contains("window"), "{html}");

    // The root has the properties the renderer set, and listens for what it asked for.
    let root = session.root();
    assert_eq!(root.prop(retrace_core::PROP_TITLE).as_str(), Some("App"));
    assert!(root.listens_for(INPUT_CLICK));

    // A click that the windows let through reaches the renderer.
    root.send_event(INPUT_CLICK);
    assert_eq!(clicks.load(Ordering::Relaxed), 1);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn only_the_windows_under_the_top_one_are_inert() {
    let ds = StandardElementDS::new();
    let mut f = Fixture::with_host(
        Arc::new(move |site: SiteRef| {
            let windows = site.fragment();
            ds.container(windows.next(), "col").content().text("under");
            ds.container(windows.next(), "col").content().text("top");
        }),
        false,
        |_| {},
    );
    let html = f.html();
    // The attribute is a string, which the browser interpreter sets as it is; a `false`
    // would be set too, as "false", making the top window inert.
    let window = |text: &str| {
        let end = html.find(&format!(">{text}<")).unwrap();
        let start = html[..end].rfind("class=\"retrace-window\"").unwrap();
        html[start..end].to_owned()
    };
    assert!(window("under").contains("inert=\"true\""), "{html}");
    assert!(!window("top").contains("inert"), "{html}");
    assert!(f.errors().is_empty(), "{:?}", f.errors());
}
