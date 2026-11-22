use std::sync::{Arc, LazyLock};

/// The standard struct to use for do-nothing implementations of control traits.
/// Use [`InertControl::arc`] to get a shared `Arc` of one.
#[derive(Default)]
pub struct InertControl {}

const INERT_CONTROL: InertControl = InertControl {};

static INERT_CONTROL_ARC: LazyLock<Arc<InertControl>> = LazyLock::new(|| Arc::new(InertControl {}));

impl InertControl {
    /// Get a new instance
    pub fn new() -> Self {
        INERT_CONTROL
    }
    /// Get a reference to a static instance
    pub fn as_ref() -> &'static Self {
        &INERT_CONTROL
    }
    /// Get a shared Arc
    pub fn arc() -> Arc<Self> {
        (*INERT_CONTROL_ARC).clone()
    }
}

/// The standard struct to use for do-nothing implementations of component traits.
/// Use [`InertComponent::arc`] to get a shared `Arc` of one.
#[derive(Default)]
pub struct InertComponent {}

const INERT_COMPONENT: InertComponent = InertComponent {};

static INERT_COMPONENT_ARC: LazyLock<Arc<InertComponent>> =
    LazyLock::new(|| Arc::new(InertComponent {}));

impl InertComponent {
    /// Get a new instance
    pub fn new() -> Self {
        INERT_COMPONENT
    }
    /// Get a reference to a static instance
    pub fn as_ref() -> &'static Self {
        &INERT_COMPONENT
    }
    /// Get a shared Arc
    pub fn arc() -> Arc<Self> {
        (*INERT_COMPONENT_ARC).clone()
    }
}

/// The standard struct to use for do-nothing implementations of location traits:
/// [`ChildPosition`](crate::ChildPosition), [`Fragment`](crate::Fragment), and
/// [`MappedFragment`](crate::MappedFragment).  As a position, its content is
/// [ignored](crate::ChildPositionContents::Ignored); as a fragment, its every position
/// is inert.  Use [`InertLocation::arc`] to get a shared `Arc` of one.
#[derive(Default)]
pub struct InertLocation {}

const INERT_LOCATION: InertLocation = InertLocation {};

static INERT_LOCATION_ARC: LazyLock<Arc<InertLocation>> =
    LazyLock::new(|| Arc::new(InertLocation {}));

impl InertLocation {
    /// Get a new instance
    pub fn new() -> Self {
        INERT_LOCATION
    }
    /// Get a reference to a static instance
    pub fn as_ref() -> &'static Self {
        &INERT_LOCATION
    }
    /// Get a shared Arc
    pub fn arc() -> Arc<Self> {
        (*INERT_LOCATION_ARC).clone()
    }
}

/// The standard struct to use for do-nothing implementations of callback traits:
/// [`Listener`](crate::Listener), which it never connects or fires, and
/// [`ErrorReporter`](crate::ErrorReporter), which discards errors.  Use
/// [`InertCallback::arc`] to get a shared `Arc` of one.
#[derive(Default)]
pub struct InertCallback {}

const INERT_CALLBACK: InertCallback = InertCallback {};

static INERT_CALLBACK_ARC: LazyLock<Arc<InertCallback>> =
    LazyLock::new(|| Arc::new(InertCallback {}));

impl InertCallback {
    /// Get a new instance
    pub fn new() -> Self {
        INERT_CALLBACK
    }
    /// Get a reference to a static instance
    pub fn as_ref() -> &'static Self {
        &INERT_CALLBACK
    }
    /// Get a shared Arc
    pub fn arc() -> Arc<Self> {
        (*INERT_CALLBACK_ARC).clone()
    }
}

/// The standard struct to use for do-nothing implementations of context traits:
/// [`FlexObject`](crate::FlexObject), which provides no interfaces, and
/// [`BuildContext`](crate::BuildContext), which never refreshes anything and discards
/// reported errors.  Use [`InertContext::arc`] to get a shared `Arc` of one.
#[derive(Default)]
pub struct InertContext {}

const INERT_CONTEXT: InertContext = InertContext {};

static INERT_CONTEXT_ARC: LazyLock<Arc<InertContext>> = LazyLock::new(|| Arc::new(InertContext {}));

impl InertContext {
    /// Get a new instance
    pub fn new() -> Self {
        INERT_CONTEXT
    }
    /// Get a reference to a static instance
    pub fn as_ref() -> &'static Self {
        &INERT_CONTEXT
    }
    /// Get a shared Arc
    pub fn arc() -> Arc<Self> {
        (*INERT_CONTEXT_ARC).clone()
    }
}
