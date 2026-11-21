//! Tests for the `components`, `protocol`, and `element` modules, driven through a fake
//! presenter that records every protocol call.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Weak};

use common::*;
use delegate_trait::delegate_trait;
use retrace::*;

mod common;

/// Installs a component instance at a site, reusing an existing one of the same type.
fn component<I: ComponentImpl + Node>(
    site: &dyn ChildPosition,
    make: impl FnOnce(ComponentBase) -> I,
) -> Arc<I> {
    site.reuse_or_set(
        |old: &I| {
            old.base().reset();
            true
        },
        |ctx| make(ComponentBase::new(ctx.clone())),
    )
}

/// A captured refresh listener, shared between a build procedure and its test.
type SharedListener = Arc<Mutex<Option<Arc<dyn Listener>>>>;

/// A root component that captures the root build context's refresh listener so that
/// tests can request a full refresh from "outside".
struct RootWithRefresh<F: Fn(&dyn ChildPosition) + Send + Sync> {
    build: F,
    refresh: SharedListener,
}

impl<F: Fn(&dyn ChildPosition) + Send + Sync> EncapsulatedComponent for RootWithRefresh<F> {
    fn at(&self, site: &dyn ChildPosition) {
        *self.refresh.lock().unwrap() = Some(site.context().refresh_listener());
        (self.build)(site);
    }
}

impl<F: Fn(&dyn ChildPosition) + Send + Sync> RootWithRefresh<F> {
    fn new(build: F) -> (Self, SharedListener) {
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

fn refresh_root(refresh: &SharedListener) {
    refresh.lock().unwrap().as_ref().unwrap().fire();
}

// ---------------------------------------------------------------------------
// A toggle input control built on ElementNodeBase
// ---------------------------------------------------------------------------

/// A boolean input element that keeps the value the user chose and whether it changed
/// through input since the node was last reused.
#[delegate_trait(ElementNodeImplDelegate)]
struct ToggleNode {
    base: ElementNodeBase,
    value: AtomicBool,
    changed: AtomicBool,
}

impl ElementNodeImpl for ToggleNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }
    fn handle_input_value(&self, name: &str, value: &PropValue<'_>) {
        if name == INPUT_VALUE
            && let Some(v) = value.as_bool()
            && v != self.value.load(Ordering::SeqCst)
        {
            self.value.store(v, Ordering::SeqCst);
            self.changed.store(true, Ordering::SeqCst);
        }
        // Like calling `super` in TypeScript: record the event and refresh the owner.
        self.base().input_received(name);
    }
}

/// The component: a factory with no per-node state.
struct Toggle;

