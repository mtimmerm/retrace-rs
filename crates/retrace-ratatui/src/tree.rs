//! The tree of elements in an app, and the protocol update sink that maintains it.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::sync::Arc;

use delegate_trait::delegate_trait;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use retrace_core::{
    ElementAppUpdateSink, ElementContentProvider, ElementContentSink, ElementId, ErrorReporter,
    PropValue, TARGET_ID_ROOT, TextContentSink,
};

use crate::ElementWidgetControlContext;
use crate::app_root::AppRoot;
use crate::widget::{
    ElementWidget, ElementWidgetBase, ElementWidgetFactory, ElementWidgetImpl,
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

    fn child_layout_changed(&self) -> bool {
        false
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
    pub(crate) focus_request: Option<ElementId>,
    /// The element whose slot each element was last placed in.  Elements don't know
    /// their parents; the tree does, so that it can tell ancestors about layout changes.
    parents: HashMap<ElementId, ElementId>,
    root: Arc<dyn ElementWidget>,
    /// The root again, as what it is.
    app_root: Arc<AppRoot>,
}

impl ElementTree {
    /// A tree with just its root, which has no windows yet.
    pub(crate) fn new(error_reporter: Arc<dyn ErrorReporter>) -> Self {
        let app_root = AppRoot::new(error_reporter);
        Self {
            elements: HashMap::new(),
            focus_request: None,
            parents: HashMap::new(),
            root: app_root.clone(),
            app_root,
        }
    }

    /// An update made a `change` to element `id`, such as invalidating its layout
    /// constraints: tell its parent, and keep going up while each
    /// ancestor passes a change on.
    pub(crate) fn layout_changed(&mut self, mut id: ElementId) {
        // The map can't form a cycle through live elements, but a stale entry could;
        // bound the walk by the map's size.
        for _ in 0..=self.parents.len() {
            let Some(&parent) = self.parents.get(&id) else {
                return;
            };
            let Some(element) = self.get(parent) else {
                return;
            };
            if !element.child_layout_changed() {
                return;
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
    }

    fn set_element_listeners(&mut self, target_id: ElementId, events: &[&str]) {
        if let Some(element) = self.tree.get(target_id)
            && element.set_listeners(events)
        {
            self.tree.layout_changed(target_id);
        }
    }

    fn set_element_prop(&mut self, target_id: ElementId, name: &str, value: &PropValue<'_>) {
        if let Some(element) = self.tree.get(target_id)
            && element.set_prop(name, value)
        {
            self.tree.layout_changed(target_id);
        }
    }

    fn send_element_message(&mut self, target_id: ElementId, name: &str, value: &PropValue<'_>) {
        if let Some(element) = self.tree.get(target_id) {
            let mut ctx = ElementWidgetControlContext::new();
            element.handle_control_message(&mut ctx, name, value);
            if ctx.layout_changed {
                self.tree.layout_changed(target_id);
            }
            if ctx.focus_request {
                self.tree.focus_request = Some(target_id);
            }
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
        if element.set_slot(slot_name, items) {
            self.tree.layout_changed(target_id);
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
