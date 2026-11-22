//! Implementations of the standard controls based on the element protocol.
//!
//! See the crate documentation for an overview.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};

use delegate_trait::delegate_trait;
use parking_lot::Mutex;

use crate::core::{BuildContext, ChildPosition, CompletionContext, Fragment, MappedFragment};
use crate::element::{
    DisplayOnlyElementNode, ElementControl, ElementNodeBase, ElementNodeImpl,
    ElementNodeImplDelegate,
};
use crate::inerts::{InertControl, InertLocation};
use crate::prop_value::PropValue;
use crate::protocol::{
    INPUT_CLICK, INPUT_COLLAPSE, INPUT_EXPAND, INPUT_REMOVE, INPUT_VALUE, SLOT_MAIN,
};
use crate::standard_controls::{
    BooleanComponent, ButtonComponent, ButtonControl, ContainerComponent, ContainerControl,
    DisplayComponent, DisplayControl, ExpanderComponent, ExpanderControl, FormatterComponent,
    IconComponent, ImageComponent, ImageControl, InputControl, ListComponent, NumberComponent,
    PageComponent, PageControl, SelectionComponent, SelectionControl, StandardDSComponents,
    StandardDSProvider, StandardDSProviderDelegate, StringComponent, StringControl,
    WindowComponent, WindowControl,
};

//=============================================================================
// Names
//=============================================================================

/// Element interface of [`ElementIconComponent`].
pub const IFACE_ICON: &str = "icon";
/// Element interface of [`ElementDisplayComponent`].
pub const IFACE_DISPLAY: &str = "display";
/// Element interface of [`ElementStringFormatterComponent`].
pub const IFACE_STRING_FORMATTER: &str = "stringFormatter";
/// Element interface of [`ElementNumberFormatterComponent`].
pub const IFACE_NUMBER_FORMATTER: &str = "numberFormatter";
/// Element interface of [`ElementWindowComponent`].
pub const IFACE_WINDOW: &str = "window";
/// Element interface of [`ElementContainerComponent`].
pub const IFACE_CONTAINER: &str = "container";
/// Element interface of [`ElementImageComponent`].
pub const IFACE_IMAGE: &str = "image";
/// Element interface of [`ElementListComponent`].
pub const IFACE_LIST: &str = "list";
/// Element interface of [`ElementPageComponent`].
pub const IFACE_PAGE: &str = "page";
/// Element interface of [`ElementExpanderComponent`].
pub const IFACE_EXPANDER: &str = "expander";
/// Element interface of [`ElementButtonComponent`].
pub const IFACE_BUTTON: &str = "button";
/// Element interface of [`ElementBooleanComponent`].
pub const IFACE_BOOLEAN_INPUT: &str = "booleanInput";
/// Element interface of [`ElementNumberComponent`].
pub const IFACE_NUMBER_INPUT: &str = "numberInput";
/// Element interface of [`ElementStringComponent`].
pub const IFACE_STRING_INPUT: &str = "stringInput";
/// Element interface of [`ElementSelectionComponent`].
pub const IFACE_SELECTION_GROUP: &str = "selectionGroup";
/// Element interface of the options of an [`ElementSelectionComponent`].
pub const IFACE_SELECTION_OPTION: &str = "selectionOption";

/// Property: the ID of an interactive component.
pub const PROP_ID: &str = "id";
/// Property: the value of a formatter or input.
pub const PROP_VALUE: &str = "value";
/// Property: the source or identifier of an image.
pub const PROP_SRC: &str = "src";
/// Property: whether an interactive component is enabled.
pub const PROP_ENABLED: &str = "enabled";
/// Property: whether an input requires a value.
pub const PROP_REQUIRED: &str = "required";
/// Property: the smallest value a number input can hold.
pub const PROP_MIN_VALUE: &str = "minValue";
/// Property: the largest value a number input can hold.
pub const PROP_MAX_VALUE: &str = "maxValue";
/// Property: the number of pages of a page component.
pub const PROP_PAGE_COUNT: &str = "pageCount";
/// Property: the current (zero-based) page number of a page component.
pub const PROP_PAGE_NUMBER: &str = "pageNumber";
/// Property: whether an expander's content is shown.
pub const PROP_EXPANDED: &str = "expanded";
/// Property: a window's title.  Containers with titles use [`SLOT_TITLE`] instead.
pub const PROP_TITLE: &str = "title";

/// Slot: the title for content.
pub const SLOT_TITLE: &str = "title";
/// Slot: a description for assistive technologies, captions, and tool tips.
pub const SLOT_DESCRIPTION: &str = "description";
/// Slot: an image's alternative content.
pub const SLOT_ALT: &str = "alt";
/// Slot: the current page of a page component.
pub const SLOT_CURRENT_PAGE: &str = "currentPage";
/// Slot: the previous page of a page component.
pub const SLOT_PREV_PAGE: &str = "prevPage";
/// Slot: the next page of a page component.
pub const SLOT_NEXT_PAGE: &str = "nextPage";
/// Slot: the label of a button, expander, or input.
pub const SLOT_LABEL: &str = "label";
/// Slot: a button's badge.
pub const SLOT_BADGE: &str = "badge";
/// Slot: a button's icon.
pub const SLOT_ICON: &str = "icon";
/// Slot: an input's help text.
pub const SLOT_HELP: &str = "help";
/// Slot: an input's error message.
pub const SLOT_ERROR: &str = "error";
/// Slot: a string input's placeholder.
pub const SLOT_PLACEHOLDER: &str = "placeholder";

/// Input message name for key press events.  The associated value is defined
/// by the presenter, but unless there's a good reason to use something different,
/// It should be a sequence of one or more W3C "key atttribute values" separated
/// by `+`.  First zero or more different modifiers in W3C KeyboardEvent property
/// order, followed by a single non-modifier key.
pub const MSG_KEY: &str = "key";

