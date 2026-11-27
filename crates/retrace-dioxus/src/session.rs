//! A running app: the application's handler and its elements, driven by the view
//! that presents it.
//!
//! See the crate documentation for an overview.

use std::cell::{Cell, RefCell};
use std::error::Error;
use std::fmt;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use dioxus::prelude::*;
use futures_channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use futures_util::StreamExt;
use retrace_core::{
    ElementAppConnection, ElementAppHandler, ElementAppUpdateSink, ElementId, ErrorReporter,
    INPUT_PONG, LayoutArea, TARGET_ID_ROOT,
};

use crate::assets::{APP_CLASS, APP_STYLE, AssetsRef, InstalledAssets};
use crate::element::{ElementRef, InputRouter, RetraceElement};
use crate::index::{ElementIndex, IndexUpdater, RendererMap};

//=============================================================================
// Messages and the connection
//=============================================================================

/// A message to an [`AppSession`] from outside the UI: what the application's
/// connection sends, from any thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Message {
    /// Send [`INPUT_PONG`] from the element.
    Ping(ElementId),
    /// Close the app.
    Close,
}

/// The [`ElementAppConnection`] given to the application: it queues messages for the
/// session, which handles them on the thread that runs Dioxus.
struct AppConnection(UnboundedSender<Message>);

impl ElementAppConnection for AppConnection {
    fn close(&self) {
        let _ = self.0.unbounded_send(Message::Close);
    }

    fn ping(&self, target_id: ElementId) {
        let _ = self.0.unbounded_send(Message::Ping(target_id));
    }
}

//=============================================================================
// The session
//=============================================================================

/// The state of a running app, shared by its session handles and its elements.
struct SessionShared {
    /// The application's handler; `None` once the app is closed.
    handler: RefCell<Option<Box<dyn ElementAppHandler>>>,
    index: RefCell<ElementIndex>,
    error_reporter: Arc<dyn ErrorReporter>,
    on_close: Option<Arc<dyn Fn() + Send + Sync>>,
    /// The stylesheets and scripts that [`AppView`] installs.
    assets: AssetsRef,
    sender: UnboundedSender<Message>,
    /// The receiving end of the connection's messages, until [`AppView`] takes it.
    receiver: RefCell<Option<UnboundedReceiver<Message>>>,
    created: Cell<bool>,
    closed: Cell<bool>,
}

impl SessionShared {
    /// Call the application's handler with an update sink for the elements.  Nothing
    /// happens once the app is closed; a call made from inside one of the handler's own
    /// calls is reported and dropped.
    fn with_handler(
        &self,
        what: &str,
        f: impl FnOnce(&mut dyn ElementAppHandler, &mut dyn ElementAppUpdateSink),
    ) {
        let Ok(mut handler) = self.handler.try_borrow_mut() else {
            self.error_reporter.report(what, &HandlerBusy);
            return;
        };
        if let Some(handler) = handler.as_mut() {
            f(&mut **handler, &mut IndexUpdater(&self.index));
        }
    }
}

impl InputRouter for SessionShared {
    fn route_input(
        &self,
        deliver: &mut dyn FnMut(&mut dyn ElementAppHandler, &mut dyn ElementAppUpdateSink),
    ) {
        self.with_handler("Delivering input", deliver);
    }

    fn element(&self, id: ElementId) -> Option<ElementRef> {
        self.index.borrow().get(id)
    }
}

/// The error reported when the application's handler is called while it is already
/// busy: when an element reports input while it is being updated, for example.
#[derive(Debug)]
struct HandlerBusy;

impl fmt::Display for HandlerBusy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the app handler is already busy")
    }
}

impl Error for HandlerBusy {}

/// A running app: the application's handler and the elements it created.
///
/// [`AppView`] presents a session, and drives it with the size of the area it is given
/// and the messages from the application's connection.  A session can also be driven
/// directly, which is how the crate is tested.  It lives on the thread that runs Dioxus.
/// Two handles are equal when they refer to the same session.
#[derive(Clone)]
pub struct AppSession(Rc<SessionShared>);

impl PartialEq for AppSession {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl AppSession {
    /// A session for `handler`, whose elements are rendered by `renderers`.
    pub(crate) fn new(
        handler: Box<dyn ElementAppHandler>,
        renderers: Arc<RendererMap>,
        error_reporter: Arc<dyn ErrorReporter>,
        on_close: Option<Arc<dyn Fn() + Send + Sync>>,
        assets: Arc<InstalledAssets>,
    ) -> Self {
        let (sender, receiver) = unbounded();
        Self(Rc::new_cyclic(|session: &Weak<SessionShared>| {
            let router: Weak<dyn InputRouter> = session.clone();
            SessionShared {
                handler: RefCell::new(Some(handler)),
                index: RefCell::new(ElementIndex::new(renderers, error_reporter.clone(), router)),
                error_reporter,
                on_close,
                assets: AssetsRef(assets),
                sender,
                receiver: RefCell::new(Some(receiver)),
                created: Cell::new(false),
                closed: Cell::new(false),
            }
        }))
    }

