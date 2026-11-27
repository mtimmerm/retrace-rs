//! Behavioural tests for the `retrace_core::core` module, exercised through a miniature
//! presenter: a build context that counts refresh requests and collects reported
//! errors, a completion context, and a render target that collects text.

use std::error::Error;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use retrace_core::*;

/// Inspecting and filling positions directly, as these tests do.  Components use
/// `reuse_or_set` instead.
trait PositionExt {
    /// The child node at the position if it is an `N`.
    fn node_as<N: Node>(&self) -> Option<Arc<N>>;

    /// Set a new child node at the position, returning it with its concrete type.
    fn set<N: Node>(&self, node: impl Into<Arc<N>>) -> Arc<N>;
}

impl PositionExt for SiteRef<'_> {
    fn node_as<N: Node>(&self) -> Option<Arc<N>> {
        self.get_child().into_option()?.downcast_arc::<N>().ok()
    }

    fn set<N: Node>(&self, node: impl Into<Arc<N>>) -> Arc<N> {
        let node: Arc<N> = node.into();
        self.set_child(Some(node.clone()));
        node
    }
}

// ---------------------------------------------------------------------------
// Test presenter
// ---------------------------------------------------------------------------

#[derive(Default)]
struct TestCtx {
    /// The context's one refresh listener, which counts how often it is fired.
    refresh: Arc<CountingListener>,
    errors: Mutex<Vec<String>>,
}

impl ErrorReporter for TestCtx {
    fn report(&self, context_message: &str, error: &dyn Error) {
        self.errors
            .lock()
            .unwrap()
            .push(format!("{context_message}: {error}"));
    }
}

impl FlexObject for TestCtx {}

/// A refresh listener that counts how often it is fired.
#[derive(Default)]
struct CountingListener(AtomicUsize);

impl Listener for CountingListener {
    fn fire(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
    fn is_connected(&self) -> bool {
        true
    }
}

impl BuildContext for TestCtx {
    fn refresh_listener(&self) -> Arc<dyn Listener> {
        // The same listener every time, as the trait requires.
        self.refresh.clone()
    }
    fn error_reporter(&self) -> &dyn ErrorReporter {
        self
    }
}

struct Completion(Arc<dyn BuildContext>);

impl FlexObject for Completion {}

impl CompletionContext for Completion {
    fn child_build_context(&self) -> Arc<dyn BuildContext> {
        self.0.clone()
    }
}

/// Collects rendered text, one entry per `add_text` call.
#[derive(Default)]
struct Output(Vec<String>);

impl TextContentSink for Output {
    fn add_text(&mut self, text: &str) {
        self.0.push(text.to_owned());
    }
}

impl FlexObject for Output {
    fn provide_mut<'a>(&'a mut self, request: &mut InterfaceRequest<'a, '_>) {
        request.provide_mut::<dyn TextContentSink>(self);
    }
}

struct Harness {
    ctx: Arc<TestCtx>,
    cx: Completion,
    root: RootSite,
}

impl Harness {
    fn new() -> Self {
        let ctx = Arc::new(TestCtx::default());
        let shared: Arc<dyn BuildContext> = ctx.clone();
        Self {
            ctx,
            cx: Completion(shared.clone()),
            root: RootSite::new(shared),
        }
    }

    /// Complete the root and return whether it needs rendering.
    fn complete(&mut self) -> bool {
        self.root.complete(&mut self.cx)
    }

    /// Render the root and return everything that was written.
    fn render(&mut self) -> Vec<String> {
        let mut out = Output::default();
        self.root.render(&mut out);
        out.0
    }

    /// Complete, assert a change was reported, and render.
    fn complete_and_render(&mut self) -> Vec<String> {
        assert!(self.complete(), "expected complete() to report a change");
        self.render()
    }
}

// ---------------------------------------------------------------------------
// Text nodes and sites
// ---------------------------------------------------------------------------

#[test]
fn text_node_renders_and_tracks_changes() {
    let mut h = Harness::new();
    h.root.site().text("hello");
    assert_eq!(h.complete_and_render(), ["hello"]);

    // Unchanged text: nothing to render.
    h.root.site().text("hello");
    assert!(!h.complete());

    // Changed text: re-render.
    h.root.site().text("world");
    assert_eq!(h.complete_and_render(), ["world"]);

    // The node is reused, not replaced.
    assert!(
        h.root
            .site()
            .get_child()
            .into_option()
            .unwrap()
            .is::<TextNode>()
    );
    assert_eq!(h.root.site().node_as::<TextNode>().unwrap().text(), "world");
}