/// Control message that asks an element to take the input focus.  It has no value.
///
/// A window takes it by activating the window that contains it, if it isn't the main
/// window and the presenter can, and giving the focus to the appropriate control in
/// its content: typically, the control in the window that already has the focus keeps
/// it, and otherwise the first control in the tab order takes it.  Other elements take
/// the focus themselves.  See [`WindowControl::take_focus`],
/// [`ButtonControl::take_focus`], and [`InputControl::take_focus`].
pub const MSG_FOCUS: &str = "focus";

//=============================================================================
// Helpers
//=============================================================================

/// Place a [`DisplayOnlyElementNode`] with the given interface and style at `site`,
/// reusing the one already there if it matches; `None` if `site` is ignored.
fn display_only(
    site: &dyn ChildPosition,
    iface: &'static str,
    style: &'static str,
) -> Option<Arc<DisplayOnlyElementNode>> {
    site.check(
        |old: &DisplayOnlyElementNode| {
            let base = old.base();
            if base.iface() == iface && base.style() == style {
                base.reset();
                true
            } else {
                false
            }
        },
        |ctx| DisplayOnlyElementNode::new(ctx.clone(), iface, style),
    )
}

/// A page count or number as a protocol value.
fn number(n: usize) -> PropValue<'static> {
    PropValue::Number(n as f64)
}

//=============================================================================
// Icons and display
//=============================================================================

/// The standard [`IconComponent`]: an [`icon`](IFACE_ICON) element whose style is the
/// icon name.  It has no props or slots.
pub struct ElementIconComponent;

impl IconComponent for ElementIconComponent {
    fn at(&self, site: &dyn ChildPosition, name: &'static str) -> Arc<dyn DisplayControl> {
        let Some(node) = display_only(site, IFACE_ICON, name) else {
            return InertControl::arc();
        };
        node
    }
}

/// The standard [`DisplayComponent`]: a [`display`](IFACE_DISPLAY) element whose style
/// completely determines what is displayed.  It has no props or slots.
pub struct ElementDisplayComponent;

impl DisplayComponent for ElementDisplayComponent {
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn DisplayControl> {
        let Some(node) = display_only(site, IFACE_DISPLAY, style) else {
            return InertControl::arc();
        };
        node
    }
}

//=============================================================================
// Formatters
//=============================================================================

/// The node of a formatter element: the datum to format is its `value` prop.
#[delegate_trait(ElementNodeImplDelegate)]
struct FormatterNode {
    base: ElementNodeBase,
    value: Mutex<PropValue<'static>>,
}

impl ElementNodeImpl for FormatterNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }
}

impl FormatterNode {
    /// Place a formatter with the given interface, style, and value at `site`; `None` if
    /// `site` is ignored.
    fn at(
        site: &dyn ChildPosition,
        iface: &'static str,
        style: &'static str,
        value: PropValue<'_>,
    ) -> Option<Arc<Self>> {
        site.check(
            |old: &Self| {
                if old.base.iface() == iface && old.base.style() == style {
                    old.base.reset();
                    {
                        let mut current = old.value.lock();
                        if *current != value {
                            old.base.set_prop(PROP_VALUE, value.clone());
                            current.set_value(&value);
                        }
                    }
                    old.init_props();
                    true
                } else {
                    false
                }
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<Self>| Self {
                    base: ElementNodeBase::new(ctx.clone(), iface, style, weak.clone()),
                    value: Mutex::new(value.clone_static()),
                });
                node.init_props();
                node
            },
        )
    }

    /// Queue the element's props from the node's state, for when its element is
    /// created: when the node is new, or reused after it was archived.  See
    /// [`ElementNodeBase::init_prop`].
    fn init_props(&self) {
        self.base
            .init_prop(PROP_VALUE, self.value.lock().clone_ref());
    }
}

/// The standard [`FormatterComponent`] for strings: a
/// [`stringFormatter`](IFACE_STRING_FORMATTER) element whose `value` prop is the string
/// to format.
pub struct ElementStringFormatterComponent;

impl FormatterComponent<str> for ElementStringFormatterComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        data: &str,
    ) -> Arc<dyn DisplayControl> {
        let Some(node) = FormatterNode::at(site, IFACE_STRING_FORMATTER, style, data.into()) else {
            return InertControl::arc();
        };
        node
    }
}

/// The standard [`FormatterComponent`] for numbers: a
/// [`numberFormatter`](IFACE_NUMBER_FORMATTER) element whose `value` prop is the number
/// to format.
pub struct ElementNumberFormatterComponent;

impl FormatterComponent<f64> for ElementNumberFormatterComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        data: &f64,
    ) -> Arc<dyn DisplayControl> {
        let Some(node) = FormatterNode::at(site, IFACE_NUMBER_FORMATTER, style, (*data).into())
        else {
            return InertControl::arc();
        };
        node
    }
}

//=============================================================================
// Containers
//=============================================================================

/// The node of a container element.
#[delegate_trait(ElementNodeImplDelegate)]
struct ContainerNode {
    base: ElementNodeBase,
}

impl ElementNodeImpl for ContainerNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }
}

impl ContainerControl for ContainerNode {
    fn slot(&self, name: &'static str) -> &dyn ChildPosition {
        self.base.slot(name)
    }
    fn content(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_MAIN)
    }
}

/// The standard [`ContainerComponent`]: a [`container`](IFACE_CONTAINER) element, whose
/// content is its main slot, and whose [`slot`](ContainerControl::slot)s are its other
/// slots, like [`SLOT_TITLE`].
pub struct ElementContainerComponent;

