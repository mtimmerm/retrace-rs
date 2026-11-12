//! Element widgets: the presenter's representation of the elements that an application
//! creates through the element protocol.
//!
//! The element protocol implies a retained-mode UI, while ratatui is immediate mode.
//! This crate fills the gap by keeping a tree of [`ElementWidget`]s that mirrors the
//! application's elements: every protocol update is stored in the widget it targets,
//! and every frame is drawn from the stored state.
//!
//! # Layout
//!
//! Every widget reports a [`SizeConstraint`] for each dimension (a minimum, a maximum,
//! and a growth factor), which its parent uses to decide how much of the space it
//! shares with its siblings to allocate to it.  Because an element's height often
//! depends on its width (text wraps, for example), layout is done in two passes:
//! [`layout_width`](ElementWidget::layout_width) is called first, with the
//! [`TerminalMetrics`] for widgets whose width depends on the terminal, and then, once
//! widths have been determined, [`layout_height`](ElementWidget::layout_height) is
//! called with the width the element will be rendered at.  A container runs its
//! children's passes within its own, and remembers what it needs to lay them out, so
//! that rendering needs nothing more; an element is not rendered while its constraints
//! are invalid.  The metrics are also broadcast down the tree whenever they change,
//! through [`handle_resize`](ElementWidget::handle_resize).
//!
//! Whenever an element is changed in a way that could affect its layout, its
//! constraints are *invalidated*: each update method returns `true` when it invalidates
//! constraints that were determined, the host (which knows the tree) then tells the
//! parent through [`child_layout_changed`](ElementWidget::child_layout_changed), and if
//! that invalidates the parent's constraints the change propagates to its parent in
//! turn.  Once invalidated, an element can expect both passes to be run again before it
//! is rendered.  Widgets with non-trivial constraint calculations keep their
//! constraints and recalculate them only once they are invalidated;
//! [`ElementWidgetBase::layout_width`] and [`ElementWidgetBase::layout_height`] do that for widgets
//! built on the base.
//!
//! # Input
//!
//! Terminal events are introduced only at the root element: the host hands each key
//! press, mouse event, and focus change to the root widget, and container widgets pass
//! them on to their children (the [`container`](crate::container) module has the
//! routing that containers share).  A container sends a mouse event to each child under
//! the pointer in order until one consumes it, remembers which of its children contains
//! the keyboard focus, sends key presses to that child only, and sends focus changes
//! ([`FocusEvent`]) to the focused child first and then to the following children in
//! tab order (or in the direction of the change) until one consumes it.  A directional
//! change carries the *focus center* of the focused element, which the host asks the
//! root for ([`get_focus_center`](ElementWidget::get_focus_center)) and which containers
//! use to pick the best-aligned child when the focus enters them from the side.  After
//! each frame the host asks the root where the terminal cursor belongs
//! ([`get_focus_cursor`](ElementWidget::get_focus_cursor)), which containers also pass
//! down the focus path, and shows it there or hides it.  An
//! input control's widget takes the focus when a focus change or a mouse press reaches
//! it, and reports focus, blur, clicks, and values to the application through the
//! [`WidgetEvent`] it is handling; display-only widgets ignore input.
//! An element doesn't remember where it was rendered or whether it has the focus for
//! its parent's benefit: a container remembers the area it rendered each child into and
//! which child has the focus (the host does the same for the root).  Every event is sent
//! with its [`focus`](WidgetEvent::focus) flag saying whether the element it is sent to
//! has the focus, and the element takes or gives up the focus by changing the flag: a
//! focusable leaf clears it on a blur and toggles it on any other focus change, and a
//! container whose child gives the focus up tries its other children, in the
//! appropriate order, until one takes it.  When a focus change other than a blur leaves
//! the root without the focus, the host sends it once more, so that the root starts
//! again from the beginning of its focus order.
//!
//! The parent makes every call, so a child's input handler reports a layout change
//! directly to it through its return value; nothing goes through the host.
//!
//! # Delegation
//!
//! `ElementWidget` is implemented for a widget type through the `delegate_trait`
//! technique: the type implements [`ElementWidgetImpl`], whose methods are those of
//! `ElementWidget` with defaults built on [`ElementWidgetBase`], and declares
//! `#[delegate_trait(ElementWidgetImplDelegate)]`, which makes it a
//! [`DelegateProvider`] with the `dyn ElementWidgetImplDelegate` provider trait as its
//! target.  `ElementWidget` is implemented for that target, and the blanket
//! implementation of `ElementWidget` for every `DelegateProvider` whose target is an
//! `ElementWidget` does the rest.  Other kinds of elements can add their own
//! implementation traits, each declaring its own provider trait with
//! `#[delegate_trait(..)]` and implementing `ElementWidget` for it.

use std::error::Error;
use std::fmt;
use std::sync::Arc;

