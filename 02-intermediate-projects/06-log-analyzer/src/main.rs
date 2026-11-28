use rf_log_analyzer::analyze;

fn main() {
    let log = include_str!("../fixtures/incident.log");
    let report = analyze(log, 9).expect("valid incident log");
    for (service, stats) in report {
        println!("{service}: {} errors, last {}", stats.count, stats.latest);
    }
}
