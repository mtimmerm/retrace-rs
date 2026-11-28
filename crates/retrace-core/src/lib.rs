//! # Retrace
//!
//! Retrace is an "out-of-order, immediate input" UI framework.  It combines the
//! advantages of immediate-mode and retained-mode user interfaces in a way that works
//! much like React, but without a virtual DOM or diffing of element trees.  An app
//! doesn't write callbacks or event handlers: when it builds a control, it asks the
//! control for its input.  And it doesn't keep its own copies of the state that the
//! controls already hold: a site stays valid for the whole build, so it can build a
//! control before what depends on it, and fill that in once it has read the control.
//!
//! - **Immediate mode** UIs are written as plain procedures that describe the whole
//!   interface every frame.  They are simple to write, but the UI has no persistent
//!   identity, so state must be kept elsewhere and the presenter must be able to
//!   redraw everything cheaply.
//! - **Retained mode** UIs build a persistent tree of objects that hold state and are
//!   updated incrementally.  They map well onto real windowing systems and DOMs, but
//!   keeping the tree in sync with application state is tedious and error-prone.
//!
//! Retrace keeps a retained tree of [`Node`]s, but the tree is populated
//! by immediate-mode-style *build procedures*.  A build procedure runs against a
//! [`SiteRef`] in the tree and, walking from top to bottom, *inputs*
//! what should be at each position: text, fragments of children, a selection between
//! alternatives, or an application-defined component.  Each site reuses the node that
//! is already there when it is of the right kind and simply resets it, so state is
//! preserved and only differences reach the presenter.  When the build procedure is
//! done, the affected nodes are [completed](Node::complete), which lets them push
//! their new state to the presenter and report whether their rendered form changed, and
//! then [rendered](Node::render) where necessary.
//!
//! The sections below cover each part of the crate, from the UI-independent core up to
//! the standard design system and its element implementation.
//!
//! # The model, ownership, and threads
//!
//! ## The model
//!
//! A Retrace UI is a tree of [`Node`]s.  The tree is *retained*: it persists between
//! iterations of the UI and holds the state of each part of the interface (input
//! values, allocated presenter resources, and so on).  The tree is *built* by ordinary
//! procedural code, written in the style of an immediate-mode UI: each time a build
//! procedure runs, it walks its part of the UI from top to bottom and *inputs* what
//! should be there into the [`SiteRef`]s of the tree, either reusing the node that
//! is already at each position or replacing it.  Hence "immediate input": immediate-mode
//! code driving a retained tree.
//!
//! After a build procedure runs, the affected nodes are *completed* ([`Node::complete`]),
//! which gives each node the chance to materialize its new state into the presented UI
//! and to report whether its rendered representation changed, and then *rendered*
//! ([`Node::render`]) into the presenter, typically only where something changed.
//!
//! ## Ownership, locking, and threads
//!
//! An active node is owned by its site, and a node exists in at most one position at a
//! time.  The site holds it as an `Arc<dyn Node>` because there may be other
//! *references* to the node as well, which are used to access or modify its state
//! rather than to place it in the UI: the control handle returned to a build procedure,
//! a presenter's input registry, or a component that lets its caller fill a child node.
//! Such references may outlive the site's ownership; the node's memory is released when
//! the last of them goes away.  Consequently every lifecycle and building method takes
//! `&self`, and nodes keep their mutable state behind atomics or
//! [`parking_lot::Mutex`]es.
//!
//! The usual positions are [`NodeSite`]s: plain values owned by the node that contains
//! them (a site that stands on its own, such as the root of a UI, is wrapped in a
//! [`RootSite`]), and the tree of sites and nodes is a strict hierarchy.  A parent therefore holds its lock while it recurses
//! into its children, and locks are only ever taken parent-first, so the standard nodes
//! cannot deadlock against each other.  A container never lends out a reference to one
//! of its sites; instead it hands a build procedure a [`SiteRef`]: a small, copyable
//! reference to the container, as a [`SiteRefHost`], with a locator for one of its
//! children, which the container resolves, under its lock, whenever the `SiteRef` is
//! used.  A `SiteRef` refers to the same position for the whole build, so a build
//! procedure can hold one while it asks the container for more, and fill it later.
//!
//! Build procedures are not required to run on any particular thread, although a tree
//! is only ever used by one thread at a time.  Nodes and sites are `Send + Sync`, build
//! contexts are `Send + Sync`, and the refresh listeners they hand out may be fired
//! from any thread.
//!
//! # Interface discovery
//!
//! The Retrace core is independent of any particular UI presentation system, but
//! nodes that target a specific presenter need presenter-specific services: a place
//! to write text, a channel to create elements on, a way to request a refresh, and
//! so on.  These services are exposed through a small "query interface" protocol
//! rather than through the static type of the context objects, so that presenters
//! and node libraries can be developed independently.
//!
//! The protocol has three parts:
//!
//! - An interface is identified purely by its type, normally a trait object type such
//!   as `dyn TextContentSink`.  [`InterfaceKey<T>`] is the type-level name through
//!   which consumers ask for an interface: `InterfaceKey::<dyn Trait>::get(&obj)`.
//! - [`FlexObject`] is implemented by objects that can expose interfaces.  Instead of
//!   returning an erased value, a provider is handed an [`InterfaceRequest`] describing
//!   the interface being asked for, and fills it in if it can.  This is the same
//!   "provide/request" shape as the standard library's `core::error::Request`, and it
//!   is what allows a borrowed `&T`/`&mut T` to be returned through a type-erased,
//!   object-safe method without allocation.
//! - [`ErrorReporter`] is the injected dependency used to report errors that the
//!   framework catches and consumes rather than propagating.
//!
//! ## Shared and exclusive access
//!
//! Some interfaces are long-lived, shared services (for example the interfaces of a
//! build context, which is shared by every node in a subtree); these are provided by
//! shared reference through [`FlexObject::provide`] and obtained with
//! [`InterfaceKey::get`].  Others are transient *sinks* that a node writes into during
//! `complete` or `render`; these are provided by exclusive reference through
//! [`FlexObject::provide_mut`] and obtained with [`InterfaceKey::get_mut`].  An object
//! decides which kind of access each of its interfaces needs; a consumer must ask the
//! matching way.
//!
//! # Components
//!
//! There is no generic "component" type in Retrace, but the common pattern is that a
//! component is an *object* with an `at` method that installs an instance of the
//! component in a given [`SiteRef`].
//!
//! They are objects, rather than functions, so that you can use their constructors to
//! provide their dependencies in the most idiomatic way possible.
//!
//! You will therefore define components using structs, but it's important to remember
//! that they are node *factory* types, not node types, and they must not carry per-node
//! state.
//!
//! Even though there is no generic "component" type, there are traits for specific
//! types of components that follow this pattern (see [`EncapsulatedComponent`]).
//!
//! As part of its implementation, a component will have:
//! - A [`Node`] implementation that represents instances of the component in
//!   [`SiteRef`]s.
//! - A control interface that is returned when the component is used in a UI. The
//!   control interface is returned by the component's `at` method, and is usually a
//!   an `Arc<dyn ...>` reference to the node itself.
//!   Components that really offer no control interface should return nothing.
//!   The control interface is used by the build procedure that uses the component,
//!   to set properties and children.
//! - Often, some per-instance state.  This should also be stored in the node.
//! - A component struct that implements the component itself.  This is like a factory
//!   that populates [`SiteRef`]s with instances of the component node.
//!
//! Retrace provides some common traits and types to facilitate component
//! development.  To implement a component using these facilities, define the component's
//! instance struct and implement [`ComponentImpl`] for it.  The struct must have a
//! [`ComponentBase`] that the `base` method returns.  Every `ComponentImpl` is a
//! [`Node`] whose lifecycle methods are the trait's `*_impl` methods; their defaults
//! delegate to the [`ComponentBase`], which calls [`ComponentImpl::build`] and
//! [`ComponentImpl::archive`] as necessary.  An instance may override any `*_impl`
//! method to customize its handling.
//!
//! If the component's at method returns a control interface, it should be an `Arc` that
//! contains either the instance struct itself or a trait object that the instance struct
//! implements.
//!
//! # Property values
//!
//! [`PropValue`] is the dynamically typed value that is set on a control's properties
//! and reported back from its inputs.  It is shared by the control interfaces and the
//! [element protocol](#the-element-protocol), so that the same value type travels from a build
//! procedure all the way to the presenter.
//!
//! # Application state and refreshes
//!
//! Most of a Retrace UI's state lives in its controls: an input knows its value, a
//! selection group what is selected.  A build procedure reads that state where it needs
//! it, and since the controls can be created in any order (the order in which they are
//! *rendered* is the order of their sites), it can always read a control before it
//! builds whatever depends on it.
//!
//! State that no control holds, like a count of clicks, has to be kept by the
//! application.  When the build procedure changes it, whatever was already built from
//! the old value is out of date, so the UI has to be built again.  [`refresh_lock`]
//! makes that automatic: it locks the state for the build, and if the build changes
//! it (through [`RefreshLock::as_changed`]), it asks for another build when it is
//! unlocked.
//!
//! # The layout area
//!
//! A build context may expose a [`SizedLayoutContext`] through its [`FlexObject`]: the
//! observable size of the user-determined layout area that the context is a part of, such as a window or a
//! pane that the user sizes.  It is not the area available to the control
//! being built.  Build procedures use it to choose responsive breakpoints.
//!
//! # The element protocol
//!
//! Retrace defines a generic native-language protocol (as opposed to a wire
//! protocol) that can be used to define and respond to an "element-based" user
//! interface.
//!
//! "Element-based" means that it can conceptually be thought of as HTML-DOM-like, but it
//! does not need to be implemented with HTML and it does not rely on HTML elements.
//!
//! In an element-based UI as defined by this protocol:
//!
//! - An *app*'s UI is a tree of elements, each with a unique integer ID.  The root,
//!   with ID 0 ([`TARGET_ID_ROOT`]), is provided by the presenter;
//! - The items in the root's main slot are the app's *windows*.  A presenter that can
//!   show several windows shows each in a window of its own; one that can't (in a
//!   terminal, say) shows them stacked, and only the topmost one receives input.  Either
//!   way, the application controls its windows and dialogs through the content of the
//!   root;
//! - An automatic layout algorithm is applied to position elements in the UI;
//! - Elements have properties that can be set to control their appearance and
//!   behaviour;
//! - Elements can capture and report user input.
//!
//! The protocol is completely independent of the Retrace UI-building framework.  The
//! [element support](#element-based-uis) links the two together and provides support for building Retrace UIs that can target any *presenter* that
//! implements this protocol.
//!
//! The roles in the protocol are:
//!
//! - The **presenter** implements [`ElementUiHost`], [`ElementAppConnection`],
//!   [`ElementAppUpdateSink`], and [`ElementContentSink`].  It owns the windows and
//!   the element trees, and delivers input.
//! - The **application** implements [`ElementAppHandler`] (and, when it has content to
//!   send, [`ElementContentProvider`]).  It decides what elements exist and how they
//!   respond to input.
//!
//! # Element-based UIs
//!
//! Retrace supports building UIs that can target any implementation of the
//! [element protocol](#the-element-protocol).
//!
//! The pieces are:
//!
//! - [`RetraceElementAppHandler`]: an [`ElementAppHandler`] that presents a
//!   [`WindowRenderer`] as an app: the renderer builds the app's root window, whose
//!   content is the app's windows.  It owns the root site ([`RootSite`]) and the app context, and turns presenter
//!   callbacks into node
//!   lifecycle calls.
//! - [`ElementAppContext`]: the interface that every build context in an
//!   element-based UI provides (`InterfaceKey::<dyn ElementAppContext>::get(ctx)`),
//!   through which element nodes allocate IDs, register for input, and request
//!   refreshes.
//! - [`ElementNodeBase`] and [`ElementNodeImpl`]: the [`Node`] implementation for
//!   elements, in the same delegation shape as [components](#components).  An element node is a struct that owns an `ElementNodeBase`, implements
//!   `ElementNodeImpl`, and declares `#[delegate_trait(ElementNodeImplDelegate)]`; blanket
//!   implementations then make it a `Node`, the [`ElementControl`] returned when the
//!   element is added to the UI, and the [`ElementInputHandler`] for the element.
//!   [`DisplayOnlyElementNode`] is the ready-made node for display-only elements.
//! - The interfaces that element nodes obtain from their contexts:
//!   [`ElementAppUpdateSink`] from the [`CompletionContext`] passed to `complete`
//!   (with `get_mut`), and [`ElementContentSink`] from the render target passed to
//!   `render` (with `get_mut`).
//!
//! ## How input and refreshes flow
//!
//! When an element node is first completed it allocates an element ID from the app
//! context and registers itself (as an [`ElementInputHandler`]) for that ID.  The
//! presenter delivers input to the app handler by element ID, and the handler passes
//! it straight to the node, which runs the [`ElementNodeImpl`] hook, records the event
//! for [`has_event`](ElementControl::has_event) if it is being listened for, and then
//! fires the refresh listener of its build context so that the build that owns the
//! element runs again.
//!
//! A build context inside an element slot refreshes by asking the app context to
//! refresh that element's slot.  Refresh requests are collected and processed at the end
//! of the current presenter callback, or, when the request comes from elsewhere, after
//! the presenter answers a [ping](ElementAppConnection::ping) of the app root with
//! an [`INPUT_PONG`] event.  Processing a request completes
//! the targeted slot (or the root) and sends the new content to the presenter if it
//! changed.
//!
//! ## The presenter's sinks
//!
//! Nothing is buffered on the way to the presenter.  The [`ElementAppUpdateSink`]
//! that the presenter passes to a handler call is handed to every node completed during
//! that call, through the completion context it is completed in: an element node obtains it with
//! `InterfaceKey::<dyn ElementAppUpdateSink>::get_mut(cx)` and writes its updates
//! straight to it.  When a slot's content has changed, the slot is given to the sink as a
//! [`SiteContent`], and the [`ElementContentSink`] that the presenter supplies to read it
//! becomes the [`ElementRenderTarget`] that the slot's nodes render into.
//!
//! # Standard controls
//!
//! Each kind of standard control is described by two traits:
//!
//! - A *component* trait (for example [`ButtonComponent`]) with an `at` method that
//!   places the control at a [`SiteRef`] in the UI, creating a new node there or
//!   reusing the one that is already there.  A component object implements exactly one
//!   of these traits; a *design system* is a collection of such objects, one for each
//!   kind of control, which build procedures call.  Build procedures may run on any
//!   thread, so components are `Send + Sync`.
//! - A *control* trait (for example [`ButtonControl`]) that `at` returns, through which
//!   the build procedure fills in the control's slots, reads input, and adjusts its
//!   presentation for the rest of the build.  Every control trait extends
//!   [`DisplayControl`], the property-setting interface that is all the display-only
//!   components (icons, displays, and formatters) return.
//!
//! [`InertComponent`] implements every component trait as a component that does
//! nothing: it leaves the site alone and returns an [`InertControl`], which implements
//! every control trait inertly (its slots are the inert position, [`InertLocation`], it
//! never reports input, and settings are ignored).  These stand in for the controls that
//! a design system doesn't implement.
//!
//! Every control trait has a blanket implementation for
//! [`DelegateProvider`](delegate_trait::DelegateProvider)s whose target implements it,
//! so a control's node can be a `#[delegate_trait(..)]` struct whose delegate target
//! supplies the control interface.
//!
//! The [standard elements](#standard-elements) implement these traits with the element
//! protocol, and so work with any element presenter that supports the standard element
//! interfaces.
//!
//! [`StandardDS`] is the standard design system: one object offering every standard
//! control, which build procedures take as `&dyn StandardDS`.  A design system is an
//! aggregate of component objects; [`StandardDSComponents`] holds the standard ones,
//! and any type that provides it (see [`StandardDSProvider`]) is a `StandardDS`.
//!
//! If an application isn't very small, then it should generally define its own design
//! system, which will often be an extension of the standard one: a type that provides
//! the standard components plus the application's own.
//!
//! ## Conventions
//!
//! - The `site` parameter of every `at` method is where the control goes.
//! - A `style` selects among the kinds of control of that type that the presenter
//!   supports.  Which values are meaningful depends on the presenter in use.  Styles are
//!   `&'static str` because they are never dynamically constructed.
//! - An `id` identifies an interactive control to the presenter (for automation,
//!   accessibility, and so on).  Controls within a composite control may have IDs that
//!   are derived from it.
//! - Slot accessors on a control (for example `label`) return the [`SiteRef`] of
//!   that part of the control, which belongs to the control's node and stays valid for
//!   as long as the control does.  Slots that a particular style doesn't display can be
//!   left empty or filled; the content simply won't be shown.
//! - `is_changed` and similar queries report user input received during the previous UI
//!   iteration.  For an action, such as a button click or an expander toggle, calling
//!   such a query is also what enables it: a control whose action isn't read will
//!   usually be presented as disabled.  Input controls always accept input, since
//!   their values must always be up to date.
//!
//! ## Example
//!
//! A build procedure written against the standard design system, so that it works with
//! any implementation of it:
//!
//! ```
//! use retrace_core::StandardDS;
//! use retrace_core::SiteRef;
//!
//! fn name_form(site: SiteRef, ds: &dyn StandardDS, name: &mut String) {
//!     let form = site.fragment();
//!
//!     let input = ds.string_input(form.next(), "text", "name", true, "");
//!     input.label().text("Name");
//!     if input.is_changed() {
//!         *name = input.value();
//!     }
//!
//!     let ok = ds.button(form.next(), "primary", "ok");
//!     ok.label().text("OK");
//!     ok.set_enabled(!name.is_empty());
//!     if ok.is_clicked() {
//!         println!("Hello, {name}!");
//!     }
//! }
//! ```
//!
//! # Standard elements
//!
//! Retrace implements the standard controls with element nodes.  These work with any element presenter that supports the standard element interfaces
//! described here.  Each component is a unit struct (for example
//! [`ElementButtonComponent`]) implementing the corresponding standard component trait;
//! its `at` method places an element node at the site, reusing the node already there
//! when it has the same interface, style, and identity, and returns the node as the
//! standard control.
//!
//! ## The standard element interfaces
//!
//! The interface names, property names, and slot names that these components use are
//! the contract with the presenter.  They are published as constants so that presenters
//! can refer to them.  The input that the interactive elements listen for is the
//! standard input of the protocol (the `INPUT_*` constants); presenters need no special
//! event names.
//!
//! | Interface | Props | Slots | Input |
//! |---|---|---|---|
//! | [`icon`](IFACE_ICON) | | | |
//! | [`display`](IFACE_DISPLAY) | | | |
//! | [`stringFormatter`](IFACE_STRING_FORMATTER) | `value` | | |
//! | [`numberFormatter`](IFACE_NUMBER_FORMATTER) | `value` | | |
//! | [`window`](IFACE_WINDOW) | `title` | main | [`INPUT_CLICK`], [`INPUT_REMOVE`] (a request to close it), messages ([`MSG_KEY`]) |
//! | [`container`](IFACE_CONTAINER) | | `title`, main | |
//! | [`image`](IFACE_IMAGE) | `src` | `description`, `alt` | |
//! | [`list`](IFACE_LIST) | | main | |
//! | [`pagenum`](IFACE_PAGE_NUM) | `id`, `pageCount`, `pageNumber`, `enabled` | `currentPage`, `prevPage`, `nextPage` | [`INPUT_VALUE`] (the new page number) |
//! | [`expander`](IFACE_EXPANDER) | `id`, `expanded`, `enabled` | `label`, `description`, main | [`INPUT_EXPAND`], [`INPUT_COLLAPSE`] |
//! | [`button`](IFACE_BUTTON) | `id`, `enabled` | `label`, `badge`, `icon`, `description` | [`INPUT_CLICK`] |
//! | [`booleanInput`](IFACE_BOOLEAN_INPUT) | `id`, `required`, `value`, `enabled` | `label`, `description`, `help`, `error` | [`INPUT_VALUE`] |
//! | [`numberInput`](IFACE_NUMBER_INPUT) | `id`, `required`, `value`, `minValue`, `maxValue`, `enabled` | `label`, `description`, `help`, `error` | [`INPUT_VALUE`] |
//! | [`stringInput`](IFACE_STRING_INPUT) | `id`, `required`, `value`, `enabled` | `label`, `description`, `help`, `error`, `placeholder` | [`INPUT_VALUE`] |
//! | [`selection+`](IFACE_SELECTION_GROUP) | | `label`, `icon`, `description`, main (the options) | |
//! | [`container+`](IFACE_CONTAINER_GROUP) | | `label`, `icon`, `description`, main (the containers: `container` elements in the group's style) | |
//! | [`expander+`](IFACE_EXPANDER_GROUP) | | `label`, `icon`, `description`, main (the expanders: `expander` elements in the group's style) | |
//! | [`button+`](IFACE_BUTTON_GROUP) | | `label`, `icon`, `description`, main (the buttons: `button` elements in the group's style) | |
//! | [`selection`](IFACE_SELECTION) | `id`, `required`, `value`, `enabled` | `label`, `icon`, `description`, `help`, `error` | [`INPUT_VALUE`] |
//!
//! The `style` of every element is the style passed to `at`; the children of a group
//! (an interface ending in `+`) have the group's style.  A group works like a container
//! whose main slot holds its children, each identified by a key.  The group's ID isn't
//! sent to the presenter; the `id` of each child that has one is the group's ID and the
//! child's key (an option's value), separated by a hyphen.
//!
//! The options of a selection group each work like a Boolean input.  Unless the group
//! allows multiple selections, when the user selects an option, the group turns the
//! others off in the build that follows, and sends that to the presenter.  The
//! presenter only has to show the options' values, and report the user's changes to
//! them.  Values the application sets are left as they are.  An expander group works the
//! same way with its expanders: unless the group allows multiple expansions, when the
//! user expands one, the group collapses the others.
//!
//! # Example: a miniature presenter
//!
//! A complete miniature presenter: a build context that records refresh requests, a
//! completion context, and a render target that collects text.
//!
//! ```
//! use std::error::Error;
//! use std::sync::Arc;
//! use retrace_core::*;
//!
//! // ---- A tiny presenter ------------------------------------------------------
//!
//! struct Ctx;
//! impl FlexObject for Ctx {}
//! impl BuildContext for Ctx {
//!     // This presenter only rebuilds when it's told to, so its listener does nothing.
//!     fn refresh_listener(&self) -> Arc<dyn Listener> { InertCallback::arc() }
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
//! fn build(site: SiteRef, items: &[&str], selected: &str) {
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
//! build(root.site(), &["a", "b"], "x");
//! assert!(root.complete(&mut cx));
//! let mut out = Output::default();
//! root.render(&mut out);
//! assert_eq!(out.0, "Items:|a|b|selected x|");
//!
//! // Rebuilding with the same input changes nothing, so nothing needs rendering.
//! build(root.site(), &["a", "b"], "x");
//! assert!(!root.complete(&mut cx));
//!
//! // Reordering keyed children is detected and re-rendered.
//! build(root.site(), &["b", "a"], "x");
//! assert!(root.complete(&mut cx));
//! let mut out = Output::default();
//! root.render(&mut out);
//! assert_eq!(out.0, "Items:|b|a|selected x|");
//! ```

mod components;
mod core;
mod element;
mod element_state;
mod flex;
mod inerts;
mod layout_context;
mod mutex_refresh;
mod observables;
mod prop_value;
mod protocol;
mod standard_controls;

pub use components::*;
pub use core::*;
pub use element::*;
pub use flex::*;
pub use inerts::*;
pub use layout_context::*;
pub use mutex_refresh::*;
pub use observables::*;
pub use prop_value::*;
pub use protocol::*;
pub use standard_controls::*;
