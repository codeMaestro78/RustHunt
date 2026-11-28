use rf_allocation_budget::{records, summarize};
use std::borrow::Cow;

#[test]
fn standard_report() {
    let (groups, _) = summarize(records(include_str!("../fixtures/events.txt")));
    assert_eq!(groups.len(), 2);
    assert_eq!(
        (
            groups[0].service.as_str(),
            groups[0].count,
            groups[0].last_message.as_ref()
        ),
        ("api", 2, "finished")
    );
    assert_eq!((groups[1].service.as_str(), groups[1].count), ("worker", 1));
}

#[test]
fn large_cardinality_workload() {
    let count = 128;
    let input: String = (0..count)
        .map(|index| format!("service-{index}|ready\n"))
        .collect();
    let (groups, stats) = summarize(records(&input));
    assert_eq!(groups.len(), count);
    assert!(
        stats.lookup_steps <= 2 * count,
        "{} lookup steps",
        stats.lookup_steps
    );
}

#[test]
fn retained_payload() {
    let input = "api|first\napi|second\n";
    let (groups, stats) = summarize(records(input));
    assert_eq!(groups[0].last_message, "second");
    assert!(matches!(groups[0].last_message, Cow::Borrowed(_)));
    assert_eq!(stats.copied_message_bytes, 0);
    assert!(summarize(records("")).0.is_empty());
}