impl ContainerComponent for ElementContainerComponent {
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn ContainerControl> {
        let Some(node) = site.check(
            |old: &ContainerNode| {
                if old.base.style() == style {
                    old.base.reset();
                    true
                } else {
                    false
                }
            },
            |ctx| {
                Arc::new_cyclic(|weak: &Weak<ContainerNode>| ContainerNode {
                    base: ElementNodeBase::new(ctx.clone(), IFACE_CONTAINER, style, weak.clone()),
                })
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}

//=============================================================================
// Windows
//=============================================================================

/// The node of a window element: the input message it received in the current
/// iteration, if any.
#[delegate_trait(ElementNodeImplDelegate)]
struct WindowNode {
    base: ElementNodeBase,
    input_message: Mutex<Option<(&'static str, PropValue<'static>)>>,
}

impl ElementNodeImpl for WindowNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }
    fn handle_input_message(&self, name: &str, value: &PropValue<'_>) {
        if let Some(found) = self.base().input_received(name) {
            *self.input_message.lock() = Some((found, value.clone_static()));
        }
    }
    fn complete_impl(&self, cx: &mut dyn CompletionContext) -> bool {
        let ret = self.base().complete(cx);
        *self.input_message.lock() = None;
        ret
    }
}

impl WindowControl for WindowNode {
    fn content(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_MAIN)
    }
    fn is_clicked(&self) -> bool {
        self.base.has_event(INPUT_CLICK)
    }
    fn close_requested(&self) -> bool {
        self.base.has_event(INPUT_REMOVE)
    }
    fn take_message(&self, names: &[&'static str]) -> Option<(&'static str, PropValue<'static>)> {
        for name in names {
            self.base.has_event(name);
        }
        let mut message = self.input_message.lock();
        if message
            .as_ref()
            .is_some_and(|(name, _)| names.contains(name))
        {
            message.take()
        } else {
            None
        }
    }

    fn take_focus(&self) {
        self.base.send_message(MSG_FOCUS, PropValue::Null)
    }
}

/// The standard [`WindowComponent`]: a [`window`](IFACE_WINDOW) element with a
/// [`title`](PROP_TITLE) property and the main slot for its content.
pub struct ElementWindowComponent;

impl WindowComponent for ElementWindowComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        title: &str,
    ) -> Arc<dyn WindowControl> {
        let Some(ret) = site.check(
            |old: &WindowNode| {
                if old.base.style() == style {
                    old.base.reset();
                    true
                } else {
                    false
                }
            },
            |ctx| {
                Arc::new_cyclic(|weak: &Weak<WindowNode>| WindowNode {
                    base: ElementNodeBase::new(ctx.clone(), IFACE_WINDOW, style, weak.clone()),
                    input_message: Mutex::new(None),
                })
            },
        ) else {
            return InertControl::arc();
        };
        if !title.is_empty() {
            ret.init_prop(PROP_TITLE, title.into());
        }
        ret
    }
}

//=============================================================================
// Images
//=============================================================================

/// The node of an image element.
#[delegate_trait(ElementNodeImplDelegate)]
struct ImageNode {
    base: ElementNodeBase,
    src: Mutex<Option<String>>,
}

impl ImageNode {
    /// Queue the element's props from the node's state, for when its element is
    /// created: when the node is new, or reused after it was archived.  See
    /// [`ElementNodeBase::init_prop`].
    fn init_props(&self) {
        let src = self.src.lock();
        self.base.init_prop(PROP_SRC, src.as_deref().into());
    }
}

impl ElementNodeImpl for ImageNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }
}

impl ImageControl for ImageNode {
    fn description(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_DESCRIPTION)
    }
    fn alt(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_ALT)
    }
}

/// The standard [`ImageComponent`]: an [`image`](IFACE_IMAGE) element whose style
/// determines cropping, scaling, etc., whose `src` prop is the image source or
/// identifier, and with `description` and `alt` slots.
pub struct ElementImageComponent;

impl ImageComponent for ElementImageComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        src: Option<&str>,
    ) -> Arc<dyn ImageControl> {
        let Some(node) = site.check(
            |old: &ImageNode| {
                if old.base.style() == style {
                    old.base.reset();
                    {
                        let mut current = old.src.lock();
                        if current.as_deref() != src {
                            old.base.set_prop(PROP_SRC, src.into());
                            *current = src.map(str::to_owned);
                        }
                    }
                    old.init_props();
                    true
                } else {
                    false
                }
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<ImageNode>| ImageNode {
                    base: ElementNodeBase::new(ctx.clone(), IFACE_IMAGE, style, weak.clone()),
                    src: Mutex::new(src.map(str::to_owned)),
                });
                node.init_props();
                node
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}

//=============================================================================
// Lists
//=============================================================================

/// The standard [`ListComponent`]: a [`list`](IFACE_LIST) element whose style
/// determines the list presentation (ordered, unordered, etc.) and whose main slot holds
/// the items.
// TODO wrap items
pub struct ElementListComponent;

impl ListComponent for ElementListComponent {
    fn at(&self, site: &dyn ChildPosition, style: &'static str) -> Arc<dyn Fragment> {
        let Some(node) = display_only(site, IFACE_LIST, style) else {
            return InertLocation::arc();
        };
        node.slot(SLOT_MAIN).fragment()
    }
}

//=============================================================================
// Pages
//=============================================================================

/// The mutable state of a page node.
struct PageState {
    page_count: usize,
    page_number: usize,
    enabled: bool,
}

/// The node of a page element.
#[delegate_trait(ElementNodeImplDelegate)]
struct PageNode {
    base: ElementNodeBase,
    id: String,
    state: Mutex<PageState>,
}

impl ElementNodeImpl for PageNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }

    /// The user changed the page: the element's value is the new page number.
    fn handle_input_value(&self, name: &str, value: &PropValue<'_>) {
        if name == INPUT_VALUE
            && let Some(page_number) = value.as_number()
        {
            let mut state = self.state.lock();
            state.page_number = Self::clamp_page(page_number as isize, state.page_count);
        }
        self.base().input_received(name);
    }
}

impl PageNode {
    /// Queue the element's props from the node's state, for when its element is
    /// created: when the node is new, or reused after it was archived.  See
    /// [`ElementNodeBase::init_prop`].
    fn init_props(&self) {
        let state = self.state.lock();
        self.base.init_prop(PROP_ID, self.id.as_str().into());
        self.base
            .init_prop(PROP_PAGE_COUNT, number(state.page_count));
        self.base
            .init_prop(PROP_PAGE_NUMBER, number(state.page_number));
        self.base.init_prop(PROP_ENABLED, state.enabled.into());
    }

