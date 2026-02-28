# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2025-02-28

### Changed

- Standardized public terminology around `notify`/`notified` across README and Rustdoc.
- **Behavior**: When the controller is already in a notified state, `SoftCycleListener` now resolves **immediately** with that state (`true` for shutdown, `false` for restart), instead of waiting for the next notify. This aligns behavior with the common expectation and simplifies usage when checking after the fact.
- README: document `try_notify`, `try_clear`, and `SoftCycleListener`; state that `global_instance` provides **async** free functions and that the global controller is lazily initialized on first use; update Notice to describe the new listener behavior.

### Added

- CHANGELOG.md for release history.

## [0.1.0] - Initial release

- `SoftCycleController` for coordinating soft restarts and graceful shutdowns.
- `SoftCycleListener` future that resolves to `true` (shutdown) or `false` (restart).
- Controller methods: `new`, `try_restart`, `try_shutdown`, `try_trigger`, `clear`, `listener`.
- Optional `global_instance` feature with process-wide controller and free functions: `get_lifetime_controller`, `try_restart`, `try_shutdown`, `listener`, `clear`.