use delegate_trait::{DelegateProvider, delegate_trait};
use parking_lot::Mutex;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Position, Rect};
use retrace::flex::ErrorReporter;
use retrace::prop_value::PropValue;
use retrace::protocol::ElementId;

pub use crate::constraints::{Insets, Justify, SizeConstraint};
use crate::constraints::{parse_cells, parse_insets, parse_justify, parse_size_constraint};

/// The property in which an application can specify an element's width constraint, as
/// parsed by [`parse_size_constraint`].
pub const PROP_WIDTH: &str = "width";
/// The property in which an application can specify an element's height constraint, as
/// parsed by [`parse_size_constraint`].
pub const PROP_HEIGHT: &str = "height";
/// The property in which an application can specify the space kept clear around an
/// element, outside it, as parsed by [`parse_insets`].
pub const PROP_MARGINS: &str = "margins";
/// The property in which an application can specify the space kept clear around an
/// element's content, inside its border, as parsed by [`parse_insets`].
pub const PROP_PADDING: &str = "padding";
/// The property in which an application can specify the space a container puts between
/// its children, as a number of cells parsed by [`parse_cells`].
pub const PROP_GAP: &str = "gap";
/// The property in which an application can specify how a container places its
/// children along its layout direction, as parsed by [`parse_justify`].
pub const PROP_JUSTIFY: &str = "justify";
/// The property in which an application can specify how a container places its
/// children across its layout direction, as parsed by [`parse_justify`].
pub const PROP_ALIGN: &str = "align";

//=============================================================================
// Slot content and events
//=============================================================================

/// What a widget may need to know about the terminal to calculate its constraints:
/// its size, for now.  Every element is given the current metrics whenever its
/// constraints are asked for, and told through
/// [`handle_resize`](ElementWidget::handle_resize) whenever they change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct TerminalMetrics {
    /// The width of the terminal, in columns.
    pub width: u16,
    /// The height of the terminal, in rows.
    pub height: u16,
}

impl TerminalMetrics {
    /// Metrics for a terminal of the given size.
    pub fn new(width: u16, height: u16) -> Self {
        Self { width, height }
    }
    /// Metrics for a terminal that reports the given size, or the
    /// [default](Self::default) metrics if the size is degenerate (less than two cells
    /// in either direction), as it is when there is no real terminal, in a debugger's
    /// console for example.
    pub fn clamped(width: u16, height: u16) -> Self {
        if width < 2 || height < 2 {
            Self::default()
        } else {
            Self { width, height }
        }
    }
}

/// The metrics assumed when the terminal doesn't report a usable size: 80 by 25.
impl Default for TerminalMetrics {
    fn default() -> Self {
        Self {
            width: 80,
            height: 25,
        }
    }
}

/// One item of the content of a slot: a child element or a run of text.
#[derive(Clone)]
pub enum SlotItem {
    /// A child element.
    Element(Arc<dyn ElementWidget>),
    /// A run of text.
    Text(Arc<str>),
}

/// An item of input generated by a widget in response to the user, to be delivered to
/// the application through the element protocol.
#[derive(Clone, Debug, PartialEq)]
pub enum WidgetInput {
    /// An event notification; the name is one of the `INPUT_*` constants or a custom
    /// name.  Names are never constructed dynamically, so they are static.
    Event(&'static str),
    /// A changed value; the name is normally
    /// [`INPUT_VALUE`](retrace::protocol::INPUT_VALUE).
    Value(&'static str, PropValue<'static>),
}

/// The kinds of change of keyboard focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusEventKind {
    /// The focus is leaving the element (and everything inside it).
    Blur,
    /// Move the focus to the next element in tab order (Tab).
    Forward,
    /// Move the focus to the previous element in tab order (Shift+Tab).
    Back,
    /// Move the focus to the element above.
    Up,
    /// Move the focus to the element below.
    Down,
    /// Move the focus to the element to the left.
    Left,
    /// Move the focus to the element to the right.
    Right,
}

/// A change of keyboard focus, routed through the element tree like a terminal event.
///
/// A directional move carries the *focus center* of the element that has the focus
/// (see [`ElementWidget::get_focus_center`]), so that the element it moves into can be
/// chosen by alignment: when the focus moves down into a horizontal container, for
/// example, the container tries its children in order of their horizontal distance from
/// the center.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FocusEvent {
    /// What change is being made.
    pub kind: FocusEventKind,
    /// The focus center at the time of the change.
    pub center: Position,
}

impl FocusEvent {
    /// A focus change of the given kind, from the given focus center.
    pub fn new(kind: FocusEventKind, center: Position) -> Self {
        Self { kind, center }
    }
}

