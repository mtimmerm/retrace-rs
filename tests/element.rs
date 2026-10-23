//! Tests for the `components`, `protocol`, and `element` modules, driven through a fake
//! presenter that records every protocol call.

use std::cell::RefCell;
use std::error::Error;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Weak};

use delegate_trait::delegate_trait;
use retrace::components::*;
use retrace::core::*;
use retrace::element::*;
use retrace::flex::*;
use retrace::protocol::*;

// ---------------------------------------------------------------------------
// Fake presenter
// ---------------------------------------------------------------------------

#[derive(Default)]
struct FakeConnection {
    pings: Mutex<Vec<ElementId>>,
    closed: AtomicUsize,
}

impl ElementPanelConnection for FakeConnection {
    fn close(&self) {
        self.closed.fetch_add(1, Ordering::SeqCst);
    }
    fn ping(&self, target_id: ElementId) {
        self.pings.lock().unwrap().push(target_id);
    }
}

/// Collects the content written for a slot as a list of `#id` and `"text"` items.
#[derive(Default)]
struct ContentCollector(Vec<String>);

impl TextContentSink for ContentCollector {
    fn add_text(&mut self, text: &str) {
        self.0.push(format!("{text:?}"));
    }
}

impl ElementContentSink for ContentCollector {
    fn add_element(&mut self, target_id: ElementId) {
        self.0.push(format!("#{target_id}"));
    }
}

/// Records protocol calls as strings.
#[derive(Default)]
struct RecordingSink {
    log: RefCell<Vec<String>>,
}