#[test]
fn empty_site_renders_nothing_but_is_initially_changed() {
    let mut h = Harness::new();
    assert!(h.complete());
    assert!(h.render().is_empty());
    assert!(!h.complete());
}

#[test]
fn blank_archives_and_drops_the_node() {
    let mut h = Harness::new();
    h.root.site().text("x");
    h.complete_and_render();
    h.root.site().blank();
    assert!(h.root.site().get_child().into_option().is_none());
    assert!(h.complete());
    assert!(h.render().is_empty());
    // Blanking an empty site is not a change.
    h.root.site().blank();
    assert!(!h.complete());
}

#[test]
fn archive_forces_rerender_on_next_complete() {
    let mut h = Harness::new();
    h.root.site().text("x");
    h.complete_and_render();
    assert!(!h.complete());
    h.root.archive();
    assert_eq!(h.complete_and_render(), ["x"]);
}

#[test]
fn render_target_without_text_sink_ignores_text() {
    let mut h = Harness::new();
    h.root.site().text("invisible");
    assert!(h.complete());
    h.root.render(&mut InertContext::new());
    assert!(!h.complete());
}

#[test]
fn replacing_node_kind_archives_old_node() {
    let mut h = Harness::new();
    h.root.site().text("t");
    h.complete_and_render();
    h.root.site().fragment().next().text("in list");
    assert!(
        h.root
            .site()
            .get_child()
            .into_option()
            .unwrap()
            .is::<ListNode>()
    );
    assert_eq!(h.complete_and_render(), ["in list"]);
    h.root.site().text("t");
    assert!(
        h.root
            .site()
            .get_child()
            .into_option()
            .unwrap()
            .is::<TextNode>()
    );
    assert_eq!(h.complete_and_render(), ["t"]);
}

// ---------------------------------------------------------------------------
// Custom nodes / components
// ---------------------------------------------------------------------------

type Log = Arc<Mutex<Vec<&'static str>>>;

/// A node that records its lifecycle calls.
#[derive(Default)]
struct Probe {
    log: Log,
    kind: AtomicU32,
}

impl Probe {
    fn with_kind(log: &Log, kind: u32) -> Self {
        Self {
            log: log.clone(),
            kind: AtomicU32::new(kind),
        }
    }
    fn kind(&self) -> u32 {
        self.kind.load(Ordering::SeqCst)
    }
}

impl Node for Probe {
    fn complete(&self, _cx: &mut dyn CompletionContext) -> bool {
        self.log.lock().unwrap().push("complete");
        true
    }
    fn render(&self, _target: &mut dyn FlexObject) {
        self.log.lock().unwrap().push("render");
    }
    fn archive(&self) {
        self.log.lock().unwrap().push("archive");
    }
}

#[test]
fn reuse_or_set_reuses_compatible_nodes_and_replaces_others() {
    let mut h = Harness::new();
    let log: Log = Default::default();

    let install = |site: SiteRef, kind: u32, log: &Log| {
        site.reuse_or_set(
            |old: &Probe| {
                old.log.lock().unwrap().push("reset");
                old.kind() == kind
            },
            |_ctx| {
                log.lock().unwrap().push("make");
                Probe::with_kind(log, kind)
            },
        );
    };

    install(h.root.site(), 1, &log);
    h.complete_and_render();
    assert_eq!(*log.lock().unwrap(), ["make", "complete", "render"]);
    log.lock().unwrap().clear();

    // Same kind: reused.
    install(h.root.site(), 1, &log);
    assert_eq!(*log.lock().unwrap(), ["reset"]);
    log.lock().unwrap().clear();

    // Different kind: a new node is made and the old one is archived when it is
    // replaced (the same order as `new X(); site.setNode(x)` in TypeScript).
    install(h.root.site(), 2, &log);
    assert_eq!(*log.lock().unwrap(), ["reset", "make", "archive"]);
}