/// An event being handled by the element tree: the event itself, whether a handler
/// has consumed it, and the input the handlers generated for the application.
///
/// `E` is [`KeyEvent`], [`MouseEvent`], [`FocusEvent`], or [`TerminalMetrics`] (for a
/// resize).
#[derive(Clone, Debug, PartialEq)]
pub struct WidgetEvent<E> {
    /// The event.
    pub event: E,
    /// Set once a handler has dealt with the event; containers then stop routing it,
    /// and the host doesn't handle it itself (for example, a consumed Tab doesn't move
    /// the focus).
    pub consumed: bool,
    /// Whether the element the event is being sent to has the keyboard focus.  The
    /// sender sets it before every call; the element takes or gives up the focus by
    /// changing it, and the sender reads it afterwards.
    pub focus: bool,
    /// The input to deliver to the application in response, with the ID of the element
    /// each item comes from.
    pub inputs: Vec<(ElementId, WidgetInput)>,
}

impl<E> WidgetEvent<E> {
    /// Wrap an event that is not yet consumed and has generated no input.
    pub fn new(event: E) -> Self {
        Self {
            event,
            consumed: false,
            focus: false,
            inputs: Vec::new(),
        }
    }

    /// Mark the event consumed.
    pub fn consume(&mut self) {
        self.consumed = true;
    }

    /// Generate `input` from element `target` for the application, and consume the
    /// event if `consume` is set.
    pub fn send(&mut self, target: ElementId, input: WidgetInput, consume: bool) {
        self.inputs.push((target, input));
        if consume {
            self.consumed = true;
        }
    }
}

//=============================================================================
// The ElementWidget trait
//=============================================================================

/// A presenter-side element.
///
/// The host keeps every element of a panel as an `Arc<dyn ElementWidget>`, indexed by
/// ID and arranged in a tree through the elements' slots.  The methods are grouped into
/// the protocol updates the host applies, the layout and rendering it drives every
/// frame, and the input that is routed down the tree.  All methods take `&self`: a
/// widget's state has interior mutability, and the whole UI is processed on one thread.
///
/// Every method that can change the element's layout returns `true` when it invalidates
/// the element's layout constraints (see the [module docs](self)).  For a protocol
/// update the host then calls [`child_layout_changed`](Self::child_layout_changed) on
/// the parent; for input, the parent made the call and sees the result itself.
///
/// Implement this trait through [`ElementWidgetImpl`] (or another implementation trait) rather
/// than directly.
pub trait ElementWidget: Send + Sync {
    /// The element's ID.
    fn id(&self) -> ElementId;

    /// The current value of an input control, if the element is one and has a value:
    /// what it would report to the application as its value.  A container that works
    /// with its children's values (a selection group with its options, say) reads them
    /// through this.
    fn get_value(&self) -> Option<PropValue<'static>>;

    // ---- Protocol updates ------------------------------------------------------

