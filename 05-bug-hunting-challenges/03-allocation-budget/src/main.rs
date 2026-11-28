use rf_allocation_budget::{records, summarize};

fn main() {
    let count = std::env::args()
        .nth(1)
        .and_then(|raw| raw.parse::<usize>().ok())
        .unwrap_or(64)
        .min(10_000);
    let input: String = (0..count)
        .map(|index| format!("service-{index}|sample message\n"))
        .collect();
    let (groups, stats) = summarize(records(&input));
    println!(
        "Groups: {}, lookup steps: {}, copied bytes: {}",
        groups.len(),
        stats.lookup_steps,
        stats.copied_message_bytes
    );
}
