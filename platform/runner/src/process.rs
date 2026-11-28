use std::{
    io::{self, Read},
    process::{Command, ExitStatus, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use crate::{Result, RunnerError};

pub(crate) struct Output {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub timed_out: bool,
    pub limited: bool,
    pub cancelled: bool,
}

fn capture(
    mut pipe: impl Read,
    total: &Mutex<usize>,
    limited: &AtomicBool,
    failed: &AtomicBool,
    limit: usize,
) -> io::Result<Vec<u8>> {
    let mut result = Vec::new();
    let mut buffer = [0; 8192];
    loop {
        match pipe.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => {
                let mut count = total.lock().unwrap();
                let take = n.min(limit.saturating_sub(*count));
                result.extend_from_slice(&buffer[..take]);
                *count += take;
                if take < n {
                    limited.store(true, Ordering::SeqCst);
                    break;
                }
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => {
                failed.store(true, Ordering::SeqCst);
                return Err(error);
            }
        }
    }
    Ok(result)
}

pub(crate) fn run(command: &mut Command, timeout: Duration, limit: usize) -> Result<Output> {
    run_interruptible(command, timeout, limit, None)
}

pub(crate) fn run_interruptible(
    command: &mut Command,
    timeout: Duration,
    limit: usize,
    cancel: Option<&AtomicBool>,
) -> Result<Output> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let total = Arc::new(Mutex::new(0usize));
    let limited = Arc::new(AtomicBool::new(false));
    let failed = Arc::new(AtomicBool::new(false));
    let reader = |pipe: Box<dyn Read + Send>| {
        let total = Arc::clone(&total);
        let limited = Arc::clone(&limited);
        let failed = Arc::clone(&failed);
        thread::spawn(move || capture(pipe, &total, &limited, &failed, limit))
    };
    let stdout = reader(Box::new(child.stdout.take().unwrap()));
    let stderr = reader(Box::new(child.stderr.take().unwrap()));
    let start = Instant::now();
    let mut timed_out = false;
    let mut cancelled = false;
    let status = loop {
        if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
            cancelled = true;
            let _ = child.kill();
            break child.wait()?;
        }
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if start.elapsed() >= timeout
            || limited.load(Ordering::SeqCst)
            || failed.load(Ordering::SeqCst)
        {
            timed_out = start.elapsed() >= timeout
                && !limited.load(Ordering::SeqCst)
                && !failed.load(Ordering::SeqCst);
            let _ = child.kill();
            break child.wait()?;
        }
        thread::sleep(Duration::from_millis(10));
    };
    let stdout = stdout.join();
    let stderr = stderr.join();
    let stdout = stdout
        .map_err(|_| RunnerError::new("stdout reader panicked"))?
        .map_err(|e| RunnerError::new(format!("stdout read failed: {e}")))?;
    let stderr = stderr
        .map_err(|_| RunnerError::new("stderr reader panicked"))?
        .map_err(|e| RunnerError::new(format!("stderr read failed: {e}")))?;
    Ok(Output {
        status,
        stdout,
        stderr,
        timed_out,
        limited: limited.load(Ordering::SeqCst),
        cancelled,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps_both_streams_and_stops_writer() {
        let output = run(
            Command::new("/bin/sh").args([
                "-c",
                "while :; do printf 1234567890; printf abcdefghij >&2; done",
            ]),
            Duration::from_secs(5),
            1024,
        )
        .unwrap();
        assert!(output.limited);
        assert!(output.stdout.len() + output.stderr.len() <= 1024);
    }

    #[test]
    fn stops_a_hung_process() {
        let output = run(
            Command::new("/bin/sh").args(["-c", "while :; do :; done"]),
            Duration::from_millis(50),
            1024,
        )
        .unwrap();
        assert!(output.timed_out);
        assert!(!output.limited);
    }

    #[test]
    fn cancellation_interrupts_a_running_process() {
        let flag = Arc::new(AtomicBool::new(false));
        let signal = Arc::clone(&flag);
        let setter = thread::spawn(move || {
            thread::sleep(Duration::from_millis(30));
            signal.store(true, Ordering::SeqCst);
        });
        let output = run_interruptible(
            Command::new("/bin/sh").args(["-c", "while :; do :; done"]),
            Duration::from_secs(5),
            1024,
            Some(&flag),
        )
        .unwrap();
        setter.join().unwrap();
        assert!(output.cancelled);
    }

    #[test]
    fn propagates_reader_errors_and_signals_failure() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("broken pipe reader"))
            }
        }
        let failed = AtomicBool::new(false);
        let result = capture(
            Broken,
            &Mutex::new(0),
            &AtomicBool::new(false),
            &failed,
            1024,
        );
        assert_eq!(result.unwrap_err().to_string(), "broken pipe reader");
        assert!(failed.load(Ordering::SeqCst));
    }
}