    /// Set a property.  See
    /// [`ElementPanelUpdateSink::set_element_prop`](retrace::protocol::ElementPanelUpdateSink::set_element_prop).
    /// Returns `true` if this invalidated the element's layout constraints.
    fn set_prop(&self, name: &str, value: &PropValue<'_>) -> bool;

    /// Set the complete set of events the element listens for.  See
    /// [`ElementPanelUpdateSink::set_element_listeners`](retrace::protocol::ElementPanelUpdateSink::set_element_listeners).
    /// Returns `true` if this invalidated the element's layout constraints.
    fn set_listeners(&self, events: &[&str]) -> bool;

    /// Replace the content of a slot.  The host has already resolved the content to
    /// widgets and text.  Returns `true` if this invalidated the element's layout
    /// constraints.
    fn set_slot(&self, name: &str, items: Vec<SlotItem>) -> bool;

    /// Called when a protocol update to a child element invalidated the child's layout
    /// constraints.  Returns `true` if this invalidated the element's own, in which case
    /// the host tells its parent.
    fn child_layout_changed(&self) -> bool;

    // ---- Layout and rendering --------------------------------------------------

    /// The element's width constraint, determined if it was invalidated: the first
    /// layout pass.  `metrics` describes the terminal, for elements whose width depends
    /// on it.  A container runs its children's width passes within its own.
    fn layout_width(&self, metrics: &TerminalMetrics) -> SizeConstraint;

    /// The element's height constraint when it is rendered `width` columns wide,
    /// determined if it was invalidated or determined for another width: the second
    /// layout pass, run once widths are known.  A container runs its children's height
    /// passes within its own, at the widths it will render them at, and remembers
    /// whatever it needs from them to lay the children out when rendering.
    fn layout_height(&self, width: u16) -> SizeConstraint;

    /// Draw the element into `area` of `buf`.  An element is not rendered while its
    /// constraints are invalid (the host runs both layout passes on the root, and so on
    /// the whole tree, before each frame), and may ignore a render call in that state.
    fn render(&self, area: Rect, buf: &mut Buffer);

    // ---- Input -----------------------------------------------------------------

    /// The point to treat as the center of the keyboard focus, assuming the element has
    /// the focus and is rendered into `area`.  A directional focus move starts from
    /// this point and prefers the element best aligned with it.  A container that has
    /// a focused child delegates to that child.
    fn get_focus_center(&self, area: Rect) -> Position;

    /// Where the terminal cursor belongs, assuming the element has the focus and is
    /// rendered into `area`: `Some` for an element that edits text at the cursor, and
    /// `None` to hide the cursor.  The host asks the root after every frame; a container
    /// that has a focused child delegates to that child.
    fn get_focus_cursor(&self, area: Rect) -> Option<Position>;

    /// Handle a key press, which reaches the element because it contains the focus.
    /// Returns `true` if this invalidated the element's layout constraints.
    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool;

    /// Handle a mouse event within the element's last rendered area.  Returns `true` if
    /// this invalidated the element's layout constraints.
    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool;

    /// Handle a change of focus, taking or giving up the focus through the event's
    /// [`focus`](WidgetEvent::focus) flag: a focusable leaf clears it on a blur and
    /// toggles it on any other change, and a container passes the change on to its
    /// children until one of them has the focus.  Returns `true` if this invalidated
    /// the element's layout constraints.
    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool;

    /// Handle a change of the terminal's metrics.  This is a broadcast: it is sent to
    /// the root whenever the terminal size changes (and to each element when it is
    /// created), containers pass it on to all of their children, and its `consumed`
    /// flag is ignored.  Returns `true` if this invalidated the element's layout
    /// constraints.
    fn handle_resize(&self, event: &mut WidgetEvent<TerminalMetrics>) -> bool;
}

/// Creates the widget for an element.  The host keeps one of these for each supported
/// `iface`/`style` combination.  Any
/// `Fn(ElementId, &str, &str, Arc<dyn ErrorReporter>) -> Arc<dyn ElementWidget>` closure
/// is a factory.
pub trait ElementWidgetFactory: Send + Sync {
    /// Create the widget for the element `id`, with the given interface and style.  The
    /// widget reports errors (such as invalid property values) to `error_reporter`.
    fn create(
        &self,
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
    ) -> Arc<dyn ElementWidget>;
}

impl<F> ElementWidgetFactory for F
where
    F: Fn(ElementId, &str, &str, Arc<dyn ErrorReporter>) -> Arc<dyn ElementWidget> + Send + Sync,
{
    fn create(
        &self,
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
    ) -> Arc<dyn ElementWidget> {
        self(id, iface, style, error_reporter)
    }
}

//=============================================================================
// Delegation
//=============================================================================

/// Every [`DelegateProvider`] whose delegate target is an `ElementWidget` is one itself.
impl<T> ElementWidget for T
where
    T: DelegateProvider + Send + Sync,
    T::Target: ElementWidget,
{
    fn id(&self) -> ElementId {
        self.delegate_ref().id()
    }
    fn get_value(&self) -> Option<PropValue<'static>> {
        self.delegate_ref().get_value()
    }
    fn set_prop(&self, name: &str, value: &PropValue<'_>) -> bool {
        self.delegate_ref().set_prop(name, value)
    }
    fn set_listeners(&self, events: &[&str]) -> bool {
        self.delegate_ref().set_listeners(events)
    }
    fn set_slot(&self, name: &str, items: Vec<SlotItem>) -> bool {
        self.delegate_ref().set_slot(name, items)
    }
    fn child_layout_changed(&self) -> bool {
        self.delegate_ref().child_layout_changed()
    }
    fn layout_width(&self, metrics: &TerminalMetrics) -> SizeConstraint {
        self.delegate_ref().layout_width(metrics)
    }
    fn layout_height(&self, width: u16) -> SizeConstraint {
        self.delegate_ref().layout_height(width)
    }
    fn render(&self, area: Rect, buf: &mut Buffer) {
        self.delegate_ref().render(area, buf)
    }
    fn get_focus_center(&self, area: Rect) -> Position {
        self.delegate_ref().get_focus_center(area)
    }
    fn get_focus_cursor(&self, area: Rect) -> Option<Position> {
        self.delegate_ref().get_focus_cursor(area)
    }
    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        self.delegate_ref().handle_key(event)
    }
    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        self.delegate_ref().handle_mouse(event)
    }
    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        self.delegate_ref().handle_focus(event)
    }
    fn handle_resize(&self, event: &mut WidgetEvent<TerminalMetrics>) -> bool {
        self.delegate_ref().handle_resize(event)
    }
}

//=============================================================================
// The widget base and the ElementWidgetImpl delegate kind
//=============================================================================

/// A named slot and its content.
struct Slot {
    name: String,
    items: Vec<SlotItem>,
}

