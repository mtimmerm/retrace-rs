//! # Retrace for Dioxus
//!
//! This crate supports Retrace-based development of [Dioxus] user interfaces:
//! applications describe their UI with Retrace build procedures, against the standard
//! design system, and this crate presents it with Dioxus, on any platform that Dioxus
//! supports.
//!
//! It is a *presenter* in Retrace terms, the other side of the
//! [element protocol](retrace#the-element-protocol).  The protocol implies a
//! retained-mode tree of elements, and Dioxus is reactive, so the crate keeps the
//! elements that a [`RetraceElementAppHandler`](retrace::RetraceElementAppHandler)
//! creates, as [`DioxusElement`]s, each holding the elements in its slots, and renders each with a Dioxus component of its own,
//! which renders again whenever the element changes.  Layout is the browser's: an
//! element renders HTML and CSS, and its children are laid out wherever it puts them.
//!
//! # The host
//!
//! [`DioxusAppUiHost`] is the [`ElementUiHost`](retrace::ElementUiHost) of this crate.
//! Register a [`DioxusElementFactory`] for each `iface`/`style` combination that the
//! application uses, and [`run`](retrace::ElementUiHost::run) launches Dioxus with the
//! app filling the window.  The application's binary chooses the platform, by enabling
//! its feature (`desktop`, `web`, and so on) in its own `dioxus` dependency.
//!
//! A host can also make an [`AppSession`] for an app handler, which [`AppView`]
//! presents inside any Dioxus UI.  The view creates the app once it knows the size of
//! the area it fills, reports changes of that size to the app as the root's
//! [`LayoutArea`](retrace::LayoutArea), in pixels, and handles the pings and closes that
//! the application sends through its connection.  A session can also be driven
//! directly, without a view, which is how the crate is tested.
//!
//! ## Windows
//!
//! The root of the element tree is the presenter's, and the application puts its
//! windows in its main slot.  They are stacked in the app's area, the last on top, each
//! centered in a layer of its own; the layers under the top one are `inert`, so only the
//! top window takes input.
//!
//! # Element handlers
//!
//! The presenter keeps each element's protocol state, its properties, the events the
//! application listens for, and the content of its slots, in its [`DioxusElement`], and
//! leaves the presentation to a [`DioxusElementHandler`], which the element's factory
//! creates for it:
//!
//! - [`render`](DioxusElementHandler::render) is the body of the element's own
//!   component, [`RetraceElement`].  It reads the element's state, renders the content
//!   of its slots where it wants them (each a [`Slot`], which renders its items in
//!   place), and may use hooks for state of its own.  Its event handlers report the
//!   user's input to the application with [`send_event`](DioxusElement::send_event)
//!   and [`send_value`](DioxusElement::send_value).
//! - It takes the ad-hoc messages that the application's control sends with
//!   [`take_messages`](DioxusElement::take_messages); each renders the element again.
//!
//! An element's component is keyed by the element, not its ID, and slots hold the
//! elements themselves: an element whose ID the application reuses for a new one stays
//! where it is until its parent's slot is updated, as the protocol requires, but it is
//! [detached](DioxusElement::is_detached), and its input is no longer reported.
//!
//! Elements with no registered factory render nothing, and an [`UnsupportedElement`]
//! error is reported for them.
//!
//! # The standard containers
//!
//! The containers registered from the start lay out the children in their main slot
//! with CSS: [`RowElement`] and [`ColElement`] in a flex row or column, and
//! [`StackElement`] in one grid cell, the last on top.  Their `gap`, `justify`, and
//! `align` properties are passed on as CSS: a number is a number of pixels, and a string
//! is a CSS value (`justify` is `justify-content`, or `justify-items` for a stack, and
//! `align` is `align-items`).
//!
//! [Dioxus]: https://dioxuslabs.com

mod app_root;
mod element;
mod handler;
mod host;
mod index;
mod session;
mod standard_containers;

pub use app_root::*;
pub use element::*;
pub use handler::*;
pub use host::*;
pub use index::*;
pub use session::*;
pub use standard_containers::*;