    /// Clamp a requested page number into the range of `page_count` pages.
    fn clamp_page(page_number: isize, page_count: usize) -> usize {
        page_number
            .max(0)
            .min(page_count.saturating_sub(1) as isize) as usize
    }

    /// Set the page count and number, sending the props that change.  This is a change
    /// made by the application, so it does not mark the control changed.
    fn update_pages(&self, state: &mut PageState, page_count: usize, page_number: usize) {
        if state.page_count != page_count {
            self.base.set_prop(PROP_PAGE_COUNT, number(page_count));
            state.page_count = page_count;
        }
        if state.page_number != page_number {
            self.base.set_prop(PROP_PAGE_NUMBER, number(page_number));
            state.page_number = page_number;
        }
    }
}

impl PageControl for PageNode {
    fn set_pages(&self, page_count: usize, page_number: usize) {
        let mut state = self.state.lock();
        let page_number = Self::clamp_page(page_number as isize, page_count);
        self.update_pages(&mut state, page_count, page_number);
    }

    fn page_count(&self) -> usize {
        self.state.lock().page_count
    }

    fn page_number(&self) -> usize {
        self.state.lock().page_number
    }

    fn change_page(&self, page_number: isize) {
        let mut state = self.state.lock();
        let page_count = state.page_count;
        let page_number = Self::clamp_page(page_number, page_count);
        self.update_pages(&mut state, page_count, page_number);
    }

    fn current_page(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_CURRENT_PAGE)
    }

    fn prev_page(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_PREV_PAGE)
    }

    fn next_page(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_NEXT_PAGE)
    }

    fn is_changed(&self) -> bool {
        self.base.has_event(INPUT_VALUE)
    }

    fn set_enabled(&self, enabled: bool) {
        let mut state = self.state.lock();
        if state.enabled != enabled {
            self.base.set_prop(PROP_ENABLED, enabled.into());
            state.enabled = enabled;
        }
    }
}

/// The standard [`PageComponent`]: a [`page`](IFACE_PAGE) element with `id`,
/// `pageCount`, `pageNumber`, and `enabled` props; `currentPage`, `prevPage`, and
/// `nextPage` slots; and a `pageChange` event.
pub struct ElementPageComponent;

impl PageComponent for ElementPageComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        page_count: usize,
        initial_page: usize,
    ) -> Arc<dyn PageControl> {
        let Some(node) = site.check(
            |old: &PageNode| {
                if old.base.style() == style && old.id == id {
                    // The page count and initial page only apply on creation.  Like
                    // the page number, the count is input state: the only valid way to
                    // change it is `set_pages`, which maps the current page number too.
                    old.base.reset();
                    old.init_props();
                    true
                } else {
                    false
                }
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<PageNode>| PageNode {
                    base: ElementNodeBase::new(ctx.clone(), IFACE_PAGE, style, weak.clone()),
                    id: id.to_owned(),
                    state: Mutex::new(PageState {
                        page_count,
                        page_number: initial_page,
                        enabled: true,
                    }),
                });
                node.init_props();
                node
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}

//=============================================================================
// Expanders
//=============================================================================

/// The mutable state of an expander node.
struct ExpanderState {
    expanded: bool,
    enabled: bool,
}

/// The node of an expander element.
#[delegate_trait(ElementNodeImplDelegate)]
struct ExpanderNode {
    base: ElementNodeBase,
    id: String,
    state: Mutex<ExpanderState>,
}

impl ExpanderNode {
    /// Queue the element's props from the node's state, for when its element is
    /// created: when the node is new, or reused after it was archived.  See
    /// [`ElementNodeBase::init_prop`].
    fn init_props(&self) {
        let state = self.state.lock();
        self.base.init_prop(PROP_ID, self.id.as_str().into());
        self.base.init_prop(PROP_EXPANDED, state.expanded.into());
        self.base.init_prop(PROP_ENABLED, state.enabled.into());
    }
}

impl ElementNodeImpl for ExpanderNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }

    /// The user expanded or collapsed the content.
    fn handle_input_event(&self, name: &str) {
        let expanded = match name {
            n if n == INPUT_EXPAND => Some(true),
            n if n == INPUT_COLLAPSE => Some(false),
            _ => None,
        };
        if let Some(expanded) = expanded {
            self.state.lock().expanded = expanded;
        }
        self.base().input_received(name);
    }
}

impl ExpanderControl for ExpanderNode {
    fn label(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_LABEL)
    }

    fn description(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_DESCRIPTION)
    }

    fn content(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_MAIN)
    }

    fn set_expanded(&self, expanded: bool) {
        let mut state = self.state.lock();
        if state.expanded != expanded {
            self.base.set_prop(PROP_EXPANDED, expanded.into());
            state.expanded = expanded;
        }
    }

    fn is_expanded(&self) -> bool {
        self.state.lock().expanded
    }

    fn is_changed(&self) -> bool {
        // Ask for both events every time, so that both stay listened for.
        let expanded = self.base.has_event(INPUT_EXPAND);
        let collapsed = self.base.has_event(INPUT_COLLAPSE);
        expanded || collapsed
    }

    fn set_enabled(&self, enabled: bool) {
        let mut state = self.state.lock();
        if state.enabled != enabled {
            self.base.set_prop(PROP_ENABLED, enabled.into());
            state.enabled = enabled;
        }
    }
}

/// The standard [`ExpanderComponent`]: an [`expander`](IFACE_EXPANDER) element with
/// `id`, `expanded`, and `enabled` props; `label` and `description` slots and the main
/// slot for its content;
/// and an `expandChange` event.
pub struct ElementExpanderComponent;

