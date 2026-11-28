use rf_task_scheduler::{Job, Scheduler};

fn job(label: &str, deadline: u64, priority: u8) -> Job {
    Job {
        label: label.to_owned(),
        deadline,
        priority,
    }
}

#[test]
fn batch_at_shift_start() {
    let mut scheduler = Scheduler::default();
    scheduler.schedule(job("low", 15, 1));
    scheduler.schedule(job("high", 15, 9));
    scheduler.schedule(job("high-second", 15, 9));
    scheduler.schedule(job("later", 18, 10));
    for label in ["high", "high-second", "low"] {
        assert_eq!(scheduler.take_ready(15).unwrap().label, label);
    }
    assert_eq!(scheduler.take_ready(15), None);
}

#[test]
fn revised_dispatch() {
    let mut scheduler = Scheduler::default();
    let removed = scheduler.schedule(job("canceled", 1, 4));
    scheduler.schedule(job("ready", 2, 4));
    assert!(scheduler.cancel(removed));
    assert!(!scheduler.cancel(removed));
    assert_eq!(
        scheduler.take_ready(2).map(|job| job.label),
        Some("ready".into())
    );
}

#[test]
fn empty_and_later() {
    let mut scheduler = Scheduler::default();
    assert_eq!(scheduler.take_ready(0), None);
    scheduler.schedule(job("later", 3, 7));
    assert_eq!(scheduler.take_ready(0), None);
    assert_eq!(scheduler.take_ready(3).unwrap().label, "later");
}
