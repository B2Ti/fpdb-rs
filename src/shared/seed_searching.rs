#![allow(unused_parens)]

use std::{
    io,
    sync::atomic::{AtomicUsize, Ordering},
};

use zstd::{bulk::Compressor};

use crate::shared::{
    compressed_file::Writer,
    shuffle::{ShuffleCache, r171_cache, r511_cache},
};

pub const ROUND_START: u16 = 141;
pub const ROUND_END: u16 = 1000;

const BLOON_CASH: [u32; 18] = [
    0, 1, 2, 3, 4, 5, 6, 6, 6, 7, 7, 8, 95, 381, 1525, 6101, 381, 13346,
];

const fn get_cash(bloon_type: u16) -> u32 {
    BLOON_CASH[(bloon_type >> 3) as usize]
}

struct Writers {
    cash: Writer,
    bads: Writer,
    fbads: Writer,
}

mod search_single_round {
    use crate::shared::{
        freeplay_groups::{BAD_TYPE, BOUNDLESS_FREEPLAY_GROUPS, FBAD_TYPE, NUM_GROUPS},
        seed_searching::{Writers, get_cash},
        shuffle::{
            CACHE_END, ShuffleCacheEntry, r171_cache,
            r511_cache::{
                self,
                max_budget::{BADS, CASH, FBADS},
            },
        },
    };

    pub fn unlimited_budget_511(writers: &mut Writers) {
        writers.cash.push4_le(CASH, 4);
        writers.bads.push4_le(BADS.into(), 1);
        writers.fbads.push4_le(FBADS.into(), 1);
    }
    pub fn cache_511(entry: &ShuffleCacheEntry, writers: &mut Writers, mut budget: f64) {
        use r511_cache::OFFSET;
        let mut cash: u32 = 0;
        let mut bads: u32 = 0;
        let mut fbads: u32 = 0;
        for i in entry.r511_cache.groups {
            if (i == CACHE_END) {
                break;
            }
            let index = u16::from(i) + OFFSET;
            let group = BOUNDLESS_FREEPLAY_GROUPS[usize::from(index)];
            if (f64::from(group.score) <= budget) {
                budget -= f64::from(group.score);
                cash += get_cash(group.type_) * u32::from(group.count);
                if (group.type_ == BAD_TYPE) {
                    bads += u32::from(group.count);
                } else if (group.type_ == FBAD_TYPE) {
                    fbads += u32::from(group.count);
                }
            }
        }
        writers.cash.push4_le(cash, 4);
        writers.bads.push4_le(bads, 1);
        writers.fbads.push4_le(fbads, 1);
    }
    pub fn cache_171(entry: &ShuffleCacheEntry, writers: &mut Writers, mut budget: f64) {
        use r171_cache::OFFSET;
        let mut cash: u32 = 0;
        let mut bads: u32 = 0;
        let mut fbads: u32 = 0;
        for i in entry.r171_cache.groups {
            if (i == CACHE_END) {
                break;
            }
            let index = u16::from(i) + OFFSET;
            let group = BOUNDLESS_FREEPLAY_GROUPS[usize::from(index)];
            if (f64::from(group.score) <= budget) {
                budget -= f64::from(group.score);
                cash += get_cash(group.type_) * u32::from(group.count);
                if (group.type_ == BAD_TYPE) {
                    bads += u32::from(group.count);
                } else if (group.type_ == FBAD_TYPE) {
                    fbads += u32::from(group.count);
                }
            }
        }
        writers.cash.push4_le(cash, 4);
        writers.bads.push4_le(bads, 1);
        writers.fbads.push4_le(fbads, 1);
    }
    pub fn search(
        entry: &mut ShuffleCacheEntry,
        writers: &mut Writers,
        group_validity: &[bool],
        mut budget: f64,
        round: u16,
    ) {
        let caching_r511 = (511..=r511_cache::BOUND).contains(&round);
        let caching_r171 = (171..=r171_cache::BOUND).contains(&round);
        let mut round_cache_index = 0;
        let offset = usize::from(round) * NUM_GROUPS;
        let mut cash: u32 = 0;
        let mut bads: u32 = 0;
        let mut fbads: u32 = 0;
        //its like 1k it/s faster than bounds-checking
        let gv_ptr = unsafe {group_validity.as_ptr().add(offset)};
        for index in entry.groups {
            if (!unsafe {*gv_ptr.add(usize::from(index))}) {
                continue;
            }
            #[allow(clippy::cast_possible_truncation)]
            if (caching_r511) {
                entry.r511_cache.groups[round_cache_index] = (index - r511_cache::OFFSET) as u8;
                round_cache_index += 1;
            } else if (caching_r171) {
                entry.r171_cache.groups[round_cache_index] = (index - r171_cache::OFFSET) as u8;
                round_cache_index += 1;
            }
            let group = BOUNDLESS_FREEPLAY_GROUPS[usize::from(index)];
            if (f64::from(group.score) <= budget) {
                budget -= f64::from(group.score);
                cash += get_cash(group.type_) * u32::from(group.count);
                if (group.type_ == BAD_TYPE) {
                    bads += u32::from(group.count);
                } else if (group.type_ == FBAD_TYPE) {
                    fbads += u32::from(group.count);
                }
            }
        }
        if (caching_r511) {
            entry.r511_cache.set = true;
        }
        if (caching_r171) {
            entry.r171_cache.set = true;
        }
        writers.cash.push4_le(cash, 4);
        writers.bads.push4_le(bads, 1);
        writers.fbads.push4_le(fbads, 1);
    }
}

