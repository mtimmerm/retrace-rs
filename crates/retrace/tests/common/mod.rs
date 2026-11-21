//! A fake presenter shared by the integration tests: it records every protocol call
//! as a string.

#![allow(dead_code)]

use std::error::Error;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use delegate_trait::delegate_trait;
use retrace::*;

// ---------------------------------------------------------------------------
// Fake presenter
// ---------------------------------------------------------------------------

#[derive(Default)]
pub struct FakeConnection {
    pub pings: Mutex<Vec<ElementId>>,
    pub closed: AtomicUsize,
}

impl ElementAppConnection for FakeConnection {
    fn close(&self) {
        self.closed.fetch_add(1, Ordering::SeqCst);
    }
    fn ping(&self, target_id: ElementId) {
        self.pings.lock().unwrap().push(target_id);
    }
}

/// Collects the content written for a slot as a list of `#id` and `"text"` items.
#[derive(Default)]
pub struct ContentCollector(pub Vec<String>);

impl TextContentSink for ContentCollector {
    fn add_text(&mut self, text: &str) {
        self.0.push(format!("{text:?}"));
    }
}

impl ElementContentSink for ContentCollector {
    fn add_element(&mut self, target_id: ElementId) {
        self.0.push(format!("#{target_id}"));
    }
}

/// Records protocol calls as strings.
#[derive(Default)]
pub struct RecordingSink {
    pub log: Vec<String>,
}

impl ElementAppUpdateSink for RecordingSink {
    fn create_element(&mut self, target_id: ElementId, iface: &str, style: &str) {
        self.log
            .push(format!("create #{target_id} {iface}/{style}"));
    }
    fn set_element_listeners(&mut self, target_id: ElementId, events: &[&str]) {
        self.log
            .push(format!("listeners #{target_id} {}", events.join(",")));
    }
    fn set_element_prop(&mut self, target_id: ElementId, name: &str, value: &PropValue<'_>) {
        self.log.push(format!("prop #{target_id} {name}={value:?}"));
    }
    fn send_element_message(&mut self, target_id: ElementId, name: &str, value: &PropValue<'_>) {
        self.log
            .push(format!("message #{target_id} {name}={value:?}"));
    }
    fn set_element_slot(
        &mut self,
        target_id: ElementId,
        slot_name: &str,
        content: &mut dyn ElementContentProvider,
    ) {
        let mut collector = ContentCollector::default();
        content.get_element_content(&mut collector);
        self.log.push(format!(
            "slot #{target_id} {slot_name:?} = [{}]",
            collector.0.join(" ")
        ));
    }
}

#[derive(Default)]
pub struct Errors(pub Mutex<Vec<String>>);

impl ErrorReporter for Errors {
    fn report(&self, context_message: &str, error: &dyn Error) {
        self.0
            .lock()
            .unwrap()
            .push(format!("{context_message}: {error}"));
    }
}

pub struct Harness {
    pub handler: RetraceElementAppHandler,
    pub connection: Arc<FakeConnection>,
    pub errors: Arc<Errors>,
    pub sink: RecordingSink,
}

impl Harness {
    /// A harness whose app's root window holds `root`.
    pub fn new(root: impl EncapsulatedComponent + 'static) -> Self {
        Self::with_renderer(move |_: &dyn BuildContext, window: &dyn WindowControl| {
            root.at(window.content());
            true
        })
    }

    /// A harness whose app's root is rendered by `renderer`.
    pub fn with_renderer(
        renderer: impl Fn(&dyn BuildContext, &dyn WindowControl) -> bool + Send + Sync + 'static,
    ) -> Self {
        let errors = Arc::new(Errors::default());
        Self {
            handler: RetraceElementAppHandler::new(Arc::new(renderer), errors.clone()),
            connection: Arc::new(FakeConnection::default()),
            errors,
            sink: RecordingSink::default(),
        }
    }

    pub fn create(&mut self) -> Vec<String> {
        self.handler.handle_create(
            self.connection.clone(),
            &mut self.sink,
            &Some(Self::INITIAL_AREA),
        );
        self.take_log()
    }

    /// The size of the root when the app is created.
    pub const INITIAL_AREA: LayoutArea = LayoutArea {
        width: 80.0,
        height: 25.0,
    };

    pub fn resize(&mut self, width: f64, height: f64) -> Vec<String> {
        self.handler.handle_resize(
            TARGET_ID_ROOT,
            &mut self.sink,
            &Some(LayoutArea { width, height }),
        );
        self.take_log()
    }

    pub fn take_log(&mut self) -> Vec<String> {
        std::mem::take(&mut self.sink.log)
    }

    pub fn input_value<'v>(
        &mut self,
        id: ElementId,
        value: impl Into<PropValue<'v>>,
    ) -> Vec<String> {
        self.handler
            .handle_input_value(id, &mut self.sink, INPUT_VALUE, &value.into());
        self.take_log()
    }

    pub fn input_message<'v>(
        &mut self,
        id: ElementId,
        name: &str,
        value: impl Into<PropValue<'v>>,
    ) -> Vec<String> {
        self.handler
            .handle_input_message(id, &mut self.sink, name, &value.into());
        self.take_log()
    }

    pub fn input_event(&mut self, id: ElementId, name: &str) -> Vec<String> {
        self.handler.handle_input_event(id, &mut self.sink, name);
        self.take_log()
    }

    pub fn pong(&mut self) -> Vec<String> {
        self.input_event(TARGET_ID_ROOT, INPUT_PONG)
    }

    pub fn pings(&self) -> Vec<ElementId> {
        self.connection.pings.lock().unwrap().clone()
    }

    pub fn errors(&self) -> Vec<String> {
        self.errors.0.lock().unwrap().clone()
    }
}

// ---------------------------------------------------------------------------
// A component whose build procedure is a closure
// ---------------------------------------------------------------------------

/// A shareable build procedure.
pub type BuildProc = Arc<dyn Fn(&dyn ChildPosition) + Send + Sync>;

/// A component that runs a closure as its build procedure, so that it is rebuilt when
/// what it read changes, by itself rather than with the whole root.
#[delegate_trait(ComponentImplDelegate)]
pub struct Procedure {
    base: ComponentBase,
    build: BuildProc,
}

impl ComponentImpl for Procedure {
    fn base(&self) -> &ComponentBase {
        &self.base
    }
    fn build(&self, target: &dyn ChildPosition) -> BuildResult {
        (self.build)(target);
        Ok(())
    }
}

/// A root component that places a [`Procedure`] running `build` at the root.
pub fn procedure_root(
    build: impl Fn(&dyn ChildPosition) + Send + Sync + 'static,
) -> impl EncapsulatedComponent + 'static {
    let build: BuildProc = Arc::new(build);
    // The root's renderer runs whenever the root is refreshed, so the procedure is
    // reused, keeping what it built.
    move |site: &dyn ChildPosition| {
        site.reuse_or_set(
            |old: &Procedure| {
                old.base().reset();
                true
            },
            |ctx| Procedure {
                base: ComponentBase::new(ctx.clone()),
                build: build.clone(),
            },
        );
    }
}

impl Harness {
    /// A harness whose root runs `build` inside a [`Procedure`], so that it is re-run
    /// whenever its build context is refreshed.
    pub fn with_procedure(build: impl Fn(&dyn ChildPosition) + Send + Sync + 'static) -> Self {
        Self::new(procedure_root(build))
    }
}