impl ExpanderComponent for ElementExpanderComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ExpanderControl> {
        let Some(node) = site.check(
            |old: &ExpanderNode| {
                if old.base.style() == style && old.id == id {
                    old.base.reset();
                    old.init_props();
                    true
                } else {
                    false
                }
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<ExpanderNode>| ExpanderNode {
                    base: ElementNodeBase::new(ctx.clone(), IFACE_EXPANDER, style, weak.clone()),
                    id: id.to_owned(),
                    state: Mutex::new(ExpanderState {
                        expanded: false,
                        enabled: true,
                    }),
                });
                node.init_props();
                node
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}

//=============================================================================
// Buttons
//=============================================================================

/// The node of a button element.
#[delegate_trait(ElementNodeImplDelegate)]
struct ButtonNode {
    base: ElementNodeBase,
    id: String,
    enabled: AtomicBool,
}

impl ButtonNode {
    /// Queue the element's props from the node's state, for when its element is
    /// created: when the node is new, or reused after it was archived.  See
    /// [`ElementNodeBase::init_prop`].
    fn init_props(&self) {
        self.base.init_prop(PROP_ID, self.id.as_str().into());
        let enabled = self.enabled.load(Ordering::Relaxed);
        self.base.init_prop(PROP_ENABLED, enabled.into());
    }
}

impl ElementNodeImpl for ButtonNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }
}

impl ButtonControl for ButtonNode {
    fn label(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_LABEL)
    }

    fn badge(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_BADGE)
    }

    fn icon(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_ICON)
    }

    fn description(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_DESCRIPTION)
    }

    fn is_clicked(&self) -> bool {
        // Asking for the event is also what enables the button.
        self.base.has_event(INPUT_CLICK)
    }

    fn set_enabled(&self, enabled: bool) {
        if self.enabled.swap(enabled, Ordering::Relaxed) != enabled {
            self.base.set_prop(PROP_ENABLED, enabled.into());
        }
    }

    fn take_focus(&self) {
        self.base.send_message(MSG_FOCUS, PropValue::Null)
    }
}

/// The standard [`ButtonComponent`]: a [`button`](IFACE_BUTTON) element with `id` and
/// `enabled` props; `label`, `badge`, `icon`, and `description` slots; and a `click`
/// event.
pub struct ElementButtonComponent;

impl ButtonComponent for ElementButtonComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
    ) -> Arc<dyn ButtonControl> {
        let Some(node) = site.check(
            |old: &ButtonNode| {
                if old.base.style() == style && old.id == id {
                    old.base.reset();
                    old.init_props();
                    true
                } else {
                    false
                }
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<ButtonNode>| ButtonNode {
                    base: ElementNodeBase::new(ctx.clone(), IFACE_BUTTON, style, weak.clone()),
                    id: id.to_owned(),
                    enabled: AtomicBool::new(true),
                });
                node.init_props();
                node
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}

//=============================================================================
// Inputs
//=============================================================================

/// The mutable state shared by the input nodes, with the value of type `V`.
struct InputState<V> {
    required: bool,
    value: V,
    enabled: bool,
}

/// The behaviour shared by the input nodes, over a state lock.
///
/// The `InputControl` methods that don't depend on the value type are written once here;
/// each input node's `InputControl` implementation forwards to them.
struct InputBase<V> {
    base: ElementNodeBase,
    id: String,
    state: Mutex<InputState<V>>,
}

impl<V: PartialEq + Clone + Into<PropValue<'static>>> InputBase<V> {
    /// Create the base for an input element, and queue its initial props.
    fn new(
        ctx: Arc<dyn BuildContext>,
        iface: &'static str,
        style: &'static str,
        handler: Weak<dyn crate::element::ElementInputHandler>,
        id: &str,
        required: bool,
        default_value: V,
    ) -> Self {
        let base = ElementNodeBase::new(ctx, iface, style, handler);
        // Always enable the value listener, because we have a `value()` method
        // that always needs to be accurate
        base.has_event(INPUT_VALUE);
        let input = Self {
            base,
            id: id.to_owned(),
            state: Mutex::new(InputState {
                required,
                value: default_value,
                enabled: true,
            }),
        };
        input.init_props();
        input
    }

    /// Queue the element's props from the node's state, for when its element is
    /// created: when the node is new, or reused after it was archived.  See
    /// [`ElementNodeBase::init_prop`].
    fn init_props(&self) {
        let state = self.state.lock();
        self.base.init_prop(PROP_ID, self.id.as_str().into());
        self.base.init_prop(PROP_REQUIRED, state.required.into());
        self.base.init_prop(PROP_VALUE, state.value.clone().into());
        self.base.init_prop(PROP_ENABLED, state.enabled.into());
    }

    /// The reuse check and reset shared by the input `at` methods: if the style and ID
    /// match, reset the node and apply the (possibly changed) parameters, and let
    /// `extra` apply any others.  The value is kept: the default value only applies
    /// when the node is created.
    fn try_reset(
        &self,
        style: &'static str,
        id: &str,
        required: bool,
        extra: impl FnOnce(&mut InputState<V>),
    ) -> bool {
        if self.base.style() != style || self.id != id {
            return false;
        }
        self.base.reset();
        {
            let mut state = self.state.lock();
            if state.required != required {
                self.base.set_prop(PROP_REQUIRED, required.into());
                state.required = required;
            }
            extra(&mut state);
        }
        self.init_props();
        // Always enable the value listener, because we have a `value()` method
        // that always needs to be accurate
        self.base.has_event(INPUT_VALUE);
        true
    }

    fn value(&self) -> V {
        self.base.has_event(INPUT_VALUE);
        self.state.lock().value.clone()
    }

    fn with_value<F: FnMut(&V) + ?Sized>(&self, f: &mut F) {
        let guard = self.state.lock();
        f(&guard.value);
    }

    fn set_value(&self, value: V) {
        let mut state = self.state.lock();
        if state.value != value {
            self.base.set_prop(PROP_VALUE, value.clone().into());
            state.value = value;
        }
    }

    fn is_changed(&self) -> bool {
        self.base.has_event(INPUT_VALUE)
    }

    fn set_enabled(&self, enabled: bool) {
        let mut state = self.state.lock();
        if state.enabled != enabled {
            self.base.set_prop(PROP_ENABLED, enabled.into());
            state.enabled = enabled;
        }
    }

    /// Record a value entered by the user.
    fn input_value(&self, value: V) {
        self.state.lock().value = value;
    }
}

