use rf_async_bugs::{Chunk, Spool};

fn main() {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(async {
            let (outbox, inbox) = tokio::sync::mpsc::channel(1);
            outbox.try_send(Chunk::Header(4)).unwrap();
            drop(outbox);
            println!("{:?}", Spool::new(inbox).next_frame().await);
        });
}
