//! Retrace UI element protocol.
//!
//! This module defines a generic native-language protocol (as opposed to a wire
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
//! The protocol defined in this module is completely independent of the Retrace
//! UI-building framework.  The [`element`](crate::element) module links the two together
//! and provides support for building Retrace UIs that can target any *presenter* that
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

use std::sync::Arc;

use crate::core::TextContentSink;
use crate::prop_value::PropValue;

//=============================================================================
// Input event / value names
//=============================================================================

/// Event sent in response to [`ElementAppConnection::ping`].
pub const INPUT_PONG: &str = "!";
/// The element was clicked or activated.
pub const INPUT_CLICK: &str = "c";
/// The element was double-clicked.
pub const INPUT_DOUBLE_CLICK: &str = "d";
/// The element gained focus.
pub const INPUT_FOCUS: &str = "f+";
/// The element lost focus.
pub const INPUT_BLUR: &str = "f-";
/// A context menu was requested on the element.
pub const INPUT_CONTEXT_MENU: &str = "&";
/// Request to delete/remove/close the element.
pub const INPUT_REMOVE: &str = "x";
/// Request to expand the element.
pub const INPUT_EXPAND: &str = "+";
/// Request to collapse the element.
pub const INPUT_COLLAPSE: &str = "-";
/// Move left / up / toward the start.
pub const INPUT_MOVE_LEFT: &str = "<<";
/// Move right / down / toward the end.
pub const INPUT_MOVE_RIGHT: &str = ">>";

/// The name of "the value of the element", as reported through
/// [`ElementAppHandler::handle_input_value`] by input controls.
pub const INPUT_VALUE: &str = "=";

//=============================================================================
// Slots and IDs
//=============================================================================

/// The name of the main content slot of an element.  In the app's root, it holds the
/// windows.
pub const SLOT_MAIN: &str = "";

/// UIs are built from "elements", and each element has an integer ID of this type.
/// ID 0 ([`TARGET_ID_ROOT`]) is the root element of the app, which the presenter
/// provides.  The application assigns the IDs of the elements it creates.
///
/// Note that presenters will use element IDs as array indexes, so they are expected to
/// be small integers, tightly packed and reused where possible.
pub type ElementId = u32;

/// The element ID of the app's root element, which the presenter provides.  The items
/// in its main slot are the app's windows.
pub const TARGET_ID_ROOT: ElementId = 0;

//=============================================================================
// Host and handler
//=============================================================================

/// The entry interface that an application uses to present its UI to the user.
pub trait ElementUiHost {
    /// Run an application.
    ///
    /// This creates or connects to the main application window and processes the UI,
    /// driving `app_handler` with the app's lifecycle and input.  The host takes
    /// ownership of the handler, and calls it only from the thread that processes the
    /// UI.  Whether this call blocks until the application is done, or returns
    /// immediately and processes the UI elsewhere, depends on the host.
    fn run(&self, app_handler: Box<dyn ElementAppHandler>);
}

/// An app handler defines an application's user interface, by implementing lifecycle
/// and input-processing methods.  Its UI is what it puts in the app's root element: its
/// windows, and their content.
///
/// All methods but [`handle_create`](Self::handle_create) have default no-op
/// implementations, so that backward compatibility can be maintained when new features
/// are added via new methods.
///
/// A handler is owned by the presenter and may be driven from whatever thread the
/// presenter uses, hence `Send`.
pub trait ElementAppHandler: Send {
    /// Handle the creation of the app by rendering its initial UI.
    ///
    /// * `connection` is the long-lived connection to the app.  It can be remembered and
    ///   used asynchronously.
    /// * `update_sink` should be used to render the app's UI.  It is only valid for the
    ///   duration of this call.
    fn handle_create(
        &mut self,
        connection: Arc<dyn ElementAppConnection>,
        update_sink: &mut dyn ElementAppUpdateSink,
    );

    /// Called when the app is closed.
    fn handle_drop(&mut self) {}

    /// Handle an event notification sent from an element.
    ///
    /// * `update_sink` should be used to make changes to the UI in response to the
    ///   event.  It is only valid for the duration of this call.
    /// * `name` is the name of the event.  It may be one of the `INPUT_*` constants, or a
    ///   custom event name.
    fn handle_input_event(
        &mut self,
        target_id: ElementId,
        update_sink: &mut dyn ElementAppUpdateSink,
        name: &str,
    ) {
        let _ = (target_id, update_sink, name);
    }

    /// Called when a value related to an element is changed via the UI (*not* when it
    /// is changed by the application).
    ///
    /// * `update_sink` should be used to make changes to the UI in response to the
    ///   event.  It is only valid for the duration of this call.
    /// * `name` is the name of the value.  This is [`INPUT_VALUE`] to indicate the "value
    ///   of the element" for the element input controls.
    fn handle_input_value(
        &mut self,
        target_id: ElementId,
        update_sink: &mut dyn ElementAppUpdateSink,
        name: &str,
        value: &PropValue<'_>,
    ) {
        let _ = (target_id, update_sink, name, value);
    }