/// Implement the parts of [`InputControl`] that every input node shares, forwarding to
/// its `InputBase` in the field `input`.
macro_rules! shared_input_control {
    () => {
        fn label(&self) -> &dyn ChildPosition {
            self.input.base.slot(SLOT_LABEL)
        }
        fn icon(&self) -> &dyn ChildPosition {
            self.input.base.slot(SLOT_ICON)
        }
        fn description(&self) -> &dyn ChildPosition {
            self.input.base.slot(SLOT_DESCRIPTION)
        }
        fn help(&self) -> &dyn ChildPosition {
            self.input.base.slot(SLOT_HELP)
        }
        fn error(&self) -> &dyn ChildPosition {
            self.input.base.slot(SLOT_ERROR)
        }
        fn is_changed(&self) -> bool {
            self.input.is_changed()
        }
        fn set_enabled(&self, enabled: bool) {
            self.input.set_enabled(enabled)
        }
        fn take_focus(&self) {
            self.input.base.send_message(MSG_FOCUS, PropValue::Null)
        }
    };
}

// ---- Boolean -----------------------------------------------------------------

/// The node of a Boolean input element.
#[delegate_trait(ElementNodeImplDelegate)]
struct BooleanNode {
    input: InputBase<Option<bool>>,
}

impl ElementNodeImpl for BooleanNode {
    fn base(&self) -> &ElementNodeBase {
        &self.input.base
    }

    fn handle_input_value(&self, name: &str, value: &PropValue<'_>) {
        if name == INPUT_VALUE
            && let Some(value) = value.as_bool()
        {
            self.input.input_value(Some(value));
        }
        self.base().input_received(name);
    }
}

impl InputControl<Option<bool>> for BooleanNode {
    shared_input_control!();

    fn value(&self) -> Option<bool> {
        self.input.value()
    }

    fn set_value(&self, value: Option<bool>) {
        self.input.set_value(value)
    }

    fn with_value(&self, f: &mut dyn FnMut(&Option<bool>)) {
        self.input.with_value(f);
    }

    fn is_set(&self) -> bool {
        self.input.value().is_some()
    }
}

/// The standard [`BooleanComponent`]: a [`booleanInput`](IFACE_BOOLEAN_INPUT) element
/// with `id`, `required`, `value`, and `enabled` props; `label`, `description`, `help`,
/// and `error` slots; and a `valueChange` event.
pub struct ElementBooleanComponent;

