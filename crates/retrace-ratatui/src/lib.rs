//! # Retrace for ratatui
//!
//! This crate supports Retrace-based development of [ratatui] terminal user
//! interfaces: applications describe their UI with Retrace build procedures, against
//! the standard design system, and this crate presents it in the terminal.
//!
//! It is a *presenter* in Retrace terms, the other side of the
//! [`protocol`](retrace::protocol).  The element protocol implies a retained-mode UI
//! while ratatui is immediate mode, so the crate keeps the tree of elements that a
//! [`RetracePanelHandler`](retrace::element::RetracePanelHandler) creates through the
//! protocol, as [`ElementWidget`]s, and draws it with ratatui
//! every frame.
//!
//! - [`host`] has [`RatatuiUiHost`], the
//!   [`ElementUiHost`](retrace::protocol::ElementUiHost) whose `run` runs the whole
//!   application on a crossterm terminal, and the [`PanelSession`]
//!   it drives, which can also be driven directly for testing.
//! - [`widget`] defines [`ElementWidget`] and the [`ElementWidgetImpl`] trait through
//!   which widget types are written; [`constraints`] defines how widgets are sized, and
//!   divides shared space accordingly.
//! - [`container`] has the input routing that container widgets share, and
//!   [`standard_containers`] the containers supported out of the box:
//!   [`RowElement`](standard_containers::RowElement),
//!   [`ColElement`](standard_containers::ColElement), and
//!   [`StackElement`](standard_containers::StackElement).  The application creates the
//!   panel's root element like any other, so it can be any registered widget.
//! - [`buttons`] has [`ButtonElement`](buttons::ButtonElement), a clickable element with
//!   a border, in primary, secondary, and bare variants.
//! - [`tree`] has the [`UnsupportedWidget`](tree::UnsupportedWidget) that stands in for
//!   elements with no registered factory, and the error reported for them.
//!
//! [ratatui]: https://ratatui.rs

pub mod buttons;
pub mod constraints;
pub mod container;
pub mod host;
pub mod standard_containers;
pub mod tree;
pub mod widget;

pub use constraints::{
    Insets, Justify, SizeConstraint, allocate_space, covering, item_height, item_width,
    parse_cells, parse_insets, parse_justify, parse_size_constraint, sum, wrap_text,
};
pub use host::{Message, PanelSession, RatatuiUiHost};
pub use widget::{
    ElementWidget, ElementWidgetBase, ElementWidgetFactory, ElementWidgetImpl,
    ElementWidgetImplDelegate, FocusEvent, FocusEventKind, SlotItem, TerminalMetrics, WidgetEvent,
    WidgetInput,
};
