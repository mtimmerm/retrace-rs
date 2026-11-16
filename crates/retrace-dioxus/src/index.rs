//! The index of an app's elements by ID, and the protocol update sink that maintains
//! it.
//!
//! See the crate documentation for an overview.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fmt;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use dioxus::prelude::*;
use retrace::{
    ElementAppUpdateSink, ElementContentProvider, ElementContentSink, ElementId, ErrorReporter,
    PropValue, SLOT_MAIN, TARGET_ID_ROOT, TextContentSink,
};
use weak_table::WeakValueHashMap;

use crate::app_root::AppRoot;
use crate::element::{ElementRef, InputRouter, Renderable, Slot, TextItem};
use crate::handler::{DioxusElementFactory, DioxusElementHandler};

/// The registered [`DioxusElementFactory`]s, by interface and then style: the exact
/// `iface`/`style` combinations they create handlers for.  Looking a factory up allocates
/// nothing.
#[derive(Clone, Default)]
pub(crate) struct FactoryMap(HashMap<Box<str>, StyleFactories>);

/// The factories for one interface, by style.
type StyleFactories = HashMap<Box<str>, Arc<dyn DioxusElementFactory>>;

impl FactoryMap {
    /// The factory for `iface` and `style`, if one is registered.
    pub(crate) fn get(&self, iface: &str, style: &str) -> Option<&Arc<dyn DioxusElementFactory>> {
        self.0.get(iface)?.get(style)
    }

    /// Register `factory` for `iface` and `style`, replacing any registered before.
    pub(crate) fn insert(
        &mut self,
        iface: &str,
        style: &str,
        factory: Arc<dyn DioxusElementFactory>,
    ) {
        self.0
            .entry(iface.into())
            .or_default()
            .insert(style.into(), factory);
    }
}

//=============================================================================
// The index
//=============================================================================

/// The elements of an app, by ID: the root, which the presenter provides, and the
/// elements that the application created.  It doesn't record how they are nested;
/// their slots do.
pub(crate) struct ElementIndex {
    root: ElementRef,
    /// The element that each ID currently identifies.
    elements: HashMap<ElementId, ElementRef>,
    factories: Arc<FactoryMap>,
    error_reporter: Arc<dyn ErrorReporter>,
    /// Where the elements report input.
    router: Weak<dyn InputRouter>,
    /// One copy of every name the elements use: interfaces, styles, and the names of
    /// properties, listeners, and slots.  There are few, so they are kept for as long as
    /// the index.
    names: HashSet<Rc<str>>,
    /// The canonical item for each run of text in the UI, while it is in use.
    texts: WeakValueHashMap<Rc<str>, Weak<TextItem>>,
}

impl ElementIndex {
    /// An empty index: just the root.
    pub(crate) fn new(
        factories: Arc<FactoryMap>,
        error_reporter: Arc<dyn ErrorReporter>,
        router: Weak<dyn InputRouter>,
    ) -> Self {
        let mut names = HashSet::new();
        let root = ElementRef::new(
            TARGET_ID_ROOT,
            intern(&mut names, "app"),
            intern(&mut names, "root"),
            Rc::new(AppRoot),
            error_reporter.clone(),
            router.clone(),
        );
        Self {
            root,
            elements: HashMap::new(),
            factories,
            error_reporter,
            router,
            names,
            texts: WeakValueHashMap::new(),
        }
    }

    /// The canonical item for the run of text `text`, made if there is none in use.
    fn text_item(&mut self, text: &str) -> Rc<TextItem> {
        if let Some(item) = self.texts.get(text) {
            return item;
        }
        let item = Rc::new(TextItem(text.into()));
        self.texts.insert(item.0.clone(), item.clone());
        item
    }

    /// The one copy of `name`.
    fn intern(&mut self, name: &str) -> Rc<str> {
        intern(&mut self.names, name)
    }

    /// The root element, whose main slot holds the app's windows.
    pub(crate) fn root(&self) -> &ElementRef {
        &self.root
    }

