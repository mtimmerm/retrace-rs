//! # Retrace for ratatui
//!
//! This crate supports Retrace-based development of [ratatui] terminal user
//! interfaces: applications describe their UI with Retrace build procedures, against
//! the standard design system, and this crate presents it in the terminal.
//!
//! It is a *presenter* in Retrace terms, the other side of the
//! [`protocol`](retrace::protocol): it owns the terminal, keeps the tree of elements
//! that a [`RetracePanelHandler`](retrace::element::RetracePanelHandler) creates
//! through the element protocol, draws them with ratatui widgets, and delivers
//! keyboard and mouse input back to the elements that listen for it.
//!
//! [ratatui]: https://ratatui.rs