    /// Called when the size of the element changes, if the element reports size changes
    /// (most don't).
    ///
    /// * `update_sink` should be used to make changes to the UI in response to the
    ///   event.  It is only valid for the duration of this call.
    fn handle_resize(
        &mut self,
        target_id: ElementId,
        update_sink: &mut dyn ElementAppUpdateSink,
        name: &str,
        width: f64,
        height: f64,
    ) {
        let _ = (target_id, update_sink, name, width, height);
    }
}

//=============================================================================
// Presenter-side interfaces
//=============================================================================

/// This connection is provided to the [`handle_create`](ElementAppHandler::handle_create)
/// method of an app handler when the app is created.  It is a long-lived, thread-safe
/// object.  It remains valid as long as a reference to it is held, although calling it
/// after the app is closed will not necessarily have any effect.
pub trait ElementAppConnection: Send + Sync {
    /// Close the app: all of its windows, and any resources associated with it.  To
    /// close one window, remove it from the root instead.
    ///
    /// In environments where the application does not control its own exit, this will
    /// have no effect.
    fn close(&self);

    /// Ping the identified element.  An event with name [`INPUT_PONG`] will be sent back
    /// from the targeted element as soon as possible after this call.  This is used to
    /// asynchronously trigger updates to the UI.
    ///
    /// If multiple pings are sent to the same element before a pong is dispatched, then a
    /// single pong will be sent to respond to all of them at once.
    fn ping(&self, target_id: ElementId);
}

/// This interface is used to update the UI content of an app.  It is a short-lived
/// interface that is only valid during the handler method that it's passed to, and is
/// written to by everything that completes during that call.
///
/// Each element in the tree is identified by an integer `target_id`.  Target `0`
/// ([`TARGET_ID_ROOT`]) is the app's root element, which the presenter provides: the
/// application doesn't create it, and fills its main slot with the app's windows.
pub trait ElementAppUpdateSink {
    /// Create a new element with ID `target_id`.
    ///
    /// If an element with ID `target_id` already exists, then it is disassociated from
    /// the ID, but will remain in the UI until it is replaced or dropped.
    ///
    /// The type of an element is determined by its required "interface" (`iface`) and
    /// "style" (`style`).
    ///
    /// * `target_id`: the target ID for the new element.  It must not be
    ///   [`TARGET_ID_ROOT`]: the root is the presenter's.
    /// * `iface`: the name of the element's interface.  This determines the types of
    ///   interactions that the element can support.  The set of supported interfaces is
    ///   independent of this protocol.  Applications should know which kinds of
    ///   interfaces their targeted presenter supports.
    /// * `style`: the name of the element's style.  This selects a presentation from
    ///   among all of the types of element that support `iface`.  The set of supported
    ///   styles is independent of this protocol.  Applications should know which kinds of
    ///   styles their targeted presenter supports for each interface.
    fn create_element(&mut self, target_id: ElementId, iface: &str, style: &str);

    /// Set the listeners for the element at `target_id`.
    ///
    /// `events` are the event/value names to listen for.  These can be any of the
    /// `INPUT_*` constants or other names.  It is not an error to set listeners for
    /// undefined events.  Those events will simply not be sent.
    fn set_element_listeners(&mut self, target_id: ElementId, events: &[&str]);

    /// Set a property of the element at `target_id`.
    fn set_element_prop(&mut self, target_id: ElementId, name: &str, value: &PropValue<'_>);

    /// Update the content of the element at `target_id`.  Use [`TARGET_ID_ROOT`] and
    /// [`SLOT_MAIN`] to set the app's windows.
    ///
    /// * `slot_name`: the name of the slot to update in the element.  The "main" content
    ///   slot, which most container elements support, is [`SLOT_MAIN`].
    /// * `content`: the provider for the new content.  It is only used inside this call.
    fn set_element_slot(
        &mut self,
        target_id: ElementId,
        slot_name: &str,
        content: &mut dyn ElementContentProvider,
    );
}

/// An interface that can be called to read out content for an element.
pub trait ElementContentProvider {
    /// Write the content, one element or text string at a time, into `sink`.
    fn get_element_content(&mut self, sink: &mut dyn ElementContentSink);
}

/// When the content of an element is updated, this interface is used to receive the new
/// content, one element or text string at a time.
///
/// It extends [`TextContentSink`], so a render target that offers it can also serve the
/// standard text nodes.
pub trait ElementContentSink: TextContentSink {
    /// Append the element with ID `target_id` to the content.
    fn add_element(&mut self, target_id: ElementId);
}