/// The lock-protected state of a [`ElementWidgetBase`].
struct BaseState {
    props: Vec<(String, PropValue<'static>)>,
    listeners: Vec<String>,
    slots: Vec<Slot>,
    /// The width constraint, once determined.
    width: Option<SizeConstraint>,
    /// The height constraint, once determined, with the width it was determined for.
    height: Option<(u16, SizeConstraint)>,
}

/// The state that every element has: its identity, props, listeners, slots, and layout
/// bookkeeping.  A widget type built on [`ElementWidgetImpl`] owns one of these and
/// returns it from [`ElementWidgetImpl::base`].
///
/// The methods named like those of [`ElementWidget`] (`set_prop`, `set_slot`,
/// `set_listeners`, `layout_width`, `layout_height`) are the bookkeeping behind the
/// corresponding `ElementWidgetImpl` methods; a widget that overrides one calls the
/// base's version for the bookkeeping, like a subclass calling `super`.
pub struct ElementWidgetBase {
    id: ElementId,
    iface: String,
    style: String,
    error_reporter: Arc<dyn ErrorReporter>,
    state: Mutex<BaseState>,
}

impl ElementWidgetBase {
    /// Create the base for the element `id`, with the given interface and style,
    /// reporting errors to `error_reporter`.  It starts with no props, listeners, or
    /// slots, and its constraints undetermined.
    pub fn new(
        id: ElementId,
        iface: &str,
        style: &str,
        error_reporter: Arc<dyn ErrorReporter>,
    ) -> Self {
        Self {
            id,
            iface: iface.to_owned(),
            style: style.to_owned(),
            error_reporter,
            state: Mutex::new(BaseState {
                props: Vec::new(),
                listeners: Vec::new(),
                slots: Vec::new(),
                width: None,
                height: None,
            }),
        }
    }

    /// The element's ID.
    pub fn id(&self) -> ElementId {
        self.id
    }

    /// The element's interface name.
    pub fn iface(&self) -> &str {
        &self.iface
    }

    /// The element's style.
    pub fn style(&self) -> &str {
        &self.style
    }

    /// The reporter for the element's errors.
    pub fn error_reporter(&self) -> &Arc<dyn ErrorReporter> {
        &self.error_reporter
    }

    // ---- Props, listeners, and slots -------------------------------------------

    /// The value of the named property, or [`PropValue::Null`] if it was never set.
    pub fn prop(&self, name: &str) -> PropValue<'static> {
        self.state
            .lock()
            .props
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    }

    /// Whether the element listens for the named event.
    pub fn listens_for(&self, event: &str) -> bool {
        self.state.lock().listeners.iter().any(|l| l == event)
    }

    /// Whether the element listens for any event at all.
    pub fn has_listeners(&self) -> bool {
        !self.state.lock().listeners.is_empty()
    }

    /// The content of the named slot (empty if the slot was never filled).
    pub fn slot_items(&self, name: &str) -> Vec<SlotItem> {
        self.state
            .lock()
            .slots
            .iter()
            .find(|s| s.name == name)
            .map(|s| s.items.clone())
            .unwrap_or_default()
    }

    /// The content of all slots, in the order the slots were first filled.
    pub fn all_slot_items(&self) -> Vec<SlotItem> {
        self.state
            .lock()
            .slots
            .iter()
            .flat_map(|s| s.items.iter().cloned())
            .collect()
    }

    /// Store a property, whatever its value, leaving the layout constraints as they are.
    /// Returns `true` if this changed the property's value.
    pub fn store_prop(&self, name: &str, value: &PropValue<'_>) -> bool {
        let mut state = self.state.lock();
        match state.props.iter_mut().find(|(n, _)| n == name) {
            Some((_, v)) => {
                if v == value {
                    false
                } else {
                    v.set_value(value);
                    true
                }
            }
            None => {
                state.props.push((name.to_owned(), value.clone_static()));
                true
            }
        }
    }

    /// Store the set of listened-for events.
    pub fn store_listeners(&self, events: &[&str]) {
        self.state.lock().listeners = events.iter().map(|e| (*e).to_owned()).collect();
    }

    /// Store the content of a slot, leaving the layout constraints as they are.
    pub fn store_slot(&self, name: &str, items: Vec<SlotItem>) {
        let mut state = self.state.lock();
        match state.slots.iter_mut().find(|s| s.name == name) {
            Some(slot) => slot.items = items,
            None => state.slots.push(Slot {
                name: name.to_owned(),
                items,
            }),
        }
    }

    /// The default [`ElementWidgetImpl::set_prop`]: store the property and, if that
    /// changed its value, invalidate the layout constraints, since most properties can
    /// affect layout.  The
    /// [`width`](PROP_WIDTH), [`height`](PROP_HEIGHT), [`margins`](PROP_MARGINS),
    /// [`padding`](PROP_PADDING), [`gap`](PROP_GAP), [`justify`](PROP_JUSTIFY), and
    /// [`align`](PROP_ALIGN) properties are checked first: an invalid value is reported
    /// to the error reporter and clears the property instead of being stored.
    pub fn set_prop(&self, name: &str, value: &PropValue<'_>) -> bool {
        // Null clears any of them.
        let valid = value.is_null()
            || match name {
                PROP_WIDTH | PROP_HEIGHT => parse_size_constraint(value).is_ok(),
                PROP_MARGINS | PROP_PADDING => parse_insets(value).is_ok(),
                PROP_GAP => parse_cells(value).is_ok(),
                PROP_JUSTIFY | PROP_ALIGN => parse_justify(value).is_ok(),
                _ => true,
            };
        let changed = if !valid {
            self.error_reporter.report(
                "Setting an element property",
                &InvalidPropValue {
                    property: name.to_owned(),
                    value: value.clone_static(),
                },
            );
            self.clear_prop(name)
        } else {
            self.store_prop(name, value)
        };
        changed && self.invalidate_constraints()
    }

