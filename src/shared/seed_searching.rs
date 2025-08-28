use std::time::{SystemTime, UNIX_EPOCH};
use std::{io, u8};

const RESULT_PATH: &str = "database-results/";
const THREAD_PATH: &str = "thread-$1/";
const FILE_NAME: &str = "$3_$1-$2.bin";

use crate::shared::{
    bitbuffer::BitVec,
    bits_array::BitsArray,
    bloon_stats::{BAD_TYPE, FBAD_TYPE, get_cash},
    compressed_file::{CompressedFile, FileMode},
    freeplay_groups::{BOUNDLESS_FREEPLAY_GROUPS, BoundlessGroup, NUM_GROUPS},
    shuffle::{R511END, ShuffleCache, ShuffleCacheEntry},
};

pub struct SeedSearchingArgument {
    pub thread_index: u32,
    pub seed_start: u32,
    pub fragment_size: u32,
    pub fragments_per_file: u32,
    pub num_files: u32,
    pub round_start: u16,
    pub round_end: u16,
    pub version_44: bool,
}

impl SeedSearchingArgument {
    pub fn new(total_threads: u32, thread_index: u32, version_44: bool) -> Self {
        let total = 1_000_000_000;
        let fragment_size = 100;
        let num_files = 100;
        let seeds_per_thread = (total + total_threads - 1) / total_threads;
        let seed_start = seeds_per_thread * thread_index;
        let num_fragments = (seeds_per_thread + fragment_size - 1) / fragment_size;
        let fragments_per_file = (num_fragments + num_files - 1) / num_files;
        SeedSearchingArgument {
            thread_index,
            seed_start,
            fragment_size,
            fragments_per_file,
            num_files,
            round_start: 141,
            round_end: 1000,
            version_44,
        }
    }
}

pub fn display_progress(current_seed: u32, time_taken: f64, arg: &SeedSearchingArgument) {
    let total_seeds = arg.fragment_size * arg.fragments_per_file * arg.num_files;
    let amount_complete = current_seed - arg.seed_start;

    let amount_done = (amount_complete as f64) / (total_seeds as f64);
    let amount_left = 1.0 - amount_done;

    let time_left = (time_taken * amount_left / amount_done).round() as i64;

    let hours = time_left / 3600;
    let minutes = (time_left - (3600 * hours)) / 60;
    let seconds = time_left - (3600 * hours) - (60 * minutes);

    let amount_per_second = (amount_complete as f64) / time_taken;

    print!(
        "\r{current_seed}/{total_seeds}; {amount_done}%; {amount_per_second}/s; going to take {hours}:{minutes}:{seconds}          "
    )
}

pub struct RoundResults {
    pub cash: f64,
    pub num_fbads: u16,
    pub num_bads: u16,
}

impl RoundResults {
    pub fn new() -> Self {
        RoundResults {
            cash: 0.0,
            num_fbads: 0,
            num_bads: 0,
        }
    }
}

fn process_group(result: &mut RoundResults, group: BoundlessGroup) {
    result.cash += get_cash(group.type_, 141) * group.count as f64;
    if group.type_ == FBAD_TYPE {
        result.num_fbads += group.count;
    }
    if group.type_ == BAD_TYPE {
        result.num_bads += group.count;
    }
}

fn search_round_511(mut budget: f32, cache_entry: &ShuffleCacheEntry) -> RoundResults {
    let mut result = RoundResults::new();
    for index in cache_entry.r511_groups {
        if index == R511END {
            break;
        }
        let group: BoundlessGroup = BOUNDLESS_FREEPLAY_GROUPS[index as usize];
        if group.score > budget {
            continue;
        }
        budget -= group.score;
        process_group(&mut result, group);
    }
    result
}

fn search_round(
    mut budget: f32,
    cache_entry: &ShuffleCacheEntry,
    groups_array: &BitsArray,
    offset: u32,
) -> RoundResults {
    let mut result = RoundResults::new();
    for index in cache_entry.array {
        if 0 == groups_array.bit_get((offset + index as u32).try_into().unwrap()) {
            continue;
        }
        let group: BoundlessGroup = BOUNDLESS_FREEPLAY_GROUPS[index as usize];
        if group.score > budget {
            continue;
        }
        budget -= group.score;
        process_group(&mut result, group);
    }
    result
}

pub struct SeedResults {
    pub seed: u32,
    pub num_fbads: Vec<u8>,
    pub num_bads: Vec<u8>,
    pub cash50: Vec<u32>,
}

// fn bitsize(x: u32) -> u32 {
//     if x == 0 {
//         1
//     } else {
//         let floor_log = x.ilog2();
//         if (x & (x - 1)) == 0 {
//             //perfect square
//             floor_log
//         } else {
//             floor_log + 1
//         }
//     }
// }

