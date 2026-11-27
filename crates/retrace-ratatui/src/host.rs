//! The host: runs an application's app handler on a ratatui terminal.
//!
//! See the crate documentation for an overview.

use std::io;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use ratatui::backend::Backend;
use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyEventKind,
    MouseEvent,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::SetTitle;
use ratatui::layout::Rect;
use ratatui::{DefaultTerminal, Terminal, Viewport};
use retrace_core::{
    ElementAppConnection, ElementAppHandler, ElementId, ElementUiHost, ErrorReporter, INPUT_PONG,
    TARGET_ID_ROOT,
};

use crate::standard_containers::{ColElement, RowElement, StackElement};
use crate::tree::{ElementTree, FactoryMap, TreeUpdater};
use crate::widget::{
    ElementWidget, ElementWidgetFactory, FocusEvent, FocusEventKind, TerminalMetrics, WidgetEvent,
    WidgetInput,
};

//=============================================================================
// Messages and the app connection
//=============================================================================

/// Something for a [`AppSession`] to process.
#[derive(Debug)]
pub enum Message {
    /// A terminal event.
    Event(Event),
    /// A ping of an element (see [`ElementAppConnection::ping`]), to be answered with
    /// an [`INPUT_PONG`] event.
    Ping(ElementId),
    /// Move the focus to an element, which the application asked to take it with a
    /// [`MSG_FOCUS`](retrace_core::MSG_FOCUS) message.  The session queues these itself,
    /// after the update that asked: see [`FocusEventKind::Target`].
    FocusRequest(ElementId),
    /// Close the app.
    Close,
}

/// The application's connection to the app: it queues messages for the session.
struct AppConnection {
    sender: Sender<Message>,
}

impl ElementAppConnection for AppConnection {
    fn close(&self) {
        let _ = self.sender.send(Message::Close);
    }

    fn ping(&self, target_id: ElementId) {
        let _ = self.sender.send(Message::Ping(target_id));
    }
}

//=============================================================================
// The app session
//=============================================================================

/// An app being presented on a ratatui terminal: the application's handler, the tree
/// of elements it has created, and the keyboard focus.
///
/// The session is driven by [messages](Message): [`handle`](Self::handle) applies one
/// to the app, and [`draw`](Self::draw) renders the result.  [`RatatuiUiHost::run`]
/// feeds it terminal events, pings, and closes; a test can feed it whatever it likes on
/// a [`TestBackend`](ratatui::backend::TestBackend).
pub struct AppSession<B: Backend> {
    terminal: Terminal<B>,
    handler: Box<dyn ElementAppHandler>,
    factories: FactoryMap,
    error_reporter: Arc<dyn ErrorReporter>,
    tree: ElementTree,
    /// The current terminal metrics, broadcast to the elements whenever they change.
    metrics: TerminalMetrics,
    /// The area the root was last drawn into: what a container remembers about each
    /// child's area, the session remembers about the root.  The root remembers whether
    /// the focus is in it itself.
    root_area: Rect,
    sender: Sender<Message>,
    closed: bool,
}

impl<B: Backend> AppSession<B> {
    /// Create the app: the handler renders its initial UI, which is not drawn until
    /// [`draw`](Self::draw).  Messages the application queues through its connection
    /// (pings and closes) arrive on `receiver`.
    fn create(
        terminal: Terminal<B>,
        mut handler: Box<dyn ElementAppHandler>,
        factories: FactoryMap,
        error_reporter: Arc<dyn ErrorReporter>,
    ) -> (Self, Receiver<Message>) {
        let (sender, receiver) = channel();
        let connection = Arc::new(AppConnection {
            sender: sender.clone(),
        });
        let metrics = terminal
            .size()
            .map(|size| TerminalMetrics::clamped(size.width, size.height))
            .unwrap_or_default();
        let mut tree = ElementTree::new(error_reporter.clone());
        handler.handle_create(
            connection,
            &mut TreeUpdater {
                tree: &mut tree,
                factories: &factories,
                error_reporter: &error_reporter,
            },
            &Some(metrics.layout_area()),
        );
        let mut session = Self {
            terminal,
            handler,
            factories,
            error_reporter,
            tree,
            metrics,
            root_area: Rect::default(),
            sender,
            closed: false,
        };
        session.queue_focus_request();
        (session, receiver)
    }

