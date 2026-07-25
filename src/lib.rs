use serde::Serialize;
use std::fs::File;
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

impl Logger {
    pub fn new(fname: &str) -> Logger {
        let fp = File::create(fname).expect("error opening log file");
        Logger {
            fp: BufWriter::new(fp),
        }
    }

    pub fn log(&mut self, event: Event) -> Result<(), std::io::Error> {
        let jstr = serde_json::to_string(&event).expect("error serializing event");
        writeln!(self.fp, "{}", jstr)
    }

    pub fn flush(&mut self) -> Result<(), std::io::Error> {
        self.fp.flush()
    }
}
