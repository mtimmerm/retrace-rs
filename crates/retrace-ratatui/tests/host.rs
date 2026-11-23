//! Tests of the ratatui presenter, driving a [`AppSession`] on a `TestBackend` with a
//! real Retrace application behind it.

use std::error::Error;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

use delegate_trait::delegate_trait;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;
use ratatui::widgets::{Paragraph, Widget};
use retrace::{
    BuildContext, BuildResult, ChildPosition, ComponentBase, ComponentImpl, ComponentImplDelegate,
    DisplayControlExt, DisplayOnlyElementNode, ElementControl, ElementId, ElementNodeImpl,
    EncapsulatedComponent, ErrorReporter, INPUT_BLUR, INPUT_CLICK, INPUT_FOCUS, InterfaceKey,
    Listener, PropValue, RetraceElementAppHandler, SLOT_LABEL, SLOT_MAIN, SLOT_TITLE,
    SizedLayoutContext, StandardDS, StandardElementDS, WindowControl, WindowRenderer,
};
use retrace_ratatui::default_widgets::register_default_widgets;
use retrace_ratatui::{
    AppSession, ElementWidget, ElementWidgetBase, ElementWidgetControlContext, ElementWidgetImpl,
    ElementWidgetImplDelegate, FocusEvent, FocusEventKind, Message, RatatuiUiHost, SizeConstraint,
    SlotItem, TerminalMetrics, WidgetEvent, WidgetInput,
};

// ---------------------------------------------------------------------------
// A Retrace application made of a closure
// ---------------------------------------------------------------------------

/// A shareable build procedure.
type BuildProc = Arc<dyn Fn(&dyn ChildPosition) + Send + Sync>;

/// A component that runs a closure as its build procedure, so that refreshes re-run it.
#[delegate_trait(ComponentImplDelegate)]
struct Procedure {
    base: ComponentBase,
    build: BuildProc,
    /// Whether to build in a single window, or at the app's root directly, where each
    /// item is a window.
    in_window: bool,
}

impl ComponentImpl for Procedure {
    fn base(&self) -> &ComponentBase {
        &self.base
    }
    /// Build the procedure in a single window (a column that fills the terminal), or at
    /// the root.
    fn build(&self, target: &dyn ChildPosition) -> BuildResult {
        if !self.in_window {
            (self.build)(target);
            return Ok(());
        }
        let window = target.reuse_or_set(
            |old: &DisplayOnlyElementNode| {
                old.base().reset();
                true
            },
            |ctx| DisplayOnlyElementNode::new(ctx.clone(), "container", "col"),
        );
        window.init_str("width", ",");
        window.init_str("height", ",");
        (self.build)(window.slot(SLOT_MAIN));
        Ok(())
    }
}

/// A root component that places a [`Procedure`] at the root, building in the app's
/// only window.
fn procedure_root(
    build: impl Fn(&dyn ChildPosition) + Send + Sync + 'static,
) -> impl EncapsulatedComponent + 'static {
    procedure_at_root(build, true)
}

/// A root component that places a [`Procedure`] at the root, building in a single
/// window if `in_window`, or at the root itself, where each item is a window.
fn procedure_at_root(
    build: impl Fn(&dyn ChildPosition) + Send + Sync + 'static,
    in_window: bool,
) -> impl EncapsulatedComponent + 'static {
    let build: BuildProc = Arc::new(build);
    move |site: &dyn ChildPosition| {
        site.reuse_or_set(
            |old: &Procedure| {
                old.base().reset();
                true
            },
            |ctx| Procedure {
                base: ComponentBase::new(ctx.clone()),
                build: build.clone(),
                in_window,
            },
        );
    }
}

/// The renderer of an app whose root holds just `root`, which it places again, reusing
/// it, whenever the root is refreshed.
fn renderer(root: impl EncapsulatedComponent + 'static) -> Arc<WindowRenderer> {
    Arc::new(move |_ctx: &dyn BuildContext, window: &dyn WindowControl| {
        root.at(window.content());
        true
    })
}

#[derive(Default)]
struct Errors(Mutex<Vec<String>>);

impl ErrorReporter for Errors {
    fn report(&self, context_message: &str, error: &dyn Error) {
        self.0
            .lock()
            .unwrap()
            .push(format!("{context_message}: {error}"));
    }
}

// ---------------------------------------------------------------------------
// A button widget: draws `[label]` on one line, and is an input control
// ---------------------------------------------------------------------------

#[delegate_trait(ElementWidgetImplDelegate)]
struct Bracketed {
    base: ElementWidgetBase,
    focused: AtomicBool,
}

impl Bracketed {
    fn create(
        id: ElementId,
        iface: &str,
        style: &str,
        errors: Arc<dyn ErrorReporter>,
    ) -> Arc<dyn ElementWidget> {
        Arc::new(Self {
            base: ElementWidgetBase::new(id, iface, style, errors),
            focused: AtomicBool::new(false),
        })
    }

