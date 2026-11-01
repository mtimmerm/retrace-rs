//! The host: runs an application's panel handler on a ratatui terminal.
//!
//! [`RatatuiUiHost`] is the [`ElementUiHost`] of this crate.  Its [`run`](RatatuiUiHost::run)
//! sets the terminal up with crossterm, creates a [`PanelSession`] for the application's
//! main panel, and processes messages until the panel is closed.  The session is also
//! usable on its own, with any ratatui backend, which is how the crate is tested.
//!
//! # Input
//!
//! Every terminal event is handed to the root widget, and the widgets route it down
//! the tree (see the [widget module docs](crate::widget#input)).  A key press that no
//! widget consumes is turned into a focus change where it is one: Tab and Shift+Tab
//! move the focus forward and back in tab order (wrapping around at the ends), and the
//! arrow keys move it in their direction, towards the element best aligned with the
//! current focus center.  Ctrl+C closes the panel.  What an element does with input is
//! up to its widget; the input the widgets generate in response (such as
//! [`INPUT_CLICK`](retrace::protocol::INPUT_CLICK)) is delivered to the application.

use std::io;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use ratatui::backend::Backend;
use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyEventKind,
    KeyModifiers, MouseEvent,
};
use ratatui::crossterm::execute;
use ratatui::layout::Rect;
use ratatui::{DefaultTerminal, Terminal};
use retrace::flex::ErrorReporter;
use retrace::protocol::{
    ElementId, ElementPanelConnection, ElementPanelHandler, ElementUiHost, INPUT_PONG,
};

use crate::buttons::{ButtonElement, ButtonVariant};
use crate::standard_containers::{ColElement, RowElement, StackElement};
use crate::tree::{ElementTree, FactoryMap, TreeUpdater};
use crate::widget::{
    ElementWidget, ElementWidgetFactory, FocusEvent, FocusEventKind, TerminalMetrics, WidgetEvent,
    WidgetInput,
};

//=============================================================================
// Messages and the panel connection
//=============================================================================

/// Something for a [`PanelSession`] to process.
#[derive(Debug)]
pub enum Message {
    /// A terminal event.
    Event(Event),
    /// A ping of an element (see [`ElementPanelConnection::ping`]), to be answered with
    /// an [`INPUT_PONG`] event.
    Ping(ElementId),
    /// Close the panel.
    Close,
}

/// The application's connection to the panel: it queues messages for the session.
struct PanelConnection {
    sender: Sender<Message>,
}

impl ElementPanelConnection for PanelConnection {
    fn close(&self) {
        let _ = self.sender.send(Message::Close);
    }

    fn ping(&self, target_id: ElementId) {
        let _ = self.sender.send(Message::Ping(target_id));
    }
}

//=============================================================================
// The panel session
//=============================================================================

/// A panel being presented on a ratatui terminal: the application's handler, the tree
/// of elements it has created, and the keyboard focus.
///
/// The session is driven by [messages](Message): [`handle`](Self::handle) applies one
/// to the panel, and [`draw`](Self::draw) renders the result.  [`RatatuiUiHost::run`]
/// feeds it terminal events, pings, and closes; a test can feed it whatever it likes on
/// a [`TestBackend`](ratatui::backend::TestBackend).
pub struct PanelSession<B: Backend> {
    terminal: Terminal<B>,
    handler: Box<dyn ElementPanelHandler>,
    factories: FactoryMap,
    error_reporter: Arc<dyn ErrorReporter>,
    tree: ElementTree,
    /// The current terminal metrics, broadcast to the elements whenever they change.
    metrics: TerminalMetrics,
    /// The area the root was last drawn into, and whether the focus is inside it:
    /// what a container remembers about each child, the session remembers about the
    /// root.
    root_area: Rect,
    root_has_focus: bool,
    sender: Sender<Message>,
    closed: bool,
}