impl BooleanComponent for ElementBooleanComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        default_value: Option<bool>,
    ) -> Arc<dyn InputControl<Option<bool>>> {
        let Some(node) = site.check(
            |old: &BooleanNode| old.input.try_reset(style, id, required, |_| {}),
            |ctx| {
                Arc::new_cyclic(|weak: &Weak<BooleanNode>| BooleanNode {
                    input: InputBase::new(
                        ctx.clone(),
                        IFACE_BOOLEAN_INPUT,
                        style,
                        weak.clone(),
                        id,
                        required,
                        default_value,
                    ),
                })
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}

// ---- Number ------------------------------------------------------------------

/// The node of a number input element.  Besides the shared input state it has the
/// `minValue` and `maxValue` props.
#[delegate_trait(ElementNodeImplDelegate)]
struct NumberNode {
    input: InputBase<f64>,
    range: Mutex<(f64, f64)>,
}

impl ElementNodeImpl for NumberNode {
    fn base(&self) -> &ElementNodeBase {
        &self.input.base
    }

    fn handle_input_value(&self, name: &str, value: &PropValue<'_>) {
        if name == INPUT_VALUE
            && let Some(value) = value.as_number()
        {
            self.input.input_value(value);
        }
        self.base().input_received(name);
    }
}

impl NumberNode {
    /// Queue the range props, for when the element is created.  See
    /// [`InputBase::init_props`].
    fn init_range(&self) {
        let (min_value, max_value) = *self.range.lock();
        self.input.base.init_prop(PROP_MIN_VALUE, min_value.into());
        self.input.base.init_prop(PROP_MAX_VALUE, max_value.into());
    }

    /// Apply new range props, sending those that change.
    fn set_range(&self, min_value: f64, max_value: f64) {
        let mut range = self.range.lock();
        if range.0 != min_value {
            self.input.base.set_prop(PROP_MIN_VALUE, min_value.into());
            range.0 = min_value;
        }
        if range.1 != max_value {
            self.input.base.set_prop(PROP_MAX_VALUE, max_value.into());
            range.1 = max_value;
        }
    }
}

impl InputControl<f64> for NumberNode {
    shared_input_control!();

    #[inline]
    fn value(&self) -> f64 {
        self.input.value()
    }

    #[inline]
    fn with_value(&self, f: &mut dyn FnMut(&f64)) {
        self.input.with_value(f);
    }

    #[inline]
    fn set_value(&self, value: f64) {
        self.input.set_value(value)
    }

    #[inline]
    fn is_set(&self) -> bool {
        !self.input.value().is_nan()
    }
}

/// The standard [`NumberComponent`]: a [`numberInput`](IFACE_NUMBER_INPUT) element
/// with `id`, `required`, `value`, `minValue`, `maxValue`, and `enabled` props;
/// `label`, `description`, `help`, and `error` slots; and a `valueChange` event.
pub struct ElementNumberComponent;

impl NumberComponent for ElementNumberComponent {
    #[allow(clippy::too_many_arguments)]
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        min_value: f64,
        max_value: f64,
        default_value: f64,
    ) -> Arc<dyn InputControl<f64>> {
        let Some(node) = site.check(
            |old: &NumberNode| {
                let reused = old
                    .input
                    .try_reset(style, id, required, |_| old.set_range(min_value, max_value));
                if reused {
                    old.init_range();
                }
                reused
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<NumberNode>| NumberNode {
                    input: InputBase::new(
                        ctx.clone(),
                        IFACE_NUMBER_INPUT,
                        style,
                        weak.clone(),
                        id,
                        required,
                        default_value,
                    ),
                    range: Mutex::new((min_value, max_value)),
                });
                node.init_range();
                node
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}

// ---- String ------------------------------------------------------------------

/// The node of a string input element.
#[delegate_trait(ElementNodeImplDelegate)]
struct StringNode {
    input: InputBase<String>,
}

impl ElementNodeImpl for StringNode {
    fn base(&self) -> &ElementNodeBase {
        &self.input.base
    }

    fn handle_input_value(&self, name: &str, value: &PropValue<'_>) {
        if name == INPUT_VALUE
            && let Some(value) = value.as_str()
        {
            self.input.input_value(value.to_owned());
        }
        self.base().input_received(name);
    }
}

impl InputControl<String> for StringNode {
    shared_input_control!();

    #[inline]
    fn value(&self) -> String {
        self.input.value()
    }

    #[inline]
    fn with_value(&self, f: &mut dyn FnMut(&String)) {
        self.input.with_value(f);
    }

    #[inline]
    fn set_value(&self, value: String) {
        self.input.set_value(value)
    }

    #[inline]
    fn is_set(&self) -> bool {
        !self.input.state.lock().value.is_empty()
    }
}

impl StringControl for StringNode {
    fn placeholder(&self) -> &dyn ChildPosition {
        self.input.base.slot(SLOT_PLACEHOLDER)
    }
}

/// The standard [`StringComponent`]: a [`stringInput`](IFACE_STRING_INPUT) element
/// with `id`, `required`, `value`, and `enabled` props; `label`, `description`, `help`,
/// `error`, and `placeholder` slots; and a `valueChange` event.
pub struct ElementStringComponent;

impl StringComponent for ElementStringComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        required: bool,
        default_value: &str,
    ) -> Arc<dyn StringControl> {
        let Some(node) = site.check(
            |old: &StringNode| old.input.try_reset(style, id, required, |_| {}),
            |ctx| {
                Arc::new_cyclic(|weak: &Weak<StringNode>| StringNode {
                    input: InputBase::new(
                        ctx.clone(),
                        IFACE_STRING_INPUT,
                        style,
                        weak.clone(),
                        id,
                        required,
                        default_value.to_owned(),
                    ),
                })
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}

//=============================================================================
// Selection groups
//=============================================================================

/// The mutable state of a selection group node.
struct SelectionState {
    /// The options added during the build in progress, in order.  Each keeps its own
    /// selected state.
    option_list: Vec<Arc<SelectionOptionNode>>,
    /// The fragment of options in the main slot, for the build in progress.
    options: Option<Arc<dyn MappedFragment>>,
    /// In a group that allows only one selection, the option the user just selected,
    /// if any: the others are turned off as they are added in the build in progress.
    /// Cleared when the build is complete.
    prev_exclusive: Option<Arc<SelectionOptionNode>>,
}

/// The node of a selection group element.  Its options are
/// [`selectionOption`](IFACE_SELECTION_OPTION) elements in its main slot, keyed by
/// value; what is selected is the state of those options.
#[delegate_trait(ElementNodeImplDelegate)]
struct SelectionGroupNode {
    base: ElementNodeBase,
    /// The group's ID: the prefix of its options' IDs.
    id: String,
    state: Mutex<SelectionState>,
}

impl ElementNodeImpl for SelectionGroupNode {
    fn base(&self) -> &ElementNodeBase {
        &self.base
    }
    /// Complete the element, then forget the option the user selected: it is only
    /// needed while the options are added.
    fn complete_impl(&self, cx: &mut dyn CompletionContext) -> bool {
        let ret = self.base().complete(cx);
        self.state.lock().prev_exclusive.take();
        ret
    }

    /// Archive the element, and let go of the option the user selected.
    fn archive_impl(&self) {
        self.base().archive();
        self.state.lock().prev_exclusive.take();
    }
}

impl SelectionGroupNode {
    /// Start a build: the options are placed in a fresh mapped fragment, so that those
    /// not added again are archived.
    ///
    /// Unless the group allows `multi`ple selections, find the option the user just
    /// selected, if any: the others are turned off as they are added again.  The
    /// options from the last build haven't been reset yet, so input they received since
    /// then is still marked on them.  Selections the application made are left alone.
    fn start_build(&self, multi: bool) {
        let mut st = self.state.lock();
        if !multi {
            // Mutual exclusion applies to what the user selects: an option that is on,
            // and was turned on since the last build.
            st.prev_exclusive = st
                .option_list
                .iter()
                .find(|option| {
                    option.input.state.lock().value
                        && option.input.base.has_event_incoming(INPUT_VALUE)
                })
                .cloned();
        }
        st.options = Some(self.base.slot(SLOT_MAIN).mapped());
        st.option_list.clear();
    }
}

impl SelectionControl for SelectionGroupNode {
    fn label(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_LABEL)
    }
    fn icon(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_ICON)
    }
    fn description(&self) -> &dyn ChildPosition {
        self.base.slot(SLOT_DESCRIPTION)
    }

    /// Add the option as the next element in the main slot, reusing the one with the
    /// same value from the previous build.  A new option is selected if `is_default`;
    /// an option's ID is the group's ID and the value, separated by a slash.
    fn add_option(&self, value: &str, is_default: bool) -> Arc<dyn InputControl<bool>> {
        let (options, prev_exclusive) = {
            let mut st = self.state.lock();
            (
                st.options
                    .get_or_insert_with(|| self.base.slot(SLOT_MAIN).mapped())
                    .clone(),
                st.prev_exclusive.clone(),
            )
        };
        let style = self.base.style();
        let option_id = format!("{}/{}", self.id, value);
        let node = options.next(value).reuse_or_set(
            |old: &SelectionOptionNode| {
                if !old.input.try_reset(style, &option_id, false, |_| {}) {
                    return false;
                }
                // Reusing the old node.  If a different mutually exclusive selection was
                // made in the previous iteration and the old node is selected, then deselect it
                if let Some(pex) = prev_exclusive
                    && pex.option_value != old.option_value
                    && old.input.state.lock().value
                {
                    old.set_value(false);
                }
                true
            },
            |ctx| {
                Arc::new_cyclic(|weak: &Weak<SelectionOptionNode>| SelectionOptionNode {
                    input: InputBase::new(
                        ctx.clone(),
                        IFACE_SELECTION_OPTION,
                        style,
                        weak.clone(),
                        &option_id,
                        false,
                        is_default,
                    ),
                    option_value: value.to_owned(),
                })
            },
        );
        self.state.lock().option_list.push(node.clone());
        node
    }

    /// The options added during this build are visited in order; the group is locked
    /// while `f` runs.
    fn for_selections(&self, f: &mut dyn FnMut(&str) -> bool) -> bool {
        self.state
            .lock()
            .option_list
            .iter()
            .filter(|option| option.value())
            .any(|option| f(&option.option_value))
    }
}

/// The node of a selection option element: a Boolean input whose value is whether the
/// option is selected, reported to its group.
#[delegate_trait(ElementNodeImplDelegate)]
struct SelectionOptionNode {
    input: InputBase<bool>,
    /// The option's value in the group.
    option_value: String,
}

impl ElementNodeImpl for SelectionOptionNode {
    fn base(&self) -> &ElementNodeBase {
        &self.input.base
    }

    fn handle_input_value(&self, name: &str, value: &PropValue<'_>) {
        if name == INPUT_VALUE
            && let Some(selected) = value.as_bool()
        {
            self.input.input_value(selected);
        }
        self.base().input_received(name);
    }
}

impl InputControl<bool> for SelectionOptionNode {
    shared_input_control!();

    #[inline]
    fn value(&self) -> bool {
        self.input.value()
    }

    #[inline]
    fn with_value(&self, f: &mut dyn FnMut(&bool)) {
        self.input.with_value(f);
    }

    #[inline]
    fn set_value(&self, value: bool) {
        self.input.set_value(value);
    }

    /// An option is set when it is selected.
    #[inline]
    fn is_set(&self) -> bool {
        self.input.value()
    }
}

/// The standard [`SelectionComponent`]: a [`selectionGroup`](IFACE_SELECTION_GROUP)
/// element with `label`, `icon`, and `description` slots, and its options in the main
/// slot.  The group's `id` isn't sent to the presenter: it identifies the group's
/// node, and prefixes its options' IDs.  Each option is a [`selectionOption`](IFACE_SELECTION_OPTION)
/// element in the group's style, with the props, slots, and `valueChange` event of a
/// Boolean input; its `id` is the group's ID and the option value, separated by a
/// slash.
///
/// What is selected is the state of the options added during the build.  An option
/// left out of a build is archived, and comes back in its default state if it is
/// added again later.
pub struct ElementSelectionComponent;

impl SelectionComponent for ElementSelectionComponent {
    fn at(
        &self,
        site: &dyn ChildPosition,
        style: &'static str,
        id: &str,
        multi: bool,
    ) -> Arc<dyn SelectionControl> {
        let Some(node) = site.check(
            |old: &SelectionGroupNode| {
                if old.base.style() == style && old.id == id {
                    old.base.reset();
                    old.start_build(multi);
                    true
                } else {
                    false
                }
            },
            |ctx| {
                let node = Arc::new_cyclic(|weak: &Weak<SelectionGroupNode>| SelectionGroupNode {
                    base: ElementNodeBase::new(
                        ctx.clone(),
                        IFACE_SELECTION_GROUP,
                        style,
                        weak.clone(),
                    ),
                    id: id.to_owned(),
                    state: Mutex::new(SelectionState {
                        options: None,
                        option_list: Vec::new(),
                        prev_exclusive: None,
                    }),
                });
                node.start_build(multi);
                node
            },
        ) else {
            return InertControl::arc();
        };
        node
    }
}

//=============================================================================
// The standard element-based design system
//=============================================================================

/// The element-based implementation of the standard design system
/// ([`StandardDS`](crate::standard_controls::StandardDS)): every standard component is
/// its element-based implementation (for example [`ElementButtonComponent`]).
#[derive(Clone)]
#[delegate_trait(StandardDSProviderDelegate)]
pub struct StandardElementDS {
    components: StandardDSComponents,
}

impl StandardDSProvider for StandardElementDS {
    fn standard_components(&self) -> &StandardDSComponents {
        &self.components
    }
}

impl StandardElementDS {
    /// Create the standard element-based design system.
    pub fn new() -> Self {
        Self {
            components: StandardDSComponents {
                icon_impl: Arc::new(ElementIconComponent),
                display_impl: Arc::new(ElementDisplayComponent),
                string_formatter_impl: Arc::new(ElementStringFormatterComponent),
                number_formatter_impl: Arc::new(ElementNumberFormatterComponent),
                window_impl: Arc::new(ElementWindowComponent),
                container_impl: Arc::new(ElementContainerComponent),
                image_impl: Arc::new(ElementImageComponent),
                list_impl: Arc::new(ElementListComponent),
                page_impl: Arc::new(ElementPageComponent),
                expander_impl: Arc::new(ElementExpanderComponent),
                button_impl: Arc::new(ElementButtonComponent),
                boolean_impl: Arc::new(ElementBooleanComponent),
                number_impl: Arc::new(ElementNumberComponent),
                string_impl: Arc::new(ElementStringComponent),
                selection_impl: Arc::new(ElementSelectionComponent),
            },
        }
    }

    /// The components, for building an extended design system on top of this one.
    pub fn components(&self) -> &StandardDSComponents {
        &self.components
    }
}

impl Default for StandardElementDS {
    fn default() -> Self {
        Self::new()
    }
}