    /// The root element, whose main slot holds the app's windows.
    pub fn root(&self) -> ElementRef {
        self.0.index.borrow().root().clone()
    }

    /// The element with ID `id`: the root, or the element that the application created
    /// with that ID most recently.
    pub fn element(&self, id: ElementId) -> Option<ElementRef> {
        self.0.index.borrow().get(id)
    }

    /// Whether the app has been created.
    pub fn is_created(&self) -> bool {
        self.0.created.get()
    }

    /// Whether the app has been closed.
    pub fn is_closed(&self) -> bool {
        self.0.closed.get()
    }

    /// Create the app, with its root `layout_area`: the application renders its initial
    /// UI.  Once the app is created, this reports a resize instead.
    pub fn create(&self, layout_area: Option<LayoutArea>) {
        if self.0.created.replace(true) {
            self.resize(layout_area);
            return;
        }
        let connection = Arc::new(AppConnection(self.0.sender.clone()));
        self.0.with_handler("Creating the app", |handler, sink| {
            handler.handle_create(connection, sink, &layout_area)
        });
    }

    /// Report a new size of the root.
    pub fn resize(&self, layout_area: Option<LayoutArea>) {
        self.0.with_handler("Resizing the app", |handler, sink| {
            handler.handle_resize(TARGET_ID_ROOT, sink, &layout_area)
        });
    }

    /// Handle a message from the application's connection.
    pub fn handle(&self, message: Message) {
        match message {
            Message::Ping(target_id) => self.0.with_handler("Answering a ping", |handler, sink| {
                handler.handle_input_event(target_id, sink, INPUT_PONG)
            }),
            Message::Close => self.close(),
        }
    }

    /// Close the app: the handler is dropped, the UI is cleared, and the host's close
    /// callback, if any, is called.
    pub fn close(&self) {
        if self.0.closed.replace(true) {
            return;
        }
        if let Some(mut handler) = self.0.handler.borrow_mut().take() {
            handler.handle_drop();
        }
        self.0.index.borrow_mut().clear();
        if let Some(on_close) = &self.0.on_close {
            on_close();
        }
    }

    /// Handle the connection's messages as they arrive, until the app is closed.  A
    /// message that arrives more than once in a batch is handled once, so that pings
    /// are answered with a single pong.
    async fn run_messages(self, mut receiver: UnboundedReceiver<Message>) {
        let mut batch = Vec::new();
        while let Some(message) = receiver.next().await {
            batch.push(message);
            while let Ok(message) = receiver.try_recv() {
                if !batch.contains(&message) {
                    batch.push(message);
                }
            }
            for message in batch.drain(..) {
                self.handle(message);
            }
            if self.is_closed() {
                break;
            }
        }
    }
}

/// Presents an [`AppSession`] in the area it is given, which it fills.
///
/// The app is created once the size of the area is known, in pixels, and told whenever
/// it changes; the messages from the application's connection are handled as they
/// arrive.  The stylesheets and scripts installed in the host are put in the
/// document's head, and the app is hidden until they have loaded (but classic scripts).
/// The document's [DOM event channel](crate::dom_events) is open while it is mounted.
#[component]
pub fn AppView(session: AppSession) -> Element {
    // The installed assets, for this document and any other the app opens.
    let assets = use_context_provider(|| session.0.assets.clone());
    use_hook(|| {
        if let Some(receiver) = session.0.receiver.borrow_mut().take() {
            let session = session.clone();
            spawn(async move {
                session.run_messages(receiver).await;
                // On the desktop, the app's window closes with the app.
                #[cfg(feature = "desktop")]
                crate::desktop::close_window();
            });
        }
    });
    // The document's channel for the DOM events that widgets report.
    crate::dom_events::use_dom_events(&session.root());
    let resized = session.clone();
    rsx! {
        {assets.0.render()}
        div {
            class: APP_CLASS,
            style: APP_STYLE,
            onresize: move |event: Event<ResizeData>| {
                if let Ok(size) = event.data().get_content_box_size() {
                    resized
                        .create(Some(LayoutArea {
                            width: size.width,
                            height: size.height,
                        }));
                }
            },
            RetraceElement { element: session.root() }
        }
    }
}