impl ElementPanelUpdateSink for RecordingSink {
    fn create_element(&self, target_id: ElementId, iface: &str, style: &str) {
        self.log
            .borrow_mut()
            .push(format!("create #{target_id} {iface}/{style}"));
    }
    fn set_element_listeners(&self, target_id: ElementId, events: &[&str]) {
        self.log
            .borrow_mut()
            .push(format!("listeners #{target_id} {}", events.join(",")));
    }
    fn set_element_prop(&self, target_id: ElementId, name: &str, value: &ElementValue) {
        self.log
            .borrow_mut()
            .push(format!("prop #{target_id} {name}={value:?}"));
    }
    fn set_element_slot(
        &self,
        target_id: ElementId,
        slot_name: &str,
        content: &mut dyn ElementContentProvider,
    ) {
        let mut collector = ContentCollector::default();
        content.get_element_content(&mut collector);
        self.log.borrow_mut().push(format!(
            "slot #{target_id} {slot_name:?} = [{}]",
            collector.0.join(" ")
        ));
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

struct Harness {
    handler: RetracePanelHandler,
    connection: Arc<FakeConnection>,
    errors: Arc<Errors>,
    sink: RecordingSink,
}

impl Harness {
    fn new(root: impl EncapsulatedComponent + Send + Sync + 'static) -> Self {
        let errors = Arc::new(Errors::default());
        Self {
            handler: RetracePanelHandler::new(Arc::new(root), errors.clone()),
            connection: Arc::new(FakeConnection::default()),
            errors,
            sink: RecordingSink::default(),
        }
    }

    fn create(&mut self) -> Vec<String> {
        self.handler
            .handle_create(self.connection.clone(), &self.sink);
        self.take_log()
    }

    fn take_log(&mut self) -> Vec<String> {
        self.sink.log.take()
    }

    fn input_value(&mut self, id: ElementId, value: impl Into<ElementValue>) -> Vec<String> {
        self.handler
            .handle_input_value(id, &self.sink, INPUT_VALUE, &value.into());
        self.take_log()
    }

    fn input_event(&mut self, id: ElementId, name: &str) -> Vec<String> {
        self.handler.handle_input_event(id, &self.sink, name);
        self.take_log()
    }

    fn pong(&mut self) -> Vec<String> {
        self.input_event(TARGET_ID_ROOT, INPUT_PONG)
    }

    fn pings(&self) -> Vec<ElementId> {
        self.connection.pings.lock().unwrap().clone()
    }

    fn errors(&self) -> Vec<String> {
        self.errors.0.lock().unwrap().clone()
    }
}

/// Installs a component instance at a site, reusing an existing one of the same type.
fn component<I: ComponentInstance + Node>(
    site: &dyn ChildPosition,
    make: impl FnOnce(ComponentDelegate) -> I,
) -> Arc<I> {
    site.reuse_or_set(
        |old: &I| {
            old.delegate().reset();
            true
        },
        |ctx| make(ComponentDelegate::new(ctx.clone())),
    )
}

/// A root component that captures the root build context's refresh procedure so that
/// tests can request a full refresh from "outside".
struct RootWithRefresh<F: Fn(&dyn ChildPosition) + Send + Sync> {
    build: F,
    refresh: Arc<Mutex<Option<RefreshProc>>>,
}

impl<F: Fn(&dyn ChildPosition) + Send + Sync> EncapsulatedComponent for RootWithRefresh<F> {
    fn at(&self, site: &dyn ChildPosition) {
        *self.refresh.lock().unwrap() = Some(site.context().refresh_proc());
        (self.build)(site);
    }
}

impl<F: Fn(&dyn ChildPosition) + Send + Sync> RootWithRefresh<F> {
    fn new(build: F) -> (Self, Arc<Mutex<Option<RefreshProc>>>) {
        let refresh = Arc::new(Mutex::new(None));
        (
            Self {
                build,
                refresh: refresh.clone(),
            },
            refresh,
        )
    }
}

fn refresh_root(refresh: &Arc<Mutex<Option<RefreshProc>>>) {
    refresh.lock().unwrap().as_ref().unwrap()();
}

// ---------------------------------------------------------------------------
// A toggle input control built on ElementNodeBase
// ---------------------------------------------------------------------------

/// A boolean input element that keeps the value the user chose and whether it changed
/// through input since the node was last reused.
#[delegate_trait(ElementInstance)]
struct ToggleNode {
    base: ElementNodeBase,
    value: AtomicBool,
    changed: AtomicBool,
}

impl ElementInstance for ToggleNode {
    fn delegate(&self) -> &ElementNodeBase {
        &self.base
    }
    fn handle_input_value(&self, name: &str, value: &ElementValue) {
        if name == INPUT_VALUE
            && let Some(v) = value.as_bool()
            && v != self.value.load(Ordering::SeqCst)
        {
            self.value.store(v, Ordering::SeqCst);
            self.changed.store(true, Ordering::SeqCst);
        }
        // Like calling `super` in TypeScript: record the event and refresh the owner.
        self.delegate().input_received(name);
    }
}

/// The component: a factory with no per-node state.
struct Toggle;

impl Toggle {
    fn at(&self, site: &dyn ChildPosition, label: &str) -> Arc<ToggleNode> {
        let node = site.reuse_or_set(
            |old: &ToggleNode| {
                old.delegate().reset();
                old.changed.store(false, Ordering::SeqCst);
                true
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<ToggleNode>| ToggleNode {
                    base: ElementNodeBase::new(ctx.clone(), "booleanInput", "switch", weak.clone()),
                    value: AtomicBool::new(false),
                    changed: AtomicBool::new(false),
                });

                node.init_prop("value", false.into());
                node
            },
        );
        node.slot("label").text(label);
        node
    }
}

// ---------------------------------------------------------------------------
// Components under test
// ---------------------------------------------------------------------------

/// Shared counters so tests can see which builds ran.
#[derive(Default)]
struct Counters {
    inner_builds: AtomicUsize,
    outer_builds: AtomicUsize,
}

/// A component with one toggle and a status line that reflects the toggle's value and
/// whether the value event was received since the previous iteration.
#[delegate_trait(ComponentInstance)]
struct Inner {
    delegate: ComponentDelegate,
    counters: Arc<Counters>,
}
impl ComponentInstance for Inner {
    fn delegate(&self) -> &ComponentDelegate {
        &self.delegate
    }
    fn build(&self, target: &dyn ChildPosition) -> BuildResult {
        self.counters.inner_builds.fetch_add(1, Ordering::SeqCst);
        let list = target.fragment();
        let toggle = Toggle.at(list.next(), "Enabled?");
        let value = toggle.value.load(Ordering::SeqCst);
        // Listening for the value makes the presenter send it.
        let changed = toggle.has_event(INPUT_VALUE);
        list.next()
            .text(&format!("value={value} changed={changed}"));
        Ok(())
    }
}

/// A component with a container element whose main slot holds an `Inner`.
#[delegate_trait(ComponentInstance)]
struct Outer {
    delegate: ComponentDelegate,
    counters: Arc<Counters>,
}
impl ComponentInstance for Outer {
    fn delegate(&self) -> &ComponentDelegate {
        &self.delegate
    }
    fn build(&self, target: &dyn ChildPosition) -> BuildResult {
        self.counters.outer_builds.fetch_add(1, Ordering::SeqCst);
        let container = target.reuse_or_set(
            |old: &DisplayOnlyElementNode| {
                old.delegate().reset();
                true
            },
            |ctx| DisplayOnlyElementNode::new(ctx.clone(), "container", "panel"),
        );
        let counters = self.counters.clone();
        component(container.slot(SLOT_MAIN), |delegate| Inner {
            delegate,
            counters,
        });
        Ok(())
    }
}

fn outer_root(counters: &Arc<Counters>) -> impl EncapsulatedComponent + Send + 'static {
    let counters = counters.clone();
    move |site: &dyn ChildPosition| {
        let counters = counters.clone();
        component(site, |delegate| Outer { delegate, counters });
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[test]
fn create_builds_elements_and_root_content() {
    let counters = Arc::new(Counters::default());
    let mut h = Harness::new(outer_root(&counters));
    let log = h.create();
    assert_eq!(
        log,
        [
            "create #1 container/panel",
            "create #2 booleanInput/switch",
            "prop #2 value=Bool(false)",
            "listeners #2 =",
            "slot #2 \"label\" = [\"Enabled?\"]",
            "slot #1 \"\" = [#2 \"value=false changed=false\"]",
            "slot #0 \"\" = [#1]",
        ]
    );
    assert_eq!(counters.outer_builds.load(Ordering::SeqCst), 1);
    assert_eq!(counters.inner_builds.load(Ordering::SeqCst), 1);
    assert!(h.pings().is_empty(), "no ping needed inside a handler call");
    assert!(h.errors().is_empty());
}

#[test]
fn input_is_pushed_to_the_node_and_refreshes_only_the_enclosing_slot() {
    let counters = Arc::new(Counters::default());
    let mut h = Harness::new(outer_root(&counters));
    h.create();

    // The presenter reports a new value for element 2.  The toggle's build context is
    // the main slot of element 1, so only that slot is refreshed: Inner rebuilds, Outer
    // does not, and only element 1's content is re-sent.
    let log = h.input_value(2, true);
    assert_eq!(log, ["slot #1 \"\" = [#2 \"value=true changed=true\"]"]);
    assert_eq!(counters.outer_builds.load(Ordering::SeqCst), 1);
    assert_eq!(counters.inner_builds.load(Ordering::SeqCst), 2);

    // Nothing pending: a pong does nothing.
    assert!(h.pong().is_empty());
    assert_eq!(counters.inner_builds.load(Ordering::SeqCst), 2);

    // An event that is not listened for does not trigger a refresh.
    assert!(h.input_event(2, INPUT_FOCUS).is_empty());
    assert_eq!(counters.inner_builds.load(Ordering::SeqCst), 2);

    // The same value again: the input state ignores it, but the listened event was
    // received, so the slot refreshes; its content is unchanged and is not re-sent.
    assert!(h.input_value(2, true).is_empty());
    assert_eq!(counters.inner_builds.load(Ordering::SeqCst), 3);
    assert!(h.errors().is_empty());
}

#[test]
fn has_event_sees_events_from_the_previous_iteration() {
    #[delegate_trait(ComponentInstance)]
    struct Clicker {
        delegate: ComponentDelegate,
        seen: Arc<Mutex<Vec<bool>>>,
    }
    impl ComponentInstance for Clicker {
        fn delegate(&self) -> &ComponentDelegate {
            &self.delegate
        }
        fn build(&self, target: &dyn ChildPosition) -> BuildResult {
            let node = target.reuse_or_set(
                |old: &DisplayOnlyElementNode| {
                    old.delegate().reset();
                    true
                },
                |ctx| DisplayOnlyElementNode::new(ctx.clone(), "display", "button"),
            );
            let clicked = node.has_event(INPUT_CLICK);
            self.seen.lock().unwrap().push(clicked);
            Ok(())
        }
    }
    let seen = Arc::new(Mutex::new(Vec::new()));
    let seen2 = seen.clone();
    let (root, refresh) = RootWithRefresh::new(move |site: &dyn ChildPosition| {
        let seen = seen2.clone();
        component(site, |delegate| Clicker { delegate, seen });
    });
    let mut h = Harness::new(root);
    let log = h.create();
    assert_eq!(
        log,
        [
            "create #1 display/button",
            "listeners #1 c",
            "slot #0 \"\" = [#1]",
        ]
    );
    // The click refreshes the build that set the listener, which sees it.
    h.input_event(1, INPUT_CLICK);
    // A later refresh for another reason does not see it again.
    refresh_root(&refresh);
    h.pong();
    assert_eq!(*seen.lock().unwrap(), [false, true, false]);
}

#[test]
fn refresh_proc_from_another_thread_pings_once_and_rebuilds_on_pong() {
    #[delegate_trait(ComponentInstance)]
    struct Capture {
        delegate: ComponentDelegate,
        refresh: Arc<Mutex<Option<RefreshProc>>>,
        builds: Arc<AtomicUsize>,
    }
    impl ComponentInstance for Capture {
        fn delegate(&self) -> &ComponentDelegate {
            &self.delegate
        }
        fn build(&self, target: &dyn ChildPosition) -> BuildResult {
            *self.refresh.lock().unwrap() = Some(target.context().refresh_proc());
            self.builds.fetch_add(1, Ordering::SeqCst);
            target.text("captured");
            Ok(())
        }
    }
    let captured: Arc<Mutex<Option<RefreshProc>>> = Arc::new(Mutex::new(None));
    let builds = Arc::new(AtomicUsize::new(0));
    let (captured2, builds2) = (captured.clone(), builds.clone());
    let mut h = Harness::new(move |site: &dyn ChildPosition| {
        let (refresh, builds) = (captured2.clone(), builds2.clone());
        component(site, |delegate| Capture {
            delegate,
            refresh,
            builds,
        });
    });
    h.create();
    let refresh = captured.lock().unwrap().clone().unwrap();

    // Calling the refresh procedure outside a handler call pings the root exactly once,
    // no matter how often it is called.
    std::thread::spawn(move || {
        refresh();
        refresh();
    })
    .join()
    .unwrap();
    assert_eq!(h.pings(), [TARGET_ID_ROOT]);

    // The pong processes the refresh: the component rebuilds, and since its content is
    // unchanged nothing is re-sent.
    assert!(h.pong().is_empty());
    assert_eq!(builds.load(Ordering::SeqCst), 2);
    assert!(h.errors().is_empty());
}

#[test]
fn root_refresh_recompletes_the_tree_without_rerunning_the_root_component() {
    #[delegate_trait(ComponentInstance)]
    struct Counter(ComponentDelegate, Arc<AtomicUsize>);
    impl ComponentInstance for Counter {
        fn delegate(&self) -> &ComponentDelegate {
            &self.0
        }
        fn build(&self, target: &dyn ChildPosition) -> BuildResult {
            let n = self.1.fetch_add(1, Ordering::SeqCst) + 1;
            target.text(&format!("build {n}"));
            Ok(())
        }
    }
    let at_runs = Arc::new(AtomicUsize::new(0));
    let builds = Arc::new(AtomicUsize::new(0));
    let (at_runs2, builds2) = (at_runs.clone(), builds.clone());
    let (root, refresh) = RootWithRefresh::new(move |site: &dyn ChildPosition| {
        at_runs2.fetch_add(1, Ordering::SeqCst);
        let builds = builds2.clone();
        component(site, |delegate| Counter(delegate, builds));
    });
    let mut h = Harness::new(root);
    assert_eq!(h.create(), ["slot #0 \"\" = [\"build 1\"]"]);
    refresh_root(&refresh);
    assert_eq!(h.pings(), [TARGET_ID_ROOT]);
    assert_eq!(h.pong(), ["slot #0 \"\" = [\"build 2\"]"]);
    assert_eq!(
        at_runs.load(Ordering::SeqCst),
        1,
        "`at` runs only at creation"
    );
    assert_eq!(builds.load(Ordering::SeqCst), 2);
}

#[test]
fn archived_elements_free_their_ids_and_new_ones_reuse_them() {
    /// Shows one of two elements depending on a flag; the other is archived.
    #[delegate_trait(ComponentInstance)]
    struct Switcher(ComponentDelegate, Arc<Mutex<bool>>);
    impl ComponentInstance for Switcher {
        fn delegate(&self) -> &ComponentDelegate {
            &self.0
        }
        fn build(&self, target: &dyn ChildPosition) -> BuildResult {
            let which = if *self.1.lock().unwrap() { "a" } else { "b" };
            target.select(which).reuse_or_set(
                |old: &DisplayOnlyElementNode| {
                    old.delegate().reset();
                    true
                },
                |ctx| DisplayOnlyElementNode::new(ctx.clone(), "display", which),
            );
            Ok(())
        }
    }
    let flag = Arc::new(Mutex::new(true));
    let flag2 = flag.clone();
    let (root, refresh) = RootWithRefresh::new(move |site: &dyn ChildPosition| {
        let flag = flag2.clone();
        component(site, |delegate| Switcher(delegate, flag));
    });
    let mut h = Harness::new(root);
    assert_eq!(h.create(), ["create #1 display/a", "slot #0 \"\" = [#1]"]);

    // Switch: element 1 is archived (its ID freed) and the new element reuses ID 1.
    *flag.lock().unwrap() = false;
    refresh_root(&refresh);
    assert_eq!(h.pong(), ["create #1 display/b", "slot #0 \"\" = [#1]"]);

    // Switch back: the archived node is reused, but it needs a fresh element.
    *flag.lock().unwrap() = true;
    refresh_root(&refresh);
    assert_eq!(h.pong(), ["create #1 display/a", "slot #0 \"\" = [#1]"]);
    assert!(h.errors().is_empty());
}

#[test]
fn dropped_element_nodes_release_their_ids() {
    /// Alternates between two elements with weight 1.0, so the deselected alternative
    /// is forgotten (dropped) rather than kept.
    #[delegate_trait(ComponentInstance)]
    struct Switcher(ComponentDelegate, Arc<Mutex<bool>>);
    impl ComponentInstance for Switcher {
        fn delegate(&self) -> &ComponentDelegate {
            &self.0
        }
        fn build(&self, target: &dyn ChildPosition) -> BuildResult {
            let which = if *self.1.lock().unwrap() { "a" } else { "b" };
            let site = target.select_weighted(which, 1.0);
            // Put the element inside a list so that the site's node is a list, and the
            // element is only reachable through it (and thus dropped with it).
            site.fragment().next().reuse_or_set(
                |old: &DisplayOnlyElementNode| {
                    old.delegate().reset();
                    true
                },
                |ctx| DisplayOnlyElementNode::new(ctx.clone(), "display", which),
            );
            Ok(())
        }
    }
    let flag = Arc::new(Mutex::new(true));
    let flag2 = flag.clone();
    let (root, refresh) = RootWithRefresh::new(move |site: &dyn ChildPosition| {
        let flag = flag2.clone();
        component(site, |delegate| Switcher(delegate, flag));
    });
    let mut h = Harness::new(root);
    assert_eq!(h.create(), ["create #1 display/a", "slot #0 \"\" = [#1]"]);
    *flag.lock().unwrap() = false;
    refresh_root(&refresh);
    assert_eq!(h.pong(), ["create #1 display/b", "slot #0 \"\" = [#1]"]);
    // "a" was dropped, not archived, and its ID was released by `Drop`, so switching
    // again still gets ID 1 for the new element.
    *flag.lock().unwrap() = true;
    refresh_root(&refresh);
    assert_eq!(h.pong(), ["create #1 display/a", "slot #0 \"\" = [#1]"]);
}

#[test]
fn child_site_shares_a_node_between_caller_and_component() {
    /// A card component whose caller fills its body.
    #[delegate_trait(ComponentInstance)]
    struct Card {
        delegate: ComponentDelegate,
        title: Mutex<String>,
        child: ComponentChildSite,
    }

    impl ComponentInstance for Card {
        fn delegate(&self) -> &ComponentDelegate {
            &self.delegate
        }
        fn build(&self, target: &dyn ChildPosition) -> BuildResult {
            let list = target.fragment();
            list.next().text(&self.title.lock().unwrap());
            self.child.at(list.next());
            Ok(())
        }
        fn archive(&self) {
            self.child.archive();
        }
    }
    struct CardComponent;
    impl CardComponent {
        fn at(&self, site: &dyn ChildPosition, title: &str) -> Arc<Card> {
            let card = site.reuse_or_set(
                |old: &Card| {
                    old.delegate().reset();
                    true
                },
                |ctx| Card {
                    delegate: ComponentDelegate::new(ctx.clone()),
                    title: Mutex::new(String::new()),
                    child: ComponentChildSite::new(ctx.clone()),
                },
            );
            *card.title.lock().unwrap() = title.to_owned();
            card
        }
    }
    /// The page that uses the card and fills its body from shared state.
    #[delegate_trait(ComponentInstance)]
    struct Page(ComponentDelegate, Arc<Mutex<String>>);
    impl ComponentInstance for Page {
        fn delegate(&self) -> &ComponentDelegate {
            &self.0
        }
        fn build(&self, target: &dyn ChildPosition) -> BuildResult {
            let card = CardComponent.at(target, "Title");
            card.child.text(&self.1.lock().unwrap());
            Ok(())
        }
    }

    let body_text = Arc::new(Mutex::new("first".to_owned()));
    let body_text2 = body_text.clone();
    let (root, refresh) = RootWithRefresh::new(move |site: &dyn ChildPosition| {
        let text = body_text2.clone();
        component(site, |delegate| Page(delegate, text));
    });
    let mut h = Harness::new(root);
    assert_eq!(h.create(), ["slot #0 \"\" = [\"Title\" \"first\"]"]);

    // Rebuilding with the same text changes nothing.
    refresh_root(&refresh);
    assert!(h.pong().is_empty());

    // Change the body text and rebuild: the text node owned by the card's list is
    // found through the child site's reference, reused, and updated.
    *body_text.lock().unwrap() = "second".to_owned();
    refresh_root(&refresh);
    assert_eq!(h.pong(), ["slot #0 \"\" = [\"Title\" \"second\"]"]);
    assert!(h.errors().is_empty());
}

#[test]
fn slot_positions_stay_valid_and_can_be_held_together() {
    /// A card element with two slots, filled while both positions are held.
    #[delegate_trait(ComponentInstance)]
    struct Card(ComponentDelegate);
    impl ComponentInstance for Card {
        fn delegate(&self) -> &ComponentDelegate {
            &self.0
        }
        fn build(&self, target: &dyn ChildPosition) -> BuildResult {
            let card = target.reuse_or_set(
                |old: &DisplayOnlyElementNode| {
                    old.delegate().reset();
                    true
                },
                |ctx| DisplayOnlyElementNode::new(ctx.clone(), "card", "plain"),
            );
            let title = card.slot("title");
            let body = card.slot("body");
            title.text("Title");
            body.text("Body");
            // Asking again yields the same slot, not a new one.
            card.slot("title").text("Title!");
            Ok(())
        }
    }
    let mut h = Harness::new(|site: &dyn ChildPosition| {
        component(site, Card);
    });
    assert_eq!(
        h.create(),
        [
            "create #1 card/plain",
            "slot #1 \"title\" = [\"Title!\"]",
            "slot #1 \"body\" = [\"Body\"]",
            "slot #0 \"\" = [#1]",
        ]
    );
}

#[test]
fn build_errors_are_reported_not_propagated() {
    #[delegate_trait(ComponentInstance)]
    struct Failing(ComponentDelegate);
    impl ComponentInstance for Failing {
        fn delegate(&self) -> &ComponentDelegate {
            &self.0
        }
        fn build(&self, target: &dyn ChildPosition) -> BuildResult {
            target.text("partial");
            Err("kaboom".into())
        }
    }
    let mut h = Harness::new(|site: &dyn ChildPosition| {
        component(site, Failing);
    });
    assert_eq!(h.create(), ["slot #0 \"\" = [\"partial\"]"]);
    assert_eq!(h.errors(), ["Error building component: kaboom"]);
}

#[test]
fn input_before_create_is_reported() {
    let mut h = Harness::new(|site: &dyn ChildPosition| site.text("x"));
    assert!(h.input_event(1, INPUT_CLICK).is_empty());
    assert_eq!(
        h.errors(),
        ["Input received before the panel was created: element 1, c"]
    );
}

#[test]
fn panel_context_is_reachable_from_build_contexts() {
    let mut h = Harness::new(|site: &dyn ChildPosition| {
        let panel = InterfaceKey::<dyn ElementPanelContext>::get(site.context()).unwrap();
        panel.ping(7);
        panel.close();
        site.text("ok");
    });
    h.create();
    assert_eq!(h.pings(), [7]);
    assert_eq!(h.connection.closed.load(Ordering::SeqCst), 1);
}

#[test]
fn handler_and_nodes_are_thread_safe() {
    fn assert_send<T: Send>() {}
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send::<RetracePanelHandler>();
    assert_send_sync::<ToggleNode>();
    assert_send_sync::<DisplayOnlyElementNode>();
    assert_send_sync::<Inner>();
    assert_send_sync::<RootSite>();
    assert_send_sync::<ComponentChildSite>();
}
