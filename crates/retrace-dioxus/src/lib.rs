//! # Retrace for Dioxus
//!
//! This crate supports Retrace-based development of [Dioxus] user interfaces:
//! applications describe their UI with Retrace build procedures, against the standard
//! design system, and this crate presents it with Dioxus, on any platform that Dioxus
//! supports.
//!
//! It is a *presenter* in Retrace terms, the other side of the
//! [element protocol](retrace_core#the-element-protocol).  The protocol implies a
//! retained-mode tree of elements, and Dioxus is reactive, so the crate keeps the
//! elements that a [`RetraceElementAppHandler`](retrace_core::RetraceElementAppHandler)
//! creates, as [`DioxusElement`]s, each holding the elements in its slots, and renders
//! each with a Dioxus component of its own, which renders again whenever the element
//! changes.  Layout is the browser's: an
//! element renders HTML and CSS, and its children are laid out wherever it puts them.
//!
//! # The host
//!
//! [`DioxusAppUiHost`] is the [`ElementUiHost`](retrace_core::ElementUiHost) of this crate.
//! Register a [`DioxusRetraceRenderer`] for each `iface`/`style` combination that the
//! application uses, and [`run`](retrace_core::ElementUiHost::run) launches Dioxus with the
//! app filling the window.  On the desktop, with this crate's `desktop` feature,
//! `DioxusAppUiHost::run_desktop` does too, with a Dioxus desktop configuration and a
//! window builder of the application's, to give the window no menu bar, say, or start it
//! maximized; the root's title and size, if it has them, still configure the window.  The
//! application's binary chooses the platform, by enabling its feature (`desktop`, `web`,
//! and so on) in its own `dioxus` dependency.
//!
//! A host can also make an [`AppSession`] for an app handler, which [`AppView`]
//! presents inside any Dioxus UI.  The view creates the app once it knows the size of
//! the area it fills, reports changes of that size to the app as the root's
//! [`LayoutArea`](retrace_core::LayoutArea), in pixels, and handles the pings and closes that
//! the application sends through its connection.  A session can also be driven
//! directly, without a view, which is how the crate is tested.
//!
//! ## Windows
//!
//! The root of the element tree is the presenter's, and the application puts its
//! windows in its main slot.  They are stacked in the app's area, the last on top, each
//! centered in a layer of its own; the layers under the top one are `inert`, so only the
//! top window takes input.  The root's [`class`](PROP_CLASS) property adds classes to
//! its HTML element, for styles of the whole app.  On the desktop, the app is created
//! before its window opens, so the root's initial [`size`](PROP_SIZE) sets the size of
//! the window's content area, and its title is the window's from the start.
//!
//! # Renderers
//!
//! The presenter keeps each element's protocol state, its properties, the events the
//! application listens for, the content of its slots, and the ad-hoc messages the
//! application's control sends it, in its [`DioxusElement`], and leaves the
//! presentation to the [`DioxusRetraceRenderer`] registered for its interface and
//! style.
//!
//! Each element is rendered by a component of its own, [`RetraceElement`], which calls
//! the renderer with a `ReadSignal` of the element.  The signal is notified whenever the
//! element changes, so whatever read it renders again.  A renderer usually renders a
//! component of its own, passing it the signal, and the component reads the element's
//! state, renders the content of its slots where it wants them (each a [`Slot`], which
//! renders its items in place), takes its messages with
//! [`take_messages`](DioxusElement::take_messages), and reports the user's input to the
//! application with [`send_event`](DioxusElement::send_event) and
//! [`send_value`](DioxusElement::send_value).  A renderer of an element that can take
//! the input focus takes it when the application asks, with
//! [`take_focus_on_request`].
//!
//! Every element's [`class`](PROP_CLASS) property adds CSS classes to the outermost HTML
//! element that its renderer renders, after the renderer's own: the renderers of this
//! crate do that with [`classes`](DioxusElement::classes), and so should those of widget
//! libraries.
//!
//! An element's component is keyed by the element, not its ID, and slots hold the
//! elements themselves: an element whose ID the application reuses for a new one stays
//! where it is until its parent's slot is updated, as the protocol requires, but it is
//! [detached](DioxusElement::is_detached), and its input is no longer reported.
//!
//! Elements with no registered renderer render nothing, and an [`UnsupportedElement`]
//! error is reported for them.
//!
//! # The standard containers
//!
//! The containers registered from the start lay out the children in their main slot
//! with CSS: [`render_row`] and [`render_col`] in a flex row or column, and
//! [`render_stack`] in one grid cell, the last on top.  Their `gap`, `justify`, and
//! `align` properties are passed on as CSS: a number is a number of pixels, and a string
//! is a CSS value (`justify` is `justify-content`, or `justify-items` for a stack, and
//! `align` is `align-items`).
//!
//! # The typographic containers
//!
//! The containers for text are registered from the start too: each wraps the content of
//! its main slot in one of HTML's elements for text, with [`render_typography`].
//! `para` is a paragraph (`<p>`), `h1` to `h6` are headings, `b` is strong importance
//! (`<strong>`), `i` is emphasis (`<em>`), and `blockquote`, `q`, `cite`, `code`,
//! `small`, `span`, `div`, `mark`, `sub`, and `sup` are the elements of those names:
//! see [`TYPOGRAPHY_STYLES`].  [`render_link`] renders `link`, a link (`<a>`) to its
//! [`href`](PROP_HREF).  Each has its [`class`](PROP_CLASS), and its
//! [`style`](PROP_STYLE), CSS declarations like an HTML `style` attribute.  How they
//! look is up to the app's CSS, or its component library's.
//!
//! The `button` style `link` ([`BUTTON_STYLE_LINK`]) is registered from the start too:
//! [`render_link_button`] renders a button as an `<a>` that acts as one, for a button
//! that looks like a link.
//!
//! # The standard windows
//!
//! The `window` elements are registered from the start too: [`render_panel`] embeds a
//! window in its layout, sized to its content, with its title above it;
//! [`render_layer`] fills the space it's offered, and hides what's behind it when the
//! app's CSS gives it a background (it has the class `retrace-layer`); and
//! [`render_popup`] opens a window of its own on the desktop platform, with the
//! crate's `desktop` feature, and is rendered exactly like a layer elsewhere.  A click or key press that a window's content lets through is the
//! window's: it reports the click, and the key as a `key` message named by
//! [`key_name`], when the application listens for them.  When the application asks a
//! window to take the focus, a control in it that has the focus keeps it, and otherwise
//! the first one takes it; a desktop popup's window is activated first.  The root is a
//! window too.
//!
//! [Dioxus]: https://dioxuslabs.com

mod app_root;
mod assets;
mod attributes;
#[cfg(feature = "codegen")]
mod codegen;
#[cfg(feature = "desktop")]
mod desktop;
pub mod dom_events;
mod element;
mod focus;
mod host;
mod index;
mod renderer;
mod session;
mod standard_containers;
mod typography;
mod windows;

pub use assets::asset_url;
pub use attributes::*;
#[cfg(feature = "codegen")]
pub use codegen::*;
pub use dom_events::DomEventHandler;
pub use element::*;
pub use focus::*;
pub use host::*;
pub use index::*;
pub use renderer::*;
pub use session::*;
pub use standard_containers::*;
pub use typography::*;
pub use windows::*;
