use crate::{Request, Response, http};
use std::{io, net::TcpStream, num::NonZeroUsize, sync::mpsc, thread};

type Job = Box<dyn FnOnce() -> bool + Send>;

pub struct Server {
    senders: Vec<mpsc::SyncSender<Job>>,
    workers: Vec<thread::JoinHandle<usize>>,
    next: usize,
}

impl Server {
    pub fn start(workers: NonZeroUsize) -> Self {
        let mut senders = Vec::new();
        let mut handles = Vec::new();
        for _ in 0..workers.get() {
            let (tx, rx) = mpsc::sync_channel::<Job>(16);
            senders.push(tx);
            handles.push(thread::spawn(move || {
                rx.into_iter().map(|job| usize::from(job())).sum()
            }));
        }
        Self {
            senders,
            workers: handles,
            next: 0,
        }
    }

    pub fn submit(&mut self, request: Request) -> mpsc::Receiver<Response> {
        let (answer, waiting) = mpsc::channel();
        self.dispatch(Box::new(move || {
            let _ = answer.send(http::route(request));
            true
        }));
        waiting
    }

    pub fn connection(&mut self, connection: TcpStream) -> mpsc::Receiver<io::Result<()>> {
        let (answer, waiting) = mpsc::channel();
        self.dispatch(Box::new(move || {
            let result = http::serve(connection);
            let served = result.is_ok();
            let _ = answer.send(result);
            served
        }));
        waiting
    }

    fn dispatch(&mut self, job: Job) {
        self.senders[self.next]
            .send(job)
            .expect("worker unexpectedly stopped");
        self.next = (self.next + 1) % self.senders.len();
    }

    pub fn finish(self) -> usize {
        drop(self.senders);
        self.workers
            .into_iter()
            .map(|worker| worker.join().expect("worker panicked"))
            .max()
            .unwrap_or(0)
    }
}
