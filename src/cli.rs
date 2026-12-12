//! Hand-rolled argv parser (wired from `main` via `parse_args`).

use crate::config::LogLevel;
use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};

pub const PACKAGE_NAME: &str = env!("CARGO_PKG_NAME");
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

const ABOUT: &str = "A fast, lightweight text editor for Markdown, JSON, and more";

/// Parsed CLI invocation (paths and flags), help, or version.
#[derive(Debug, PartialEq, Eq)]
pub enum CliRequest {
    Run(ParsedCli),
    Help(CliHelp),
    Version(String),
}

/// Successful parse of paths and optional flags.
#[derive(Debug, PartialEq, Eq, Default)]
pub struct ParsedCli {
    pub paths: Vec<PathBuf>,
    pub log_level: Option<LogLevel>,
    pub new_instance: bool,
}

/// Metadata the caller prints for `-h` / `--help`.
#[derive(Debug, PartialEq, Eq)]
pub struct CliHelp {
    pub command_name: String,
    pub version: &'static str,
    /// `true` for `-h` (clap short help); `false` for `--help`.
    pub short: bool,
}

impl CliHelp {
    /// Full help text matching current clap output for the given command name.
    pub fn format(&self) -> String {
        if self.short {
            format!(
                "{ABOUT}\n\n\
Usage: {} [OPTIONS] [PATH]...\n\n\
Arguments:\n  \
[PATH]...  Files or directory to open on startup\n\n\
Options:\n      \
--log-level <LEVEL>  Set the log level for debugging\n      \
--new-instance       Start a new Ferrite process even if another instance is already running\n  \
-h, --help               Print help (see more with '--help')\n  \
-V, --version            Print version\n",
                self.command_name
            )
        } else {
            format!(
                "{ABOUT}\n\n\
Usage: {} [OPTIONS] [PATH]...\n\n\
Arguments:\n  \
[PATH]...\n          Files or directory to open on startup.\n          \
\n          Pass one or more file paths to open them as tabs. Pass a directory path to open it as a workspace.\n\n\
Options:\n      \
--log-level <LEVEL>\n          Set the log level for debugging.\n          \
\n          Overrides the log_level setting in config.json. Valid values: debug, info, warn, error, off\n\n      \
--new-instance\n          Start a new Ferrite process even if another instance is already running\n\n  \
-h, --help\n          Print help (see a summary with '-h')\n\n  \
-V, --version\n          Print version\n",
                self.command_name
            )
        }
    }
}

/// Single-line parse error for stderr (caller chooses exit code).
#[derive(Debug, PartialEq, Eq)]
pub struct CliError {
    message: String,
}

impl CliError {
    pub fn message(&self) -> &str {
        &self.message
    }

    fn unexpected_argument(arg: &str) -> Self {
        Self {
            message: format!("error: unexpected argument '{arg}' found"),
        }
    }

    fn missing_log_level_value() -> Self {
        Self {
            message: "error: a value is required for '--log-level <LEVEL>' but none was supplied".to_string(),
        }
    }

