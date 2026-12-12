//! Open a path or URL in the OS handler and return without waiting.
//!
//! The launcher is chosen by [`select_open_command`] so tests can check the
//! command without starting a process.

use std::ffi::OsStr;
use std::io;
use std::process::{Command, Stdio};

/// How a target OS opens a path or URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenCommand {
    /// `ShellExecute` on Windows, `xdg-open` on Linux, `/usr/bin/open` on macOS.
    pub launcher: &'static str,
    /// Shell verb. `open` for `ShellExecuteW`; empty when the launcher is a program.
    pub verb: &'static str,
}

/// Pure command selector. `target_os` is a [`std::env::consts::OS`] value.
pub fn select_open_command(target_os: &str) -> OpenCommand {
    match target_os {
        "windows" => OpenCommand {
            launcher: "ShellExecute",
            verb: "open",
        },
        "macos" => OpenCommand {
            launcher: "/usr/bin/open",
            verb: "",
        },
        _ => OpenCommand {
            launcher: "xdg-open",
            verb: "",
        },
    }
}

/// Open `target` with the OS handler. Returns as soon as the launch is issued.
///
/// An empty target is an error. A missing helper (`xdg-open`, `/usr/bin/open`)
/// is the spawn error. On Windows a `ShellExecuteW` result `<= 32` is an error.
pub fn open_that(target: impl AsRef<OsStr>) -> io::Result<()> {
    let target = target.as_ref();
    if target.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "empty open target",
        ));
    }
    launch(select_open_command(std::env::consts::OS), target)
}

fn launch(command: OpenCommand, target: &OsStr) -> io::Result<()> {
    if command.launcher == "ShellExecute" {
        shell_execute(command.verb, target)
    } else {
        spawn_and_return(command.launcher, target)
    }
}

fn spawn_and_return(program: &str, target: &OsStr) -> io::Result<()> {
    Command::new(program)
        .arg(target)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
}

#[cfg(windows)]
fn shell_execute(verb: &str, target: &OsStr) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    fn wide_null(value: &OsStr) -> Vec<u16> {
        value.encode_wide().chain(std::iter::once(0)).collect()
    }

    let verb_wide = wide_null(OsStr::new(verb));
    let file_wide = wide_null(target);
    let code = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb_wide.as_ptr()),
            PCWSTR(file_wide.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    let code = code.0 as isize;
    if code > 32 {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "ShellExecuteW returned {code}"
        )))
    }
}

#[cfg(not(windows))]
fn shell_execute(_verb: &str, _target: &OsStr) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "ShellExecuteW is only available on Windows",
    ))
}

#[cfg(test)]
mod tests {
    use super::{open_that, select_open_command};

    #[test]
    fn empty_target_is_an_error() {
        let err = open_that("").expect_err("empty target");
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    }

    #[test]
    fn command_selector_matches_target_os() {
        let windows = select_open_command("windows");
        assert_eq!(windows.launcher, "ShellExecute");
        assert_eq!(windows.verb, "open");

        assert_eq!(select_open_command("linux").launcher, "xdg-open");
        assert_eq!(select_open_command("macos").launcher, "/usr/bin/open");
    }
}
