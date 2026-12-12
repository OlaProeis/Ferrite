# Ignore console Ctrl+C without the `ctrlc` crate

`platform::ignore_ctrl_c()` stops a terminal-launched Ferrite process from exiting when the user presses Ctrl+C in the outer console. The integrated terminal still delivers interrupt to the shell via the PTY.

## API

`src/platform/console_interrupt.rs`:

| Item | Role |
|------|------|
| `ignore_ctrl_c()` | Install once at startup (`main.rs`, before logger init). Errors are ignored (no console on release Windows GUI builds). |
| `console_handler_returns_handled(ctrl_type)` | Windows only. Pure decision: `TRUE` for `CTRL_C_EVENT`, `FALSE` for break, close, and other events. |
| `unix_signal_to_ignore()` | Unix only. Returns `SIGINT` (2), not `SIGTERM`. |

## Platform behavior

| OS | Mechanism |
|----|-----------|
| Windows | `SetConsoleCtrlHandler`: log at debug and return `TRUE` only for `CTRL_C_EVENT`. `CTRL_BREAK_EVENT` and `CTRL_CLOSE_EVENT` return `FALSE`. |
| Unix | `signal(SIGINT, handler)` with a handler that logs at debug. `SIGTERM` is unchanged. |

Debug log text matches the former `ctrlc` handler; it may be dropped if Ctrl+C arrives before `env_logger` init.

## Tests

`cargo test console_interrupt` checks Windows event gating and Unix signal number choice. On Unix, the install test restores the previous `SIGINT` handler before returning. `cargo tree -i ctrlc` should match nothing.