#[test]
fn set_returns_shared_typed_node_and_downcasts_work() {
    let h = Harness::new();
    let probe = h.root.site().set(Probe::default());
    probe.kind.store(7, Ordering::SeqCst);
    // The site and the caller share the node.
    assert_eq!(h.root.site().node_as::<Probe>().unwrap().kind(), 7);
    let as_node: Arc<dyn Node> = probe.clone();
    assert!(Arc::ptr_eq(
        &as_node,
        &h.root.site().get_child().into_option().unwrap()
    ));
    assert!(h.root.site().node_as::<TextNode>().is_none());
    assert!(
        h.root
            .site()
            .get_child()
            .into_option()
            .unwrap()
            .downcast_ref::<Probe>()
            .is_some()
    );
    assert!(
        !h.root
            .site()
            .get_child()
            .into_option()
            .unwrap()
            .is::<TextNode>()
    );
    // A node given as an `Arc` is used as is.
    let shared = Arc::new(Probe::default());
    let placed = h.root.site().set(shared.clone());
    assert!(Arc::ptr_eq(&shared, &placed));
}

#[test]
fn context_is_available_from_sites_and_reports_errors() {
    let h = Harness::new();
    let list = h.root.site().fragment();
    let child = list.next();
    // Child sites share their parent's context.
    assert!(Arc::ptr_eq(child.context(), &h.cx.0));
    child.context().refresh_listener().fire();
    child
        .context()
        .report_error("building", &std::io::Error::other("boom"));
    assert_eq!(h.ctx.refresh.0.load(Ordering::SeqCst), 1);
    assert_eq!(*h.ctx.errors.lock().unwrap(), ["building: boom"]);
}

// ---------------------------------------------------------------------------
// ListNode
// ---------------------------------------------------------------------------

fn build_list(site: SiteRef, items: &[&str]) {
    let list = site.fragment();
    for item in items {
        list.next().text(item);
    }
}

#[test]
fn list_renders_children_in_order() {
    let mut h = Harness::new();
    build_list(h.root.site(), &["a", "b", "c"]);
    assert_eq!(h.complete_and_render(), ["a", "b", "c"]);
    build_list(h.root.site(), &["a", "b", "c"]);
    assert!(!h.complete());
}

#[test]
fn list_detects_growth_and_shrinkage() {
    let mut h = Harness::new();
    build_list(h.root.site(), &["a"]);
    assert_eq!(h.complete_and_render(), ["a"]);
    build_list(h.root.site(), &["a", "b"]);
    assert_eq!(h.complete_and_render(), ["a", "b"]);
    build_list(h.root.site(), &["a"]);
    assert_eq!(h.complete_and_render(), ["a"]);
    build_list(h.root.site(), &[]);
    assert_eq!(h.complete_and_render(), Vec::<String>::new());
    build_list(h.root.site(), &[]);
    assert!(!h.complete());
}

#[test]
fn list_change_in_one_child_rerenders_the_list() {
    let mut h = Harness::new();
    build_list(h.root.site(), &["a", "b"]);
    h.complete_and_render();
    build_list(h.root.site(), &["a", "B"]);
    assert_eq!(h.complete_and_render(), ["a", "B"]);
}

#[test]
fn list_children_are_matched_by_position() {
    let mut h = Harness::new();
    {
        let list = h.root.site().fragment();
        list.next().set(Probe::default());
        list.next().text("t");
    }
    h.complete_and_render();
    {
        // Positions shift: the probe is now at index 1, where a text node lives, so
        // it is replaced, and the text at index 0 replaces the probe.
        let list = h.root.site().fragment();
        list.next().text("t");
        assert!(list.next().node_as::<Probe>().is_none());
    }
}

#[test]
fn nested_fragments() {
    let mut h = Harness::new();
    {
        let outer = h.root.site().fragment();
        // The child site guard is a temporary here; the inner list is returned as a
        // node reference, so it stays usable after the guard is gone.
        let inner = outer.next().fragment();
        inner.next().text("1");
        inner.next().text("2");
        outer.next().text("3");
    }
    assert_eq!(h.complete_and_render(), ["1", "2", "3"]);
}

#[test]
fn a_position_from_a_fragment_stays_put() {
    // A position obtained from a container refers to the same child for the whole
    // build: using it after another `next` still acts on its own child.
    let mut h = Harness::new();
    let list = h.root.site().fragment();
    let first = list.next();
    first.text("1");
    let second = list.next();
    second.text("2");
    first.text("1 again"); // acts on the first child, not the second
    assert_eq!(h.complete_and_render(), ["1 again", "2"]);
}

