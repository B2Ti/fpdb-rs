use std::{fs, io::Write, sync::atomic::{AtomicUsize, Ordering}};

use fpdb_rs::shared::{apply_threads, freeplay_groups::make_groups_array, seed_searching::{self, ROUND_END}};

const TOTAL_SEEDS: u32 = 1_000_000_000;
const FRAGMENT_SIZE: u32 = 100;
const NUM_FRAGMENTS: u32 = 1000;

fn search_seeds(arg: (u32, &[bool]), progress: &AtomicUsize) {
    let (index, group_validity) = arg;
    let seed_start = index * FRAGMENT_SIZE * NUM_FRAGMENTS;
    seed_searching::search_seeds(group_validity, progress, seed_start, FRAGMENT_SIZE, NUM_FRAGMENTS).unwrap();
}

#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
fn display_progress(
    jobs_complete: &AtomicUsize, 
    total_jobs: usize,
    job_progress: &[AtomicUsize],
    time_elapsed_sec: f64
) {
    static LATCH: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    if LATCH.get().is_some() {
        for _ in 0..=job_progress.len() {
            print!("\x1b[A\x1b[K");
        }
    } else {
        let _ = LATCH.set(());
    }
    let total_work = FRAGMENT_SIZE * NUM_FRAGMENTS;
    let current_progress: f64 = job_progress.iter().map(|j| j.load(Ordering::Relaxed) as f64 / total_work as f64).sum();
    let jobs_complete = jobs_complete.load(Ordering::Relaxed) as f64 + current_progress;
    let rate = jobs_complete / time_elapsed_sec;
    let proportion_complete = jobs_complete as f64 / total_jobs as f64;
    let proportion_left = 1.0 - proportion_complete;
    let percent_complete = 100.0 * proportion_complete;
    let time_remaining = (time_elapsed_sec * proportion_left / proportion_complete) as u64;
    let hours = time_remaining / 3600;
    let minutes = (time_remaining % 3600) / 60;
    let seconds = time_remaining % 60;
    std::io::stdout().flush().unwrap();
    println!("{jobs_complete:.02}/{total_jobs}; {percent_complete:.5}%; {rate:.1}/s; {hours}:{minutes}:{seconds} remaining");
    for thread in 0..job_progress.len() {
        let thread_progress = job_progress[thread].load(Ordering::Relaxed);
        let percent_progress = 100.0 * thread_progress as f64 / total_work as f64;
        let mut latch = false;
        const BAR_CHARS: usize = 40;
        print!("[");
        for i in 0..BAR_CHARS {
            if percent_progress >= (i * 100 + 50) as f64 / BAR_CHARS as f64 {
                print!("=")
            } else if latch {
                print!(" ");
            } else {
                print!(">");
                latch = true;
            }
        }
        println!("] thread {}: {:02.01}% ({} / {})", thread, percent_progress, thread_progress, total_work);
    }
    std::io::stdout().flush().unwrap();
    // let amount_complete = progress.load(Ordering::Relaxed);

    // let time_taken = std::time::Instant::now()
    //     .duration_since(time_start)
    //     .as_secs_f64();

    // let amount_done = (amount_complete as f64) / f64::from(TOTAL_SEEDS);
    // let amount_left = 1.0 - amount_done;

    // let time_left = (time_taken * amount_left / amount_done).round() as i64;

    // let hours = time_left / 3600;
    // let minutes = (time_left - (3600 * hours)) / 60;
    // let seconds = time_left - (3600 * hours) - (60 * minutes);

    // let amount_per_second = (amount_complete as f64) / time_taken;

    // print!(
    //     "\r{amount_complete}/{TOTAL_SEEDS}; {amount_done:.6}%; {amount_per_second:.1}/s; going to take {hours}:{minutes}:{seconds}          "
    // );
    // std::io::stdout().flush().unwrap();
}

fn main() {
    fs::create_dir_all("database-results/").unwrap();
    let group_validity = make_groups_array(ROUND_END);
    let mut args: Vec<(u32, &[bool])> = vec![(0, &group_validity)];
    for i in 1..(TOTAL_SEEDS / (NUM_FRAGMENTS * FRAGMENT_SIZE)) {
        args.push((i, &group_validity));
    }
    apply_threads::apply_threads(10, search_seeds, &args, Some(display_progress)).unwrap();
    // search_seeds(args[0], None);
}