    /// The element with ID `id`: the root, or the element that the application created
    /// with that ID most recently.
    pub(crate) fn get(&self, id: ElementId) -> Option<ElementRef> {
        if id == TARGET_ID_ROOT {
            Some(self.root.clone())
        } else {
            self.elements.get(&id).cloned()
        }
    }

    /// Create the element `id`, with the handler that the registered factory makes, or
    /// a stand-in if there is none.  An element that already had the ID is detached: it
    /// stays wherever it is in the UI, but is no longer reachable by its ID.
    fn create(&mut self, id: ElementId, iface: &str, style: &str) {
        if id == TARGET_ID_ROOT {
            self.error_reporter.report(
                "Creating an element",
                &RootIsPresenters {
                    iface: iface.to_owned(),
                    style: style.to_owned(),
                },
            );
            return;
        }
        let handler: Rc<dyn DioxusElementHandler> = match self.factories.get(iface, style) {
            Some(factory) => factory.create(iface, style),
            None => {
                self.error_reporter.report(
                    "Creating an element",
                    &UnsupportedElement {
                        iface: iface.to_owned(),
                        style: style.to_owned(),
                    },
                );
                Rc::new(UnsupportedHandler)
            }
        };
        let element = ElementRef::new(
            id,
            self.intern(iface),
            self.intern(style),
            handler,
            self.error_reporter.clone(),
            self.router.clone(),
        );
        if let Some(old) = self.elements.insert(id, element) {
            old.detach();
        }
    }

    /// Set the property `name` of the element `id`.
    fn set_prop(&mut self, id: ElementId, name: &str, value: &PropValue<'_>) {
        if let Some(element) = self.get(id) {
            element.set_prop(self.intern(name), value);
        }
    }

    /// Set the events that the application listens for from the element `id`.
    fn set_listeners(&mut self, id: ElementId, events: &[&str]) {
        if let Some(element) = self.get(id) {
            element.set_listeners(events.iter().map(|&e| self.intern(e)).collect());
        }
    }

    /// Set the content of the slot `name` of the element `id`.
    fn set_slot(&mut self, id: ElementId, name: &str, content: Slot) {
        if let Some(element) = self.get(id) {
            element.set_slot(self.intern(name), content);
        }
    }

    /// Remove every element from the UI, and detach them all.
    pub(crate) fn clear(&mut self) {
        let main = self.intern(SLOT_MAIN);
        self.root.set_slot(main, Slot::default());
        for (_, element) in self.elements.drain() {
            element.detach();
        }
    }
}

/// The one copy of `name` in `names`, added if it isn't there yet.
fn intern(names: &mut HashSet<Rc<str>>, name: &str) -> Rc<str> {
    match names.get(name) {
        Some(interned) => interned.clone(),
        None => {
            let interned: Rc<str> = name.into();
            names.insert(interned.clone());
            interned
        }
    }
}

//=============================================================================
// The update sink
//=============================================================================

/// The [`ElementAppUpdateSink`] through which the application updates its UI: each
/// update is applied to the element it targets, found in the index.
///
/// The index is borrowed only for each lookup or change, never while an element is
/// rendering a slot's content, which looks up the elements it contains.
pub(crate) struct IndexUpdater<'a>(pub(crate) &'a RefCell<ElementIndex>);

impl IndexUpdater<'_> {
    fn get(&self, id: ElementId) -> Option<ElementRef> {
        self.0.borrow().get(id)
    }
}

impl ElementAppUpdateSink for IndexUpdater<'_> {
    fn create_element(&mut self, target_id: ElementId, iface: &str, style: &str) {
        self.0.borrow_mut().create(target_id, iface, style);
    }

    fn set_element_listeners(&mut self, target_id: ElementId, events: &[&str]) {
        self.0.borrow_mut().set_listeners(target_id, events);
    }

    fn set_element_prop(&mut self, target_id: ElementId, name: &str, value: &PropValue<'_>) {
        self.0.borrow_mut().set_prop(target_id, name, value);
    }

    fn send_element_message(&mut self, target_id: ElementId, name: &str, value: &PropValue<'_>) {
        if let Some(element) = self.get(target_id) {
            element.handle_control_message(name, value);
        }
    }

    fn set_element_slot(
        &mut self,
        target_id: ElementId,
        slot_name: &str,
        content: &mut dyn ElementContentProvider,
    ) {
        let mut collector = SlotCollector {
            index: self.0,
            items: Vec::new(),
        };
        content.get_element_content(&mut collector);
        self.0
            .borrow_mut()
            .set_slot(target_id, slot_name, collector.items.into());
    }
}

