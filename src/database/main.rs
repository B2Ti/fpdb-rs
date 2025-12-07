use fpdb_rs::shared::{
    bits_array::BitsArray,
    seed_searching::{self, SeedSearchingArgument},
};
use std::{
    any::Any, io::Write, sync::{Arc, Mutex}, thread::ScopedJoinHandle
};

fn get_finished_index(threads: &Vec<Option<ScopedJoinHandle<()>>>) -> Option<usize> {
    threads
        .iter()
        .position(|thread: &Option<ScopedJoinHandle<()>>| {
            thread
                .as_ref()
                .is_none_or(|x: &ScopedJoinHandle<()>| x.is_finished())
        })
}

fn is_finished(threads: &Vec<Option<ScopedJoinHandle<()>>>) -> bool {
    threads.iter().all(|thread: &Option<ScopedJoinHandle<()>>| {
        thread.as_ref().is_none_or(|x: &ScopedJoinHandle<()>| x.is_finished())
    })
}

pub fn apply_threads<T>(
    nthreads: usize,
    operation: fn(T, Option<&Arc<Mutex<u64>>>) -> (),
    arguments: &[T],
    progress_reporter: Option<fn(progress: &Arc<Mutex<u64>>, time_start: std::time::Instant) -> ()>,
    progress: Option<&Arc<Mutex<u64>>>,
) -> Result<(), Box<dyn Any + Send + 'static>>
where
    T: Send + Clone,
{
    std::thread::scope(|spawner| {
        let time_start = std::time::Instant::now();
        //prevent fully spinlocking
        let sleep = std::time::Duration::from_millis(10);
        let mut threads: Vec<Option<ScopedJoinHandle<()>>> = (0..nthreads).map(|_| None).collect();
        for _arg in arguments {
            loop {
                if let Some(idx) = get_finished_index(&threads) {
                    if let Some(thread) = threads[idx].take() {
                        thread.join()?;
                    }
                    let arg = _arg.clone();
                    threads[idx] = Some(spawner.spawn(|| {
                        operation(arg, progress);
                    }));
                    break;
                }
                progress_reporter.inspect(|reporter| {
                    progress.inspect(|val| {
                        reporter(val, time_start);
                    });
                });
                std::thread::sleep(sleep);
            }
        }
        while !is_finished(&threads) {
            progress_reporter.inspect(|reporter| {
                progress.inspect(|val| {
                    reporter(val, time_start);
                });
            });
            std::thread::sleep(sleep);
        }
        Ok(())
    })
}

const TOTAL_SEEDS: u32 = 1_000_000_000;
const SEEDS_PER_THREAD: u32 = 100_000;

#[derive(Clone)]
struct ThreadArg {
    index: usize,
    groups: Arc<BitsArray>,
}

fn seed_searching_thread(arg: ThreadArg, progress: Option<&Arc<Mutex<u64>>>) {
    // let groups = BitsArray::from_groups(1000);
    let fragment_size = 100;
    let num_fragments = SEEDS_PER_THREAD / fragment_size;
    let seed_start = SEEDS_PER_THREAD * u32::try_from(arg.index).unwrap();
    let version_44 = false;
    // let num_fragments = (seeds_per_thread + fragment_size - 1) / fragment_size;
    // let fragments_per_file = (num_fragments + num_files - 1) / num_files;
    let _arg = SeedSearchingArgument {
        thread_index: arg.index,
        seed_start,
        fragment_size,
        fragments_per_file: num_fragments,
        num_files: 1,
        round_start: 141,
        round_end: 1000,
        version_44,
    };
    seed_searching::search_seeds(_arg, arg.groups, progress).unwrap();
}

// pub fn display_progress(current_seed: u32, time_taken: f64, arg: &SeedSearchingArgument) {
fn display_progress(progress: &Arc<Mutex<u64>>, time_start: std::time::Instant) {
    // let amount_complete = {
    //     let value = progress.lock().expect("mutex broke");
    //     *value
    // };
    let amount_complete = *progress.lock().expect("mutex broke");

    let time_taken = std::time::Instant::now()
        .duration_since(time_start)
        .as_secs_f64();

    let amount_done = (amount_complete as f64) / (TOTAL_SEEDS as f64);
    let amount_left = 1.0 - amount_done;

    let time_left = (time_taken * amount_left / amount_done).round() as i64;

    let hours = time_left / 3600;
    let minutes = (time_left - (3600 * hours)) / 60;
    let seconds = time_left - (3600 * hours) - (60 * minutes);

    let amount_per_second = (amount_complete as f64) / time_taken;

    // let amount_done_s = format!("{:.6}", amount_done);
    print!(
        "\r{amount_complete}/{TOTAL_SEEDS}; {amount_done:.6}%; {amount_per_second:.1}/s; going to take {hours}:{minutes}:{seconds}          "
    );
    std::io::stdout().flush().unwrap();
}

fn main() {
    let n = num_cpus::get();
    let c = num_cpus::get_physical();
    println!("logical processors: {n}, cores: {c}");
    let groups = Arc::new(BitsArray::from_groups(1000));
    let args: Vec<ThreadArg> = (0..10)
        .map(|i| {
            let cloned_groups = Arc::clone(&groups);
            ThreadArg {
                index: i,
                groups: cloned_groups,
            }
        })
        .collect();
    // let args: Vec<i32> = (0..10).collect();
    // apply_threads(3, p, &v).unwrap();
    // let pool = ThreadPool::new(5);
    // for i in 0..10 {
    //     let groups_clone = Arc::clone(&groups);
    //     pool.execute(move || {
    //         seed_searching_thread(usize::try_from(i).unwrap(), groups_clone);
    //     });
    // }
    // pool.join();
    let progress = Arc::new(Mutex::new(0u64));
    apply_threads(
        10,
        seed_searching_thread,
        &args,
        Some(display_progress),
        Some(&progress),
    )
    .expect("things went wrong");
    // std::fs::create_dir_all("database-results").unwrap();
    // let num_threads: usize = 10;
    // let mut threads: Vec<JoinHandle<()>> = Vec::new();
    // for i in 0..num_threads {
    //     let num_threads = num_threads;
    //     threads.push(std::thread::spawn(move || {
    //         let arg =
    //             seed_searching::SeedSearchingArgument::new(num_threads as u32, i as u32, false);
    //         seed_searching::search_seeds(arg).unwrap();
    //     }));
    // }
    // for _ in 0..num_threads {
    //     let thread = threads.pop().unwrap();
    //     thread.join().unwrap();
    // }
}