impl<B: Backend> PanelSession<B> {
    /// Create the panel: the handler renders its initial UI, which is not drawn until
    /// [`draw`](Self::draw).  Messages the application queues through its connection
    /// (pings and closes) arrive on `receiver`.
    fn create(
        terminal: Terminal<B>,
        mut handler: Box<dyn ElementPanelHandler>,
        factories: FactoryMap,
        error_reporter: Arc<dyn ErrorReporter>,
    ) -> (Self, Receiver<Message>) {
        let (sender, receiver) = channel();
        let connection = Arc::new(PanelConnection {
            sender: sender.clone(),
        });
        let metrics = terminal
            .size()
            .map(|size| TerminalMetrics::new(size.width, size.height))
            .unwrap_or_default();
        let mut tree = ElementTree::new(error_reporter.clone());
        handler.handle_create(
            connection,
            &mut TreeUpdater {
                tree: &mut tree,
                factories: &factories,
                error_reporter: &error_reporter,
            },
        );
        let session = Self {
            terminal,
            handler,
            factories,
            error_reporter,
            tree,
            metrics,
            root_area: Rect::default(),
            root_has_focus: false,
            sender,
            closed: false,
        };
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

    /// Whether the panel has been closed; nothing more should be done with it.
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// Draw the panel, after determining the elements' layout constraints.
    pub fn draw(&mut self) -> Result<(), B::Error> {
        let root = self.tree.root().clone();
        // Nothing is rendered with invalid constraints: running both layout passes on the
        // root runs them on every element that is laid out.  The root is as wide as the
        // terminal.
        root.layout_width(&self.metrics);
        root.layout_height(self.metrics.width);
        let mut root_area = self.root_area;
        self.terminal.draw(|frame| {
            root_area = frame.area();
            root.render(root_area, frame.buffer_mut());
        })?;
        self.root_area = root_area;
        Ok(())
    }

    /// Apply a message to the panel.  Nothing is drawn; call [`draw`](Self::draw) once
    /// the pending messages are processed.
    pub fn handle(&mut self, message: Message) {
        if self.closed {
            return;
        }
        match message {
            Message::Event(Event::Key(key)) => self.handle_key(key),
            Message::Event(Event::Mouse(mouse)) => self.handle_mouse(mouse),
            Message::Event(Event::Resize(width, height)) => self.handle_resize(width, height),
            Message::Event(_) => {}
            Message::Ping(target_id) => self.send_event(target_id, INPUT_PONG),
            Message::Close => self.close(),
        }
    }

    fn close(&mut self) {
        self.closed = true;
        self.handler.handle_drop();
    }

    fn handle_key(&mut self, key: KeyEvent) {
        // Some terminals report releases and repeats as well.
        if key.kind != KeyEventKind::Press {
            return;
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.close();
            return;
        }
        let mut event = WidgetEvent::new(key);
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
                inputs.append(&mut self.move_focus(kind));
            }
        }
        self.deliver(inputs);
    }

    /// The terminal was resized: tell every element, and deliver whatever they report.
    fn handle_resize(&mut self, width: u16, height: u16) {
        self.metrics = TerminalMetrics::new(width, height);
        let mut event = WidgetEvent::new(self.metrics);
        self.tree.root().handle_resize(&mut event);
        self.deliver(event.inputs);
    }

    fn handle_mouse(&mut self, mouse: MouseEvent) {
        if !self.root_area.contains((mouse.column, mouse.row).into()) {
            return;
        }
        let mut event = WidgetEvent::new(mouse);
        self.tree.root().handle_mouse(&mut event);
        if event.took_focus {
            self.root_has_focus = true;
        }
        self.deliver(event.inputs);
    }

    /// Send a focus change to the root, keeping track of whether the focus is inside
    /// it.  A move forward or back that nothing consumes (the focus was at the end)
    /// wraps around: the focus is given up everywhere and the move is sent again from
    /// the start.  A directional move that nothing consumes leaves the focus where it
    /// is.
    fn move_focus(&mut self, kind: FocusEventKind) -> Vec<(ElementId, WidgetInput)> {
        let mut inputs = self.send_focus(kind);
        if !self.root_has_focus && matches!(kind, FocusEventKind::Forward | FocusEventKind::Back) {
            // Either nothing was focused, or the move ran off the end: (re)start.
            inputs.append(&mut self.send_focus(kind));
        }
        inputs
    }

    /// Send one focus change to the root, from the current focus center.  If it is
    /// consumed, the focus is inside the root afterwards unless it was a blur; if a move
    /// forward or back is not consumed, the focus has run off the end and is given up,
    /// so that the next move starts over.
    fn send_focus(&mut self, kind: FocusEventKind) -> Vec<(ElementId, WidgetInput)> {
        let root = self.tree.root().clone();
        let center = root.get_focus_center(self.root_area);
        let mut event = WidgetEvent::new(FocusEvent::new(kind, center));
        root.handle_focus(&mut event);
        let mut inputs = event.inputs;
        if event.consumed {
            self.root_has_focus = kind != FocusEventKind::Blur;
        } else if matches!(kind, FocusEventKind::Forward | FocusEventKind::Back)
            && self.root_has_focus
        {
            let mut blur = WidgetEvent::new(FocusEvent::new(FocusEventKind::Blur, center));
            root.handle_focus(&mut blur);
            inputs.append(&mut blur.inputs);
            self.root_has_focus = false;
        }
        inputs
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
            }
        }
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
/// combination that the application uses, beyond those registered from the start: the
/// standard containers (`container/row`, `container/col`, and `container/stack`; see
/// [`standard_containers`](crate::standard_containers)) and the buttons
/// (`button/primary`, `button/secondary`, and `button/bare`; see [`buttons`](crate::buttons)).  An element without one is
/// reported to the host's error reporter and takes no space in the UI.
pub struct RatatuiUiHost {
    factories: FactoryMap,
    error_reporter: Arc<dyn ErrorReporter>,
    mouse: bool,
}

