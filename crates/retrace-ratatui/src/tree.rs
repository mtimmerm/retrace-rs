//! The tree of elements in an app, and the protocol update sink that maintains it.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::sync::Arc;

use delegate_trait::delegate_trait;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use retrace::{
    ElementAppUpdateSink, ElementContentProvider, ElementContentSink, ElementId, ErrorReporter,
    PropValue, TARGET_ID_ROOT, TextContentSink,
};

use crate::app_root::AppRoot;
use crate::widget::{
    CHANGE_REFRESH, ElementWidget, ElementWidgetBase, ElementWidgetFactory, ElementWidgetImpl,
    ElementWidgetImplDelegate, SizeConstraint, SlotItem, TerminalMetrics,
};

//=============================================================================
// Factories and unsupported elements
//=============================================================================

/// The registered [`ElementWidgetFactory`]s, by interface and then style: the exact
/// `iface`/`style` combinations they create widgets for.  Looking a factory up allocates
/// nothing.
#[derive(Clone, Default)]
pub(crate) struct FactoryMap(HashMap<Box<str>, StyleFactories>);

/// The factories for one interface, by style.
type StyleFactories = HashMap<Box<str>, Arc<dyn ElementWidgetFactory>>;

impl FactoryMap {
    /// The factory for `iface` and `style`, if one is registered.
    pub(crate) fn get(&self, iface: &str, style: &str) -> Option<&Arc<dyn ElementWidgetFactory>> {
        self.0.get(iface)?.get(style)
    }

    /// Register `factory` for `iface` and `style`, replacing any registered before.
    pub(crate) fn insert(
        &mut self,
        iface: &str,
        style: &str,
        factory: Arc<dyn ElementWidgetFactory>,
    ) {
        self.0
            .entry(iface.into())
            .or_default()
            .insert(style.into(), factory);
    }
}

/// The error reported when an application creates an element for which no factory is
/// registered.
#[derive(Debug)]
pub struct UnsupportedElement {
    /// The element's interface name.
    pub iface: String,
    /// The element's style.
    pub style: String,
}

impl fmt::Display for UnsupportedElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "no widget is registered for elements with iface {:?} and style {:?}",
            self.iface, self.style
        )
    }
}

impl Error for UnsupportedElement {}

/// The widget that stands in for an element with no registered factory.  It takes no
/// space and draws nothing, but it keeps the element's props, listeners, and slots like
/// any other widget, so the rest of the UI is unaffected.
#[delegate_trait(ElementWidgetImplDelegate)]
pub struct UnsupportedWidget {
    base: ElementWidgetBase,
}

impl UnsupportedWidget {
    /// Create the stand-in for the element `id`.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
    ) -> Arc<Self> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, error_reporter),
        })
    }
}

impl ElementWidgetImpl for UnsupportedWidget {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }

    // Nothing changes its (empty) layout, so its constraints are never invalidated:
    // updates are only stored.
    fn set_prop(&self, name: &str, value: &PropValue<'_>) -> bool {
        self.base.store_prop(name, value);
        false
    }

    fn set_slot(&self, name: &str, items: Vec<SlotItem>) -> bool {
        self.base.store_slot(name, items);
        false
    }

    fn child_layout_changed(
        &self,
        _child: &Arc<dyn ElementWidget>,
        _change: &'static str,
    ) -> Option<&'static str> {
        None
    }

    fn layout_width(&self, _metrics: &TerminalMetrics) -> SizeConstraint {
        SizeConstraint::fixed(0)
    }

    fn layout_height(&self, _width: u16) -> SizeConstraint {
        SizeConstraint::fixed(0)
    }

    fn render(&self, _area: Rect, _buf: &mut Buffer) {}
}

/// The error reported when an application tries to create the root element, which is
/// the presenter's.
#[derive(Debug)]
pub struct RootIsPresenters {
    /// The interface name the application gave.
    pub iface: String,
    /// The style the application gave.
    pub style: String,
}

impl fmt::Display for RootIsPresenters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the root element is the presenter's, so it can't be created (with iface {:?} and style {:?})",
            self.iface, self.style
        )
    }
}

impl Error for RootIsPresenters {}

//=============================================================================
// The element tree
//=============================================================================

/// The elements of an app, indexed by ID, with the app's root as element
/// [`TARGET_ID_ROOT`]: an [`AppRoot`], which the presenter provides, and whose main
/// slot holds the app's windows.
pub(crate) struct ElementTree {
    elements: HashMap<ElementId, Arc<dyn ElementWidget>>,
    /// The element whose slot each element was last placed in.  Elements don't know
    /// their parents; the tree does, so that it can tell ancestors about layout changes.
    parents: HashMap<ElementId, ElementId>,
    root: Arc<dyn ElementWidget>,
    /// The root again, as what it is.
    app_root: Arc<AppRoot>,
    /// Changes other than refreshes to elements that weren't in a slot yet, such as a
    /// new control taking the focus: each is passed on to the element's parent when the
    /// element is placed in one.
    unplaced_changes: HashMap<ElementId, &'static str>,
}

impl ElementTree {
    /// A tree with just its root, which has no windows yet.
    pub(crate) fn new(error_reporter: Arc<dyn ErrorReporter>) -> Self {
        let app_root = AppRoot::new(error_reporter);
        Self {
            elements: HashMap::new(),
            parents: HashMap::new(),
            root: app_root.clone(),
            app_root,
            unplaced_changes: HashMap::new(),
        }
    }