    /// A sender for queueing messages to this session, as the application's connection
    /// does.
    pub fn sender(&self) -> Sender<Message> {
        self.sender.clone()
    }

    /// The terminal.
    pub fn terminal(&self) -> &Terminal<B> {
        &self.terminal
    }

    /// The terminal, mutably: for querying a test backend's cursor, say.
    pub fn terminal_mut(&mut self) -> &mut Terminal<B> {
        &mut self.terminal
    }

    /// Whether the app has been closed; nothing more should be done with it.
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// The app's title: the root's [`title`](retrace_core::PROP_TITLE) property, if it is set.  On a
    /// real terminal, the host shows it as the terminal's title.
    pub fn title(&self) -> Option<String> {
        self.tree.app_root().title()
    }

    /// Draw the app, after determining the elements' layout constraints.
    pub fn draw(&mut self) -> Result<(), B::Error> {
        let root = self.tree.root().clone();
        // Nothing is rendered with invalid constraints: running both layout passes on the
        // root runs them on every element that is laid out.  The root is as wide as the
        // terminal.
        root.layout_width(&self.metrics);
        root.layout_height(self.metrics.width);
        let mut root_area = self.root_area;
        let root_has_focus = self.root_has_focus();
        self.terminal.draw(|frame| {
            root_area = frame.area();
            root.render(root_area, frame.buffer_mut());
            // The cursor is shown only where the focused element wants it.
            if root_has_focus && let Some(cursor) = root.get_focus_cursor(root_area) {
                frame.set_cursor_position(cursor);
            }
        })?;
        self.root_area = root_area;
        Ok(())
    }

    /// Apply a message to the app.  Nothing is drawn; call [`draw`](Self::draw) once
    /// the pending messages are processed.
    pub fn handle(&mut self, message: Message) {
        if self.closed {
            return;
        }
        match message {
            Message::Event(Event::Key(key)) => self.handle_key(key),
            Message::Event(Event::Mouse(mouse)) => self.handle_mouse(mouse),
            Message::Event(Event::Resize(width, height)) => self.handle_resize(width, height),
            Message::FocusRequest(id) => self.handle_focus_request(id),
            Message::Event(_) => {}
            Message::Ping(target_id) => self.send_event(target_id, INPUT_PONG),
            Message::Close => self.close(),
        }
        self.queue_focus_request();
    }

    fn close(&mut self) {
        self.closed = true;
        self.handler.handle_drop();
    }

    /// Queue a [`FocusRequest`](Message::FocusRequest) for the element that last asked
    /// for the focus in the updates since this was last called, if any.
    fn queue_focus_request(&mut self) {
        if let Some(target_id) = self.tree.focus_request.take() {
            let _ = self.sender.send(Message::FocusRequest(target_id));
        }
    }

    /// Move the focus to the element `target_id`, as it asked.
    fn handle_focus_request(&mut self, target_id: ElementId) {
        let inputs = self.move_focus(FocusEventKind::Target, Some(target_id));
        self.deliver(inputs);
    }

    fn handle_key(&mut self, key: KeyEvent) {
        // Some terminals report releases and repeats as well.
        if key.kind != KeyEventKind::Press {
            return;
        }
        let mut event = WidgetEvent::new(key);
        event.focus = self.root_has_focus();
        self.tree.root().handle_key(&mut event);
        let mut inputs = event.inputs;
        if !event.consumed {
            let kind = match key.code {
                KeyCode::Tab => Some(FocusEventKind::Forward),
                KeyCode::BackTab => Some(FocusEventKind::Back),
                KeyCode::Up => Some(FocusEventKind::Up),
                KeyCode::Down => Some(FocusEventKind::Down),
                KeyCode::Left => Some(FocusEventKind::Left),
                KeyCode::Right => Some(FocusEventKind::Right),
                _ => None,
            };
            if let Some(kind) = kind {
                inputs.append(&mut self.move_focus(kind, None));
            }
        }
        self.deliver(inputs);
    }

    fn handle_mouse(&mut self, mouse: MouseEvent) {
        if !self.root_area.contains((mouse.column, mouse.row).into()) {
            return;
        }
        let mut event = WidgetEvent::new(mouse);
        event.focus = self.root_has_focus();
        self.tree.root().handle_mouse(&mut event);
        self.deliver(event.inputs);
    }

