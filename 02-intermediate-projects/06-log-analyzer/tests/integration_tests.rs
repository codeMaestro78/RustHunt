use rf_log_analyzer::{Error, Stats, analyze};

#[test]
fn incident_window() {
    let report = analyze("10|ERROR|web|timeout\n9|ERROR|web|old", 10).unwrap();
    assert_eq!(
        report.get("web"),
        Some(&Stats {
            count: 1,
            latest: 10,
            message: "timeout"
        })
    );
}

#[test]
fn incident_summary() {
    let report = analyze(include_str!("../fixtures/incident.log"), 9).unwrap();
    assert_eq!(
        report.get("web"),
        Some(&Stats {
            count: 3,
            latest: 16,
            message: "reset"
        })
    );
}

#[test]
fn validation_and_empty_report() {
    assert_eq!(analyze("1|WARN|watch|early\ncorrupt", 99), Err(Error(2)));
    assert!(analyze("1|WARN|watch|early", 0).unwrap().is_empty());
}