impl Toggle {
    fn at(&self, site: &dyn ChildPosition, label: &str) -> Arc<ToggleNode> {
        let node = site.reuse_or_set(
            |old: &ToggleNode| {
                old.base().reset();
                old.changed.store(false, Ordering::SeqCst);
                true
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<ToggleNode>| ToggleNode {
                    base: ElementNodeBase::new(ctx.clone(), "booleanInput", "switch", weak.clone()),
                    value: AtomicBool::new(false),
                    changed: AtomicBool::new(false),
                });

                node.init_bool("value", false);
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
#[delegate_trait(ComponentImplDelegate)]
struct Inner {
    base: ComponentBase,
    counters: Arc<Counters>,
}
impl ComponentImpl for Inner {
    fn base(&self) -> &ComponentBase {
        &self.base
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
#[delegate_trait(ComponentImplDelegate)]
struct Outer {
    base: ComponentBase,
    counters: Arc<Counters>,
}
impl ComponentImpl for Outer {
    fn base(&self) -> &ComponentBase {
        &self.base
    }
    fn build(&self, target: &dyn ChildPosition) -> BuildResult {
        self.counters.outer_builds.fetch_add(1, Ordering::SeqCst);
        let container = target.reuse_or_set(
            |old: &DisplayOnlyElementNode| {
                old.base().reset();
                true
            },
            |ctx| DisplayOnlyElementNode::new(ctx.clone(), "container", "panel"),
        );
        let counters = self.counters.clone();
        component(container.slot(SLOT_MAIN), |base| Inner { base, counters });
        Ok(())
    }
}

fn outer_root(counters: &Arc<Counters>) -> impl EncapsulatedComponent + 'static {
    let counters = counters.clone();
    move |site: &dyn ChildPosition| {
        let counters = counters.clone();
        component(site, |base| Outer { base, counters });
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
    #[delegate_trait(ComponentImplDelegate)]
    struct Clicker {
        base: ComponentBase,
        seen: Arc<Mutex<Vec<bool>>>,
    }
    impl ComponentImpl for Clicker {
        fn base(&self) -> &ComponentBase {
            &self.base
        }
        fn build(&self, target: &dyn ChildPosition) -> BuildResult {
            let node = target.reuse_or_set(
                |old: &DisplayOnlyElementNode| {
                    old.base().reset();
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
        component(site, |base| Clicker { base, seen });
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
fn refresh_listener_from_another_thread_pings_once_and_rebuilds_on_pong() {
    #[delegate_trait(ComponentImplDelegate)]
    struct Capture {
        base: ComponentBase,
        refresh: SharedListener,
        builds: Arc<AtomicUsize>,
    }
    impl ComponentImpl for Capture {
        fn base(&self) -> &ComponentBase {
            &self.base
        }
        fn build(&self, target: &dyn ChildPosition) -> BuildResult {
            *self.refresh.lock().unwrap() = Some(target.context().refresh_listener());
            self.builds.fetch_add(1, Ordering::SeqCst);
            target.text("captured");
            Ok(())
        }
    }
    let captured: SharedListener = Arc::new(Mutex::new(None));
    let builds = Arc::new(AtomicUsize::new(0));
    let (captured2, builds2) = (captured.clone(), builds.clone());
    let mut h = Harness::new(move |site: &dyn ChildPosition| {
        let (refresh, builds) = (captured2.clone(), builds2.clone());
        component(site, |base| Capture {
            base,
            refresh,
            builds,
        });
    });
    h.create();
    let refresh = captured.lock().unwrap().clone().unwrap();

    // Firing the refresh listener outside a handler call pings the root exactly once,
    // no matter how often it is fired.
    std::thread::spawn(move || {
        refresh.fire();
        refresh.fire();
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
fn root_refresh_runs_the_renderer_again_which_reuses_the_root_component() {
    #[delegate_trait(ComponentImplDelegate)]
    struct Counter(ComponentBase, Arc<AtomicUsize>);
    impl ComponentImpl for Counter {
        fn base(&self) -> &ComponentBase {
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
        component(site, |base| Counter(base, builds));
    });
    let mut h = Harness::new(root);
    assert_eq!(h.create(), ["slot #0 \"\" = [\"build 1\"]"]);
    refresh_root(&refresh);
    assert_eq!(h.pings(), [TARGET_ID_ROOT]);
    assert_eq!(h.pong(), ["slot #0 \"\" = [\"build 2\"]"]);
    assert_eq!(
        at_runs.load(Ordering::SeqCst),
        2,
        "the renderer places the component again"
    );
    assert_eq!(builds.load(Ordering::SeqCst), 2);
}

#[test]
fn archived_elements_free_their_ids_for_reuse_after_the_call_that_freed_them() {
    /// Shows one of two elements depending on a flag; the other is archived.
    #[delegate_trait(ComponentImplDelegate)]
    struct Switcher(ComponentBase, Arc<Mutex<bool>>);
    impl ComponentImpl for Switcher {
        fn base(&self) -> &ComponentBase {
            &self.0
        }
        fn build(&self, target: &dyn ChildPosition) -> BuildResult {
            let which = if *self.1.lock().unwrap() { "a" } else { "b" };
            target.select(which).reuse_or_set(
                |old: &DisplayOnlyElementNode| {
                    old.base().reset();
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
        component(site, |base| Switcher(base, flag));
    });
    let mut h = Harness::new(root);
    assert_eq!(h.create(), ["create #1 display/a", "slot #0 \"\" = [#1]"]);

    // Switch: element 1 is archived (its ID freed), but the new element can't have its
    // ID in the same call, so it gets ID 2.
    *flag.lock().unwrap() = false;
    refresh_root(&refresh);
    assert_eq!(h.pong(), ["create #2 display/b", "slot #0 \"\" = [#2]"]);

    // Switch back: the archived node is reused, but it needs a fresh element, which
    // gets ID 1, freed in the previous call.
    *flag.lock().unwrap() = true;
    refresh_root(&refresh);
    assert_eq!(h.pong(), ["create #1 display/a", "slot #0 \"\" = [#1]"]);
    assert!(h.errors().is_empty());
}

#[test]
fn dropped_element_nodes_release_their_ids() {
    /// Alternates between two elements with weight 1.0, so the deselected alternative
    /// is forgotten (dropped) rather than kept.
    #[delegate_trait(ComponentImplDelegate)]
    struct Switcher(ComponentBase, Arc<Mutex<bool>>);
    impl ComponentImpl for Switcher {
        fn base(&self) -> &ComponentBase {
            &self.0
        }
        fn build(&self, target: &dyn ChildPosition) -> BuildResult {
            let which = if *self.1.lock().unwrap() { "a" } else { "b" };
            let site = target.select_weighted(which, 1.0);
            // Put the element inside a list so that the site's node is a list, and the
            // element is only reachable through it (and thus dropped with it).
            site.fragment().next().reuse_or_set(
                |old: &DisplayOnlyElementNode| {
                    old.base().reset();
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
        component(site, |base| Switcher(base, flag));
    });
    let mut h = Harness::new(root);
    assert_eq!(h.create(), ["create #1 display/a", "slot #0 \"\" = [#1]"]);
    *flag.lock().unwrap() = false;
    refresh_root(&refresh);
    assert_eq!(h.pong(), ["create #2 display/b", "slot #0 \"\" = [#2]"]);
    // "a" was dropped, not archived, and its ID was released by `Drop`, so switching
    // again gets ID 1 for the new element.
    *flag.lock().unwrap() = true;
    refresh_root(&refresh);
    assert_eq!(h.pong(), ["create #1 display/a", "slot #0 \"\" = [#1]"]);
}

#[test]
fn child_site_shares_a_node_between_caller_and_component() {
    /// A card component whose caller fills its body.
    #[delegate_trait(ComponentImplDelegate)]
    struct Card {
        base: ComponentBase,
        title: Mutex<String>,
        child: ComponentChildSite,
    }

    impl ComponentImpl for Card {
        fn base(&self) -> &ComponentBase {
            &self.base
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
                    old.base().reset();
                    true
                },
                |ctx| Card {
                    base: ComponentBase::new(ctx.clone()),
                    title: Mutex::new(String::new()),
                    child: ComponentChildSite::new(ctx.clone()),
                },
            );
            *card.title.lock().unwrap() = title.to_owned();
            card
        }
    }
    /// The page that uses the card and fills its body from shared state.
    #[delegate_trait(ComponentImplDelegate)]
    struct Page(ComponentBase, Arc<Mutex<String>>);
    impl ComponentImpl for Page {
        fn base(&self) -> &ComponentBase {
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
        component(site, |base| Page(base, text));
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
    #[delegate_trait(ComponentImplDelegate)]
    struct Card(ComponentBase);
    impl ComponentImpl for Card {
        fn base(&self) -> &ComponentBase {
            &self.0
        }
        fn build(&self, target: &dyn ChildPosition) -> BuildResult {
            let card = target.reuse_or_set(
                |old: &DisplayOnlyElementNode| {
                    old.base().reset();
                    true
                },
                |ctx| DisplayOnlyElementNode::new(ctx.clone(), "card", "plain"),
            );
            let title = card.slot(SLOT_TITLE);
            let body = card.slot("body");
            title.text("Title");
            body.text("Body");
            // Asking again yields the same slot, not a new one.
            card.slot(SLOT_TITLE).text("Title!");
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
    #[delegate_trait(ComponentImplDelegate)]
    struct Failing(ComponentBase);
    impl ComponentImpl for Failing {
        fn base(&self) -> &ComponentBase {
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
        ["Input received before the app was created: element 1, c"]
    );
}

#[test]
fn app_context_is_reachable_from_build_contexts() {
    let mut h = Harness::new(|site: &dyn ChildPosition| {
        let app = InterfaceKey::<dyn ElementAppContext>::get(site.context()).unwrap();
        app.ping(7);
        app.close();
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
    assert_send::<RetraceElementAppHandler>();
    assert_send_sync::<ToggleNode>();
    assert_send_sync::<DisplayOnlyElementNode>();
    assert_send_sync::<Inner>();
    assert_send_sync::<RootSite>();
    assert_send_sync::<ComponentChildSite>();
}

#[test]
fn refresh_listeners_disconnect_when_their_element_id_is_freed() {
    // The procedure places a column, or a row in its place.
    let style = Arc::new(Mutex::new("col"));
    let placed: Arc<Mutex<Option<Arc<DisplayOnlyElementNode>>>> = Arc::default();
    let context: Arc<Mutex<Option<Arc<dyn BuildContext>>>> = Arc::default();
    let (s, p, c) = (style.clone(), placed.clone(), context.clone());
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        *c.lock().unwrap() = Some(site.context().clone());
        let style = *s.lock().unwrap();
        let node = site.reuse_or_set(
            |old: &DisplayOnlyElementNode| {
                old.base().reset();
                old.base().style() == style
            },
            |ctx| DisplayOnlyElementNode::new(ctx.clone(), "container", style),
        );
        *p.lock().unwrap() = Some(node);
    });
    h.create();
    let ctx = context.lock().unwrap().clone().unwrap();
    let app = InterfaceKey::<dyn ElementAppContext>::get(&ctx).unwrap();
    let id = placed
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .base()
        .id()
        .unwrap();
    let listener = app.get_refresh_listener(id, SLOT_MAIN);
    assert!(listener.is_connected());
    // The same listener every time, one for each slot, and none for unallocated IDs.
    assert!(Arc::ptr_eq(
        &listener,
        &app.get_refresh_listener(id, SLOT_MAIN)
    ));
    assert!(!Arc::ptr_eq(
        &listener,
        &app.get_refresh_listener(id, "title")
    ));
    assert!(!app.get_refresh_listener(id + 7, SLOT_MAIN).is_connected());
    assert!(Arc::ptr_eq(
        &ctx.refresh_listener(),
        &ctx.refresh_listener()
    ));

    // Replacing the column frees its ID, which disconnects its listener.  The row can't
    // have the ID in the same call, so it gets another.
    let placed_id = || {
        placed
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .base()
            .id()
            .unwrap()
    };
    *style.lock().unwrap() = "row";
    ctx.refresh_listener().fire();
    h.pong();
    assert_ne!(placed_id(), id);
    assert!(!listener.is_connected());

    // Replacing the row with a new column in a later call gives the column the freed
    // ID: the old column's listener stays disconnected, and the new one's is connected.
    *style.lock().unwrap() = "col";
    ctx.refresh_listener().fire();
    h.pong();
    assert_eq!(placed_id(), id);
    assert!(!listener.is_connected());
    let new_listener = app.get_refresh_listener(id, SLOT_MAIN);
    assert!(new_listener.is_connected());
    assert!(!Arc::ptr_eq(&listener, &new_listener));

    // Firing the stale listener asks for nothing.
    let pings = h.pings().len();
    listener.fire();
    assert_eq!(h.pings().len(), pings);
    assert!(h.pong().is_empty());
    assert!(h.errors().is_empty());
}

#[test]
fn every_build_context_in_the_app_shares_the_apps_layout_context() {
    /// The layout area of each context that the card was built in, the root's and its
    /// body slot's, and the address of the observable it came from.
    type Areas = Arc<Mutex<Vec<(usize, LayoutArea)>>>;
    let areas: Areas = Arc::default();
    let record = |areas: &Areas, site: &dyn ChildPosition| {
        let layout = InterfaceKey::<SizedLayoutContext>::get(site.context())
            .expect("an app's build contexts have a layout context");
        let area = *layout.lock_read(None);
        let address = std::ptr::from_ref(layout).cast::<()>() as usize;
        areas.lock().unwrap().push((address, area.unwrap()));
    };
    let a = areas.clone();
    let mut h = Harness::new(move |site: &dyn ChildPosition| {
        record(&a, site);
        let card = site.reuse_or_set(
            |old: &DisplayOnlyElementNode| {
                old.base().reset();
                true
            },
            |ctx| DisplayOnlyElementNode::new(ctx.clone(), "card", "plain"),
        );
        record(&a, card.slot("body"));
    });
    h.create();

    let areas = areas.lock().unwrap();
    assert_eq!(areas.len(), 2);
    assert_eq!(areas[0].0, areas[1].0);
    assert_eq!(areas[0].1, Harness::INITIAL_AREA);
}

#[test]
fn resizing_the_root_rebuilds_what_observed_the_layout_area() {
    let built = Arc::new(AtomicUsize::new(0));
    let b = built.clone();
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        b.fetch_add(1, Ordering::Relaxed);
        let ctx = site.context();
        let layout = InterfaceKey::<SizedLayoutContext>::get(ctx).unwrap();
        let area = layout.lock_read(Some(&ctx.refresh_listener())).unwrap();
        // A responsive breakpoint.
        site.text(if area.width < 60.0 { "narrow" } else { "wide" });
    });
    assert_eq!(h.create(), ["slot #0 \"\" = [\"wide\"]"]);
    assert_eq!(built.load(Ordering::Relaxed), 1);

    // A new size rebuilds the procedure that read the area.
    assert_eq!(h.resize(40.0, 25.0), ["slot #0 \"\" = [\"narrow\"]"]);
    assert_eq!(built.load(Ordering::Relaxed), 2);

    // The same size again changes nothing, and so does the size of another element.
    assert!(h.resize(40.0, 25.0).is_empty());
    h.handler.handle_resize(
        1,
        &mut h.sink,
        &Some(LayoutArea {
            width: 100.0,
            height: 25.0,
        }),
    );
    assert!(h.take_log().is_empty());
    assert_eq!(built.load(Ordering::Relaxed), 2);
    assert!(h.pings().is_empty());
    assert!(h.errors().is_empty());
}

#[test]
fn messages_reach_the_node_and_count_as_events() {
    /// An element that keeps the messages it was sent.
    #[delegate_trait(ElementNodeImplDelegate)]
    struct Receiver {
        base: ElementNodeBase,
        messages: Mutex<Vec<(String, PropValue<'static>)>>,
    }
    impl ElementNodeImpl for Receiver {
        fn base(&self) -> &ElementNodeBase {
            &self.base
        }
        fn handle_input_message(&self, name: &str, value: &PropValue<'_>) {
            self.messages
                .lock()
                .unwrap()
                .push((name.to_owned(), value.clone_static()));
            self.base().input_received(name);
        }
    }

    type Seen = Arc<Mutex<Vec<(bool, Vec<(String, PropValue<'static>)>)>>>;
    let seen: Seen = Arc::default();
    let s = seen.clone();
    let mut h = Harness::with_procedure(move |site: &dyn ChildPosition| {
        let node = site.reuse_or_set(
            |old: &Receiver| {
                old.base().reset();
                true
            },
            |ctx| {
                Arc::new_cyclic(|weak: &Weak<Receiver>| Receiver {
                    base: ElementNodeBase::new(ctx.clone(), "receiver", "plain", weak.clone()),
                    messages: Mutex::default(),
                })
            },
        );
        let heard = node.has_event("hello");
        s.lock()
            .unwrap()
            .push((heard, node.messages.lock().unwrap().clone()));
    });
    h.create();

    // The message is handed to the node with its value, and the build that listens
    // for it is refreshed and sees it.
    h.input_message(1, "hello", 42);
    assert_eq!(
        *seen.lock().unwrap(),
        [
            (false, vec![]),
            (true, vec![("hello".to_owned(), PropValue::Number(42.0))]),
        ]
    );
    assert!(h.errors().is_empty());
}

#[test]
fn messages_follow_the_properties_and_are_never_replaced() {
    let mut h = Harness::new(|site: &dyn ChildPosition| {
        let node = site.reuse_or_set(
            |old: &DisplayOnlyElementNode| {
                old.base().reset();
                true
            },
            |ctx| DisplayOnlyElementNode::new(ctx.clone(), "chart", "plain"),
        );
        node.send_message("scroll", 1.into());
        node.set_prop("title", "a".into());
        node.send_message("scroll", 2.into());
        node.set_prop("title", "b".into());
    });
    assert_eq!(
        h.create(),
        [
            "create #1 chart/plain",
            "prop #1 title=String(\"b\")",
            "message #1 scroll=Number(1.0)",
            "message #1 scroll=Number(2.0)",
            "slot #0 \"\" = [#1]",
        ]
    );
}

#[test]
fn the_renderer_sets_the_roots_properties_and_takes_the_input_the_windows_let_through() {
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let s = seen.clone();
    let mut h = Harness::with_renderer(move |_: &dyn BuildContext, window: &dyn WindowControl| {
        window.set_prop(PROP_TITLE, "App".into());
        window.content().text("hi");
        let mut seen = s.lock().unwrap();
        if window.is_clicked() {
            seen.push("click".into());
        }
        if window.close_requested() {
            seen.push("close".into());
        }
        if let Some((_, key)) = window.take_message(&[MSG_KEY]) {
            let key = key.as_str().unwrap_or_default().to_owned();
            seen.push(key.clone());
            // Returning false closes the app.
            return key != "Control+q";
        }
        true
    });
    // The root's properties and listeners are sent, then its content.
    assert_eq!(
        h.create(),
        [
            "prop #0 title=String(\"App\")",
            "listeners #0 c,x,key",
            "slot #0 \"\" = [\"hi\"]",
        ]
    );

    // Input to the root reaches the renderer, which runs again.
    assert_eq!(
        h.input_event(TARGET_ID_ROOT, INPUT_CLICK),
        ["prop #0 title=String(\"App\")"]
    );
    h.input_event(TARGET_ID_ROOT, INPUT_REMOVE);
    h.input_message(TARGET_ID_ROOT, MSG_KEY, "a");
    assert_eq!(h.connection.closed.load(Ordering::SeqCst), 0);
    h.input_message(TARGET_ID_ROOT, MSG_KEY, "Control+q");
    assert_eq!(*seen.lock().unwrap(), ["click", "close", "a", "Control+q"]);
    assert_eq!(h.connection.closed.load(Ordering::SeqCst), 1);
    assert!(h.errors().is_empty());
}
