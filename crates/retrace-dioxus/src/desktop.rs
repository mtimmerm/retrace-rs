//! What only the desktop platform does: launching the app with its main window
//! configured by the root, popups as windows of their own, and the user's attempts to
//! close a window reported to the app.
//!
//! See [`render_popup`](crate::render_popup).
//!
//! A popup's window doesn't close when the user closes it: the application decides.
//! The window is set to hide instead, and when the user tries to close it, it reports
//! [`INPUT_REMOVE`] if the application listens for it, and shows itself again.  When
//! the popup closes the window itself, it lets it close.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use dioxus::desktop::tao::event::Event;
use dioxus::desktop::{
    Config, DesktopContext, LogicalSize, WindowBuilder, WindowCloseBehaviour, WindowEvent,
    use_wry_event_handler,
};
use dioxus::prelude::*;
use retrace_core::{ElementId, INPUT_REMOVE, MSG_FOCUS};

use crate::app_root::{APP_ROOT_CLASS, AppRoot};
use crate::assets::{APP_CLASS, APP_STYLE, AssetsRef};
use crate::element::ElementRef;
use crate::focus::focus_request_script;
use crate::host::{WindowedApp, WindowedAppProps};
use crate::session::AppSession;
use crate::windows::{PROP_SIZE, layer, title};

/// Launch `session`'s app in the main window, which runs until the app exits, with the
/// application's Dioxus desktop configuration and window builder, from
/// [`run_desktop`](crate::DioxusAppUiHost::run_desktop), or Dioxus's defaults.
///
/// The app is created first, with [`INITIAL_LAYOUT_AREA`], so that the root's initial
/// properties configure the window: its title, if it has one, is the window's from the
/// start, and its [`size`](PROP_SIZE), if it has one, is the initial size of the
/// window's content area.  Whatever the root doesn't configure is the window builder's.
/// The app's view reports the real size as soon as the window opens.
pub(crate) fn launch(session: AppSession, desktop: Option<(Config, WindowBuilder)>) -> ! {
    session.create(None);
    let root = session.root();
    let (config, window) = desktop.unwrap_or_else(|| (Config::new(), default_window()));
    let config = config.with_window(root_window(&root, window));
    let dom = VirtualDom::new_with_props(WindowedApp, WindowedAppProps { session });
    dioxus::desktop::launch::launch_virtual_dom(dom, config)
}

/// The window that Dioxus's default configuration gives an app: titled with the app's
/// name, from the Dioxus CLI, or "Untitled", and, in debug builds, always on top, unless
/// the CLI says otherwise.  Its size is Dioxus's default, or, in debug builds, the size
/// it had when the app was last closed.
fn default_window() -> WindowBuilder {
    let title = dioxus::cli_config::app_title().unwrap_or_else(|| "Untitled".to_owned());
    let mut window = WindowBuilder::new().with_title(title);
    if cfg!(debug_assertions) {
        window = window.with_always_on_top(dioxus::cli_config::always_on_top().unwrap_or(true));
    }
    window
}

/// The main window, `window`, configured by the root: with the root's title, if it has
/// one, and its size, if it has one, as the window's initial content size.
fn root_window(root: &ElementRef, window: WindowBuilder) -> WindowBuilder {
    let mut window = window;
    let title = title(root);
    if !title.is_empty() {
        window = window.with_title(title);
    }
    if let Some((width, height)) = root.prop(PROP_SIZE).as_coords() {
        window = window.with_inner_size(LogicalSize::new(width, height));
    }
    window
}

/// A popup's window: opened when the popup is first rendered, closed when its component
/// is dropped.
struct PopupWindow {
    /// The window, once it is open.  It opens asynchronously.
    context: RefCell<Option<DesktopContext>>,
    /// Renders the window's content again, once its root component is mounted.
    refresh: RefCell<Option<Arc<dyn Fn() + Send + Sync>>>,
    /// The title the window was last given.
    title: RefCell<String>,
    /// The class of the element around the window's content: the app root's.
    class: RefCell<String>,
    /// Whether the popup is gone, so that a window that opens after it is closed.
    closed: Cell<bool>,
    /// The script that takes the focus into the window's content, when the application
    /// asked for the focus before the window opened.
    focus: RefCell<Option<String>>,
}