/// Collects the new content of a slot.
struct SlotCollector<'a> {
    index: &'a RefCell<ElementIndex>,
    items: Vec<Rc<dyn Renderable>>,
}

impl TextContentSink for SlotCollector<'_> {
    fn add_text(&mut self, text: &str) {
        self.items.push(self.index.borrow_mut().text_item(text));
    }
}

impl ElementContentSink for SlotCollector<'_> {
    fn add_element(&mut self, target_id: ElementId) {
        // Only the application's elements can be placed; never the root.
        if target_id != TARGET_ID_ROOT
            && let Some(element) = self.index.borrow().get(target_id)
        {
            self.items.push(element.renderable());
        }
    }
}

//=============================================================================
// Errors, and unsupported elements
//=============================================================================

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
            "no handler is registered for elements with iface {:?} and style {:?}",
            self.iface, self.style
        )
    }
}

impl Error for UnsupportedElement {}

/// The error reported when an application tries to create the root element, which is
/// the presenter's.
#[derive(Debug)]
pub struct RootIsPresenters {
    /// The interface the application asked for.
    pub iface: String,
    /// The style the application asked for.
    pub style: String,
}

impl fmt::Display for RootIsPresenters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the root element is the presenter's; it can't be created as {}/{}",
            self.iface, self.style
        )
    }
}

impl Error for RootIsPresenters {}

/// The handler that stands in for an element with no registered factory: it renders
/// nothing, but the element keeps its properties, listeners, and slots like any other,
/// so the rest of the UI is unaffected.
pub struct UnsupportedHandler;

impl DioxusElementHandler for UnsupportedHandler {
    fn render(&self, _element: &ElementRef) -> Element {
        rsx! {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Ignore;
    impl ErrorReporter for Ignore {
        fn report(&self, _context_message: &str, _error: &dyn Error) {}
    }

    #[test]
    fn each_name_is_allocated_once() {
        let router: Weak<dyn InputRouter> = Weak::<IgnoreInput>::new();
        let mut index = ElementIndex::new(Arc::default(), Arc::new(Ignore), router);
        for id in [1, 2] {
            index.create(id, "button", "plain");
            index.set_prop(id, "value", &PropValue::from(1));
            index.set_prop(id, "enabled", &PropValue::from(true));
            index.set_listeners(id, &["!", "="]);
            index.set_slot(id, "label", Slot::default());
        }
        // "app" and "root" for the root, then the interface, style, two properties, two
        // listeners, and a slot, once each.
        assert_eq!(index.names.len(), 2 + 2 + 2 + 2 + 1);
        let one = index.get(1).unwrap();
        let two = index.get(2).unwrap();
        assert!(std::ptr::eq(one.iface(), two.iface()));
    }

    #[test]
    fn text_is_canonical_while_it_is_in_use() {
        let router: Weak<dyn InputRouter> = Weak::<IgnoreInput>::new();
        let mut index = ElementIndex::new(Arc::default(), Arc::new(Ignore), router);
        let hello = index.text_item("hello");
        assert!(Rc::ptr_eq(&hello, &index.text_item("hello")));
        assert!(!Rc::ptr_eq(&hello, &index.text_item("world")));
        // Once nothing holds it, it is no longer in the map.
        drop(hello);
        assert!(index.texts.get("hello").is_none());
    }

    struct IgnoreInput;
    impl InputRouter for IgnoreInput {
        fn route_input(
            &self,
            _deliver: &mut dyn FnMut(
                &mut dyn retrace::ElementAppHandler,
                &mut dyn ElementAppUpdateSink,
            ),
        ) {
        }
    }
}
