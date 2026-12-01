//! The host: the registry of renderers, and the launcher of apps.
//!
//! See the crate documentation for an overview.

use std::sync::Arc;

use dioxus::prelude::*;
#[cfg(not(feature = "desktop"))]
use parking_lot::Mutex;
use retrace_core::{
    ElementAppHandler, ElementUiHost, ErrorReporter, IFACE_BUTTON, IFACE_CONTAINER, IFACE_WINDOW,
};

use crate::assets::InstalledAssets;
use crate::index::RendererMap;
use crate::renderer::DioxusRetraceRenderer;
use crate::session::{AppSession, AppView};
use crate::standard_containers::{render_col, render_row, render_stack};
use crate::typography::{
    BUTTON_STYLE_LINK, CONTAINER_STYLE_LINK, TYPOGRAPHY_STYLES, render_link, render_link_button,
    render_typography,
};
use crate::windows::{render_layer, render_panel, render_popup};

/// The [`ElementUiHost`] for Dioxus: presents an application with Dioxus, on whatever
/// platform the application enables in its `dioxus` dependency (`desktop`, `web`, and
/// so on).
///
/// Before running, [`register`](DioxusAppRegistration::register) a renderer for each exact
/// `iface`/`style` combination that the application uses, beyond those registered from
/// the start: the standard containers (`container/row`, `container/col`, and
/// `container/stack`; see [the standard containers](crate#the-standard-containers)),
/// the [typographic containers](crate#the-typographic-containers), like
/// `container/para` and `container/link`, and the
/// [standard windows](crate#the-standard-windows).  An element without a renderer is
/// reported to the host's error reporter and renders nothing.
///
/// [`run`](ElementUiHost::run) launches Dioxus with the app filling its window.  To put
/// a Retrace app inside a Dioxus UI of your own instead, make a [`session`](Self::session)
/// and present it with [`AppView`].
#[derive(Clone)]
pub struct DioxusAppUiHost {
    /// Shared with the sessions, and copied only if a renderer is registered after one
    /// is made.
    renderers: Arc<RendererMap>,
    error_reporter: Arc<dyn ErrorReporter>,
    on_close: Option<Arc<dyn Fn() + Send + Sync>>,
    /// The stylesheets and scripts installed in every app, shared with the sessions
    /// like the renderers.
    assets: Arc<InstalledAssets>,
}

impl DioxusAppUiHost {
    /// Create a host that reports errors to `error_reporter`, with the standard
    /// containers, the typographic containers, and the standard windows registered.
    pub fn new(error_reporter: Arc<dyn ErrorReporter>) -> Self {
        let mut host = Self {
            renderers: Arc::default(),
            error_reporter,
            on_close: None,
            assets: Arc::default(),
        };
        host.register(IFACE_CONTAINER, "row", Arc::new(render_row));
        host.register(IFACE_CONTAINER, "col", Arc::new(render_col));
        host.register(IFACE_CONTAINER, "stack", Arc::new(render_stack));
        for (style, _) in TYPOGRAPHY_STYLES {
            host.register(IFACE_CONTAINER, style, Arc::new(render_typography));
        }
        host.register(IFACE_CONTAINER, CONTAINER_STYLE_LINK, Arc::new(render_link));
        host.register(
            IFACE_BUTTON,
            BUTTON_STYLE_LINK,
            Arc::new(render_link_button),
        );
        host.register(IFACE_WINDOW, "panel", Arc::new(render_panel));
        host.register(IFACE_WINDOW, "layer", Arc::new(render_layer));
        host.register(IFACE_WINDOW, "popup", Arc::new(render_popup));
        host
    }

    /// Call `on_close` when the application closes the app, after its handler is
    /// dropped: to close the window, say, which the host can't do on every platform.
    pub fn on_close(&mut self, on_close: impl Fn() + Send + Sync + 'static) {
        self.on_close = Some(Arc::new(on_close));
    }

    /// Launch Dioxus on the desktop, like [`run`](ElementUiHost::run), but with Dioxus's
    /// desktop configuration `config`, and the window builder `window`, rather than
    /// Dioxus's defaults: to give the window no menu bar, say, or start it maximized.
    /// This never returns.  It needs this crate's `desktop` feature.
    ///
    /// The root's initial properties configure the window as they do for `run`, on top
    /// of `window`: the root's [`title`](retrace_core::PROP_TITLE), if it has one, is the
    /// window's, and its [`size`](crate::PROP_SIZE), if it has one, is the initial size
    /// of the window's content area.  Otherwise, they are `window`'s.  `config`'s own
    /// window builder isn't used: `window` replaces it.
    #[cfg(feature = "desktop")]
    pub fn run_desktop(
        &self,
        app_handler: Box<dyn ElementAppHandler>,
        config: dioxus::desktop::Config,
        window: dioxus::desktop::WindowBuilder,
    ) -> ! {
        crate::desktop::launch(self.session(app_handler), Some((config, window)))
    }

