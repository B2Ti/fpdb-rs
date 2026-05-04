use std::{any::Any, io, sync::{atomic::AtomicUsize, mpsc}, thread::{self, ScopedJoinHandle}};

fn spawn_stdin_channel() -> mpsc::Receiver<String> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || loop {
        let mut buffer = String::new();
        io::stdin().read_line(&mut buffer).unwrap();
        match tx.send(buffer) {
            Ok(_) => (),
            Err(mpsc::SendError(_)) => return,
        }
    });
    rx
}

fn get_finished_index<T>(threads: &Vec<Option<ScopedJoinHandle<T>>>) -> Option<usize> {
    threads
        .iter()
        .position(|thread| thread.as_ref().is_none_or(|x| x.is_finished()))
}

fn is_finished<T>(threads: &Vec<Option<ScopedJoinHandle<T>>>) -> bool {
    threads
        .iter()
        .all(|thread| thread.as_ref().is_none_or(|x| x.is_finished()))
}

fn wait_for_input(recv: &mpsc::Receiver<String>, sleep: std::time::Duration) {
    loop {
        match recv.try_recv() {
            Err(mpsc::TryRecvError::Empty) => (),
            _ => return,
        }
        thread::sleep(sleep);
    }
}

type ProgressReporter = fn(
    jobs_complete: &AtomicUsize, 
    total_jobs: usize,
    job_progress: &[AtomicUsize],
    time_elapsed_sec: f64
) -> ();

///
/// # Errors
/// Returns Err if the operation being targeted by the threads panics
///
pub fn apply_threads<T>(
    nthreads: usize,
    operation: fn(arg: T, progress: &AtomicUsize) -> (),
    arguments: &[T],
    progress_reporter: Option<ProgressReporter>,
    // progress: Option<&AtomicU64>,
) -> Result<(), Box<dyn Any + Send + 'static>>
where
    T: Send + Clone,
{
    //prevent fully spinlocking
    let sleep = std::time::Duration::from_millis(10);
    let recv = spawn_stdin_channel();
    let mut time_elapsed = 0.0;
    let jobs_complete = AtomicUsize::new(0);
    let progress: Vec<_> = (0..nthreads).map(|_| AtomicUsize::new(0)).collect();
    let mut last_tick = std::time::Instant::now();
    std::thread::scope(|spawner| {
        let mut threads: Vec<Option<ScopedJoinHandle<()>>> = (0..nthreads).map(|_| None).collect();
        for arg in arguments {
            loop {
                match recv.try_recv() {
                    Ok(_) => wait_for_input(&recv, sleep),
                    Err(_) => (),
                }
                let next_tick = std::time::Instant::now();
                time_elapsed += next_tick.duration_since(last_tick).as_secs_f64();
                last_tick = next_tick;
                if let Some(idx) = get_finished_index(&threads) {
                    if let Some(thread) = threads[idx].take() {
                        thread.join()?;
                    }
                    let arg = arg.clone();
                    let progress = &progress[idx];
                    threads[idx] = Some(spawner.spawn(|| {
                        operation(arg, progress);
                    }));
                    break;
                }
                progress_reporter.inspect(|reporter| {
                    reporter(&jobs_complete, arguments.len(), &progress, time_elapsed);
                });
                thread::sleep(sleep);
            }
        }
        while !is_finished(&threads) {
            progress_reporter.inspect(|reporter| {
                reporter(&jobs_complete, arguments.len(), &progress, time_elapsed);
            });
            thread::sleep(sleep);
        }
        Ok(())
    })
}