    /// An update made a `change` to element `id`, such as invalidating its layout
    /// constraints ([`CHANGE_REFRESH`]): tell its parent, and keep going up while each
    /// ancestor passes a change on.  An element that isn't in a slot yet keeps a change
    /// other than a refresh until it is placed in one (a refresh doesn't matter: placing
    /// it changes the parent's layout anyway).
    pub(crate) fn layout_changed(&mut self, mut id: ElementId, mut change: &'static str) {
        // The map can't form a cycle through live elements, but a stale entry could;
        // bound the walk by the map's size.
        for _ in 0..=self.parents.len() {
            let Some(&parent) = self.parents.get(&id) else {
                if id != TARGET_ID_ROOT && change != CHANGE_REFRESH {
                    self.unplaced_changes.insert(id, change);
                }
                return;
            };
            let (Some(child), Some(element)) = (self.get(id), self.get(parent)) else {
                return;
            };
            match element.child_layout_changed(child, change) {
                Some(next) if parent != TARGET_ID_ROOT => change = next,
                _ => return,
            }
            id = parent;
        }
    }

    /// The app's root.
    pub(crate) fn root(&self) -> &Arc<dyn ElementWidget> {
        &self.root
    }

    /// The app's root, as what it is.
    pub(crate) fn app_root(&self) -> &AppRoot {
        &self.app_root
    }

    /// The element with the given ID, if it exists.
    pub(crate) fn get(&self, id: ElementId) -> Option<&Arc<dyn ElementWidget>> {
        if id == TARGET_ID_ROOT {
            Some(&self.root)
        } else {
            self.elements.get(&id)
        }
    }
}

//=============================================================================
// The update sink
//=============================================================================

/// The [`ElementAppUpdateSink`] through which the application updates its UI: each
/// update is applied to the [`ElementTree`], creating widgets with the factories.
pub(crate) struct TreeUpdater<'a> {
    pub(crate) tree: &'a mut ElementTree,
    pub(crate) factories: &'a FactoryMap,
    pub(crate) error_reporter: &'a Arc<dyn ErrorReporter>,
}

impl ElementAppUpdateSink for TreeUpdater<'_> {
    fn create_element(&mut self, target_id: ElementId, iface: &str, style: &str) {
        if target_id == TARGET_ID_ROOT {
            self.error_reporter.report(
                "Creating an element",
                &RootIsPresenters {
                    iface: iface.to_owned(),
                    style: style.to_owned(),
                },
            );
            return;
        }
        let widget = match self.factories.get(iface, style) {
            Some(factory) => factory.create(target_id, iface, style, self.error_reporter.clone()),
            None => {
                self.error_reporter.report(
                    "Creating an element",
                    &UnsupportedElement {
                        iface: iface.to_owned(),
                        style: style.to_owned(),
                    },
                );
                UnsupportedWidget::new(target_id, iface, style, self.error_reporter.clone())
            }
        };
        // IDs are reused once freed: whatever was there is simply replaced.
        self.tree.elements.insert(target_id, widget);
        self.tree.unplaced_changes.remove(&target_id);
    }

    fn set_element_listeners(&mut self, target_id: ElementId, events: &[&str]) {
        if let Some(element) = self.tree.get(target_id)
            && element.set_listeners(events)
        {
            self.tree.layout_changed(target_id, CHANGE_REFRESH);
        }
    }

    fn set_element_prop(&mut self, target_id: ElementId, name: &str, value: &PropValue<'_>) {
        if let Some(element) = self.tree.get(target_id)
            && element.set_prop(name, value)
        {
            self.tree.layout_changed(target_id, CHANGE_REFRESH);
        }
    }

    fn send_element_message(&mut self, target_id: ElementId, name: &str, value: &PropValue<'_>) {
        if let Some(element) = self.tree.get(target_id)
            && let Some(change) = element.handle_control_message(name, value)
        {
            self.tree.layout_changed(target_id, change);
        }
    }

    fn set_element_slot(
        &mut self,
        target_id: ElementId,
        slot_name: &str,
        content: &mut dyn ElementContentProvider,
    ) {
        let Some(element) = self.tree.get(target_id).cloned() else {
            return;
        };
        let mut collector = ContentCollector {
            tree: self.tree,
            items: Vec::new(),
        };
        content.get_element_content(&mut collector);
        let items = collector.items;
        for item in &items {
            if let SlotItem::Element(child) = item {
                self.tree.parents.insert(child.id(), target_id);
            }
        }
        // TODO revisit unplaced_changes mechanism and this unnecessary vector
        let placed: Vec<ElementId> = items
            .iter()
            .filter_map(|item| match item {
                SlotItem::Element(child) => Some(child.id()),
                SlotItem::Text(_) => None,
            })
            .collect();
        if element.set_slot(slot_name, items) {
            self.tree.layout_changed(target_id, CHANGE_REFRESH);
        }
        // Pass on what happened to the children before they had a parent.
        for child in placed {
            if let Some(change) = self.tree.unplaced_changes.remove(&child) {
                self.tree.layout_changed(child, change);
            }
        }
    }
}

/// Collects the content of a slot, resolving element IDs to the tree's widgets.
struct ContentCollector<'a> {
    tree: &'a ElementTree,
    items: Vec<SlotItem>,
}

impl TextContentSink for ContentCollector<'_> {
    fn add_text(&mut self, text: &str) {
        self.items.push(SlotItem::Text(Arc::from(text)));
    }
}

impl ElementContentSink for ContentCollector<'_> {
    fn add_element(&mut self, target_id: ElementId) {
        // Content can only refer to elements that have been created; anything else is
        // left out.
        if target_id != TARGET_ID_ROOT
            && let Some(element) = self.tree.get(target_id)
        {
            self.items.push(SlotItem::Element(element.clone()));
        }
    }
}
