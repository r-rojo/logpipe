use serde::Serialize;
use std::fs::{File, OpenOptions};
use std::io::BufWriter;
use std::io::Write; // Required for write_all and writeln!
use strum_macros::Display;

#[derive(Display, Serialize)]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

pub struct Logger {
    fp: BufWriter<File>,
}

#[derive(Serialize)]
pub struct Event {
    pub level: Level,
    pub message: String,
}

/// A bad log file path, a full disk, a permissions error, or a value that
/// can't serialize should be reported to the caller, not panic the process
/// this logger happens to be running inside of.
#[derive(Debug, thiserror::Error)]
pub enum LogError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to serialize event: {0}")]
    Serialize(#[from] serde_json::Error),
}

impl Logger {
    pub fn new(fname: &str) -> Result<Logger, LogError> {
        let fp = OpenOptions::new().create(true).append(true).open(fname)?;
        Ok(Logger {
            fp: BufWriter::new(fp),
        })
    }

    pub fn log(&mut self, event: Event) -> Result<(), LogError> {
        self.log_value(&event)
    }

    /// Writes any serialisable value as one NDJSON line.
    ///
    /// `Event` is a level and a message, which is the right shape for a
    /// diagnostic and the wrong one for telemetry: a sensor's output is a
    /// record with dozens of typed fields, and flattening it into a message
    /// string would throw away the structure a downstream query needs and
    /// then ask that query to parse it back out.
    pub fn log_value<T: Serialize>(&mut self, value: &T) -> Result<(), LogError> {
        let jstr = serde_json::to_string(value)?;
        writeln!(self.fp, "{}", jstr)?;
        Ok(())
    }

    pub fn flush(&mut self) -> Result<(), LogError> {
        self.fp.flush()?;
        Ok(())
    }
}
