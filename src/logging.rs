//! Ferrite stderr logger.
//!
//! Does not read `RUST_LOG`. Level comes from config / CLI via `LogLevel::to_level_filter`
//! when wired in `main`.

use log::{LevelFilter, Log, Metadata, Record};
use std::io::{self, Write};

struct FerriteLogger;

impl Log for FerriteLogger {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        record_enabled(metadata, log::max_level())
    }

    fn log(&self, record: &Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let _ = write_record(record, &mut io::stderr().lock());
    }

    fn flush(&self) {}
}

static LOGGER: FerriteLogger = FerriteLogger;

/// Install Ferrite's stderr logger with the given maximum level.
pub fn init(level: LevelFilter) -> Result<(), log::SetLoggerError> {
    log::set_max_level(level);
    log::set_logger(&LOGGER)
}

/// Whether `metadata` would be written at `filter`.
pub fn record_enabled(metadata: &Metadata<'_>, filter: LevelFilter) -> bool {
    if filter == LevelFilter::Off {
        return false;
    }
    metadata.level() <= filter
}

/// Write one line for `record`: level, target, message (no timestamp).
pub fn write_record(record: &Record<'_>, writer: &mut impl Write) -> io::Result<()> {
    writeln!(
        writer,
        "{} {}: {}",
        record.level(),
        record.target(),
        record.args()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use log::Level;

    fn metadata(level: Level, target: &'static str) -> Metadata<'static> {
        log::MetadataBuilder::new()
            .level(level)
            .target(target)
            .build()
    }

    #[test]
    fn record_enabled_respects_filter() {
        let info = metadata(Level::Info, "ferrite::test");
        assert!(record_enabled(&info, LevelFilter::Info));
        assert!(record_enabled(&info, LevelFilter::Debug));
        assert!(!record_enabled(&info, LevelFilter::Warn));
        assert!(!record_enabled(&info, LevelFilter::Off));

        let warn = metadata(Level::Warn, "ferrite::test");
        assert!(record_enabled(&warn, LevelFilter::Warn));
        assert!(!record_enabled(&warn, LevelFilter::Error));
    }

    #[test]
    fn write_record_includes_level_target_message() {
        let rec = Record::builder()
            .metadata(metadata(Level::Warn, "ferrite::app"))
            .args(format_args!("disk full"))
            .build();
        let mut buf = Vec::new();
        write_record(&rec, &mut buf).unwrap();
        let line = String::from_utf8(buf).unwrap();
        assert_eq!(line, "WARN ferrite::app: disk full\n");
    }

    #[test]
    fn filtered_record_not_written_by_convention() {
        assert!(!record_enabled(
            &metadata(Level::Debug, "ferrite::noise"),
            LevelFilter::Warn
        ));
    }
}