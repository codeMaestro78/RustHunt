use rf_async_bugs::{Chunk, Error, Frame, Spool};
use std::task::{Context, Poll, Waker};
use tokio::sync::mpsc;

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
}

#[test]
fn canceled_frame_read() {
    runtime().block_on(async {
        let (outbox, inbox) = mpsc::channel(1);
        outbox.try_send(Chunk::Header(17)).unwrap();
        let mut spool = Spool::new(inbox);
        {
            let mut waiting = Box::pin(spool.next_frame());
            let mut cx = Context::from_waker(Waker::noop());
            assert_eq!(waiting.as_mut().poll(&mut cx), Poll::Pending);
        }
        outbox.try_send(Chunk::Data(vec![1, 5])).unwrap();
        drop(outbox);
        assert_eq!(
            spool.next_frame().await,
            Ok(Some(Frame {
                sequence: 17,
                bytes: vec![1, 5]
            }))
        );
        assert_eq!(spool.next_frame().await, Ok(None));
    });
}

#[test]
fn interrupted_upload() {
    runtime().block_on(async {
        let (outbox, inbox) = mpsc::channel(1);
        outbox.try_send(Chunk::Header(81)).unwrap();
        drop(outbox);
        assert_eq!(Spool::new(inbox).next_frame().await, Err(Error::Truncated));
    });
}

#[test]
fn completed_frame() {
    runtime().block_on(async {
        let (outbox, inbox) = mpsc::channel(2);
        outbox.try_send(Chunk::Header(1)).unwrap();
        outbox.try_send(Chunk::Data(vec![])).unwrap();
        drop(outbox);
        let mut spool = Spool::new(inbox);
        assert_eq!(
            spool.next_frame().await,
            Ok(Some(Frame {
                sequence: 1,
                bytes: vec![]
            }))
        );
        assert_eq!(spool.next_frame().await, Ok(None));
    });
}