// ---------------------------------------------------------------------------
// MapNode
// ---------------------------------------------------------------------------

fn build_map(site: SiteRef, items: &[&str]) {
    let map = site.mapped();
    for item in items {
        map.next(item).text(item);
    }
}

#[test]
fn map_renders_in_use_order_and_detects_no_change() {
    let mut h = Harness::new();
    build_map(h.root.site(), &["a", "b", "c"]);
    assert_eq!(h.complete_and_render(), ["a", "b", "c"]);
    build_map(h.root.site(), &["a", "b", "c"]);
    assert!(!h.complete());
}

#[test]
fn map_detects_reorder_insert_and_removal() {
    let mut h = Harness::new();
    build_map(h.root.site(), &["a", "b", "c"]);
    h.complete_and_render();
    build_map(h.root.site(), &["c", "b", "a"]);
    assert_eq!(h.complete_and_render(), ["c", "b", "a"]);
    build_map(h.root.site(), &["c", "x", "b", "a"]);
    assert_eq!(h.complete_and_render(), ["c", "x", "b", "a"]);
    build_map(h.root.site(), &["c", "a"]);
    assert_eq!(h.complete_and_render(), ["c", "a"]);
}

#[test]
fn map_preserves_node_identity_across_reorder_and_drops_unused() {
    let mut h = Harness::new();
    let log: Log = Default::default();
    {
        let map = h.root.site().mapped();
        map.next("p").set(Probe::with_kind(&log, 42));
        map.next("t").text("t");
    }
    h.complete_and_render();
    log.lock().unwrap().clear();
    {
        // Reordered: the probe keeps its state.
        let map = h.root.site().mapped();
        map.next("t").text("t");
        assert_eq!(map.next("p").node_as::<Probe>().unwrap().kind(), 42);
    }
    h.complete_and_render();
    log.lock().unwrap().clear();
    {
        // Unused: the probe is archived at completion and then forgotten.
        let map = h.root.site().mapped();
        map.next("t").text("t");
    }
    assert!(h.complete());
    assert_eq!(*log.lock().unwrap(), ["archive"]);
    {
        let map = h.root.site().mapped();
        map.next("t").text("t");
        assert!(map.next("p").get_child().into_option().is_none());
    }
}

// ---------------------------------------------------------------------------
// SelectNode
// ---------------------------------------------------------------------------

#[test]
fn select_keeps_a_site_per_value() {
    let mut h = Harness::new();
    let log: Log = Default::default();
    h.root.site().select("a").set(Probe::with_kind(&log, 1));
    h.complete_and_render();
    h.root.site().select("b").set(Probe::with_kind(&log, 2));
    h.complete_and_render();
    // Switching back finds the original node, with its state.
    assert_eq!(
        h.root.site().select("a").node_as::<Probe>().unwrap().kind(),
        1
    );
    assert!(h.complete());
    // And forward again.
    assert_eq!(
        h.root.site().select("b").node_as::<Probe>().unwrap().kind(),
        2
    );
    assert!(h.complete());
}

#[test]
fn select_reports_change_only_when_selection_or_content_changes() {
    let mut h = Harness::new();
    h.root.site().select("a").text("A");
    assert_eq!(h.complete_and_render(), ["A"]);
    h.root.site().select("a").text("A");
    assert!(!h.complete());
    h.root.site().select("b").text("B");
    assert_eq!(h.complete_and_render(), ["B"]);
    h.root.site().select("a").text("A");
    assert_eq!(h.complete_and_render(), ["A"]);
    // Reselecting a value whose content changes.
    h.root.site().select("a").text("A2");
    assert_eq!(h.complete_and_render(), ["A2"]);
}

#[test]
fn select_archives_the_previous_selection() {
    let mut h = Harness::new();
    let log: Log = Default::default();
    h.root.site().select("a").set(Probe::with_kind(&log, 0));
    h.complete_and_render();
    log.lock().unwrap().clear();
    h.root.site().select("b").text("b");
    assert_eq!(*log.lock().unwrap(), ["archive"]);
    h.complete_and_render();
    // Archiving the select node archives only the selected child.
    log.lock().unwrap().clear();
    h.root.archive();
    assert!(log.lock().unwrap().is_empty());
}