    /// Record the focus state the event ends up with, reporting the change if listened
    /// for.
    fn focus_changed<E>(&self, event: &mut WidgetEvent<E>) {
        let before = self.focused.swap(event.focus, Ordering::SeqCst);
        if before != event.focus {
            let name = if event.focus { INPUT_FOCUS } else { INPUT_BLUR };
            if self.base.listens_for(name) {
                event.send(self.base.id(), WidgetInput::Event(name), false);
            }
        }
    }

    fn click(&self, event: &mut WidgetEvent<impl Sized>) {
        if self.base.listens_for(INPUT_CLICK) {
            event.send(self.base.id(), WidgetInput::Event(INPUT_CLICK), true);
        }
    }
}

impl ElementWidgetImpl for Bracketed {
    fn base(&self) -> &ElementWidgetBase {
        &self.base
    }
    fn layout_width(&self, _metrics: &TerminalMetrics) -> SizeConstraint {
        SizeConstraint::fixed(10)
    }
    fn layout_height(&self, _width: u16) -> SizeConstraint {
        SizeConstraint::fixed(1)
    }
    fn render(&self, area: Rect, buf: &mut Buffer) {
        let label: String = self
            .base
            .slot_items("label")
            .iter()
            .filter_map(|item| match item {
                SlotItem::Text(t) => Some(t.to_string()),
                _ => None,
            })
            .collect();
        Paragraph::new(format!("[{label}]")).render(area, buf);
    }
    fn handle_key(&self, event: &mut WidgetEvent<KeyEvent>) -> bool {
        if matches!(event.event.code, KeyCode::Enter | KeyCode::Char(' ')) {
            self.click(event);
        }
        false
    }
    fn handle_mouse(&self, event: &mut WidgetEvent<MouseEvent>) -> bool {
        if event.event.kind == MouseEventKind::Down(MouseButton::Left) {
            if self.base.has_listeners() {
                event.focus = true;
                event.consume();
            }
            self.focus_changed(event);
            self.click(event);
        }
        false
    }
    fn handle_focus(&self, event: &mut WidgetEvent<FocusEvent>) -> bool {
        if event.event.kind == FocusEventKind::Blur {
            event.focus = false;
        } else if self.base.has_listeners() {
            event.focus = !event.focus;
        }
        self.focus_changed(event);
        false
    }
}

// ---------------------------------------------------------------------------
// Harness
// ---------------------------------------------------------------------------

/// A host that knows `button/bracket` (a [`Bracketed`]) besides the standard
/// containers and the default widgets, reporting errors to `errors`.
fn host(errors: &Arc<Errors>) -> RatatuiUiHost {
    let mut host = RatatuiUiHost::new(errors.clone());
    host.register("button", "bracket", Bracketed::create);
    register_default_widgets(&mut host);
    host
}

/// A session on a 20x5 test terminal, presenting `build` inside a procedure, with the
/// receiver of the messages the application queues.
fn session(
    build: impl Fn(&dyn ChildPosition) + Send + Sync + 'static,
) -> (AppSession<TestBackend>, Receiver<Message>, Arc<Errors>) {
    let errors = Arc::new(Errors::default());
    let handler = RetraceElementAppHandler::new(renderer(procedure_root(build)), errors.clone());
    let terminal = Terminal::new(TestBackend::new(20, 5)).unwrap();
    let (session, receiver) = host(&errors).session(terminal, Box::new(handler));
    (session, receiver, errors)
}

/// The rows of the terminal, trimmed on the right.
fn screen(session: &AppSession<TestBackend>) -> Vec<String> {
    let buffer = session.terminal().backend().buffer();
    let area = buffer.area;
    (0..area.height)
        .map(|y| {
            let row: String = (0..area.width)
                .map(|x| buffer[(x, y)].symbol().to_owned())
                .collect();
            row.trim_end().to_owned()
        })
        .collect()
}

fn key(code: KeyCode) -> Message {
    Message::Event(Event::Key(KeyEvent::new(code, KeyModifiers::NONE)))
}

fn click(column: u16, row: u16) -> Message {
    Message::Event(Event::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }))
}

