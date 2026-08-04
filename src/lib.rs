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
        let jstr = serde_json::to_string(&event)?;
        writeln!(self.fp, "{}", jstr)?;
        Ok(())
    }

    pub fn flush(&mut self) -> Result<(), LogError> {
        self.fp.flush()?;
        Ok(())
    }
}