    /// Send a focus change to the root.  If a change other than a blur leaves the root
    /// without the focus (nothing was focused, or the focus ran off the end), the change
    /// is sent once more, so that the root starts again from the beginning of its focus
    /// order.
    fn move_focus(
        &mut self,
        kind: FocusEventKind,
        target: Option<ElementId>,
    ) -> Vec<(ElementId, WidgetInput)> {
        let mut inputs = self.send_focus(kind, target);
        if kind != FocusEventKind::Blur && kind != FocusEventKind::Target && !self.root_has_focus()
        {
            inputs.append(&mut self.send_focus(kind, target));
        }
        inputs
    }

    /// Send one focus change to the root, from the current focus center.
    fn send_focus(
        &mut self,
        kind: FocusEventKind,
        target: Option<ElementId>,
    ) -> Vec<(ElementId, WidgetInput)> {
        let root = self.tree.root().clone();
        let center = root.get_focus_center(self.root_area);
        let mut event = WidgetEvent::new(FocusEvent::new(kind, center, target));
        event.focus = self.root_has_focus();
        root.handle_focus(&mut event);
        event.inputs
    }

    /// Whether the focus is in the app's root.
    fn root_has_focus(&self) -> bool {
        self.tree.app_root().has_focus()
    }

    /// Deliver the inputs the widgets generated to the application.
    fn deliver(&mut self, inputs: Vec<(ElementId, WidgetInput)>) {
        for (target_id, input) in inputs {
            match input {
                WidgetInput::Event(name) => self.send_event(target_id, name),
                WidgetInput::Value(name, value) => {
                    let mut updater = TreeUpdater {
                        tree: &mut self.tree,
                        factories: &self.factories,
                        error_reporter: &self.error_reporter,
                    };
                    self.handler
                        .handle_input_value(target_id, &mut updater, name, &value);
                }
                WidgetInput::Message(name, value) => {
                    let mut updater = TreeUpdater {
                        tree: &mut self.tree,
                        factories: &self.factories,
                        error_reporter: &self.error_reporter,
                    };
                    self.handler
                        .handle_input_message(target_id, &mut updater, name, &value);
                }
            }
        }
    }

    /// The terminal was resized: lay out with the new metrics, and tell the
    /// application that the root's size, its layout area, changed.
    fn handle_resize(&mut self, width: u16, height: u16) {
        self.metrics = TerminalMetrics::clamped(width, height);
        let mut updater = TreeUpdater {
            tree: &mut self.tree,
            factories: &self.factories,
            error_reporter: &self.error_reporter,
        };
        self.handler.handle_resize(
            TARGET_ID_ROOT,
            &mut updater,
            &Some(self.metrics.layout_area()),
        );
    }

    fn send_event(&mut self, target_id: ElementId, name: &str) {
        let mut updater = TreeUpdater {
            tree: &mut self.tree,
            factories: &self.factories,
            error_reporter: &self.error_reporter,
        };
        self.handler
            .handle_input_event(target_id, &mut updater, name);
    }
}

//=============================================================================
// The host
//=============================================================================

/// The [`ElementUiHost`] for ratatui: presents an application in the terminal, with
/// crossterm.
///
/// Before running, register an [`ElementWidgetFactory`] for each exact `iface`/`style`
/// combination that the application uses, beyond the standard containers
/// (`container/row`, `container/col`, and `container/stack`; see
/// [the standard containers](crate#the-standard-containers)), which are registered
/// from the start.  [`register_default_widgets`](crate::default_widgets::register_default_widgets)
/// registers the widgets that ship with this crate for the rest of the standard
/// element interfaces.  An element without a factory is reported to the host's error
/// reporter and takes no space in the UI.
pub struct RatatuiUiHost {
    factories: FactoryMap,
    error_reporter: Arc<dyn ErrorReporter>,
    mouse: bool,
}

