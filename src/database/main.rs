use std::{fs, io::Write, sync::atomic::{AtomicU64, Ordering}};

use fpdb_rs::shared::{apply_threads, freeplay_groups::make_groups_array, seed_searching::{self, ROUND_END}};

const TOTAL_SEEDS: u32 = 1_000_000_000;
const FRAGMENT_SIZE: u32 = 100;
const NUM_FRAGMENTS: u32 = 1000;

fn search_seeds(arg: (u32, &[bool]), progress: Option<&AtomicU64>) {
    let (index, group_validity) = arg;
    let seed_start = index * FRAGMENT_SIZE * NUM_FRAGMENTS;
    seed_searching::search_seeds(group_validity, progress, seed_start, FRAGMENT_SIZE, NUM_FRAGMENTS).unwrap();
}

#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
fn display_progress(progress: &AtomicU64, time_start: std::time::Instant) {
    let amount_complete = progress.load(Ordering::Relaxed);

    let time_taken = std::time::Instant::now()
        .duration_since(time_start)
        .as_secs_f64();

    let amount_done = (amount_complete as f64) / f64::from(TOTAL_SEEDS);
    let amount_left = 1.0 - amount_done;

    let time_left = (time_taken * amount_left / amount_done).round() as i64;

    let hours = time_left / 3600;
    let minutes = (time_left - (3600 * hours)) / 60;
    let seconds = time_left - (3600 * hours) - (60 * minutes);

    let amount_per_second = (amount_complete as f64) / time_taken;

    print!(
        "\r{amount_complete}/{TOTAL_SEEDS}; {amount_done:.6}%; {amount_per_second:.1}/s; going to take {hours}:{minutes}:{seconds}          "
    );
    std::io::stdout().flush().unwrap();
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
