use logpipe::{Event, Level, Logger};

#[test]
fn single_event() {
    let mut logger = Logger::new("test_output.ndjson");

    let mut r = logger.log(Event {
        level: Level::Info,
        message: "hello from logpipe".to_string(),
    });
    assert!(r.is_ok());

    r = logger.flush();
    assert!(r.is_ok());

    let contents = std::fs::read_to_string("test_output.ndjson").expect("error reading log file");
    let line = contents.split("\n").next().unwrap();
    let msg: serde_json::Value = serde_json::from_str(line).unwrap();

    assert_eq!(msg["level"], "Info");
    assert_eq!(msg["message"], "hello from logpipe");

    // assert output file contains the event
}

#[test]
fn threaded() {
    let mut logger = Logger::new("test_output.ndjson");
    let h = std::thread::spawn(move || {
        let r = logger.log(Event {
            level: Level::Info,
            message: "threaded test".to_string(),
        });
    });

    h.join().unwrap();
}