impl SeedResults {
    pub fn new(seed: u32) -> Self {
        SeedResults {
            seed,
            num_fbads: Vec::new(),
            num_bads: Vec::new(),
            cash50: Vec::new(),
        }
    }
    // fn get_deltas(vector: &[u8]) -> DeltaCompression {
    //     let mut largest_increase = 0;
    //     let mut largest_decrease = 0;
    //     let mut current = vector[0];
    //     for val in &vector[1..] {
    //         if (*val) >= current {
    //             let increase = val - current;
    //             if increase > largest_increase {
    //                 largest_increase = increase;
    //             }
    //         } else {
    //             let decrease = current - val;
    //             if decrease > largest_decrease {
    //                 largest_decrease = decrease;
    //             }
    //         }
    //         current = *val;
    //     }
    //     return DeltaCompression {
    //         largest_increase,
    //         largest_decrease,
    //     };
    // }
    // fn compress_arr(array: &[u8], buffer: &mut BitVec) {
    //     let DeltaCompression {
    //         largest_increase,
    //         largest_decrease,
    //     } = SeedResults::get_deltas(&array);
    //     let size = usize::from(
    //         u8::try_from(bitsize((largest_increase + largest_decrease).into())).unwrap(),
    //     );
    //     let length = u16::try_from(array.len()).unwrap();
    //     let mut current: i16 = array[0].into();

    //     buffer.push56(length.into(), 16);
    //     buffer.push56(size.try_into().unwrap(), 8);
    //     buffer.push56(largest_increase.into(), 8);
    //     buffer.push56(largest_decrease.into(), 8);
    //     buffer.push56(current.try_into().unwrap(), 8);

    //     for val_ in &array[1..] {
    //         let val: i16 = (*val_).into();
    //         let delta = u8::try_from(current - val + i16::from(largest_decrease)).unwrap();

    //         buffer.push56(delta.into(), size);

    //         current = val;
    //     }
    // }
    pub fn write_to_file(&self, file: &mut CompressedFile, level: i32) -> io::Result<()> {
        let mut buffer = BitVec::new();
        self.write_to_buffer(&mut buffer);
        file.write_buffer(&buffer.get_buffer(), level)?;
        Ok(())
    }
    pub fn write_to_buffer(&self, buffer: &mut BitVec) {
        buffer.push56(self.seed.into(), 32);
        buffer.diff_compress(&self.num_fbads);
        buffer.diff_compress(&self.num_bads);
        buffer.diff_compress(&self.cash50);
        // for fbads in &self.num_fbads {
        //     buffer.push56(fbads.clone().into(), 6);
        // }
        // for bads in &self.num_bads {
        //     buffer.push56(bads.clone().into(), 6);
        // }
        // for cash50 in &self.cash50 {
        //     buffer.push56(cash50.clone().into(), 21);
        // }
    }
    pub fn write_cash(&self, cash: &mut BitVec) {
        cash.push56(self.seed.into(), 32);
        // cash.diff_compress(&self.cash50);
        for cash50 in &self.cash50 {
            cash.push56(cash50.clone().into(), 24);
        }
    }
    pub fn write_cash_v(&self, cash: &mut Vec<u8>) {
        cash.extend_from_slice(&self.seed.to_ne_bytes());
        for cash50 in &self.cash50 {
            cash.extend_from_slice(&cash50.clone().to_ne_bytes()[0..3]);
        }
    }
    pub fn write_fbads(&self, fbads: &mut BitVec) {
        fbads.push56(self.seed.into(), 32);
        for nfbads in &self.num_fbads {
            fbads.push56(nfbads.clone().into(), 8);
        }
    }
    pub fn write_fbads_v(&self, fbads: &mut Vec<u8>) {
        fbads.extend_from_slice(&self.seed.to_ne_bytes());
        fbads.extend_from_slice(&self.num_fbads);
    }
    pub fn write_bads(&self, bads: &mut BitVec) {
        bads.push56(self.seed.into(), 32);
        for nbads in &self.num_bads {
            bads.push56(nbads.clone().into(), 8);
        }
    }
    pub fn write_bads_v(&self, bads: &mut Vec<u8>) {
        bads.extend_from_slice(&self.seed.to_ne_bytes());
        bads.extend_from_slice(&self.num_bads);
    }
}

pub fn search_single_seed(
    seed: u32,
    round_start: u16,
    round_end: u16,
    cache: &mut ShuffleCache,
    groups_array: &BitsArray,
) -> SeedResults {
    let mut results: SeedResults = SeedResults::new(seed);

    for round in round_start..round_end {
        let cache_entry: &ShuffleCacheEntry =
            cache.request(seed + round as u32, Some(groups_array));

        let offset: u32 = round as u32 * NUM_GROUPS as u32;

        let budget: f32 = ((round as f32) * 4000.0 - 225000.0) * cache_entry.budget_mult;

        let result: RoundResults = if (round >= 511) && cache_entry.validity_set {
            search_round_511(budget, cache_entry)
        } else {
            search_round(budget, cache_entry, groups_array, offset)
        };

        results.num_fbads.push(result.num_fbads.try_into().unwrap());
        results.num_bads.push(result.num_bads.try_into().unwrap());
        results.cash50.push((result.cash * 50.0).round() as u32);
    }
    results
}