    /// Remove a property, as if it had never been set.  Returns `true` if it was set.
    pub fn clear_prop(&self, name: &str) -> bool {
        let mut state = self.state.lock();
        let len = state.props.len();
        state.props.retain(|(n, _)| n != name);
        state.props.len() < len
    }

    /// The default [`ElementWidgetImpl::set_listeners`]: store the listeners.  They
    /// don't affect layout, so the constraints stay as they are.
    pub fn set_listeners(&self, events: &[&str]) -> bool {
        self.store_listeners(events);
        false
    }

    /// The default [`ElementWidgetImpl::set_slot`]: store the content and invalidate
    /// the layout constraints.
    pub fn set_slot(&self, name: &str, items: Vec<SlotItem>) -> bool {
        self.store_slot(name, items);
        self.invalidate_constraints()
    }

    // ---- Layout ----------------------------------------------------------------

    /// The width constraint specified in the element's [`width`](PROP_WIDTH) property,
    /// if it is set and valid.  A widget can use it instead of calculating its width.
    pub fn get_width_prop(&self) -> Option<SizeConstraint> {
        self.size_prop(PROP_WIDTH)
    }

    /// The height constraint specified in the element's [`height`](PROP_HEIGHT)
    /// property, if it is set and valid.  A widget can use it instead of calculating
    /// its height.
    pub fn get_height_prop(&self) -> Option<SizeConstraint> {
        self.size_prop(PROP_HEIGHT)
    }

    fn size_prop(&self, name: &str) -> Option<SizeConstraint> {
        parse_size_constraint(&self.prop(name)).ok()
    }

    /// The margins specified in the element's [`margins`](PROP_MARGINS) property, if it
    /// is set and valid.
    pub fn get_margins_prop(&self) -> Option<Insets> {
        parse_insets(&self.prop(PROP_MARGINS)).ok().flatten()
    }

    /// The element's margins: those specified in its `margins` property, or none.  A
    /// widget adds them to its constraints, specified or calculated, and keeps them
    /// clear outside itself when rendering.
    pub fn margins(&self) -> Insets {
        self.get_margins_prop().unwrap_or_default()
    }

    /// The padding specified in the element's [`padding`](PROP_PADDING) property, if it
    /// is set and valid.
    pub fn get_padding_prop(&self) -> Option<Insets> {
        parse_insets(&self.prop(PROP_PADDING)).ok().flatten()
    }

    /// The element's padding: that specified in its `padding` property, or none.  A
    /// widget adds it to the constraints it calculates from its content (a specified
    /// `width` or `height` includes it), and keeps it clear inside its border when
    /// rendering.
    pub fn padding(&self) -> Insets {
        self.get_padding_prop().unwrap_or_default()
    }

    /// The gap specified in the element's [`gap`](PROP_GAP) property, if it is set and
    /// valid: the number of cells a container puts between its children.
    pub fn get_gap_prop(&self) -> Option<u16> {
        parse_cells(&self.prop(PROP_GAP)).ok().flatten()
    }

    /// The justification specified in the element's [`justify`](PROP_JUSTIFY) property,
    /// if it is set and valid: how a container places its children along its direction.
    pub fn get_justify_prop(&self) -> Option<Justify> {
        parse_justify(&self.prop(PROP_JUSTIFY)).ok()
    }

    /// The alignment specified in the element's [`align`](PROP_ALIGN) property, if it
    /// is set and valid: how a container places its children across its direction.
    pub fn get_align_prop(&self) -> Option<Justify> {
        parse_justify(&self.prop(PROP_ALIGN)).ok()
    }
}

/// The error reported when a property with a defined format (`width`, `height`,
/// `margins`, `padding`, `gap`, `justify`, or `align`) is set to something that doesn't
/// follow it.
#[derive(Debug)]
pub struct InvalidPropValue {
    /// The property.
    pub property: String,
    /// The value it was set to.
    pub value: PropValue<'static>,
}

impl fmt::Display for InvalidPropValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} is not a valid value for the {} property",
            self.value, self.property
        )
    }
}

impl Error for InvalidPropValue {}

impl ElementWidgetBase {
    /// Whether either of the element's layout constraints is undetermined, and so needs
    /// to be calculated.
    pub fn needs_constraints(&self) -> bool {
        let state = self.state.lock();
        state.width.is_none() || state.height.is_none()
    }

