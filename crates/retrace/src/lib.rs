//! # Retrace
//!
//! Retrace is an "immediate input" UI framework.  It combines the advantages of
//! immediate-mode and retained-mode user interfaces in a way that works much like
//! React, but without a virtual DOM or diffing of element trees.
//!
//! - **Immediate mode** UIs are written as plain procedures that describe the whole
//!   interface every frame.  They are simple to write, but the UI has no persistent
//!   identity, so state must be kept elsewhere and the presenter must be able to
//!   redraw everything cheaply.
//! - **Retained mode** UIs build a persistent tree of objects that hold state and are
//!   updated incrementally.  They map well onto real windowing systems and DOMs, but
//!   keeping the tree in sync with application state is tedious and error-prone.
//!
//! Retrace keeps a retained tree of [`Node`](core::Node)s, but the tree is populated
//! by immediate-mode-style *build procedures*.  A build procedure runs against a
//! [`ChildPosition`](core::ChildPosition) in the tree and, walking from top to bottom, *inputs*
//! what should be at each position: text, fragments of children, a selection between
//! alternatives, or an application-defined component.  Each site reuses the node that
//! is already there when it is of the right kind and simply resets it, so state is
//! preserved and only differences reach the presenter.  When the build procedure is
//! done, the affected nodes are [completed](core::Node::complete), which lets them push
//! their new state to the presenter and report whether their rendered form changed, and
//! then [rendered](core::Node::render) where necessary.
//!
//! The crate is organized in layers:
//!
//! - [`core`] holds the UI-system-independent machinery: contexts, nodes, sites, and the
//!   standard text, list, map, and select nodes.
//! - [`flex`] holds the small run-time interface discovery protocol through which nodes
//!   obtain presenter-specific services from their contexts.
//! - [`components`] provides the standard way to define components: an instance struct
//!   implementing [`ComponentImpl`](components::ComponentImpl) with a build
//!   procedure, which owns a [`ComponentBase`](components::ComponentBase) that
//!   supplies the node machinery.
//! - [`prop_value`] defines [`PropValue`](prop_value::PropValue), the dynamically typed
//!   value of a control's properties and inputs.
//! - [`mutex_refresh`] has [`refresh_lock`](mutex_refresh::refresh_lock), for
//!   application state that a build procedure changes, which asks for another build
//!   when it was changed.
//! - [`protocol`] defines the element-based UI protocol, a native-language contract
//!   between an application and a *presenter* that owns windows and element trees.
//! - [`element`] links the protocol to the core: [`ElementNodeBase`](element::ElementNodeBase)
//!   underlies every element node, and [`RetraceAppHandler`](element::RetraceAppHandler)
//!   runs a component as an app, whose content is the app's windows.
//! - [`standard_controls`] defines the standard control interfaces: the component
//!   traits, whose implementations a *design system* aggregates, the control traits
//!   that build procedures use, and [`StandardDS`](standard_controls::StandardDS), the
//!   standard design system that offers them all.
//! - [`standard_elements`] implements the standard controls with element nodes, for any
//!   presenter that supports the standard element interfaces, and
//!   [`StandardElementDS`](standard_elements::StandardElementDS), the design system
//!   made of them.
//!
//! # Example
//!
//! A complete miniature presenter: a build context that records refresh requests, a
//! completion context, and a render target that collects text.
//!
//! ```
//! use std::error::Error;
//! use std::sync::Arc;
//! use retrace::core::*;
//! use retrace::flex::*;
//! use retrace::observables::Listener;
//!
//! // ---- A tiny presenter ------------------------------------------------------
//!
//! struct Ctx;
//! impl FlexObject for Ctx {}
//! impl BuildContext for Ctx {
//!     // This presenter only rebuilds when it's told to, so its listener does nothing.
//!     fn refresh_listener(&self) -> Arc<dyn Listener> { Arc::new(()) }
//!     fn error_reporter(&self) -> &dyn ErrorReporter { &|msg: &str, e: &dyn Error| eprintln!("{msg}: {e}") }
//! }
//!
//! struct Completion(Arc<dyn BuildContext>);
//! impl FlexObject for Completion {}
//! impl CompletionContext for Completion {
//!     fn child_build_context(&self) -> Arc<dyn BuildContext> { self.0.clone() }
//! }
//!
//! #[derive(Default)]
//! struct Output(String);
//! impl TextContentSink for Output {
//!     fn add_text(&mut self, text: &str) { self.0.push_str(text); self.0.push('|'); }
//! }
//! impl FlexObject for Output {
//!     fn provide_mut<'a>(&'a mut self, request: &mut InterfaceRequest<'a, '_>) {
//!         request.provide_mut::<dyn TextContentSink>(self);
//!     }
//! }
//!
//! // ---- A build procedure -----------------------------------------------------
//!
//! fn build(site: &dyn ChildPosition, items: &[&str], selected: &str) {
//!     let list = site.fragment();
//!     list.next().text("Items:");
//!     let by_key = list.next().mapped();
//!     for item in items {
//!         by_key.next(item).text(item);
//!     }
//!     // One child site per distinct `selected` value; each keeps its own state.
//!     list.next().select(selected).text(&format!("selected {selected}"));
//! }
//!
//! // ---- Driving it --------------------------------------------------------------
//!
//! let ctx: Arc<dyn BuildContext> = Arc::new(Ctx);
//! let root = RootSite::new(ctx.clone());
//! let mut cx = Completion(ctx.clone());
//!
//! build(&root, &["a", "b"], "x");
//! assert!(root.complete(&mut cx));
//! let mut out = Output::default();
//! root.render(&mut out);
//! assert_eq!(out.0, "Items:|a|b|selected x|");
//!
//! // Rebuilding with the same input changes nothing, so nothing needs rendering.
//! build(&root, &["a", "b"], "x");
//! assert!(!root.complete(&mut cx));
//!
//! // Reordering keyed children is detected and re-rendered.
//! build(&root, &["b", "a"], "x");
//! assert!(root.complete(&mut cx));
//! let mut out = Output::default();
//! root.render(&mut out);
//! assert_eq!(out.0, "Items:|b|a|selected x|");
//! ```

pub mod components;
pub mod core;
pub mod element;
pub mod flex;
pub mod mutex_refresh;
pub mod observables;
pub mod prop_value;
pub mod protocol;
pub mod standard_controls;
pub mod standard_elements;