#[test]
fn select_weighted_forgets_least_recently_used_alternatives() {
    let mut h = Harness::new();
    let log: Log = Default::default();
    // Each alternative weighs 0.5, so at most two are remembered.
    h.root
        .site()
        .select_weighted("a", 0.5)
        .set(Probe::with_kind(&log, 1));
    h.complete_and_render();
    h.root
        .site()
        .select_weighted("b", 0.5)
        .set(Probe::with_kind(&log, 2));
    h.complete_and_render();
    h.root
        .site()
        .select_weighted("c", 0.5)
        .set(Probe::with_kind(&log, 3));
    h.complete_and_render();
    // "b" and "c" are remembered; "a" was forgotten.
    assert_eq!(
        h.root
            .site()
            .select_weighted("b", 0.5)
            .node_as::<Probe>()
            .unwrap()
            .kind(),
        2
    );
    assert_eq!(
        h.root
            .site()
            .select_weighted("c", 0.5)
            .node_as::<Probe>()
            .unwrap()
            .kind(),
        3
    );
    assert!(
        h.root
            .site()
            .select_weighted("a", 0.5)
            .get_child()
            .into_option()
            .is_none()
    );
}

#[test]
fn select_weight_one_remembers_only_the_current_selection() {
    let mut h = Harness::new();
    h.root
        .site()
        .select_weighted("a", 1.0)
        .set(Probe::default());
    h.complete_and_render();
    h.root.site().select_weighted("b", 1.0).text("b");
    h.complete_and_render();
    assert!(
        h.root
            .site()
            .select_weighted("a", 1.0)
            .get_child()
            .into_option()
            .is_none()
    );
}

#[test]
fn select_with_zero_weight_remembers_everything() {
    let mut h = Harness::new();
    let log: Log = Default::default();
    for i in 0..20 {
        h.root
            .site()
            .select(&i.to_string())
            .set(Probe::with_kind(&log, i));
        h.complete_and_render();
    }
    for i in 0..20 {
        assert_eq!(
            h.root
                .site()
                .select(&i.to_string())
                .node_as::<Probe>()
                .unwrap()
                .kind(),
            i
        );
    }
}

#[test]
fn selection_position_stays_valid_while_the_list_is_used() {
    // The position `select` returns reaches the selected site through the list's
    // position, which stays valid while the list is used further.
    let mut h = Harness::new();
    {
        let list = h.root.site().fragment();
        let tab = list.next().select("one");
        list.next().text("after");
        tab.text("tab one");
    }
    assert_eq!(h.complete_and_render(), ["tab one", "after"]);
}

#[test]
fn nested_selections_resolve_through_each_selection() {
    // A selection inside a selection: the inner position drills through both selection
    // nodes, and each keeps its alternatives.
    let mut h = Harness::new();
    let log = Arc::new(Mutex::new(Vec::new()));
    h.root
        .site()
        .select("a")
        .select("x")
        .set(Probe::with_kind(&log, 1));
    h.complete_and_render();
    h.root.site().select("a").select("y").text("a y");
    assert_eq!(h.complete_and_render(), ["a y"]);
    h.root.site().select("b").select("x").text("b x");
    assert_eq!(h.complete_and_render(), ["b x"]);
    // Back to a, x: the node placed there in the first build is still there.
    let inner = h.root.site().select("a").select("x");
    assert_eq!(inner.node_as::<Probe>().unwrap().kind(), 1);
}

#[test]
fn a_selection_position_follows_a_later_selection_at_its_position() {
    // A position from `select` reaches whatever is selected at its position, so
    // selecting another value there moves it to that value's site.
    let mut h = Harness::new();
    let site = h.root.site();
    let a = site.select("a");
    site.select("b");
    a.text("in b");
    assert_eq!(h.complete_and_render(), ["in b"]);
    let b = h.root.site().select("b");
    assert_eq!(b.node_as::<TextNode>().unwrap().text(), "in b");
}

#[test]
fn a_selection_position_is_ignored_once_its_selection_node_is_replaced() {
    // When something else replaces the selection node at its position, a position that
    // drilled through it reaches nothing: what is put there is dropped.
    let mut h = Harness::new();
    let site = h.root.site();
    let tab = site.select("a");
    site.text("plain");
    assert!(tab.get_child().is_ignored());
    tab.text("dropped");
    assert_eq!(h.complete_and_render(), ["plain"]);
}

