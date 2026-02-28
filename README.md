# soft-cycle

A small async Rust crate for coordinating **soft restarts** and **graceful shutdowns** using a shared controller. Tasks can wait on a listener and react when a restart or shutdown is triggered.

## Usage

Use [`SoftCycleController::new`] to create a new controller instance. Trigger with [`try_trigger`](SoftCycleController::try_trigger) (returns `Result<usize, T>`: success gives the trigger sequence number `sn` from 0 upward). Clear the triggered state with [`clear`](SoftCycleController::clear) (returns `Result<usize, usize>`: success returns the cleared trigger `sn`, failure returns the last cleared `sn`). Use [`listener`](SoftCycleController::listener) to obtain a [`SoftCycleListener`] future that completes with `Ok(payload)` when a trigger is observed.

### Guarantees

- **Global order**: All `try_trigger`, `clear`, and `listener` operations observe a single global order.
- **Non-blocking**: `try_trigger` and `clear` are synchronous and never block.
- **Listener completion**: If a listener is created while triggered (after `try_trigger`, before `clear`), it completes in a finite number of polls. If created while not triggered, it completes in a finite number of polls after the next `try_trigger`. If multiple trigger/clear cycles occur after a listener is created, it may return any one of the payloads (no guarantee of earliest or latest).

### Notice

If the controller is already triggered when a listener is awaited, the listener can resolve immediately with the current payload.

With the default payload type `bool`, `true` is typically used for shutdown and `false` for restart; they differ only by the value returned to listeners.

## Features

- **`global_instance`** (default): Enables a process-wide default controller and the async free functions [`get_lifetime_controller`], [`try_restart`], [`try_shutdown`], [`listener`], and [`clear`] at the crate root. The global controller is lazily initialized on first use.

## Example

```rust,no_run
use soft_cycle::{get_lifetime_controller, try_restart, try_shutdown, listener, clear};
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    // Spawn a task to trigger a restart or shutdown
    tokio::spawn(async move {
        sleep(Duration::from_secs(2)).await;
        assert!(try_restart().await);
        clear().await;
        sleep(Duration::from_secs(2)).await;
        assert!(try_shutdown().await);
    });

    // Simulate another working task
    tokio::spawn(async move {
        loop {
            println!("Worker is doing some work...");

            tokio::select! {
                _ = sleep(Duration::from_millis(500)) => {},
                msg = listener() => {
                    if let Ok(is_shutdown) = msg.await {
                        if is_shutdown {
                            println!("Worker received shutdown signal.");
                            break;
                        } else {
                            println!("Worker received restart signal.");
                        }
                    }
                }
            }
        }
    });

    // Main loop
    let mut counter = 0;
    loop {
        tokio::select! {
            _ = sleep(Duration::from_millis(200)) => {
                counter += 1;
                println!("Main loop counter: {}", counter);
            }
            msg = listener() => {
                if let Ok(is_shutdown) = msg.await {
                    if is_shutdown {
                        println!("Main loop received shutdown signal.");
                        break;
                    } else {
                        println!("Main loop received restart signal.");
                        counter = 0;
                    }
                }
            }
        }
    }
}
```
