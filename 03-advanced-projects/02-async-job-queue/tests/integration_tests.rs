use rf_async_job_queue::{Job, SubmitError, channel};

fn run<T>(future: impl Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(future)
}

#[test]
fn queue_at_capacity() {
    let (client, _worker) = channel(1.try_into().unwrap());
    let _first = client.try_submit(Job(10)).unwrap();
    assert_eq!(
        client.try_submit(Job(22)).unwrap_err(),
        SubmitError::Full(Job(22))
    );
}

#[test]
fn client_disconnect_during_batch() {
    run(async {
        let (client, worker) = channel(2.try_into().unwrap());
        drop(client.try_submit(Job(3)).unwrap());
        let second = client.try_submit(Job(7)).unwrap();
        drop(client);
        assert_eq!(worker.run().await, 2);
        assert_eq!(second.await.unwrap(), 49);
    });
}

#[test]
fn normal_drain_and_closed_state() {
    run(async {
        let (client, worker) = channel(1.try_into().unwrap());
        let result = client.submit(Job(6)).await.unwrap();
        drop(client);
        assert_eq!(worker.run().await, 1);
        assert_eq!(result.await.unwrap(), 36);

        let (client, worker) = channel(1.try_into().unwrap());
        drop(worker);
        assert_eq!(
            client.submit(Job(8)).await.unwrap_err(),
            SubmitError::Closed(Job(8))
        );
    });
}
