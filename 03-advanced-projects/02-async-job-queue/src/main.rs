use rf_async_job_queue::{Job, channel};

fn main() {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(async {
            let (client, worker) = channel(2.try_into().unwrap());
            drop(client.try_submit(Job(3)).unwrap());
            let reply = client.try_submit(Job(7)).unwrap();
            drop(client);
            println!("Processed: {}", worker.run().await);
            println!("Second job: {:?}", reply.await);
        });
}
