//! The host: the registry of element factories, and the launcher of apps.
//!
//! See the crate documentation for an overview.

use std::rc::Rc;
use std::sync::Arc;

use dioxus::prelude::*;
use parking_lot::Mutex;
use retrace::{ElementAppHandler, ElementUiHost, ErrorReporter, IFACE_CONTAINER};

use crate::handler::{DioxusElementFactory, DioxusElementHandler};
use crate::index::FactoryMap;
use crate::session::{AppSession, AppView};
use crate::standard_containers::{ColElement, RowElement, StackElement};

/// The [`ElementUiHost`] for Dioxus: presents an application with Dioxus, on whatever
/// platform the application enables in its `dioxus` dependency (`desktop`, `web`, and
/// so on).
///
/// Before running, register a [`DioxusElementFactory`] for each exact `iface`/`style`
/// combination that the application uses, beyond the standard containers
/// (`container/row`, `container/col`, and `container/stack`; see
/// [the standard containers](crate#the-standard-containers)), which are registered
/// from the start.  An element without a factory is reported to the host's error
/// reporter and renders nothing.
///
/// [`run`](ElementUiHost::run) launches Dioxus with the app filling its window.  To put
/// a Retrace app inside a Dioxus UI of your own instead, make a [`session`](Self::session)
/// and present it with [`AppView`].
#[derive(Clone)]
pub struct DioxusAppUiHost {
    /// Shared with the sessions, and copied only if a factory is registered after one is
    /// made.
    factories: Arc<FactoryMap>,
    error_reporter: Arc<dyn ErrorReporter>,
    on_close: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl DioxusAppUiHost {
    /// Create a host that reports errors to `error_reporter`, with the standard
    /// containers registered.
    pub fn new(error_reporter: Arc<dyn ErrorReporter>) -> Self {
        let mut host = Self {
            factories: Arc::default(),
            error_reporter,
            on_close: None,
        };
        host.register(IFACE_CONTAINER, "row", |_: &str, _: &str| {
            Rc::new(RowElement) as Rc<dyn DioxusElementHandler>
        });
        host.register(IFACE_CONTAINER, "col", |_: &str, _: &str| {
            Rc::new(ColElement) as Rc<dyn DioxusElementHandler>
        });
        host.register(IFACE_CONTAINER, "stack", |_: &str, _: &str| {
            Rc::new(StackElement) as Rc<dyn DioxusElementHandler>
        });
        host
    }

    /// Register the factory for elements with the given `iface` and `style`, replacing
    /// any registered before.
    pub fn register(
        &mut self,
        iface: &str,
        style: &str,
        factory: impl DioxusElementFactory + 'static,
    ) {
        Arc::make_mut(&mut self.factories)
            .insert((iface.to_owned(), style.to_owned()), Arc::new(factory));
    }

    /// Call `on_close` when the application closes the app, after its handler is
    /// dropped: to close the window, say, which the host can't do on every platform.
    pub fn on_close(&mut self, on_close: impl Fn() + Send + Sync + 'static) {
        self.on_close = Some(Arc::new(on_close));
    }

    /// Make a session for `app_handler`, to present with [`AppView`].  It must be made
    /// on the thread that runs Dioxus.
    pub fn session(&self, app_handler: Box<dyn ElementAppHandler>) -> AppSession {
        AppSession::new(
            app_handler,
            self.factories.clone(),
            self.error_reporter.clone(),
            self.on_close.clone(),
        )
    }
}

/// What [`DioxusAppUiHost::run`] gives the app it launches: the host, and the handler
/// for its one session.
#[derive(Clone)]
struct Launch {
    host: Arc<DioxusAppUiHost>,
    handler: Arc<Mutex<Option<Box<dyn ElementAppHandler>>>>,
}

impl ElementUiHost for DioxusAppUiHost {
    /// Launch Dioxus, with the app filling the window.  Whether this returns depends on
    /// the platform.
    fn run(&self, app_handler: Box<dyn ElementAppHandler>) {
        let launch = Launch {
            host: Arc::new(self.clone()),
            handler: Arc::new(Mutex::new(Some(app_handler))),
        };
        // `new` is deprecated where no renderer is enabled, as it is in this crate: the
        // application's binary enables one.
        #[allow(deprecated)]
        let builder = LaunchBuilder::new();
        builder.with_context(launch).launch(LaunchedApp);
    }
}

/// The root component of an app launched by [`DioxusAppUiHost::run`]: the app's view,
/// filling the window.
#[allow(non_snake_case)]
fn LaunchedApp() -> Element {
    let launch = use_context::<Launch>();
    let session = use_hook(|| {
        let handler = launch
            .handler
            .lock()
            .take()
            .expect("the app is launched once");
        launch.host.session(handler)
    });
    rsx! {
        div { style: "position: fixed; inset: 0;",
            AppView { session }
        }
    }
}
