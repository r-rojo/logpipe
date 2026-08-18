use logpipe::{Event, Level, LogError, Logger};

#[test]
fn single_event() {
    // Own file per test — single_event and threaded used to share
    // "test_output.ndjson" and race under cargo's parallel test execution,
    // an unrelated pre-existing bug found while fixing Logger::new's panic.
    let mut logger = Logger::new("test_output_single_event.ndjson").expect("open log file");

    let mut r = logger.log(Event {
        level: Level::Info,
        message: "hello from logpipe".to_string(),
    });
    assert!(r.is_ok());

    r = logger.flush();
    assert!(r.is_ok());

    let contents =
        std::fs::read_to_string("test_output_single_event.ndjson").expect("error reading log file");
    let line = contents.split("\n").next().unwrap();
    let msg: serde_json::Value = serde_json::from_str(line).unwrap();

    assert_eq!(msg["level"], "Info");
    assert_eq!(msg["message"], "hello from logpipe");

    // assert output file contains the event
}

#[test]
fn bad_path_returns_an_error_instead_of_panicking() {
    // The actual bug being fixed: Logger::new used to .expect() on
    // File::create, so a bad path would panic the whole process instead of
    // giving the caller a chance to handle it.
    let result = Logger::new("/nonexistent/directory/log.ndjson");
    assert!(matches!(result, Err(LogError::Io(_))));
}

#[test]
fn threaded() {
    let mut logger = Logger::new("test_output_threaded.ndjson").expect("open log file");
    let h = std::thread::spawn(move || {
        logger.log(Event {
            level: Level::Info,
            message: "threaded test".to_string(),
        })
    });

    h.join().unwrap().expect("log from spawned thread");
}

/// Telemetry is a record with typed fields, not a level and a message.
#[test]
fn log_value_writes_an_arbitrary_record_as_one_ndjson_line() {
    #[derive(serde::Serialize)]
    struct Conn<'a> {
        ts: f64,
        community_id: &'a str,
        proto: &'a str,
        duration: f64,
    }

    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("conn.ndjson");
    let name = path.to_str().expect("utf-8 path");

    let mut logger = Logger::new(name).expect("logger");
    logger
        .log_value(&Conn {
            ts: 1_700_000_000.5,
            community_id: "1:wCb3OG7yAFWelaUydu0D+125CLM=",
            proto: "tcp",
            duration: 0.25,
        })
        .expect("write");
    logger.flush().expect("flush");

    let written = std::fs::read_to_string(&path).expect("read back");
    let lines: Vec<_> = written.lines().collect();
    assert_eq!(lines.len(), 1, "one record is one line");

    let parsed: serde_json::Value = serde_json::from_str(lines[0]).expect("valid json");
    assert_eq!(parsed["proto"], "tcp");
    assert_eq!(parsed["community_id"], "1:wCb3OG7yAFWelaUydu0D+125CLM=");
    assert_eq!(
        parsed["duration"], 0.25,
        "a typed field stays typed rather than becoming text inside a message"
    );
}
