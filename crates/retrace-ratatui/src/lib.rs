//! # Retrace for ratatui
//!
//! This crate supports Retrace-based development of [ratatui] terminal user
//! interfaces: applications describe their UI with Retrace build procedures, against
//! the standard design system, and this crate presents it in the terminal.
//!
//! It is a *presenter* in Retrace terms, the other side of the
//! [element protocol](retrace_core#the-element-protocol).  The element protocol implies a
//! retained-mode UI while ratatui is immediate mode, so the crate keeps the tree of
//! elements that a [`RetraceElementAppHandler`](retrace_core::RetraceElementAppHandler) creates through the
//! protocol, as [`ElementWidget`]s, and draws it with ratatui every frame.
//!
//! The sections below cover:
//!
//! - [The host](#the-host): [`RatatuiUiHost`], the
//!   [`ElementUiHost`](retrace_core::ElementUiHost) whose `run` runs the whole application on
//!   a crossterm terminal, and the [`AppSession`] it drives, which can also be driven
//!   directly for testing.
//! - [Element widgets](#element-widgets): [`ElementWidget`] and the
//!   [`ElementWidgetImpl`] trait through which widget types are written.
//! - [Layout constraints](#layout-constraints): how widgets are sized, and how shared
//!   space is divided accordingly.
//! - [Containers](#containers): the input routing that container widgets share, and the
//!   containers supported out of the box: [`RowElement`], [`ColElement`], and
//!   [`StackElement`].
//!
//! The widgets that ship with the crate for the standard element interfaces (buttons,
//! inputs, selection groups, boxes, and more) are in [`default_widgets`], whose
//! [`register_default_widgets`](default_widgets::register_default_widgets) registers
//! them with a host.
//!
//! Elements with no registered factory are shown as an [`UnsupportedWidget`], and an
//! [`UnsupportedElement`] error is reported for them.
//!
//! # The host
//!
//! [`RatatuiUiHost`] is the [`ElementUiHost`](retrace_core::ElementUiHost) of this crate.  Its
//! [`run`](retrace_core::ElementUiHost::run)
//! sets the terminal up with crossterm, creates an [`AppSession`] for the application,
//! and processes messages until the app is closed.  The session is also usable on its
//! own, with any ratatui backend, which is how the crate is tested.
//!
//! ## Windows
//!
//! The root of the element tree is an [`AppRoot`], which the
//! host provides: the application puts its windows in its main slot.  A terminal shows
//! them stacked, the last on top, and only the top window receives input.
//!
//! ## Input
//!
//! Every terminal event is handed to the root widget, which hands it to the top window,
//! and the widgets route it down
//! the tree (see [input routing](#input-routing)).  A key press that no
//! widget consumes is turned into a focus change where it is one: Tab and Shift+Tab
//! move the focus forward and back in tab order, and the arrow keys move it in their
//! direction, towards the element best aligned with the current focus center.  A move
//! that runs off the end starts again from the beginning.  When the application asks a
//! control or a window to take the focus (a [`MSG_FOCUS`](retrace_core::MSG_FOCUS) message),
//! the widget asks for it through its [`ElementWidgetControlContext`], and once the
//! update is done the host moves it there with a [`Target`](FocusEventKind::Target)
//! focus change.  What an element does with
//! input is up to its widget; the input the widgets generate in response (such as
//! [`INPUT_CLICK`](retrace_core::INPUT_CLICK)) is delivered to the application.
//!
//! The root takes the input that its windows don't consume, like any window (see
//! [`Window`](default_widgets::Window)): an app's renderer listens for clicks and key
//! messages on its root, and closes the app, by returning `false`, on whatever keys
//! it chooses.  Nothing closes an app otherwise.
//!
//! # Element widgets
//!
//! The element protocol implies a retained-mode UI, while ratatui is immediate mode.
//! This crate fills the gap by keeping a tree of [`ElementWidget`]s that mirrors the
//! application's elements: every protocol update is stored in the widget it targets,
//! and every frame is drawn from the stored state.
//!
//! ## Layout passes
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
//! are invalid.
//!
//! Whenever an element is changed in a way that could affect its layout, its
//! constraints are *invalidated*: each update method returns `true` when it invalidates
//! constraints that were determined, the host (which knows the tree) then tells the
//! parent through [`child_layout_changed`](ElementWidget::child_layout_changed), and if
//! that invalidates the parent's constraints the change propagates to its parent in
//! turn.  A control message reports that it invalidated them through an
//! [`ElementWidgetControlContext`] instead.  Once invalidated, an element can expect
//! both passes to be run again before it is rendered.  Widgets with non-trivial constraint calculations keep their
//! constraints and recalculate them only once they are invalidated;
//! [`ElementWidgetBase::layout_width`] and [`ElementWidgetBase::layout_height`] do that for widgets
//! built on the base.
//!
//! ## Input routing
//!
//! Terminal events are introduced only at the root element: the host hands each key
//! press, mouse event, and focus change to the root widget, and container widgets pass
//! them on to their children (see [containers](#containers) for the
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
//! which child has the focus (and the root, whether its top window has it).  Every event is sent
//! with its [`focus`](WidgetEvent::focus) flag saying whether the element it is sent to
//! has the focus, and the element takes or gives up the focus by changing the flag: a
//! focusable leaf clears it on a blur and toggles it on any other focus change, and a
//! container whose child gives the focus up tries its other children, in the
//! appropriate order, until one takes it.  A [`Target`](FocusEventKind::Target) change
//! is different: it goes to every child, and only the element it names takes the focus,
//! which is otherwise left as it was.  When a focus change other than a blur or a
//! target leaves the root without the focus, the host sends it once more, so that the
//! root starts again from the beginning of its focus order.
//!
//! The parent makes every call, so a child's input handler reports a layout change
//! directly to it through its return value; nothing goes through the host.
//!
//! ## Delegation
//!
//! `ElementWidget` is implemented for a widget type through the `delegate_trait`
//! technique: the type implements [`ElementWidgetImpl`], whose methods are those of
//! `ElementWidget` with defaults built on [`ElementWidgetBase`], and declares
//! `#[delegate_trait(ElementWidgetImplDelegate)]`, which makes it a
//! [`DelegateProvider`](delegate_trait::DelegateProvider) with the `dyn ElementWidgetImplDelegate` provider trait as its
//! target.  `ElementWidget` is implemented for that target, and the blanket
//! implementation of `ElementWidget` for every `DelegateProvider` whose target is an
//! `ElementWidget` does the rest.  Other kinds of elements can add their own
//! implementation traits, each declaring its own provider trait with
//! `#[delegate_trait(..)]` and implementing `ElementWidget` for it.
//!
//! # Layout constraints
//!
//! Every element reports a [`SizeConstraint`] for each dimension: a minimum, a maximum,
//! and a growth factor.  A container combines its children's constraints into its own
//! with [`sum`] or [`covering`], and decides with [`allocate_space`] how much of the
//! space it shares among its children each one gets.  The items of a slot are elements
//! or runs of text; [`item_width`] and [`item_height`] give the constraints of either,
//! with text wrapped by [`wrap_text`].  An application can also specify an element's
//! constraints in its `width` and `height` properties, in the form parsed by
//! [`parse_size_constraint`], and space around it or around its content in its
//! `margins` and `padding` properties, in the form parsed by [`parse_insets`].  A
//! property that is simply a number of cells, such as a container's `gap`, is parsed by
//! [`parse_cells`].  Each of these accepts a number as well as a string specification.
//! How a container places its children in a direction is a [`Justify`], parsed by
//! [`parse_justify`] from its `justify` and `align` properties.
//!
//! # Containers
//!
//! Terminal events are introduced only at the root element, and container widgets pass
//! them on to their children (see [input routing](#input-routing)).
//! [`Children`] is what a container needs for that: it remembers the area each child
//! was last rendered into and which child, if any, contains the keyboard focus, and
//! routes mouse, key, and focus events accordingly.
//!
//! Every event is sent to a child with its [`focus`](WidgetEvent::focus) flag telling
//! the child whether it has the focus, and the child answers by changing the flag if it
//! takes or gives up the focus.  Each routing method leaves the flag telling the
//! container's own parent whether the container contains the focus.
//!
//! ## The standard containers
//!
//! The standard containers: elements that lay the children in their main slot out, and
//! route input to them.
//!
//! - [`RowElement`] arranges its children horizontally.  Each is rendered at the row's
//!   full height, with its width determined by
//!   [`allocate_space`].
//! - [`ColElement`] does the same vertically: each child is rendered at the column's
//!   full width, with its height determined by `allocate_space`.
//!
//!   Both put the number of cells specified in their `gap` property, if any, between
//!   each pair of children.  Extra space in either direction goes first to the children
//!   that grow, up to their maximums; when that doesn't fill the container, the
//!   `justify` property says where the children go along its direction, and the
//!   `align` property where each goes across it: packed at the start (the default), the
//!   end, or the middle.
//! - [`StackElement`] renders all of its children in the same place, in order, so that
//!   the last child renders on top of the others.  Its `justify` property places each
//!   child horizontally and its `align` property vertically, in the same way.
//!
//! All three are built on [`Children`] for input routing, and determine what they need
//! to render during the two layout passes (see the
//! [layout passes](#layout-passes)).
//!
//! [ratatui]: https://ratatui.rs

mod app_root;
mod constraints;
mod container;
pub mod default_widgets;
mod host;
mod standard_containers;
mod tree;
mod widget;

pub use app_root::*;
pub use constraints::*;
pub use container::*;
pub use host::*;
pub use standard_containers::*;
pub use tree::*;
pub use widget::*;
