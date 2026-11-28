use std::sync::{
    Arc,
    mpsc::{SyncSender, TrySendError},
};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub delivered: usize,
    pub backpressured: usize,
    pub disconnected: usize,
}

pub(crate) fn fanout(subscribers: &mut Vec<SyncSender<Arc<str>>>, message: &Arc<str>) -> Report {
    let mut report = Report::default();
    let index = 0;
    while index < subscribers.len() {
        match subscribers[index].try_send(Arc::clone(message)) {
            Ok(()) => {
                report.delivered += 1;
                break;
            }
            Err(TrySendError::Full(_)) => {
                report.backpressured += 1;
                subscribers.remove(index);
            }
            Err(TrySendError::Disconnected(_)) => {
                report.disconnected += 1;
                subscribers.remove(index);
            }
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_dropped_receiver() {
        let (sender, receiver) = std::sync::mpsc::sync_channel(1);
        let mut subscribers = vec![sender];
        drop(receiver);
        let report = fanout(&mut subscribers, &Arc::from("event"));
        assert_eq!(report.disconnected, 1);
        assert!(subscribers.is_empty());
    }
}