impl PopupWindow {
    /// Open the window for `element`, whose content its own virtual DOM renders, in an
    /// element of the app root's `class`.
    fn open(element: &ElementRef, class: String, assets: AssetsRef) -> Rc<Self> {
        let title = title(element);
        let window = Rc::new(Self {
            context: RefCell::new(None),
            refresh: RefCell::new(None),
            title: RefCell::new(title.clone()),
            class: RefCell::new(class),
            closed: Cell::new(false),
            focus: RefCell::new(None),
        });
        let mut builder = WindowBuilder::new().with_title(title);
        if let Some((width, height)) = element.prop(PROP_SIZE).as_coords() {
            builder = builder.with_inner_size(LogicalSize::new(width, height));
        }
        let dom = VirtualDom::new_with_props(
            PopupContent,
            PopupContentProps {
                element: element.clone(),
                window: WindowRef(window.clone()),
                assets,
            },
        );
        let config = Config::new()
            .with_window(builder)
            .with_menu(None)
            .with_close_behaviour(WindowCloseBehaviour::WindowHides);
        let pending = dioxus::desktop::window().new_window(dom, config);
        // At the root, so that it outlives the popup's component if that is dropped
        // before the window opens.
        let opening = window.clone();
        dioxus::core::spawn_forever(async move {
            let context = pending.await;
            if opening.closed.get() {
                context.set_close_behavior(WindowCloseBehaviour::WindowCloses);
                context.close();
            } else {
                if let Some(script) = opening.focus.take() {
                    take_focus(&context, &script);
                }
                *opening.context.borrow_mut() = Some(context);
            }
        });
        window
    }

    /// Take the focus into the window's content, the HTML element of element `id`:
    /// activate the window, now or as soon as it opens, and make the content the
    /// window's focus target (see [`take_focus_on_request`](crate::take_focus_on_request)),
    /// which gives the focus to the appropriate control in it once the window's app is
    /// visible.
    fn take_focus(&self, id: ElementId) {
        let script = focus_request_script(id);
        match &*self.context.borrow() {
            Some(context) => take_focus(context, &script),
            None => *self.focus.borrow_mut() = Some(script),
        }
    }

    /// Bring the window up to date with `element`, or the app root's `class`, which may
    /// have changed: its title, and its content.
    fn update(&self, element: &ElementRef, class: String) {
        let title = title(element);
        if *self.title.borrow() != title {
            if let Some(context) = &*self.context.borrow() {
                context.window.set_title(&title);
            }
            *self.title.borrow_mut() = title;
        }
        *self.class.borrow_mut() = class;
        if let Some(refresh) = &*self.refresh.borrow() {
            refresh();
        }
    }

    /// Close the window, now or as soon as it opens.
    fn close(&self) {
        self.closed.set(true);
        if let Some(context) = self.context.borrow_mut().take() {
            context.set_close_behavior(WindowCloseBehaviour::WindowCloses);
            context.close();
        }
    }
}

/// A shared reference to a [`PopupWindow`], for the props of its content; references
/// are equal when they refer to the same window.
#[derive(Clone)]
struct WindowRef(Rc<PopupWindow>);