    /// Invalidate the element's layout constraints: both will be calculated again.
    /// Returns `true` if either was determined, which is what the `ElementWidget`
    /// methods report.
    pub fn invalidate_constraints(&self) -> bool {
        let mut state = self.state.lock();
        state.width.take().is_some() | state.height.take().is_some()
    }

    /// The element's width constraint, calculated with `calculate` if it is
    /// undetermined, and kept until it is invalidated.  An [`ElementWidgetImpl`] whose
    /// width is non-trivial to calculate implements `layout_width` with this.
    pub fn layout_width(&self, calculate: impl FnOnce() -> SizeConstraint) -> SizeConstraint {
        if let Some(width) = self.state.lock().width {
            return width;
        }
        let width = calculate();
        self.state.lock().width = Some(width);
        width
    }

    /// The element's height constraint at `width`, calculated with `calculate` if it is
    /// undetermined or was determined for another width, and kept until it is
    /// invalidated.  An [`ElementWidgetImpl`] whose height is non-trivial to calculate
    /// implements `layout_height` with this.
    pub fn layout_height(
        &self,
        width: u16,
        calculate: impl FnOnce() -> SizeConstraint,
    ) -> SizeConstraint {
        if let Some((for_width, height)) = self.state.lock().height
            && for_width == width
        {
            return height;
        }
        let height = calculate();
        self.state.lock().height = Some((width, height));
        height
    }
}

/// The implementation of an [`ElementWidget`] built on a [`ElementWidgetBase`].
///
/// A widget type declares `#[delegate_trait(ElementWidgetImplDelegate)]`, owns an
/// `ElementWidgetBase`,
/// and implements this trait; it is then an `ElementWidget`.  The methods are those of
/// `ElementWidget`, with defaults that do the bookkeeping through the base (see
/// [`ElementWidgetBase`]), plus `base`.  A widget overrides the methods whose behaviour it
/// changes, calling the base's version where it wants the default bookkeeping as well.
///
/// The default input methods do nothing, which is right for a display-only widget.  An
/// input control implements them: it keeps its own focus state, takes the focus when a
/// focus change or a mouse press reaches it (noting that in the event), gives it up on
/// a blur, and reports focus, blur, clicks, and values to the application when they
/// are listened for.  A container routes events to its children; see
/// [`Children`](crate::container::Children).
///
/// ```
/// use delegate_trait::delegate_trait;
/// use ratatui::buffer::Buffer;
/// use ratatui::layout::Rect;
/// use ratatui::widgets::{Paragraph, Widget};
/// use retrace_ratatui::widget::{
///     ElementWidgetBase, ElementWidgetImpl, ElementWidgetImplDelegate, SizeConstraint, TerminalMetrics,
/// };
///
/// /// Shows its `text` prop on one line.  A factory creates it with
/// /// `ElementWidgetBase::new(id, iface, style, error_reporter)`.
/// #[delegate_trait(ElementWidgetImplDelegate)]
/// struct Label {
///     base: ElementWidgetBase,
/// }
///
/// impl ElementWidgetImpl for Label {
///     fn base(&self) -> &ElementWidgetBase {
///         &self.base
///     }
///     fn layout_width(&self, _metrics: &TerminalMetrics) -> SizeConstraint {
///         self.base.layout_width(|| {
///             let width = self.base.prop("text").as_str().map_or(0, |s| s.chars().count());
///             SizeConstraint::fixed(width as u16)
///         })
///     }
///     fn layout_height(&self, _width: u16) -> SizeConstraint {
///         SizeConstraint::fixed(1)
///     }
///     fn render(&self, area: Rect, buf: &mut Buffer) {
///         let text = self.base.prop("text").as_str().unwrap_or("").to_owned();
///         Paragraph::new(text).render(area, buf);
///     }
/// }
/// ```
#[delegate_trait(ElementWidgetImplDelegate)]
pub trait ElementWidgetImpl: Send + Sync {
    /// The base that holds the element's state.
    fn base(&self) -> &ElementWidgetBase;

    /// See [`ElementWidget::id`].
    fn id(&self) -> ElementId {
        self.base().id()
    }

