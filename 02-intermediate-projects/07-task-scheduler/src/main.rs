use rf_task_scheduler::{Job, Scheduler};

fn main() {
    let mut scheduler = Scheduler::default();
    for (label, priority) in [("archive artifacts", 1), ("page incident owner", 9)] {
        scheduler.schedule(Job {
            label: label.into(),
            deadline: 15,
            priority,
        });
    }
    while let Some(job) = scheduler.take_ready(15) {
        println!("{}", job.label);
    }
}