impl PartialEq for WindowRef {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// The root of a popup window's virtual DOM: the popup's content, as a layer filling the
/// window, in an element of the app root's class, as the app's windows are.  The
/// popup's own component renders it again whenever the popup changes.
///
/// When the user tries to close the window, it hides, as it is set to; this reports the
/// request, if the application listens for it, and shows the window again.
#[component]
fn PopupContent(element: ElementRef, window: WindowRef, assets: AssetsRef) -> Element {
    use_hook(|| *window.0.refresh.borrow_mut() = Some(dioxus::core::schedule_update()));
    // The window's document has a DOM event channel of its own.
    crate::dom_events::use_dom_events(&element);
    let desktop = dioxus::desktop::window();
    let requests = element.clone();
    use_wry_event_handler(move |event, _| {
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            window_id,
            ..
        } = event
            && *window_id == desktop.window.id()
        {
            if requests.listens_for(INPUT_REMOVE) {
                requests.send_event(INPUT_REMOVE);
            }
            // The window hides after this handler runs: show it again after that.
            let desktop = desktop.clone();
            spawn(async move { desktop.window.set_visible(true) });
        }
    });
    // The window is a document of its own, which needs the assets installed in the
    // host too: the widgets in it are styled by the installed stylesheets, and custom
    // elements, like a component library's, are only defined in a document that loads
    // their modules.  It is hidden until they have loaded, like the app's, and the
    // script that reveals it defines the function that takes the focus as the
    // application asks.
    rsx! {
        {assets.0.render()}
        div { class: APP_CLASS, style: APP_STYLE,
            div {
                class: window.0.class.borrow().clone(),
                style: "position: absolute; inset: 0; display: flex;",
                {layer(&element)}
            }
        }
    }
}

/// The popup's component in its parent's window renders nothing there, but keeps the
/// popup's own window open, and up to date, for as long as it is mounted.
pub(crate) fn render_popup_window(element: ReadSignal<ElementRef>) -> Element {
    let element = element();
    // The app root's class, which its window gets too.  Reading the root's signal
    // renders this again when the root changes, so the class stays up to date.
    let root = use_hook(try_consume_context::<AppRoot>);
    let class = root.map_or_else(
        || APP_ROOT_CLASS.to_owned(),
        |root| root.0().classes(APP_ROOT_CLASS),
    );
    let window = use_hook(|| {
        // The host's installed assets, which `AppView` provides: the popup's window
        // needs them too.
        let assets = try_consume_context::<AssetsRef>().unwrap_or_default();
        PopupWindow::open(&element, class.clone(), assets)
    });
    let closing = window.clone();
    use_drop(move || closing.close());
    window.update(&element, class);
    if !element.take_messages_named(MSG_FOCUS).is_empty() {
        window.take_focus(element.id());
    }
    rsx! {}
}

/// Activate the window of `context`, and run `script` in it, to give the focus to the
/// appropriate control.
fn take_focus(context: &DesktopContext, script: &str) {
    context.window.set_focus();
    let _ = context.webview.evaluate_script(script);
}

/// Report the user's attempts to close the app's window as requests to close the root
/// ([`INPUT_REMOVE`]), when the app's renderer listens for them: the window is then set
/// to hide rather than close, and is shown again.  Otherwise, the window closes, and
/// with it the app.
pub(crate) fn use_close_requests(element: ReadSignal<ElementRef>) {
    let desktop = dioxus::desktop::window();
    let listening = element.peek().listens_for(INPUT_REMOVE);
    desktop.set_close_behavior(if listening {
        WindowCloseBehaviour::WindowHides
    } else {
        WindowCloseBehaviour::WindowCloses
    });
    use_wry_event_handler(move |event, _| {
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            window_id,
            ..
        } = event
            && *window_id == desktop.window.id()
        {
            let element = element.peek();
            if element.listens_for(INPUT_REMOVE) {
                element.send_event(INPUT_REMOVE);
                // The window hides after this handler runs: show it again after that.
                let desktop = desktop.clone();
                spawn(async move { desktop.window.set_visible(true) });
            }
        }
    });
}

/// Close the app's window, once the app is closed.
pub(crate) fn close_window() {
    if let Some(desktop) = try_consume_context::<DesktopContext>() {
        desktop.set_close_behavior(WindowCloseBehaviour::WindowCloses);
        desktop.close();
    }
}