    /// See [`ElementWidget::get_value`].  The default is no value, which is right for
    /// everything but an input control.
    fn get_value(&self) -> Option<PropValue<'static>> {
        None
    }

    /// See [`ElementWidget::set_prop`].  The default is [`ElementWidgetBase::set_prop`].
    fn set_prop(&self, name: &str, value: &PropValue<'_>) -> bool {
        self.base().set_prop(name, value)
    }

    /// See [`ElementWidget::set_listeners`].  The default is
    /// [`ElementWidgetBase::set_listeners`].
    fn set_listeners(&self, events: &[&str]) -> bool {
        self.base().set_listeners(events)
    }

    /// See [`ElementWidget::set_slot`].  The default is [`ElementWidgetBase::set_slot`].
    fn set_slot(&self, name: &str, items: Vec<SlotItem>) -> bool {
        self.base().set_slot(name, items)
    }

    /// See [`ElementWidget::child_layout_changed`].  The default invalidates the
    /// element's constraints, since a container's size usually depends on its
    /// children's.
    fn child_layout_changed(&self) -> bool {
        self.base().invalidate_constraints()
    }

    /// See [`ElementWidget::layout_width`].  Calculate the constraint through
    /// [`ElementWidgetBase::layout_width`] to have it kept until it is invalidated.
    fn layout_width(&self, metrics: &TerminalMetrics) -> SizeConstraint;

    /// See [`ElementWidget::layout_height`].  Calculate the constraint through
    /// [`ElementWidgetBase::layout_height`] to have it kept until it is invalidated.
    fn layout_height(&self, width: u16) -> SizeConstraint;

    /// See [`ElementWidget::render`].
    fn render(&self, area: Rect, buf: &mut Buffer);

    /// See [`ElementWidget::get_focus_center`].  The default is the cursor position if
    /// [`get_focus_cursor`](Self::get_focus_cursor) gives one, and otherwise the center
    /// of the area, which is right for a leaf; a container delegates to its focused
    /// child.
    fn get_focus_center(&self, area: Rect) -> Position {
        self.get_focus_cursor(area)
            .unwrap_or_else(|| rect_center(area))
    }

    /// See [`ElementWidget::get_focus_cursor`].  The default hides the cursor, which is
    /// right for everything but a text editor; a container delegates to its focused
    /// child.
    fn get_focus_cursor(&self, area: Rect) -> Option<Position> {
        let _ = area;
        None
    }

    /// See [`ElementWidget::handle_key`].  The default ignores the key.
    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        let _ = event;
        false
    }

    /// See [`ElementWidget::handle_mouse`].  The default ignores the event.
    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        let _ = event;
        false
    }

    /// See [`ElementWidget::handle_focus`].  The default ignores the change and leaves
    /// the focus flag alone, so the focus passes the element by.
    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        let _ = event;
        false
    }

    /// See [`ElementWidget::handle_resize`].  The default ignores the change; a widget
    /// whose constraints depend on the terminal invalidates them, and a container passes
    /// the event on to its children.
    fn handle_resize(&self, event: &mut WidgetEvent<TerminalMetrics>) -> bool {
        let _ = event;
        false
    }
}

/// The center of an area: the natural focus center of a leaf element.
pub fn rect_center(area: Rect) -> Position {
    Position::new(area.x + area.width / 2, area.y + area.height / 2)
}

/// Every widget built on [`ElementWidgetImpl`] is an [`ElementWidget`], reached through
/// its `dyn ElementWidgetImplDelegate` target.
impl ElementWidget for dyn ElementWidgetImplDelegate {
    #[inline]
    fn id(&self) -> ElementId {
        ElementWidgetImpl::id(self)
    }
    #[inline]
    fn get_value(&self) -> Option<PropValue<'static>> {
        ElementWidgetImpl::get_value(self)
    }
    #[inline]
    fn set_prop(&self, name: &str, value: &PropValue<'_>) -> bool {
        ElementWidgetImpl::set_prop(self, name, value)
    }
    #[inline]
    fn set_listeners(&self, events: &[&str]) -> bool {
        ElementWidgetImpl::set_listeners(self, events)
    }
    #[inline]
    fn set_slot(&self, name: &str, items: Vec<SlotItem>) -> bool {
        ElementWidgetImpl::set_slot(self, name, items)
    }
    #[inline]
    fn child_layout_changed(&self) -> bool {
        ElementWidgetImpl::child_layout_changed(self)
    }
    #[inline]
    fn layout_width(&self, metrics: &TerminalMetrics) -> SizeConstraint {
        ElementWidgetImpl::layout_width(self, metrics)
    }
    #[inline]
    fn layout_height(&self, width: u16) -> SizeConstraint {
        ElementWidgetImpl::layout_height(self, width)
    }
    #[inline]
    fn render(&self, area: Rect, buf: &mut Buffer) {
        ElementWidgetImpl::render(self, area, buf)
    }
    #[inline]
    fn get_focus_center(&self, area: Rect) -> Position {
        ElementWidgetImpl::get_focus_center(self, area)
    }
    #[inline]
    fn get_focus_cursor(&self, area: Rect) -> Option<Position> {
        ElementWidgetImpl::get_focus_cursor(self, area)
    }
    #[inline]
    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        ElementWidgetImpl::handle_key(self, event)
    }
    #[inline]
    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        ElementWidgetImpl::handle_mouse(self, event)
    }
    #[inline]
    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        ElementWidgetImpl::handle_focus(self, event)
    }
    #[inline]
    fn handle_resize(&self, event: &mut WidgetEvent<TerminalMetrics>) -> bool {
        ElementWidgetImpl::handle_resize(self, event)
    }
}
