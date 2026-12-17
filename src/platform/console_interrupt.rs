//! Ignore console Ctrl+C so a terminal-launched Ferrite process does not exit.
//!
//! Does not affect Ctrl+Break (Windows) or SIGTERM (Unix). The integrated
//! terminal still delivers interrupt to the shell via the PTY.

/// Windows `CTRL_C_EVENT` (`wincon.h`).
#[cfg(windows)]
pub const CTRL_C_EVENT: u32 = 0;
/// Windows `CTRL_BREAK_EVENT`.
#[cfg(windows)]
pub const CTRL_BREAK_EVENT: u32 = 1;
/// Windows `CTRL_CLOSE_EVENT`.
#[cfg(windows)]
pub const CTRL_CLOSE_EVENT: u32 = 2;

/// Whether the console control handler should swallow this event (return `TRUE`).
#[cfg(windows)]
pub fn console_handler_returns_handled(ctrl_type: u32) -> bool {
    ctrl_type == CTRL_C_EVENT
}

/// Unix signal number for Ctrl+C (`SIGINT`).
#[cfg(unix)]
pub const SIGINT: i32 = 2;
/// Unix graceful shutdown (`SIGTERM`) — must not be ignored here.
#[cfg(unix)]
pub const SIGTERM: i32 = 15;

/// Signal Ferrite ignores at the process level for console Ctrl+C.
#[cfg(unix)]
pub fn unix_signal_to_ignore() -> i32 {
    SIGINT
}

/// Install platform-specific Ctrl+C ignore. Failures (e.g. no console on GUI builds) are ignored.
pub fn ignore_ctrl_c() {
    install_inner();
}

#[cfg(windows)]
fn install_inner() {
    unsafe extern "system" fn on_console_ctrl(ctrl_type: u32) -> i32 {
        if console_handler_returns_handled(ctrl_type) {
            log::debug!("Ctrl+C received in console, ignoring to prevent app exit");
            1 // TRUE
        } else {
            0 // FALSE
        }
    }

    unsafe extern "system" {
        fn SetConsoleCtrlHandler(
            handler_routine: Option<unsafe extern "system" fn(u32) -> i32>,
            add: i32,
        ) -> i32;
    }

    // No console (release GUI subsystem) may fail — same as ignoring `ctrlc` errors.
    let _ = unsafe { SetConsoleCtrlHandler(Some(on_console_ctrl), 1) };
}

#[cfg(unix)]
fn install_inner() {
    // `sighandler_t` as an address: `signal` returns `SIG_DFL` (0) or `SIG_ERR`
    // (-1) as well as real handlers, and a Rust `fn` pointer may never be null.
    type SignalHandler = usize;

    unsafe extern "C" {
        fn signal(sig: i32, handler: SignalHandler) -> SignalHandler;
    }

    // Does nothing: catching the signal is what keeps the app alive. Unlike
    // `SIG_IGN`, a caught signal is reset to the default in spawned commands.
    // No logging here: it may lock or allocate, which a signal handler must not.
    extern "C" fn on_sigint(_signum: i32) {}

    let sig = unix_signal_to_ignore();
    let handler: extern "C" fn(i32) = on_sigint;
    // SAFETY: `signal` from libc; `handler` is a valid `extern "C" fn(i32)`
    // that only returns.
    let prev = unsafe { signal(sig, handler as SignalHandler) };
    if is_sig_err(prev) {
        log::debug!("could not install SIGINT ignore handler");
    }
}

#[cfg(unix)]
fn is_sig_err(handler: usize) -> bool {
    handler == usize::MAX
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn ctrl_c_event_is_handled() {
        assert!(console_handler_returns_handled(CTRL_C_EVENT));
    }

    #[test]
    fn break_and_close_are_not_handled() {
        assert!(!console_handler_returns_handled(CTRL_BREAK_EVENT));
        assert!(!console_handler_returns_handled(CTRL_CLOSE_EVENT));
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// `sighandler_t` as an address, as in `install_inner`.
    type SignalHandler = usize;

    unsafe extern "C" {
        fn signal(sig: i32, handler: SignalHandler) -> SignalHandler;
    }

    #[test]
    fn ignore_targets_sigint_not_sigterm() {
        assert_eq!(unix_signal_to_ignore(), SIGINT);
        assert_ne!(unix_signal_to_ignore(), SIGTERM);
    }

    extern "C" fn probe(_signum: i32) {}

    #[test]
    fn install_can_restore_previous_sigint_handler() {
        let probe_addr = probe as extern "C" fn(i32) as SignalHandler;
        // The first `before` is usually `SIG_DFL` (0): fine as an address.
        let before = unsafe { signal(SIGINT, probe_addr) };
        assert!(!is_sig_err(before));
        ignore_ctrl_c();
        let installed = unsafe { signal(SIGINT, before) };
        assert!(!is_sig_err(installed));
        assert_ne!(installed, probe_addr, "ignore_ctrl_c installed its handler");
        assert_ne!(installed, 0, "not SIG_DFL");
    }
}