// ---------------------------------------------------------------------------
// Putting it together
// ---------------------------------------------------------------------------

#[test]
fn mixed_tree_only_reports_changes_when_something_changed() {
    fn build(site: SiteRef, tab: &str, rows: &[&str], footer: &str) {
        let list = site.fragment();
        let tabs = list.next().select(tab);
        let rows_map = tabs.mapped();
        for row in rows {
            rows_map.next(row).text(row);
        }
        list.next().text(footer);
    }

    let mut h = Harness::new();
    build(h.root.site(), "one", &["r1", "r2"], "end");
    assert_eq!(h.complete_and_render(), ["r1", "r2", "end"]);
    build(h.root.site(), "one", &["r1", "r2"], "end");
    assert!(!h.complete());
    build(h.root.site(), "two", &["x"], "end");
    assert_eq!(h.complete_and_render(), ["x", "end"]);
    build(h.root.site(), "one", &["r1", "r2"], "end");
    assert_eq!(h.complete_and_render(), ["r1", "r2", "end"]);
    build(h.root.site(), "one", &["r1", "r2"], "fin");
    assert_eq!(h.complete_and_render(), ["r1", "r2", "fin"]);
}

#[test]
fn a_reference_to_a_node_can_modify_it_outside_its_site() {
    // The site owns the node; the `Arc` the caller keeps is a reference for accessing
    // and modifying the node's state.
    let mut h = Harness::new();
    let node = h.root.site().fragment().next().set(TextNode::new("first"));
    assert_eq!(h.complete_and_render(), ["first"]);
    node.reset("changed");
    h.root.site().fragment().next();
    assert_eq!(h.complete_and_render(), ["changed"]);
    // Removing the node from the UI does not invalidate the reference.
    h.root.site().blank();
    h.complete_and_render();
    assert_eq!(node.text(), "changed");
}

// ---------------------------------------------------------------------------
// Thread safety
// ---------------------------------------------------------------------------

#[test]
fn tree_can_move_between_threads() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<NodeSite>();
    assert_send_sync::<RootSite>();
    assert_send_sync::<Arc<dyn Node>>();
    assert_send_sync::<ListNode>();
    assert_send_sync::<MapNode>();
    assert_send_sync::<TextNode>();

    let mut h = Harness::new();
    h.root.site().fragment().next().text("built on thread 1");
    let mut h = std::thread::spawn(move || {
        assert_eq!(h.complete_and_render(), ["built on thread 1"]);
        h.root.site().fragment().next().text("built on thread 2");
        h
    })
    .join()
    .unwrap();
    assert_eq!(h.complete_and_render(), ["built on thread 2"]);
}

#[test]
fn the_inert_position_ignores_its_content() {
    let position = SiteRef::new(InertLocation::as_ref(), 0);
    assert!(position.get_child().is_ignored());
    position.text("dropped");
    assert!(position.get_child().is_ignored());
    assert!(position.get_child().into_option().is_none());
}

#[test]
fn check_fills_positions_unless_they_are_ignored() {
    let made = AtomicUsize::new(0);
    let make = |_: &Arc<dyn BuildContext>| {
        made.fetch_add(1, Ordering::SeqCst);
        TextNode::new("made")
    };

    // An ignored position is left alone: nothing is made.
    let inert = SiteRef::new(InertLocation::as_ref(), 0);
    assert!(inert.check(|_: &TextNode| true, make).is_none());
    assert_eq!(made.load(Ordering::SeqCst), 0);

    // Otherwise, it's like `reuse_or_set`: a node is made, then reused.
    let h = Harness::new();
    let node = h.root.site().check(|_: &TextNode| true, make).unwrap();
    assert_eq!(made.load(Ordering::SeqCst), 1);
    assert!(
        h.root
            .site()
            .node_as::<TextNode>()
            .is_some_and(|n| Arc::ptr_eq(&n, &node))
    );
    let again = h.root.site().check(|_: &TextNode| true, make).unwrap();
    assert!(Arc::ptr_eq(&again, &node));
    assert_eq!(made.load(Ordering::SeqCst), 1);
}