// #[derive(Clone)]
// struct BestSeed {
//     cash50: u64,
//     seed: u32,
//     round: u16,
// }

// fn compare_best_seeds(best_seeds: &mut [BestSeed], results: &SeedResults, start_round: u16) {
//     let mut total_cash: u64 = 0u64;
//     for (round_offset, cash) in results.cash50.iter().enumerate() {
//         let round = round_offset + usize::from(start_round);
//         let seed = results.seed;
//         best_seeds[round_offset].round = round.try_into().unwrap();
//         total_cash += u64::from(*cash);
//         if best_seeds[round_offset].cash50 < total_cash {
//             best_seeds[round_offset].cash50 = total_cash;
//             best_seeds[round_offset].seed = seed;
//             // println!("found seed: {seed} which has {total_cash} on round {round}")
//         }
//     }
// }

pub fn search_seeds(arg: SeedSearchingArgument) -> io::Result<()> {
    std::fs::create_dir_all(format!(
        "{}{}",
        RESULT_PATH,
        THREAD_PATH.replace("$1", &format!("{}", arg.thread_index))
    ))?;
    let seeds_per_file = arg.fragment_size * arg.fragments_per_file;
    let groups = BitsArray::from_groups(arg.round_end.into());

    let start_time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("?")
        .as_millis() as f64;

    let mut cache = ShuffleCache::new(arg.round_end.into(), arg.version_44, Some(&groups));

    for file_num in 0..arg.num_files {
        let seed_begin = arg.seed_start + seeds_per_file * file_num;
        let seed_end = arg.seed_start + seeds_per_file * (file_num + 1);
        let fname = FILE_NAME
            .replace("$1", &format!("{}", seed_begin))
            .replace("$2", &format!("{}", seed_end));
        let cash_name = format!(
            "{}{}{}",
            RESULT_PATH,
            THREAD_PATH.replace("$1", &format!("{}", arg.thread_index)),
            fname.replace("$3", "cash")
        );
        let bads_name = format!(
            "{}{}{}",
            RESULT_PATH,
            THREAD_PATH.replace("$1", &format!("{}", arg.thread_index)),
            fname.replace("$3", "bads")
        );
        let fbads_name = format!(
            "{}{}{}",
            RESULT_PATH,
            THREAD_PATH.replace("$1", &format!("{}", arg.thread_index)),
            fname.replace("$3", "fbads")
        );
        let mut cash_file = CompressedFile::new(
            cash_name.as_str(),
            FileMode::Write, // (arg.round_end - arg.round_start).into(),
                             // arg.fragment_size.try_into().unwrap(),
        );
        let mut bads_file = CompressedFile::new(
            bads_name.as_str(),
            FileMode::Write, // (arg.round_end - arg.round_start).into(),
                             // arg.fragment_size.try_into().unwrap(),
        );
        let mut fbads_file = CompressedFile::new(
            fbads_name.as_str(),
            FileMode::Write, // (arg.round_end - arg.round_start).into(),
                             // arg.fragment_size.try_into().unwrap(),
        );
        let mut cash_buffer = BitVec::new();
        let mut fbads_buffer = BitVec::new();
        let mut bads_buffer = BitVec::new();
        // let mut fbads_buffer = Vec::new();
        // let mut bads_buffer = Vec::new();

        // let mut best_seeds: Vec<BestSeed> = vec![BestSeed{
        //     round: 0, seed: 0, cash50: 0
        // }; arg.round_end.into()];

        for fragment in 0..arg.fragments_per_file {
            for seed in 0..arg.fragment_size {
                let current_seed = seed + arg.fragment_size * fragment + seed_begin;
                let results: SeedResults = search_single_seed(
                    current_seed,
                    arg.round_start,
                    arg.round_end,
                    &mut cache,
                    &groups,
                );
                // compare_best_seeds(&mut best_seeds, &results, arg.round_start);
                results.write_cash(&mut cash_buffer);
                results.write_fbads(&mut fbads_buffer);
                results.write_bads(&mut bads_buffer);
            }
            if arg.thread_index == 0 {
                let current_seed = arg.fragment_size * (fragment + 1) + seed_begin;
                let time_now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .expect("?")
                    .as_millis() as f64;
                let time_taken = (time_now - start_time) / 1000.0;
                display_progress(current_seed, time_taken, &arg);
                // let seed = best_seeds[500].seed;
                // let cash = best_seeds[500].cash50 as f64 / 50.0;
                // let round = best_seeds[500].round;
                // println!("\nr{round}: {seed} = ${cash}")
            }
            cash_file.write_buffer(&cash_buffer.get_buffer(), 14)?;
            cash_buffer.clear();
            bads_file.write_buffer(&bads_buffer.get_buffer(), 14)?;
            bads_buffer.clear();
            fbads_file.write_buffer(&fbads_buffer.get_buffer(), 14)?;
            fbads_buffer.clear();
        }
    }
    Ok(())
}
