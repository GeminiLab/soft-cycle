#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]

use std::{
    future::Future,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    task::{Context, Poll},
};

use tokio::sync::{Notify, futures::OwnedNotified};

/// Future that completes when the associated controller triggers a restart or shutdown.
///
/// Returned by [`SoftCycleController::listener`]. Resolves to `true` for shutdown, `false` for restart.
pub struct SoftCycleListener<'a> {
    notify: OwnedNotified,
    controller: &'a SoftCycleController,
}

impl Future for SoftCycleListener<'_> {
    type Output = bool;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let notify_pin = unsafe { self.as_mut().map_unchecked_mut(|s| &mut s.notify) };

        notify_pin
            .poll(cx)
            .map(|_| self.controller.is_shutdown.load(Ordering::Relaxed))
    }
}

/// Controller for soft restarts and graceful shutdowns.
///
/// See the [crate-level documentation](crate) for usage, notices, and a full example.
pub struct SoftCycleController {
    /// Whether a restart or shutdown has already been triggered.
    ///
    /// Used to prevent multiple triggers.
    triggered: AtomicBool,
    /// Is the triggered action a shutdown (true) or restart (false).
    is_shutdown: AtomicBool,

    /// Notifier to signal when a restart or shutdown has been triggered.
    notify: Arc<Notify>,
}

impl SoftCycleController {
    /// Creates a new [`SoftCycleController`].
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            triggered: AtomicBool::new(false),
            is_shutdown: AtomicBool::new(false),
            notify: Arc::new(Notify::new()),
        }
    }

    /// Attempts to trigger a restart.
    ///
    /// Returns true if successful, and false if a shutdown or restart has
    /// already been triggered.
    #[must_use = "Caller must check if the operation was successful"]
    pub async fn try_restart(&self) -> bool {
        self.try_trigger(false).await
    }

    /// Attempts to trigger a shutdown.
    ///
    /// Returns true if successful, and false if a shutdown or restart has
    /// already been triggered.
    #[must_use = "Caller must check if the operation was successful"]
    pub async fn try_shutdown(&self) -> bool {
        self.try_trigger(true).await
    }

    /// Attempts to trigger a shutdown or restart.
    ///
    /// Returns true if successful, and false if a shutdown or restart has
    /// already been triggered.
    #[must_use = "Caller must check if the operation was successful"]
    pub async fn try_trigger(&self, is_shutdown: bool) -> bool {
        match self
            .triggered
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
        {
            Ok(_) => {
                self.is_shutdown.store(is_shutdown, Ordering::Relaxed);
                self.notify.notify_waiters();
                true
            }
            Err(_) => false,
        }
    }

    /// Clears the triggered state.
    pub fn clear(&self) {
        self.is_shutdown.store(false, Ordering::Relaxed);
        self.triggered.store(false, Ordering::Release);
    }

    /// Listener that resolves when a restart or shutdown is triggered. Returns
    /// true if a shutdown was triggered, and false if a restart was triggered.
    ///
    /// If the controller is already in a triggered state, this will resolve
    /// **after the next trigger**.
    #[must_use = "Caller must await the listener to receive the signal"]
    pub fn listener<'a>(&'a self) -> SoftCycleListener<'a> {
        SoftCycleListener {
            notify: self.notify.clone().notified_owned(),
            controller: self,
        }
    }
}

#[cfg(feature = "global_instance")]
#[cfg_attr(docsrs, doc(cfg(feature = "global_instance")))]
mod global;

#[cfg(feature = "global_instance")]
#[cfg_attr(docsrs, doc(cfg(feature = "global_instance")))]
pub use global::*;