fn search_single_seed(
    writers: &mut Writers,
    cache: &mut ShuffleCache,
    group_validity: &[bool],
    seed: u32,
) {
    use r511_cache::max_budget;
    for round in ROUND_START..ROUND_END {
        let entry = cache.request(seed + u32::from(round));
        let budget = (f64::from(round) * 4000.0 - 225_000.0) * entry.budget_mult;
        if (511..=r511_cache::BOUND).contains(&round) && (budget >= max_budget::BUDGET) {
            search_single_round::unlimited_budget_511(writers);
        } else if (511..=r511_cache::BOUND).contains(&round) && (entry.r511_cache.set) {
            search_single_round::cache_511(entry, writers, budget);
        } else if (171..=r171_cache::BOUND).contains(&round) && (entry.r171_cache.set) {
            search_single_round::cache_171(entry, writers, budget);
        } else {
            search_single_round::search(entry, writers, group_validity, budget, round);
        }
    }
}

///
/// # Errors
/// Returns Err if writing the results to file fails
/// 
pub fn search_seeds(
    group_validity: &[bool],
    progress: &AtomicUsize,
    seed_start: u32,
    fragment_size: u32,
    num_fragments: u32,
) -> io::Result<()> {
    let buffer_size = usize::from(ROUND_END - ROUND_START) * fragment_size as usize;
    let mut cache = ShuffleCache::new(ROUND_END.into());
    let seed_end = seed_start + fragment_size * num_fragments;
    let mut writers = Writers {
        cash: Writer::new(
            Some(&format!(
                "database-results/cash_{seed_start}-{seed_end}.bin"
            )),
            Some(4 * buffer_size),
        )?,
        bads: Writer::new(
            Some(&format!(
                "database-results/bads_{seed_start}-{seed_end}.bin"
            )),
            Some(buffer_size),
        )?,
        fbads: Writer::new(
            Some(&format!(
                "database-results/fbads_{seed_start}-{seed_end}.bin"
            )),
            Some(buffer_size),
        )?,
    };
    let mut compressor = Compressor::new(12)?;
    progress.store(0, Ordering::Relaxed);
    for i in 0..num_fragments {
        for j in 0..fragment_size {
            let seed = seed_start + i * fragment_size + j;
            search_single_seed(&mut writers, &mut cache, group_validity, seed);
        }
        writers.cash.write_buffer(&mut compressor)?;
        writers.bads.write_buffer(&mut compressor)?;
        writers.fbads.write_buffer(&mut compressor)?;
        progress.fetch_add(fragment_size as usize, Ordering::Relaxed);
    }
    Ok(())
}
