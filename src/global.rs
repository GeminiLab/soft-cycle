//! Global [`SoftCycleController`] instance and convenience functions.
//!
//! This module is only available when the `global_instance` feature is enabled (default).

use tokio::sync::OnceCell;

use crate::{SoftCycleController, SoftCycleListener};

/// Global [`SoftCycleController`] instance, lazily initialized on first use.
static SHUTDOWN_CONTROLLER: OnceCell<SoftCycleController<bool>> = OnceCell::const_new();

/// Returns a reference to the global [`SoftCycleController`], initializing it on first call.
pub async fn get_lifetime_controller() -> &'static SoftCycleController<bool> {
    SHUTDOWN_CONTROLLER
        .get_or_init(|| async { SoftCycleController::new() })
        .await
}

/// Attempts to trigger a shutdown on the global [`SoftCycleController`]
/// instance.
///
/// Returns true if successful, and false if a shutdown or restart has already
/// been triggered.
#[must_use = "Caller must check if the operation was successful"]
pub async fn try_shutdown() -> bool {
    get_lifetime_controller().await.try_notify(true).is_ok()
}

/// Attempts to trigger a restart on the global [`SoftCycleController`]
/// instance.
///
/// Returns true if successful, and false if a shutdown or restart has already
/// been triggered.
#[must_use = "Caller must check if the operation was successful"]
pub async fn try_restart() -> bool {
    get_lifetime_controller().await.try_notify(false).is_ok()
}

/// Listener that resolves when a restart or shutdown is triggered on the
/// global [`SoftCycleController`] instance.
///
/// Returns true if a shutdown was triggered, and false if a restart was
/// triggered.
#[must_use = "Caller must await the listener to receive the signal"]
pub async fn listener() -> SoftCycleListener<'static, bool> {
    get_lifetime_controller().await.listener()
}

/// Clears the triggered state on the global [`SoftCycleController`]
/// instance. The controller's [`try_clear`](SoftCycleController::try_clear) returns
/// `Result<u32, ()>`; callers that need the cleared sn can use
/// `get_lifetime_controller().await.try_clear()`.
pub async fn clear() {
    let _ = get_lifetime_controller().await.try_clear();
}