/// A build procedure with a title and a button that counts its clicks.
fn title_and_button(
    clicks: &Arc<AtomicUsize>,
) -> impl Fn(&dyn ChildPosition) + Send + Sync + 'static {
    let ds = StandardElementDS::new();
    let clicks = clicks.clone();
    move |site: &dyn ChildPosition| {
        let list = site.fragment();
        list.next().text("Title");
        let button = ds.button(list.next(), "bracket", "ok");
        button.label().text("OK");
        if button.is_clicked() {
            clicks.fetch_add(1, Ordering::SeqCst);
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[test]
fn content_is_drawn_as_a_vertical_stack() {
    let ds = StandardElementDS::new();
    let (mut session, _, errors) = session(move |site| {
        let list = site.fragment();
        list.next().text("Hello");
        let card = ds.container(list.next(), "col");
        card.slot(SLOT_TITLE).text("Card");
        card.content().text("inside");
        list.next().text("Bye");
    });
    session.draw().unwrap();
    // A column arranges its main slot only; the title slot is not shown.
    assert_eq!(screen(&session), ["Hello", "inside", "Bye", "", ""]);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn unsupported_elements_are_reported_and_take_no_space() {
    let ds = StandardElementDS::new();
    let (mut session, _, errors) = session(move |site| {
        let list = site.fragment();
        list.next().text("Hello");
        ds.icon(list.next(), "unicorn");
        let card = ds.container(list.next(), "plain");
        card.content().text("hidden");
        list.next().text("Bye");
    });
    session.draw().unwrap();
    assert_eq!(screen(&session), ["Hello", "Bye", "", "", ""]);
    assert_eq!(
        *errors.0.lock().unwrap(),
        [
            "Creating an element: no widget is registered for elements with iface \"icon\" and style \"unicorn\"",
            "Creating an element: no widget is registered for elements with iface \"container\" and style \"plain\"",
        ]
    );
}

#[test]
fn a_ping_rebuilds_and_redraws() {
    let text = Arc::new(Mutex::new("one".to_owned()));
    let refresh = Arc::new(Mutex::new(None::<Arc<dyn Listener>>));
    let (t, r) = (text.clone(), refresh.clone());
    let (mut session, receiver, errors) = session(move |site| {
        *r.lock().unwrap() = Some(site.context().refresh_listener());
        site.text(&t.lock().unwrap());
    });
    session.draw().unwrap();
    assert_eq!(screen(&session)[0], "one");

    // The application changes its state and asks for a refresh: the app queues a
    // ping of the root through its connection, and the pong rebuilds the UI.
    *text.lock().unwrap() = "two".to_owned();
    refresh.lock().unwrap().as_ref().unwrap().fire();
    let message = receiver.try_recv().unwrap();
    assert!(matches!(message, Message::Ping(0)), "{message:?}");
    session.handle(message);
    session.draw().unwrap();
    assert_eq!(screen(&session)[0], "two");
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn keyboard_focus_and_enter_click_a_button() {
    let clicks = Arc::new(AtomicUsize::new(0));
    let (mut session, _, errors) = session(title_and_button(&clicks));
    session.draw().unwrap();
    assert_eq!(screen(&session)[..2], ["Title", "[OK]"]);

    // Enter with nothing focused does nothing; Tab focuses the button (the only
    // element that listens for input), then Enter and Space click it.
    session.handle(key(KeyCode::Enter));
    assert_eq!(clicks.load(Ordering::SeqCst), 0);
    session.handle(key(KeyCode::Tab));
    session.handle(key(KeyCode::Enter));
    assert_eq!(clicks.load(Ordering::SeqCst), 1);
    session.handle(key(KeyCode::Char(' ')));
    assert_eq!(clicks.load(Ordering::SeqCst), 2);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn a_mouse_click_goes_to_the_element_under_it() {
    let clicks = Arc::new(AtomicUsize::new(0));
    let (mut session, _, errors) = session(title_and_button(&clicks));
    session.draw().unwrap();

    // The button is on the row after the title.  Clicking the title does nothing.
    session.handle(click(0, 0));
    assert_eq!(clicks.load(Ordering::SeqCst), 0);
    session.handle(click(0, 1));
    assert_eq!(clicks.load(Ordering::SeqCst), 1);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn the_app_takes_what_its_windows_dont_and_closes_itself() {
    // The root's renderer titles the app, counts the clicks the windows let through,
    // and closes the app on Ctrl+C.
    let clicks = Arc::new(AtomicUsize::new(0));
    let c = clicks.clone();
    let renderer = move |_ctx: &dyn BuildContext, root: &dyn WindowControl| {
        root.set_prop(retrace::PROP_TITLE, "Title".into());
        root.content().text("x");
        if root.is_clicked() {
            c.fetch_add(1, Ordering::SeqCst);
        }
        let key = root.take_message(&[retrace::MSG_KEY]);
        key.is_none_or(|(_, key)| key.as_str() != Some("Control+c"))
    };
    let errors = Arc::new(Errors::default());
    let handler = RetraceElementAppHandler::new(Arc::new(renderer), errors.clone());
    let terminal = Terminal::new(TestBackend::new(20, 5)).unwrap();
    let (mut session, receiver) = host(&errors).session(terminal, Box::new(handler));
    session.draw().unwrap();
    assert_eq!(session.title().as_deref(), Some("Title"));

    // A click on the text, which doesn't take it.
    session.handle(Message::Event(Event::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: 9,
        row: 2,
        modifiers: KeyModifiers::NONE,
    })));
    assert_eq!(clicks.load(Ordering::SeqCst), 1);

    // Other keys don't close the app; Ctrl+C does, through the app's connection.
    session.handle(key(KeyCode::Char('q')));
    assert!(receiver.try_recv().is_err());
    session.handle(Message::Event(Event::Key(KeyEvent::new(
        KeyCode::Char('c'),
        KeyModifiers::CONTROL,
    ))));
    let message = receiver.try_recv().unwrap();
    assert!(matches!(message, Message::Close));
    session.handle(message);
    assert!(session.is_closed());
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn nested_changes_invalidate_the_ancestors_so_layout_follows() {
    let ds = StandardElementDS::new();
    let text = Arc::new(Mutex::new("a".to_owned()));
    let refresh = Arc::new(Mutex::new(None::<Arc<dyn Listener>>));
    let (t, r) = (text.clone(), refresh.clone());
    let (mut session, receiver, errors) = session(move |site| {
        *r.lock().unwrap() = Some(site.context().refresh_listener());
        let list = site.fragment();
        list.next().text("Hello");
        let card = ds.container(list.next(), "col");
        card.content().text(&t.lock().unwrap());
        list.next().text("Bye");
    });
    session.draw().unwrap();
    assert_eq!(screen(&session), ["Hello", "a", "Bye", "", ""]);

    // The card's content grows to two lines.  The card's and the root's constraints
    // must be invalidated, or the card would keep its one-row height.
    *text.lock().unwrap() = "a\nb".to_owned();
    refresh.lock().unwrap().as_ref().unwrap().fire();
    session.handle(receiver.try_recv().unwrap());
    session.draw().unwrap();
    assert_eq!(screen(&session), ["Hello", "a", "b", "Bye", ""]);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn tab_order_moves_between_buttons_and_wraps() {
    let ds = StandardElementDS::new();
    let clicks = Arc::new(Mutex::new(Vec::<&'static str>::new()));
    let c = clicks.clone();
    let (mut session, _, errors) = session(move |site| {
        let list = site.fragment();
        for name in ["one", "two"] {
            let button = ds.button(list.next(), "bracket", name);
            button.label().text(name);
            if button.is_clicked() {
                c.lock().unwrap().push(name);
            }
        }
    });
    session.draw().unwrap();

    // Tab focuses the first button; Tab again the second; Enter clicks it; Tab wraps
    // around to the first; Shift+Tab wraps back to the second.
    session.handle(key(KeyCode::Tab));
    session.handle(key(KeyCode::Tab));
    session.handle(key(KeyCode::Enter));
    session.handle(key(KeyCode::Tab));
    session.handle(key(KeyCode::Enter));
    session.handle(key(KeyCode::BackTab));
    session.handle(key(KeyCode::Enter));
    assert_eq!(*clicks.lock().unwrap(), ["two", "one", "two"]);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn arrow_keys_move_the_focus_by_alignment() {
    // Two rows of two buttons, each button 10 columns wide on a 20-column terminal:
    //   [a][b]
    //   [c][d]
    let ds = StandardElementDS::new();
    let clicks = Arc::new(Mutex::new(Vec::<&'static str>::new()));
    let c = clicks.clone();
    let (mut session, _, errors) = session(move |site| {
        let rows = site.fragment();
        for names in [["a", "b"], ["c", "d"]] {
            let row = ds.container(rows.next(), "row");
            let cells = row.content().fragment();
            for name in names {
                let button = ds.button(cells.next(), "bracket", name);
                button.label().text(name);
                if button.is_clicked() {
                    c.lock().unwrap().push(name);
                }
            }
        }
    });
    session.draw().unwrap();
    assert_eq!(screen(&session)[..2], ["[a]       [b]", "[c]       [d]"]);

    // Tab enters the first row at `a`; Right moves along the row to `b`; Down leaves
    // the row and enters the second one at the button aligned with `b`, which is `d`;
    // Up goes back to `b`; Left to `a`; Down from `a` reaches `c`.
    session.handle(key(KeyCode::Tab));
    session.handle(key(KeyCode::Right));
    session.handle(key(KeyCode::Down));
    session.handle(key(KeyCode::Enter));
    session.handle(key(KeyCode::Up));
    session.handle(key(KeyCode::Enter));
    session.handle(key(KeyCode::Left));
    session.handle(key(KeyCode::Down));
    session.handle(key(KeyCode::Enter));
    // A move that runs off the end starts again from the beginning: Down from `c`
    // enters the first row at the button aligned with it, `a`.
    session.handle(key(KeyCode::Down));
    session.handle(key(KeyCode::Enter));
    assert_eq!(*clicks.lock().unwrap(), ["d", "b", "c", "a"]);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn terminal_metrics_reach_every_element() {
    /// Takes half the terminal's width, and shows the width it was given.
    #[delegate_trait(ElementWidgetImplDelegate)]
    struct Ruler {
        base: ElementWidgetBase,
    }
    impl ElementWidgetImpl for Ruler {
        fn base(&self) -> &ElementWidgetBase {
            &self.base
        }
        fn layout_width(&self, metrics: &TerminalMetrics) -> SizeConstraint {
            // Half the terminal, so the constraint depends on the metrics.
            self.base
                .layout_width(|| SizeConstraint::fixed(metrics.width / 2))
        }
        fn layout_height(&self, _width: u16) -> SizeConstraint {
            SizeConstraint::fixed(1)
        }
        fn render(&self, area: Rect, buf: &mut Buffer) {
            Paragraph::new(format!("{}", area.width)).render(area, buf);
        }
    }

    let ds = StandardElementDS::new();
    let errors = Arc::new(Errors::default());
    let handler = RetraceElementAppHandler::new(
        renderer(procedure_root(move |site| {
            let row = ds.container(site, "row");
            ds.icon(row.content(), "ruler");
        })),
        errors.clone(),
    );
    let mut host = host(&errors);
    host.register(
        "icon",
        "ruler",
        |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
            Arc::new(Ruler {
                base: ElementWidgetBase::new(id, iface, style, errors),
            }) as Arc<dyn ElementWidget>
        },
    );
    let terminal = Terminal::new(TestBackend::new(20, 5)).unwrap();
    let (mut session, _) = host.session(terminal, Box::new(handler));

    // Created on a 20-column terminal: allocated half of it.
    session.draw().unwrap();
    assert_eq!(screen(&session)[0], "10");
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn a_stack_renders_its_children_in_the_same_place_last_on_top() {
    let ds = StandardElementDS::new();
    let clicks = Arc::new(Mutex::new(Vec::<&'static str>::new()));
    let c = clicks.clone();
    let (mut session, _, errors) = session(move |site| {
        let stack = ds.container(site, "stack");
        let layers = stack.content().fragment();
        layers.next().text("abcdefghijkl");
        for name in ["under", "over"] {
            let button = ds.button(layers.next(), "bracket", name);
            button.label().text(name);
            if button.is_clicked() {
                c.lock().unwrap().push(name);
            }
        }
    });
    session.draw().unwrap();
    // Each layer is drawn over the previous one, leaving the rest of it showing: the
    // text, then `[under]` over it, then the shorter `[over]` over that.
    assert_eq!(screen(&session)[0], "[over]]hijkl");

    // A click goes to the topmost child under the pointer.
    session.handle(click(0, 0));
    assert_eq!(*clicks.lock().unwrap(), ["over"]);
    // Tab order is still bottom to top: from `over`, Shift+Tab reaches `under`.
    session.handle(key(KeyCode::BackTab));
    session.handle(key(KeyCode::Enter));
    assert_eq!(*clicks.lock().unwrap(), ["over", "under"]);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn size_properties_override_the_calculated_constraints() {
    let (mut session, _, errors) = session(|site| {
        let list = site.fragment();
        // A row that would be one line tall, told to be three; its text keeps its width.
        let row = list.next().reuse_or_set(
            |old: &DisplayOnlyElementNode| {
                old.base().reset();
                true
            },
            |ctx| DisplayOnlyElementNode::new(ctx.clone(), "container", "row"),
        );
        row.init_str("height", "3");
        row.slot(SLOT_MAIN).text("tall");
        list.next().text("Bye");
    });
    session.draw().unwrap();
    assert_eq!(screen(&session), ["tall", "", "", "Bye", ""]);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn an_invalid_size_property_is_reported_and_cleared() {
    let (mut session, _, errors) = session(|site| {
        let row = site.reuse_or_set(
            |old: &DisplayOnlyElementNode| {
                old.base().reset();
                true
            },
            |ctx| DisplayOnlyElementNode::new(ctx.clone(), "container", "row"),
        );
        row.init_str("height", "tall");
        row.slot(SLOT_MAIN).text("x");
    });
    session.draw().unwrap();
    // The property is cleared, so the row takes its calculated one-line height.
    assert_eq!(screen(&session)[..2], ["x", ""]);
    assert_eq!(
        *errors.0.lock().unwrap(),
        [
            "Setting an element property: String(\"tall\") is not a valid value for the height property"
        ]
    );
}

#[test]
fn margins_are_added_to_the_constraints_and_kept_clear() {
    let (mut session, _, errors) = session(|site| {
        let list = site.fragment();
        let row = list.next().reuse_or_set(
            |old: &DisplayOnlyElementNode| {
                old.base().reset();
                true
            },
            |ctx| DisplayOnlyElementNode::new(ctx.clone(), "container", "row"),
        );
        row.init_str("margins", "1,2");
        // A specified size doesn't include the margins: they are added on top.
        row.init_str("height", "2");
        row.slot(SLOT_MAIN).text("x");
        list.next().text("Bye");
    });
    session.draw().unwrap();
    assert_eq!(screen(&session), ["", "  x", "", "", "Bye"]);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn gap_spaces_the_children_of_rows_and_columns() {
    let (mut session, _, errors) = session(|site| {
        let list = site.fragment();
        let container = |site: &dyn ChildPosition, style: &'static str| {
            site.reuse_or_set(
                |old: &DisplayOnlyElementNode| {
                    old.base().reset();
                    true
                },
                |ctx| DisplayOnlyElementNode::new(ctx.clone(), "container", style),
            )
        };
        // A row with a numeric gap, rounded; a column with a string gap.
        let row = container(list.next(), "row");
        row.init_number("gap", 1.6);
        let cells = row.slot(SLOT_MAIN).fragment();
        cells.next().text("a");
        cells.next().text("b");
        cells.next().text("c");
        let col = container(list.next(), "col");
        col.init_str("gap", " 1 ");
        let rows = col.slot(SLOT_MAIN).fragment();
        rows.next().text("x");
        rows.next().text("y");
        // A gap has no effect on a single child, and an invalid one is reported and
        // ignored.
        let lone = container(list.next(), "row");
        lone.init_str("gap", "two");
        lone.slot(SLOT_MAIN).text("z");
    });
    session.draw().unwrap();
    assert_eq!(screen(&session), ["a  b  c", "x", "", "y", "z"]);
    assert_eq!(
        *errors.0.lock().unwrap(),
        ["Setting an element property: String(\"two\") is not a valid value for the gap property"]
    );
}

#[test]
fn blank_spacing_properties_are_no_value() {
    let (mut session, _, errors) = session(|site| {
        let row = site.reuse_or_set(
            |old: &DisplayOnlyElementNode| {
                old.base().reset();
                true
            },
            |ctx| DisplayOnlyElementNode::new(ctx.clone(), "container", "row"),
        );
        // Blank strings, as from an empty text field, are accepted and change nothing.
        row.init_str("gap", "");
        row.init_str("padding", " ");
        row.init_str("margins", "");
        let cells = row.slot(SLOT_MAIN).fragment();
        cells.next().text("a");
        cells.next().text("b");
    });
    session.draw().unwrap();
    assert_eq!(screen(&session)[0], "ab");
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn justify_places_children_along_the_axis() {
    let (mut session, _, errors) = session(|site| {
        let list = site.fragment();
        let container = |site: &dyn ChildPosition, style: &'static str| {
            site.reuse_or_set(
                |old: &DisplayOnlyElementNode| {
                    old.base().reset();
                    true
                },
                |ctx| DisplayOnlyElementNode::new(ctx.clone(), "container", style),
            )
        };
        // Rows that fill the width, with their children packed at the end and in the
        // middle, with a gap.  (Text doesn't grow past its longest line.)
        for justify in ["end", " center "] {
            let row = container(list.next(), "row");
            row.init_str("width", ",");
            row.init_str("justify", justify);
            row.init_number("gap", 1.0);
            let cells = row.slot(SLOT_MAIN).fragment();
            cells.next().text("a");
            cells.next().text("b");
        }
        // A column taller than its content, packed at the bottom; a numeric height.
        let col = container(list.next(), "col");
        col.init_str("justify", "end");
        col.init_number("height", 2.0);
        col.slot(SLOT_MAIN).text("x");
        // An invalid justification is reported and the default (start) used.
        let bad = container(list.next(), "row");
        bad.init_str("justify", "middle");
        bad.slot(SLOT_MAIN).text("y");
    });
    session.draw().unwrap();
    assert_eq!(
        screen(&session),
        ["                 a b", "        a b", "", "x", "y"]
    );
    assert_eq!(
        *errors.0.lock().unwrap(),
        [
            "Setting an element property: String(\"middle\") is not a valid value for the justify property"
        ]
    );
}

#[test]
fn align_places_children_across_the_axis() {
    let (mut session, _, errors) = session(|site| {
        let list = site.fragment();
        let container = |site: &dyn ChildPosition, style: &'static str| {
            site.reuse_or_set(
                |old: &DisplayOnlyElementNode| {
                    old.base().reset();
                    true
                },
                |ctx| DisplayOnlyElementNode::new(ctx.clone(), "container", style),
            )
        };
        // A row taller than its children, which are centered in it.
        let row = container(list.next(), "row");
        row.init_str("align", "center");
        row.init_number("height", 3.0);
        let cells = row.slot(SLOT_MAIN).fragment();
        cells.next().text("a");
        cells.next().text("b");
        // Columns that fill the width, whose children are flush right and centered, at
        // their own widths.
        let col = container(list.next(), "col");
        col.init_str("width", ",");
        col.init_str("align", "end");
        col.slot(SLOT_MAIN).text("x");
        let col = container(list.next(), "col");
        col.init_str("width", ",");
        col.init_str("align", " center ");
        col.slot(SLOT_MAIN).text("ab");
    });
    session.draw().unwrap();
    assert_eq!(
        screen(&session),
        ["", "ab", "", "                   x", "         ab"]
    );
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn stack_places_children_in_both_directions() {
    let (mut session, _, errors) = session(|site| {
        let list = site.fragment();
        let container = |site: &dyn ChildPosition, style: &'static str| {
            site.reuse_or_set(
                |old: &DisplayOnlyElementNode| {
                    old.base().reset();
                    true
                },
                |ctx| DisplayOnlyElementNode::new(ctx.clone(), "container", style),
            )
        };
        // `justify` places horizontally and `align` vertically, in a stack that fills
        // the width.
        let stack = container(list.next(), "stack");
        stack.init_str("width", ",");
        stack.init_str("justify", "end");
        stack.init_str("align", "center");
        stack.init_number("height", 3.0);
        stack.slot(SLOT_MAIN).text("ab");
        list.next().text("z");
        // An invalid alignment is reported and the default (start) used.
        let bad = container(list.next(), "row");
        bad.init_str("align", "middle");
        bad.slot(SLOT_MAIN).text("w");
    });
    session.draw().unwrap();
    assert_eq!(screen(&session), ["", "                  ab", "", "z", "w"]);
    assert_eq!(
        *errors.0.lock().unwrap(),
        [
            "Setting an element property: String(\"middle\") is not a valid value for the align property"
        ]
    );
}

#[test]
fn padding_is_inside_the_border_and_included_in_a_specified_size() {
    let ds = StandardElementDS::new();
    let errors = Arc::new(Errors::default());
    let handler = RetraceElementAppHandler::new(
        renderer(procedure_root(move |site| {
            let list = site.fragment();
            // A padded button beside some text, so that it isn't stretched: the padding
            // goes outside the brackets.
            let top = ds.container(list.next(), "row");
            let cells = top.content().fragment();
            let button = cells.next().reuse_or_set(
                |old: &DisplayOnlyElementNode| {
                    old.base().reset();
                    true
                },
                |ctx| DisplayOnlyElementNode::new(ctx.clone(), "button", "secondary"),
            );
            button.init_str("padding", ",1");
            button.slot(SLOT_LABEL).text("OK");
            cells.next().text("x");
            // A padded row whose specified height includes the padding: three rows in
            // all, with its content on the middle one.
            let row = list.next().reuse_or_set(
                |old: &DisplayOnlyElementNode| {
                    old.base().reset();
                    true
                },
                |ctx| DisplayOnlyElementNode::new(ctx.clone(), "container", "row"),
            );
            row.init_str("padding", "1,2");
            row.init_str("height", "3");
            row.slot(SLOT_MAIN).text("y");
            list.next().text("Bye");
        })),
        errors.clone(),
    );
    let terminal = Terminal::new(TestBackend::new(20, 8)).unwrap();
    let (mut session, _) = host(&errors).session(terminal, Box::new(handler));
    session.draw().unwrap();
    assert_eq!(
        screen(&session),
        [" [ OK ] x", "", "  y", "", "Bye", "", "", ""]
    );
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn windows_stack_and_only_the_top_one_takes_input() {
    let ds = StandardElementDS::new();
    let clicks = Arc::new(Mutex::new(Vec::<&str>::new()));
    let dialog_open = Arc::new(AtomicBool::new(true));
    let (c, open) = (clicks.clone(), dialog_open.clone());
    let errors = Arc::new(Errors::default());
    let build = move |site: &dyn ChildPosition| {
        // Each item at the root is a window: a full-size one, and a dialog over it.
        let windows = site.fragment();
        let main = ds.container(windows.next(), "col");
        main.init_str("width", ",");
        main.init_str("height", ",");
        let under = ds.button(main.content(), "bracket", "under");
        under.label().text("Under");
        if under.is_clicked() {
            c.lock().unwrap().push("under");
        }
        if open.load(Ordering::SeqCst) {
            let dialog = ds.container(windows.next(), "row");
            let top = ds.button(dialog.content(), "bracket", "top");
            top.label().text("Top");
            if top.is_clicked() {
                c.lock().unwrap().push("top");
                open.store(false, Ordering::SeqCst);
                site.context().refresh_listener().fire();
            }
        }
    };
    let handler =
        RetraceElementAppHandler::new(renderer(procedure_at_root(build, false)), errors.clone());
    let terminal = Terminal::new(TestBackend::new(20, 5)).unwrap();
    let (mut session, _) = host(&errors).session(terminal, Box::new(handler));
    session.draw().unwrap();
    // The dialog is sized by its content and centered over the window under it.
    assert_eq!(screen(&session), ["[Under]", "", "     [Top]", "", ""]);

    // A press on the window under the dialog goes nowhere; Tab finds only the dialog.
    session.handle(click(1, 0));
    session.handle(key(KeyCode::Tab));
    session.handle(key(KeyCode::Enter));
    assert_eq!(*clicks.lock().unwrap(), ["top"]);

    // The dialog closed itself, so the window under it takes input again.
    session.draw().unwrap();
    assert_eq!(screen(&session)[2], "");
    session.handle(key(KeyCode::Tab));
    session.handle(key(KeyCode::Enter));
    assert_eq!(*clicks.lock().unwrap(), ["top", "under"]);
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn the_root_element_is_the_presenters() {
    let errors = Arc::new(Errors::default());
    // An app handler that tries to create the root, as the old protocol had it.
    struct CreatesRoot;
    impl retrace::ElementAppHandler for CreatesRoot {
        fn handle_create(
            &mut self,
            _connection: Arc<dyn retrace::ElementAppConnection>,
            update_sink: &mut dyn retrace::ElementAppUpdateSink,
            _layout_area: &Option<retrace::LayoutArea>,
        ) {
            update_sink.create_element(retrace::TARGET_ID_ROOT, "container", "col");
        }
    }
    let terminal = Terminal::new(TestBackend::new(20, 5)).unwrap();
    let (mut session, _) = host(&errors).session(terminal, Box::new(CreatesRoot));
    session.draw().unwrap();
    assert_eq!(
        *errors.0.lock().unwrap(),
        [
            "Creating an element: the root element is the presenter's, so it can't be created (with iface \"container\" and style \"col\")"
        ]
    );
}

#[test]
fn the_terminal_size_is_the_apps_layout_area() {
    let ds = StandardElementDS::new();
    let (mut session, _, errors) = session(move |site| {
        let ctx = site.context();
        let layout = InterfaceKey::<SizedLayoutContext>::get(ctx).unwrap();
        let area = (*layout.lock_read(Some(&ctx.refresh_listener()))).unwrap();
        let col = ds.container(site, "col");
        col.content()
            .text(&format!("{}x{}", area.width, area.height));
    });
    session.draw().unwrap();
    assert_eq!(screen(&session)[0], "20x5");

    // The application hears of a resize, and rebuilds what depends on the size (the
    // test backend's buffer stays the same).
    session.handle(Message::Event(Event::Resize(16, 4)));
    session.draw().unwrap();
    assert_eq!(screen(&session)[0], "16x4");
    assert!(errors.0.lock().unwrap().is_empty());
}

#[test]
fn messages_reach_the_widget() {
    /// Shows the messages it was sent.
    #[delegate_trait(ElementWidgetImplDelegate)]
    struct Echo {
        base: ElementWidgetBase,
        heard: parking_lot::Mutex<String>,
    }
    impl ElementWidgetImpl for Echo {
        fn base(&self) -> &ElementWidgetBase {
            &self.base
        }
        fn layout_width(&self, _metrics: &TerminalMetrics) -> SizeConstraint {
            SizeConstraint::fixed(20)
        }
        fn layout_height(&self, _width: u16) -> SizeConstraint {
            SizeConstraint::fixed(1)
        }
        fn render(&self, area: Rect, buf: &mut Buffer) {
            Paragraph::new(self.heard.lock().as_str()).render(area, buf);
        }
        fn handle_control_message(
            &self,
            ctx: &mut ElementWidgetControlContext,
            name: &str,
            value: &PropValue<'_>,
        ) {
            let _ = ctx;
            let number = value.as_number().unwrap_or_default();
            self.heard.lock().push_str(&format!("{name}{number} "));
        }
    }

    let ds = StandardElementDS::new();
    let errors = Arc::new(Errors::default());
    let handler = RetraceElementAppHandler::new(
        renderer(procedure_root(move |site| {
            let col = ds.container(site, "col");
            let echo = ds.icon(col.content(), "echo");
            echo.send_message("go", 1.into());
            echo.send_message("go", 2.into());
        })),
        errors.clone(),
    );
    let mut host = host(&errors);
    host.register(
        "icon",
        "echo",
        |id: ElementId, iface: &str, style: &str, errors: Arc<dyn ErrorReporter>| {
            Arc::new(Echo {
                base: ElementWidgetBase::new(id, iface, style, errors),
                heard: Default::default(),
            }) as Arc<dyn ElementWidget>
        },
    );
    let terminal = Terminal::new(TestBackend::new(20, 5)).unwrap();
    let (mut session, _) = host.session(terminal, Box::new(handler));
    session.draw().unwrap();
    // Both messages arrive, in order.
    assert_eq!(screen(&session)[0], "go1 go2");
    assert!(errors.0.lock().unwrap().is_empty());
}
