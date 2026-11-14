//! Utilities for dispatching and waiting for events
use parking_lot::Mutex;
use std::sync::Arc;

/// A target for event dispatch.
/// An `Arc<dyn Listener>` can be registered with an observable
/// to receive events.
/// The `is_connected()` method can be called to determine if
/// the listener is still connected. Disconnected listeners
/// must consume minimal resources.
pub trait Listener: Send + Sync {
    /// Send the event that the listener is waiting for
    fn fire(&self);
    /// Determine whether or not the listener is still connected.
    /// If this returns `false`, the listener is not "connected", and
    /// no longer needs to receive events.  Once disconnected, a
    /// Listener will never become connected again.
    fn is_connected(&self) -> bool;
}

/// The inert listener: `()` does nothing when fired, and is never connected.
impl Listener for () {
    fn fire(&self) {}

    fn is_connected(&self) -> bool {
        false
    }
}

/// An implementation of this trait represents a possibly recurring event
/// that can be waited for.
///
/// Typical use:
/// 1. call `add_wait` to make sure you catch the next event
/// 2. process the previous event, if any
/// 3. wait for `fire()`
///
/// This makes sure that no event will be missed.
pub trait Waitable {
    /// Add a listener that will be fired on the next occurrence of the
    /// event.  This method waits ONLY FOR ONE OCCURRENCE. Once the listener
    /// is fired, it will be forgotten.  Listeners will eventually be dropped
    /// after they become disconnected, so they do not need to be removed.
    fn add_wait(&self, listener: Arc<dyn Listener>);
}

struct WaitListState {
    listeners: Vec<Arc<dyn Listener>>,
    gc_wpos: usize,
    gc_rpos: usize,
}

/// A standard implementation of [`Waitable`].
/// This stores a list of listeners, and fires and forgets them on demand.
/// An efficient garbage collection process limits the number of disconnected
/// listeners that will be remembered.
pub struct WaitList {
    state: Mutex<WaitListState>,
}
impl Default for WaitList {
    fn default() -> Self {
        Self::new()
    }
}
impl WaitList {
    /// Create a new WaitList
    pub fn new() -> Self {
        WaitList {
            state: Mutex::new(WaitListState {
                listeners: Vec::new(),
                gc_rpos: 0,
                gc_wpos: 0,
            }),
        }
    }
    /// Fire and forget all the registered listeners
    pub fn fire(&self) {
        loop {
            let l = {
                let mut st = self.state.lock();
                if st.gc_rpos >= st.listeners.len() {
                    let w = st.gc_wpos;
                    st.listeners.truncate(w);
                    st.gc_rpos = 0;
                    st.gc_wpos = 0;
                }
                st.listeners.pop()
            };
            match l {
                Some(l) => l,
                None => break,
            }
            .fire();
        }
    }
}

impl Waitable for WaitList {
    fn add_wait(&self, listener: Arc<dyn Listener>) {
        if !listener.is_connected() {
            return;
        }
        let mut st = self.state.lock();
        if st.listeners.iter().any(|l| Arc::ptr_eq(l, &listener)) {
            return;
        }
        if st.gc_wpos < st.gc_rpos {
            let pos = st.gc_wpos;
            st.gc_wpos = pos + 1;
            st.listeners[pos] = listener;
            return;
        }
        st.listeners.push(listener);
        for _ in 0..2 {
            let sz = st.listeners.len();
            if sz < 4 {
                break;
            }
            let r = st.gc_rpos;
            let w = st.gc_wpos;
            if r >= sz {
                st.listeners.truncate(w);
                st.gc_rpos = 0;
                st.gc_wpos = 0;
            } else if !st.listeners[r].is_connected() {
                st.gc_rpos = r + 1;
            } else if w >= r {
                st.gc_rpos = r + 1;
                st.gc_wpos = r + 1;
            } else {
                st.listeners[w] = st.listeners[r].clone();
                st.gc_rpos = r + 1;
                st.gc_wpos = w + 1;
            }
        }
    }
}
