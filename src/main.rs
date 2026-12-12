// Hide console window on Windows in release builds
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Ferrite - Main Entry Point
//!
//! A fast, lightweight text editor for Markdown, JSON, and more. Built with Rust and egui.

// ============================================================================
// Global Memory Allocator Configuration
// ============================================================================
// Use high-performance allocators to reduce heap fragmentation and memory usage.
// - Windows: mimalloc - Microsoft's compact, fast allocator
// - Unix (Linux/macOS): jemalloc - battle-tested allocator from Facebook/Meta
//
// These allocators are enabled by the "high-perf-alloc" feature (default on).
// Disable with: cargo build --no-default-features --features bundle-icon
// ============================================================================

#[cfg(all(feature = "high-perf-alloc", target_os = "windows"))]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[cfg(all(feature = "high-perf-alloc", unix))]
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

// Initialize internationalization system
// The locales directory contains YAML files for each supported language (e.g., en.yaml, zh.yaml)
// Usage: rust_i18n::t!("menu.file.open") returns the translated string
rust_i18n::i18n!("locales", fallback = "en");

mod app;
mod cli;
mod config;
mod diag;
mod editor;
mod error;
mod export;
mod files;
mod fonts;
mod logging;
#[cfg(feature = "lsp")]
mod lsp;
#[cfg(not(feature = "lsp"))]
#[path = "lsp_stub.rs"]
mod lsp;
mod markdown;
mod path_utils;
mod platform;
mod preview;
mod single_instance;
#[cfg(feature = "spellcheck")]
mod spellcheck;
mod state;
mod string_utils;
mod terminal;
mod theme;
mod ui;
mod update;
mod util;
mod vcs;
#[cfg(feature = "async-workers")]
mod workers;
mod workspaces;

use app::FerriteApp;
use cli::{parse_args, CliRequest};
use config::load_config;
use log::info;
use rust_i18n::{set_locale, t};
use std::io::Write;
use ui::get_app_icon;

/// Ask the global allocator to aggressively return freed memory to the OS.
///
/// mimalloc retains freed arenas for reuse, which makes RSS appear inflated
/// after large allocations are freed (e.g. closing a big file tab).
/// This function calls `mi_collect(true)` which forces mimalloc to decommit
/// pages back to the OS. jemalloc (Unix) handles this well by default.
///
/// This is intentionally expensive and should only be called after freeing
/// large amounts of memory (e.g. tab close of a multi-MB file).
pub fn purge_allocator_caches() {
    #[cfg(all(feature = "high-perf-alloc", target_os = "windows"))]
    {
        extern "C" {
            fn mi_collect(force: bool);
        }
        // SAFETY: mi_collect is always safe to call when mimalloc is the global allocator.
        // force=true makes it aggressively decommit pages (expensive but returns RSS).
        unsafe { mi_collect(true) };
        log::debug!("mimalloc: forced memory purge");
    }
}

