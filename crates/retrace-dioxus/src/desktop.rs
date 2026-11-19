//! What only the desktop platform does: popups as windows of their own, and the
//! user's attempts to close a window reported to the app.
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
use retrace::INPUT_REMOVE;

use crate::element::ElementRef;
use crate::windows::{PROP_SIZE, layer, title};

/// A popup's window: opened when the popup is first rendered, closed when its component
/// is dropped.
struct PopupWindow {
    /// The window, once it is open.  It opens asynchronously.
    context: RefCell<Option<DesktopContext>>,
    /// Renders the window's content again, once its root component is mounted.
    refresh: RefCell<Option<Arc<dyn Fn() + Send + Sync>>>,
    /// The title the window was last given.
    title: RefCell<String>,
    /// Whether the popup is gone, so that a window that opens after it is closed.
    closed: Cell<bool>,
}

impl PopupWindow {
    /// Open the window for `element`, whose content its own virtual DOM renders.
    fn open(element: &ElementRef) -> Rc<Self> {
        let title = title(element);
        let window = Rc::new(Self {
            context: RefCell::new(None),
            refresh: RefCell::new(None),
            title: RefCell::new(title.clone()),
            closed: Cell::new(false),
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
                *opening.context.borrow_mut() = Some(context);
            }
        });
        window
    }

    /// Bring the window up to date with `element`, which has changed: its title, and
    /// its content.
    fn update(&self, element: &ElementRef) {
        let title = title(element);
        if *self.title.borrow() != title {
            if let Some(context) = &*self.context.borrow() {
                context.window.set_title(&title);
            }
            *self.title.borrow_mut() = title;
        }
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
/// window.  The popup's own component renders it again whenever the popup changes.
///
/// When the user tries to close the window, it hides, as it is set to; this reports the
/// request, if the application listens for it, and shows the window again.
#[component]
fn PopupContent(element: ElementRef, window: WindowRef) -> Element {
    use_hook(|| *window.0.refresh.borrow_mut() = Some(dioxus::core::schedule_update()));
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
    layer(&element)
}

/// The popup's component in its parent's window renders nothing there, but keeps the
/// popup's own window open, and up to date, for as long as it is mounted.
pub(crate) fn render_popup_window(element: ReadSignal<ElementRef>) -> Element {
    let element = element();
    let window = use_hook(|| PopupWindow::open(&element));
    let closing = window.clone();
    use_drop(move || closing.close());
    window.update(&element);
    rsx! {}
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