impl RatatuiUiHost {
    /// A host with the standard containers and buttons registered and mouse input enabled,
    /// reporting errors (such as unsupported elements) to `error_reporter`.
    pub fn new(error_reporter: Arc<dyn ErrorReporter>) -> Self {
        let mut host = Self {
            factories: FactoryMap::new(),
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
        for (style, variant) in [
            ("primary", ButtonVariant::Primary),
            ("secondary", ButtonVariant::Secondary),
            ("bare", ButtonVariant::Bare),
        ] {
            host.register(
                "button",
                style,
                move |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
                    ButtonElement::new(id, iface, style, errors, variant) as Arc<dyn ElementWidget>
                },
            );
        }
        host
    }

    /// Register the factory for elements with the given interface and style.
    pub fn register(
        &mut self,
        iface: &str,
        style: &str,
        factory: impl ElementWidgetFactory + 'static,
    ) {
        self.factories
            .insert((iface.to_owned(), style.to_owned()), Arc::new(factory));
    }

    /// Enable or disable mouse input (enabled by default).
    pub fn set_mouse(&mut self, enabled: bool) {
        self.mouse = enabled;
    }

    /// Create a session presenting `handler`'s panel on `terminal`, with this host's
    /// factories.  The handler's initial UI is created; messages the application queues
    /// through its connection arrive on the returned receiver, and the caller is
    /// responsible for feeding them (and any terminal events) to the session.
    pub fn session<B: Backend>(
        &self,
        terminal: Terminal<B>,
        handler: Box<dyn ElementPanelHandler>,
    ) -> (PanelSession<B>, Receiver<Message>) {
        PanelSession::create(
            terminal,
            handler,
            self.factories.clone(),
            self.error_reporter.clone(),
        )
    }

    /// Run the main panel on `terminal` until it is closed, with terminal events read
    /// on a background thread.
    fn run_on(
        &self,
        terminal: DefaultTerminal,
        handler: Box<dyn ElementPanelHandler>,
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
                session.draw()?;
            }
        }
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        let _ = reader.join();
        Ok(())
    }
}

impl ElementUiHost for RatatuiUiHost {
    /// Take over the terminal, run the application until its main panel is closed, and
    /// restore the terminal.  Blocks for the life of the application.
    fn run(&self, main_panel_handler: Box<dyn ElementPanelHandler>) {
        let terminal = ratatui::init();
        if self.mouse {
            let _ = execute!(io::stdout(), EnableMouseCapture);
        }
        let result = self.run_on(terminal, main_panel_handler);
        if self.mouse {
            let _ = execute!(io::stdout(), DisableMouseCapture);
        }
        ratatui::restore();
        if let Err(error) = result {
            eprintln!("retrace-ratatui: terminal error: {error}");
        }
    }
}