    /// Make a session for `app_handler`, to present with [`AppView`].  It must be made
    /// on the thread that runs Dioxus.
    pub fn session(&self, app_handler: Box<dyn ElementAppHandler>) -> AppSession {
        AppSession::new(
            app_handler,
            self.renderers.clone(),
            self.error_reporter.clone(),
            self.on_close.clone(),
            self.assets.clone(),
        )
    }
}

/// What a component library registers in a host: the renderers of the elements it
/// supports, and the stylesheets and scripts they need.
///
/// [`DioxusAppUiHost`] implements it.  A component library's registration function takes
/// a `&mut dyn DioxusAppRegistration`, so that other implementations can collect what
/// it registers: the stylesheets and scripts it needs, to vendor them, say.
pub trait DioxusAppRegistration {
    /// Register the renderer of elements with the given `iface` and `style`, replacing
    /// any registered before.
    fn register(&mut self, iface: &str, style: &str, renderer: DioxusRetraceRenderer);

    /// Install the stylesheet at `href` in every app: it is put in the head of the app's
    /// document, and of any other document the app opens, like a desktop popup's.  The
    /// app is hidden until the installed stylesheets and ES modules have loaded, so that
    /// nothing shows unstyled.  Installing a stylesheet twice installs it once.
    ///
    /// `href` may be a Dioxus asset's string: [`DioxusAppUiHost`] installs it by its
    /// [`asset_url`](crate::asset_url), which is a URL even where the asset's string is
    /// a path in the filesystem, as it is on Windows when the app is run with
    /// `cargo run`.
    fn install_stylesheet(&mut self, href: &str);

    /// Install the script at `src` in every app, like
    /// [`install_stylesheet`](Self::install_stylesheet): as an ES module (with
    /// `type="module"`) if `module`, and otherwise as a classic script.  Installing a
    /// script twice installs it once.
    fn install_script(&mut self, src: &str, module: bool);
}

impl DioxusAppRegistration for DioxusAppUiHost {
    fn register(&mut self, iface: &str, style: &str, renderer: DioxusRetraceRenderer) {
        Arc::make_mut(&mut self.renderers).insert(iface, style, renderer);
    }

    fn install_stylesheet(&mut self, href: &str) {
        Arc::make_mut(&mut self.assets).add_stylesheet(href);
    }

    fn install_script(&mut self, src: &str, module: bool) {
        Arc::make_mut(&mut self.assets).add_script(src, module);
    }
}

impl ElementUiHost for DioxusAppUiHost {
    /// Launch Dioxus, with the app filling the window.  Whether this returns depends on
    /// the platform.
    ///
    /// On the desktop, with this crate's `desktop` feature, the app is created before
    /// its window opens, so that the root's initial properties can configure the window:
    /// its [`title`](retrace_core::PROP_TITLE) is the window's from the start, and its
    /// [`size`](crate::PROP_SIZE), if it has one, is the initial size of the window's
    /// content area.  Until the window opens, the app's root
    /// [`LayoutArea`](retrace_core::LayoutArea) is 800 by 600 pixels; it is resized as soon
    /// as the real size is known.  Dioxus's `logger` isn't initialized, as Dioxus's own
    /// launch would: an app that uses it initializes it first.
    ///
    /// The window is otherwise Dioxus's default.  To launch with a Dioxus desktop
    /// configuration and a window builder of the application's, as for a window
    /// without a menu bar, use `DioxusAppUiHost::run_desktop` instead, with the
    /// `desktop` feature.
    fn run(&self, app_handler: Box<dyn ElementAppHandler>) {
        #[cfg(feature = "desktop")]
        crate::desktop::launch(self.session(app_handler), None);
        #[cfg(not(feature = "desktop"))]
        {
            let launch = Launch {
                host: Arc::new(self.clone()),
                handler: Arc::new(Mutex::new(Some(app_handler))),
            };
            // `new` is deprecated where no renderer is enabled, as it is in this crate:
            // the application's binary enables one.
            #[allow(deprecated)]
            let builder = LaunchBuilder::new();
            builder.with_context(launch).launch(LaunchedApp);
        }
    }
}

/// What [`DioxusAppUiHost::run`] gives the app it launches: the host, and the handler
/// for its one session.
#[cfg(not(feature = "desktop"))]
#[derive(Clone)]
struct Launch {
    host: Arc<DioxusAppUiHost>,
    handler: Arc<Mutex<Option<Box<dyn ElementAppHandler>>>>,
}

/// The root component of an app launched by [`DioxusAppUiHost::run`], where Dioxus
/// launches it: the session, made once the app is launched, in its window.
#[cfg(not(feature = "desktop"))]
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
        WindowedApp { session }
    }
}

/// An app's view, filling its window.
#[component]
pub(crate) fn WindowedApp(session: AppSession) -> Element {
    rsx! {
        div { style: "position: fixed; inset: 0;",
            AppView { session }
        }
    }
}