impl RatatuiUiHost {
    /// A host with the standard containers registered and mouse input enabled, reporting
    /// errors (such as unsupported elements) to `error_reporter`.
    pub fn new(error_reporter: Arc<dyn ErrorReporter>) -> Self {
        let mut host = Self {
            factories: FactoryMap::default(),
            error_reporter,
            mouse: true,
        };
        host.register(
            "container",
            "row",
            |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                RowElement::new(id, iface, style, errors) as Arc<dyn ElementWidget>
            },
        );
        host.register(
            "container",
            "col",
            |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                ColElement::new(id, iface, style, errors) as Arc<dyn ElementWidget>
            },
        );
        host.register(
            "container",
            "stack",
            |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                StackElement::new(id, iface, style, errors) as Arc<dyn ElementWidget>
            },
        );
        host
    }

    /// Register the factory for elements with the given interface and style.
    pub fn register(
        &mut self,
        iface: &str,
        style: &str,
        factory: impl ElementWidgetFactory + 'static,
    ) {
        self.factories.insert(iface, style, Arc::new(factory));
    }

    /// Enable or disable mouse input (enabled by default).
    pub fn set_mouse(&mut self, enabled: bool) {
        self.mouse = enabled;
    }

    /// Create a session presenting `handler`'s app on `terminal`, with this host's
    /// factories.  The handler's initial UI is created; messages the application queues
    /// through its connection arrive on the returned receiver, and the caller is
    /// responsible for feeding them (and any terminal events) to the session.
    pub fn session<B: Backend>(
        &self,
        terminal: Terminal<B>,
        handler: Box<dyn ElementAppHandler>,
    ) -> (AppSession<B>, Receiver<Message>) {
        AppSession::create(
            terminal,
            handler,
            self.factories.clone(),
            self.error_reporter.clone(),
        )
    }

    /// Run the app on `terminal` until it is closed, with terminal events read
    /// on a background thread.
    fn run_on(
        &self,
        terminal: DefaultTerminal,
        handler: Box<dyn ElementAppHandler>,
    ) -> io::Result<()> {
        let (mut session, receiver) = self.session(terminal, handler);
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let reader = {
            let sender = session.sender();
            let stop = stop.clone();
            thread::spawn(move || {
                while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                    match event::poll(Duration::from_millis(50)) {
                        Ok(true) => match event::read() {
                            Ok(event) => {
                                if sender.send(Message::Event(event)).is_err() {
                                    break;
                                }
                            }
                            Err(_) => break,
                        },
                        Ok(false) => {}
                        Err(_) => break,
                    }
                }
            })
        };
        let mut title = None;
        let mut show_title = |session: &AppSession<_>| {
            let current = session.title();
            if current != title {
                let _ = execute!(io::stdout(), SetTitle(current.as_deref().unwrap_or("")));
                title = current;
            }
        };
        show_title(&session);
        session.draw()?;
        while !session.is_closed() {
            let Ok(message) = receiver.recv() else {
                break;
            };
            session.handle(message);
            // Process everything that is already queued before drawing again.
            while let Ok(message) = receiver.try_recv() {
                session.handle(message);
            }
            if !session.is_closed() {
                show_title(&session);
                session.draw()?;
            }
        }
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        let _ = reader.join();
        Ok(())
    }
}

impl ElementUiHost for RatatuiUiHost {
    /// Take over the terminal, run the application until it is closed, and
    /// restore the terminal.  Blocks for the life of the application.
    fn run(&self, app_handler: Box<dyn ElementAppHandler>) {
        // Without a real terminal (in a debugger's console, say), the reported size is
        // degenerate: draw into a fixed area the size of the default metrics, which is
        // what the layout assumes in that case (see `TerminalMetrics::clamped`).
        let terminal = match ratatui::crossterm::terminal::size() {
            Ok((cols, rows)) if cols < 2 || rows < 2 => {
                let metrics = TerminalMetrics::clamped(cols, rows);
                let viewport = Viewport::Fixed(Rect::new(0, 0, metrics.width, metrics.height));
                ratatui::init_with_options(ratatui::TerminalOptions { viewport })
            }
            _ => ratatui::init(),
        };
        if self.mouse {
            let _ = execute!(io::stdout(), EnableMouseCapture);
        }
        let result = self.run_on(terminal, app_handler);
        if self.mouse {
            let _ = execute!(io::stdout(), DisableMouseCapture);
        }
        ratatui::restore();
        if let Err(error) = result {
            eprintln!("retrace-ratatui: terminal error: {error}");
        }
    }
}