    fn invalid_log_level(value: &str, detail: &str) -> Self {
        Self {
            message: format!(
                "error: invalid value '{value}' for '--log-level <LEVEL>': {detail}"
            ),
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

/// Parse a log level string into a `LogLevel` enum (same rules as legacy clap `value_parser`).
pub fn parse_log_level(s: &str) -> Result<LogLevel, String> {
    match s.to_lowercase().as_str() {
        "debug" => Ok(LogLevel::Debug),
        "info" => Ok(LogLevel::Info),
        "warn" | "warning" => Ok(LogLevel::Warn),
        "error" => Ok(LogLevel::Error),
        "off" | "none" => Ok(LogLevel::Off),
        _ => Err(format!(
            "Invalid log level '{s}'. Valid values: debug, info, warn, error, off"
        )),
    }
}

/// Parse `std::env::args_os()`-style argv (program name in `args[0]`).
pub fn parse_args<I>(args: I) -> Result<CliRequest, CliError>
where
    I: IntoIterator<Item = OsString>,
{
    let args: Vec<OsString> = args.into_iter().collect();
    let command_name = args
        .first()
        .map(|a| command_display_name(a))
        .unwrap_or_else(|| PACKAGE_NAME.to_string());

    let mut parsed = ParsedCli::default();
    let mut end_of_flags = false;
    let mut i = 1usize;

    while i < args.len() {
        let raw = &args[i];
        let lossy = raw.to_string_lossy();

        if end_of_flags {
            parsed.paths.push(PathBuf::from(raw));
            i += 1;
            continue;
        }

        if lossy == "--" {
            end_of_flags = true;
            i += 1;
            continue;
        }

        if lossy == "-h" {
            return Ok(CliRequest::Help(CliHelp {
                command_name,
                version: VERSION,
                short: true,
            }));
        }

        if lossy == "--help" {
            return Ok(CliRequest::Help(CliHelp {
                command_name,
                version: VERSION,
                short: false,
            }));
        }

        if lossy == "-V" || lossy == "--version" {
            return Ok(CliRequest::Version(format!("{PACKAGE_NAME} {VERSION}")));
        }

        if lossy == "--new-instance" {
            parsed.new_instance = true;
            i += 1;
            continue;
        }

        if let Some(level) = lossy.strip_prefix("--log-level=") {
            let level = parse_log_level(level)
                .map_err(|e| CliError::invalid_log_level(level, &e))?;
            parsed.log_level = Some(level);
            i += 1;
            continue;
        }

        if lossy == "--log-level" {
            i += 1;
            let Some(next) = args.get(i) else {
                return Err(CliError::missing_log_level_value());
            };
            let value = next.to_string_lossy();
            let level = parse_log_level(&value)
                .map_err(|e| CliError::invalid_log_level(&value, &e))?;
            parsed.log_level = Some(level);
            i += 1;
            continue;
        }

        if lossy.starts_with('-') {
            return Err(CliError::unexpected_argument(&unexpected_flag_token(
                &lossy,
            )));
        }

        parsed.paths.push(PathBuf::from(raw));
        i += 1;
    }

    Ok(CliRequest::Run(parsed))
}

fn command_display_name(arg0: &std::ffi::OsStr) -> String {
    Path::new(arg0)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(PACKAGE_NAME)
        .to_string()
}

/// Match clap-style reporting for clustered short flags (`-weird` → first unknown `-w`).
fn unexpected_flag_token(lossy: &str) -> String {
    if lossy.starts_with("--") {
        if let Some((flag, _)) = lossy.split_once('=') {
            return flag.to_string();
        }
        return lossy.to_string();
    }
    // Single short flag or cluster: clap reports the first unknown letter.
    match lossy.chars().nth(1) {
        Some(c) => format!("-{c}"),
        None => lossy.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(argv: &[&str]) -> Result<CliRequest, CliError> {
        let os: Vec<OsString> = std::iter::once(OsString::from("ferrite"))
            .chain(argv.iter().map(|s| OsString::from(*s)))
            .collect();
        parse_args(os)
    }

    fn run(argv: &[&str]) -> ParsedCli {
        match parse(argv).unwrap() {
            CliRequest::Run(p) => p,
            other => panic!("expected Run, got {other:?}"),
        }
    }

    #[test]
    fn positional_paths_preserve_order() {
        let p = run(&["a.md", "b.md", "dir/"]);
        assert_eq!(
            p.paths,
            vec![
                PathBuf::from("a.md"),
                PathBuf::from("b.md"),
                PathBuf::from("dir/")
            ]
        );
    }

    #[test]
    fn log_level_equals_form() {
        let p = run(&["--log-level=debug"]);
        assert_eq!(p.log_level, Some(LogLevel::Debug));
    }

    #[test]
    fn log_level_space_form() {
        let p = run(&["--log-level", "info"]);
        assert_eq!(p.log_level, Some(LogLevel::Info));
    }

    #[test]
    fn log_level_warn_and_warning() {
        assert_eq!(
            run(&["--log-level=warn"]).log_level,
            Some(LogLevel::Warn)
        );
        assert_eq!(
            run(&["--log-level=warning"]).log_level,
            Some(LogLevel::Warn)
        );
    }

    #[test]
    fn log_level_off_and_none() {
        assert_eq!(run(&["--log-level=off"]).log_level, Some(LogLevel::Off));
        assert_eq!(run(&["--log-level=none"]).log_level, Some(LogLevel::Off));
    }

    #[test]
    fn new_instance_flag() {
        assert!(run(&["--new-instance"]).new_instance);
    }

    #[test]
    fn double_dash_then_dash_path() {
        let p = run(&["--", "-nope.md"]);
        assert_eq!(p.paths, vec![PathBuf::from("-nope.md")]);
    }

    #[test]
    fn unknown_flag_errors() {
        let err = parse(&["--nope"]).unwrap_err();
        assert_eq!(err.message(), "error: unexpected argument '--nope' found");
    }

    #[test]
    fn missing_log_level_value_errors() {
        let err = parse(&["--log-level"]).unwrap_err();
        assert_eq!(
            err.message(),
            "error: a value is required for '--log-level <LEVEL>' but none was supplied"
        );
    }

    #[test]
    fn help_long_returns_ok_without_exit() {
        let req = parse(&["--help"]).unwrap();
        let CliRequest::Help(h) = req else {
            panic!("expected Help");
        };
        assert_eq!(h.command_name, "ferrite");
        assert_eq!(h.version, VERSION);
        assert!(!h.short);
        assert!(h.format().contains("Usage: ferrite"));
        assert!(h.format().contains("--log-level"));
        assert!(h.format().contains("--new-instance"));
        assert!(h.format().contains("[PATH]"));
    }

    #[test]
    fn help_short_returns_ok() {
        let req = parse(&["-h"]).unwrap();
        let CliRequest::Help(h) = req else {
            panic!("expected Help");
        };
        assert!(h.short);
    }

    #[test]
    fn version_returns_ok() {
        let req = parse(&["--version"]).unwrap();
        assert_eq!(req, CliRequest::Version(format!("{PACKAGE_NAME} {VERSION}")));
        let req = parse(&["-V"]).unwrap();
        assert_eq!(req, CliRequest::Version(format!("{PACKAGE_NAME} {VERSION}")));
    }

    #[test]
    fn flags_may_interleave_with_paths() {
        let p = run(&["a.md", "--new-instance", "b.md"]);
        assert!(p.new_instance);
        assert_eq!(p.paths, vec![PathBuf::from("a.md"), PathBuf::from("b.md")]);
    }
}