/// Get current process memory usage in MB (for diagnostics).
/// Returns (working_set_mb, private_bytes_mb) on Windows.
#[cfg(target_os = "windows")]
pub fn get_memory_usage_mb() -> (f64, f64) {
    use std::mem::MaybeUninit;

    #[repr(C)]
    struct ProcessMemoryCounters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }

    #[link(name = "psapi")]
    extern "system" {
        fn GetProcessMemoryInfo(
            process: *mut std::ffi::c_void,
            pmc: *mut ProcessMemoryCounters,
            cb: u32,
        ) -> i32;
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
    }

    unsafe {
        let mut pmc = MaybeUninit::<ProcessMemoryCounters>::uninit();
        (*pmc.as_mut_ptr()).cb = std::mem::size_of::<ProcessMemoryCounters>() as u32;

        if GetProcessMemoryInfo(
            GetCurrentProcess(),
            pmc.as_mut_ptr(),
            std::mem::size_of::<ProcessMemoryCounters>() as u32,
        ) != 0
        {
            let pmc = pmc.assume_init();
            let working_set_mb = (pmc.working_set_size as f64) / (1024.0 * 1024.0);
            let private_mb = (pmc.pagefile_usage as f64) / (1024.0 * 1024.0);
            (working_set_mb, private_mb)
        } else {
            (0.0, 0.0)
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn get_memory_usage_mb() -> (f64, f64) {
    // On non-Windows, return 0 (could implement /proc/self/status parsing for Linux)
    (0.0, 0.0)
}

/// Log current memory usage with a label.
pub fn log_memory(label: &str) {
    let (working_set, private) = get_memory_usage_mb();
    info!(
        "[MEM] {}: {:.1} MB (working set), {:.1} MB (private)",
        label, working_set, private
    );
}

// Default window chrome is custom title bar (no native decorations). Linux/macOS users
// can opt into native decorations via Settings → Appearance → Use system title bar.

/// Application name constant.
const APP_NAME: &str = "Ferrite";

/// CLI parse outcome before the GUI starts (testable without `process::exit`).
#[derive(Debug, PartialEq, Eq)]
enum CliStartup {
    Run(cli::ParsedCli),
    /// Help text for stdout.
    Help(String),
    /// One line for stdout.
    Version(String),
    /// One line for stderr; non-zero exit in `main`.
    Error(String),
}

fn resolve_cli_from_args<I>(args: I) -> CliStartup
where
    I: IntoIterator<Item = std::ffi::OsString>,
{
    match parse_args(args) {
        Ok(CliRequest::Run(parsed)) => CliStartup::Run(parsed),
        Ok(CliRequest::Help(h)) => CliStartup::Help(h.format()),
        Ok(CliRequest::Version(line)) => CliStartup::Version(line),
        Err(e) => CliStartup::Error(e.message().to_string()),
    }
}

fn main() -> eframe::Result<()> {
    // Trace file works in release (no console on Windows). Check %TEMP%\ferrite_startup_trace.log
    if std::env::var("FERRITE_DIAG")
        .ok()
        .is_some_and(|v| matches!(v.as_str(), "1" | "true" | "yes" | "on"))
    {
        diag::trace_reset();
        diag::trace("main() entered");
    }

    // Initialize macOS app delegate FIRST, before anything else
    // This must happen very early to catch Apple Events for "Open With" functionality
    #[cfg(target_os = "macos")]
    platform::macos::init_app_delegate();

    // Parse CLI arguments first (before logging, so --help/--version work without config)
    let cli = match resolve_cli_from_args(std::env::args_os()) {
        CliStartup::Run(parsed) => parsed,
        CliStartup::Help(text) => {
            let _ = std::io::stdout().write_all(text.as_bytes());
            std::process::exit(0);
        }
        CliStartup::Version(line) => {
            println!("{line}");
            std::process::exit(0);
        }
        CliStartup::Error(msg) => {
            eprintln!("{msg}");
            std::process::exit(2);
        }
    };

    // CLI paths. macOS Finder Open With paths usually arrive later (during
    // AppKit finish-launching); an early drain here is typically empty. The
    // eframe CreationContext drains again via `platform::take_opened_files`.
    let mut initial_paths = cli.paths;
    let early_apple_event_paths = platform::get_open_file_paths();
    if !early_apple_event_paths.is_empty() {
        initial_paths.extend(early_apple_event_paths);
    }

    // Load settings before the single-instance check so `allow_multiple_instances`
    // is honoured. Logging and icons stay deferred until after acquisition.
    diag::trace("after CLI parse");
    let settings = load_config();
    let skip_single_instance = cli.new_instance || settings.allow_multiple_instances;
    let instance_listener =
        match single_instance::try_acquire_instance(&initial_paths, skip_single_instance) {
            single_instance::InstanceAcquire::Primary(listener) => Some(listener),
            single_instance::InstanceAcquire::Forwarded => {
                diag::trace("secondary instance — forwarded paths, exiting");
                // Paths were forwarded to the existing instance — exit cleanly.
                // No logging here since logger isn't initialized yet.
                return Ok(());
            }
            single_instance::InstanceAcquire::Independent => {
                diag::trace("independent instance — skip single-instance lock");
                None
            }
        };
    diag::trace("primary instance acquired");

    // Set up Ctrl+C handler to prevent the app from closing when running from console.
    // We handle Ctrl+C internally in the integrated terminal.
    platform::ignore_ctrl_c();

    // Apply saved language setting for i18n
    set_locale(settings.language.locale_code());

    // Determine effective log level: CLI > config > default (Warn)
    let effective_log_level = cli.log_level.unwrap_or(settings.log_level);

    // Initialize logging with the effective log level (no RUST_LOG)
    logging::init(effective_log_level.to_level_filter()).expect("logger init");

    info!("Starting {}", APP_NAME);
    if diag::enabled() {
        diag::trace(&format!(
            "logging init — trace file: {}",
            diag::trace_path().display()
        ));
    }
    log_memory("After logging init");
    info!(
        "Language: {} ({})",
        settings.language.native_name(),
        settings.language.locale_code()
    );
    info!("i18n initialized: {}", t!("app.name"));
    info!(
        "Log level: {} (source: {})",
        effective_log_level.display_name(),
        if cli.log_level.is_some() {
            "CLI flag"
        } else {
            "config"
        }
    );

    if !initial_paths.is_empty() {
        info!("CLI paths provided: {:?}", initial_paths);
    }
    let window_size = &settings.window_size;

    info!(
        "Window configuration: {}x{}, maximized: {}",
        window_size.width, window_size.height, window_size.maximized
    );

    // Load application icon
    let app_icon = get_app_icon();
    if app_icon.is_some() {
        info!("Application icon loaded successfully");
    }

    let use_native_decorations = settings.native_window_decorations_enabled();
    let mut viewport = crate::ui::apply_window_chrome(
        eframe::egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_app_id("ferrite")
            .with_inner_size([window_size.width, window_size.height])
            .with_min_inner_size([400.0, 300.0]),
        use_native_decorations,
    );

    // Set application icon if available
    if let Some(icon) = app_icon {
        viewport = viewport.with_icon(icon);
    }

    // Apply position if saved
    let viewport = if let (Some(x), Some(y)) = (window_size.x, window_size.y) {
        viewport.with_position([x, y])
    } else {
        viewport
    };

    // Apply maximized state
    let viewport = if window_size.maximized {
        viewport.with_maximized(true)
    } else {
        viewport
    };

    let native_options = eframe::NativeOptions {
        viewport,
        vsync: true,
        run_and_return: true,
        ..Default::default()
    };

    log_memory("Before eframe::run_native");

    // Run the application
    diag::trace("calling eframe::run_native");
    eframe::run_native(
        APP_NAME,
        native_options,
        Box::new(move |cc| {
            diag::trace("eframe CreationContext — FerriteApp::new");

            // macOS: wake UI on warm Open With + install AE handler; cold-launch
            // paths are already queued by willFinishLaunching → openURLs inject.
            platform::bind_egui_context(cc.egui_ctx.clone());
            let late_open_paths = platform::take_opened_files();
            if !late_open_paths.is_empty() {
                info!(
                    "macOS Open With paths available at app creation: {:?}",
                    late_open_paths
                );
                initial_paths.extend(late_open_paths);
            }

            let mut app = FerriteApp::new(cc, cli.new_instance);
            diag::trace("FerriteApp::new finished");

            // Store the single-instance listener for polling in the update loop
            if let Some(listener) = instance_listener {
                app.set_instance_listener(listener);
            }

            // Open files/directories from CLI arguments and Apple Events
            let has_initial_paths = !initial_paths.is_empty();
            app.open_initial_paths(initial_paths);

            // Only show welcome screen when no files were passed via CLI / Open With
            if !has_initial_paths {
                app.open_welcome_on_startup();
            }

            log_memory("After app creation and initial paths");

            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod cli_startup_tests {
    use super::*;
    use std::ffi::OsString;

    fn resolve(argv: &[&str]) -> CliStartup {
        let os: Vec<OsString> = std::iter::once(OsString::from("ferrite"))
            .chain(argv.iter().map(|s| OsString::from(*s)))
            .collect();
        resolve_cli_from_args(os)
    }

    #[test]
    fn resolve_help_version_and_error_without_gui() {
        match resolve(&["--help"]) {
            CliStartup::Help(t) => assert!(t.contains("Usage: ferrite")),
            other => panic!("expected Help, got {other:?}"),
        }
        match resolve(&["--version"]) {
            CliStartup::Version(v) => assert!(v.starts_with("ferrite ")),
            other => panic!("expected Version, got {other:?}"),
        }
        match resolve(&["--nope"]) {
            CliStartup::Error(msg) => {
                assert_eq!(msg, "error: unexpected argument '--nope' found")
            }
            other => panic!("expected Error, got {other:?}"),
        }
    }

    #[test]
    fn resolve_run_maps_flags_and_paths() {
        let CliStartup::Run(p) = resolve(&["--new-instance", "a.md"]) else {
            panic!("expected Run");
        };
        assert!(p.new_instance);
        assert_eq!(p.paths, vec![std::path::PathBuf::from("a.md")]);
    }
}
