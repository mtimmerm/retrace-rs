//! # Retrace for ratatui
//!
//! This crate supports Retrace-based development of [ratatui] terminal user
//! interfaces: applications describe their UI with Retrace build procedures, against
//! the standard design system, and this crate presents it in the terminal.
//!
//! It is a *presenter* in Retrace terms, the other side of the
//! [`protocol`](retrace::protocol).  The element protocol implies a retained-mode UI
//! while ratatui is immediate mode, so the crate keeps the tree of elements that a
//! [`RetraceAppHandler`](retrace::element::RetraceAppHandler) creates through the
//! protocol, as [`ElementWidget`]s, and draws it with ratatui
//! every frame.
//!
//! - [`host`] has [`RatatuiUiHost`], the
//!   [`ElementUiHost`](retrace::protocol::ElementUiHost) whose `run` runs the whole
//!   application on a crossterm terminal, and the [`AppSession`]
//!   it drives, which can also be driven directly for testing.
//! - [`widget`] defines [`ElementWidget`] and the [`ElementWidgetImpl`] trait through
//!   which widget types are written; [`constraints`] defines how widgets are sized, and
//!   divides shared space accordingly.
//! - [`container`] has the input routing that container widgets share, and
//!   [`standard_containers`] the containers supported out of the box:
//!   [`RowElement`](standard_containers::RowElement),
//!   [`ColElement`](standard_containers::ColElement), and
//!   [`StackElement`](standard_containers::StackElement).
//! - [`app_root`] has [`AppRoot`](app_root::AppRoot), the root of every app's element
//!   tree, which stacks the app's windows on the terminal and gives the top one the
//!   input.
//! - [`default_widgets`] has the widgets that ship with the crate for the standard
//!   element interfaces (buttons, inputs, selection groups, boxes, and more), which
//!   [`register_default_widgets`] registers
//!   with a host.
//! - [`tree`] has the [`UnsupportedWidget`](tree::UnsupportedWidget) that stands in for
//!   elements with no registered factory, and the error reported for them.
//!
//! [ratatui]: https://ratatui.rs

pub mod app_root;
pub mod constraints;
pub mod container;
pub mod default_widgets;
pub mod host;
pub mod standard_containers;
pub mod tree;
pub mod widget;

pub use constraints::{
    Insets, Justify, SizeConstraint, allocate_space, covering, item_height, item_width,
    parse_cells, parse_insets, parse_justify, parse_size_constraint, sum, wrap_text,
};
pub use default_widgets::{Theme, register_default_widgets, register_default_widgets_with_theme};
pub use host::{AppSession, Message, RatatuiUiHost};
pub use widget::{
    ElementWidget, ElementWidgetBase, ElementWidgetFactory, ElementWidgetImpl,
    ElementWidgetImplDelegate, FocusEvent, FocusEventKind, SlotItem, TerminalMetrics, WidgetEvent,
    WidgetInput,
};
