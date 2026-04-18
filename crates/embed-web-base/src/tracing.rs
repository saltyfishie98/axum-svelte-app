use std::fmt;
use std::{fs, path::Path};

use nu_ansi_term::{Color, Style};
use snafu::{Location, ResultExt, Snafu};
use tracing_appender::rolling::{self, Rotation};
use tracing_subscriber::{
    EnvFilter,
    field::Visit,
    fmt::{FormatFields, format::Writer},
    layer::SubscriberExt,
    reload,
    util::SubscriberInitExt,
};

use crate::app_dir;

pub use tracing::{debug, error, info, trace, warn};

#[derive(Snafu)]
#[my_error::stack_trace_debug]
pub enum Error {
    #[snafu(display("log level string error, reason: {error}"))]
    LogLevel {
        #[snafu(implicit)]
        location: Location,
        #[snafu(source)]
        error: tracing_subscriber::reload::Error,
    },
}

type ReloadHandle = reload::Handle<EnvFilter, tracing_subscriber::Registry>;

use tracing::{Event, Level, Subscriber};
use tracing_subscriber::fmt::{FmtContext, FormatEvent};
use tracing_subscriber::registry::LookupSpan;

pub struct PrettyIndentFormat;

impl<S, N> FormatEvent<S, N> for PrettyIndentFormat
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        ctx: &FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> std::fmt::Result {
        let meta = event.metadata();
        let ansi = writer.has_ansi_escapes();

        // Timestamp
        let now = chrono::Utc::now();
        write!(writer, "  {}  ", now.format("%Y-%m-%dT%H:%M:%S%.6fZ"))?;

        // Level with color
        let level_str = format!("{:>4}", meta.level());
        if ansi {
            let styled = match *meta.level() {
                Level::ERROR => Color::Red.bold().paint(&level_str),
                Level::WARN => Color::Yellow.bold().paint(&level_str),
                Level::INFO => Color::Green.bold().paint(&level_str),
                Level::DEBUG => Color::Blue.bold().paint(&level_str),
                Level::TRACE => Color::Purple.bold().paint(&level_str),
            };
            write!(writer, "{} ", styled)?;
        } else {
            write!(writer, "{} ", level_str)?;
        }

        // Target (dimmed)
        if ansi {
            write!(writer, "{}: ", Style::new().dimmed().paint(meta.target()))?;
        } else {
            write!(writer, "{}: ", meta.target())?;
        }

        // Fields
        ctx.format_fields(writer.by_ref(), event)?;
        writeln!(writer)?;

        // File + line (dimmed)
        if let (Some(file), Some(line)) = (meta.file(), meta.line()) {
            if ansi {
                writeln!(
                    writer,
                    "    {} {}:{}\n",
                    Style::new().dimmed().paint("at"),
                    file,
                    line
                )?;
            } else {
                writeln!(writer, "    at {}:{}", file, line)?;
            }
        }

        Ok(())
    }
}
/// Replaces `\n` inside field values with `\n    ` so multiline
/// values stay visually grouped under their log line.
pub struct IndentFields;

struct IndentVisitor<'w> {
    writer: Writer<'w>,
    is_first: bool,
}

impl<'w> Visit for IndentVisitor<'w> {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn fmt::Debug) {
        let raw = format!("{:?}", value);

        if field.name() == "message" {
            let trimmed = raw.trim_end_matches('\n');
            let indented = trimmed.replace('\n', "\n      ");
            let _ = write!(self.writer, "{}", indented);
            self.is_first = false;
        } else {
            let indented = raw.replace('\n', "\n      ");
            let _ = write!(
                self.writer,
                "\n    [{}] - {}",
                Style::new()
                    .italic()
                    .bold()
                    .fg(Color::Green)
                    .paint(field.name()),
                indented
            );
        }
    }

    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        let indented = value.replace('\n', "\n      ");

        if field.name() == "message" {
            let _ = write!(self.writer, "{}", indented);
            self.is_first = false;
        } else {
            let _ = write!(
                self.writer,
                "\n    [{}] - {}",
                Style::new()
                    .italic()
                    .bold()
                    .fg(Color::Green)
                    .paint(field.name()),
                indented
            );
        }
    }
}

impl<'writer> FormatFields<'writer> for IndentFields {
    fn format_fields<R: tracing_subscriber::field::RecordFields>(
        &self,
        writer: Writer<'writer>,
        fields: R,
    ) -> fmt::Result {
        let mut visitor = IndentVisitor {
            writer,
            is_first: true,
        };
        fields.record(&mut visitor);
        Ok(())
    }
}

pub fn init(path: impl AsRef<Path>) -> ReloadHandle {
    let filter_layer = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    let (filter_layer, reload_handle) = reload::Layer::new(filter_layer);

    if cfg!(not(feature = "dist")) {
        tracing_subscriber::registry()
            .with(filter_layer)
            .with(
                tracing_subscriber::fmt::layer()
                    .event_format(PrettyIndentFormat)
                    .fmt_fields(IndentFields)
                    .with_ansi(true),
            )
            .init();
    } else {
        let dir = app_dir().join(path);
        fs::create_dir_all(&dir).expect("cannot create log directory!");

        let file_appender = rolling::RollingFileAppender::builder()
            .rotation(Rotation::DAILY)
            .filename_prefix("app")
            .filename_suffix("log")
            .build(&dir)
            .expect("failed to create log file");

        tracing_subscriber::registry()
            .with(filter_layer)
            .with(
                tracing_subscriber::fmt::layer()
                    .event_format(PrettyIndentFormat)
                    .fmt_fields(IndentFields)
                    .with_ansi(true),
            )
            .with(
                tracing_subscriber::fmt::layer()
                    .json()
                    .with_writer(file_appender),
            )
            .init();
    }

    reload_handle
}

pub fn reload_log_level(handle: &ReloadHandle, level: impl AsRef<str>) -> Result<(), Error> {
    let out = handle.reload(EnvFilter::new(&level)).context(LogLevelSnafu);
    tracing::debug!("reloaded log level to '{}'", level.as_ref());
    out
}
