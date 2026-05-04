#[allow(unused_imports)]
use fpdb_rs::shared::{freeplay_groups::{BAD_TYPE, BOUNDLESS_FREEPLAY_GROUPS, FBAD_TYPE, NUM_GROUPS, make_groups_array}, shuffle::ShuffleCacheEntry};

use crate::u64ify::{BOUNDLESS_FREEPLAY_GROUPS64, ShuffleCacheEntry64};

mod u64ify;

const BLOON_CASH: [u32; 18] = [
    0, 1, 2, 3, 4, 5, 6, 6, 6, 7, 7, 8, 95, 381, 1525, 6101, 381, 13346,
];

const fn get_cash(bloon_type: u16) -> u32 {
    BLOON_CASH[(bloon_type >> 3) as usize]
}

fn search_single_round(
    entry: &ShuffleCacheEntry64,
    group_validity: &[bool],
    mut budget: u64,
    round: u16,
) {
    let offset = usize::from(round) * NUM_GROUPS;
    let mut cash: u32 = 0;
    let mut bads: u32 = 0;
    let mut fbads: u32 = 0;
    //its like 1k it/s faster than bounds-checking
    let gv_ptr = unsafe {group_validity.as_ptr().add(offset)};
    for index in entry.groups {
        if !unsafe {*gv_ptr.add(usize::from(index))} {
            continue;
        }
        let group = BOUNDLESS_FREEPLAY_GROUPS64[usize::from(index)];
        if group.score <= budget {
            budget -= group.score;
            cash += get_cash(group.type_) * u32::from(group.count);
            if group.type_ == BAD_TYPE {
                bads += u32::from(group.count);
            } else if group.type_ == FBAD_TYPE {
                fbads += u32::from(group.count);
            }
        }
    }
    println!("seed {} r{round}: {} bads, {} fbads, {} $50", entry.seed - round as u32, bads, fbads, cash);
}

fn main() {
    let args: Vec<_> = std::env::args().into_iter().collect();
    // let args = ["", "493933842", "470"];
    let seed: u32 = args.get(1).expect("./printer seed round").parse().expect("./printer seed round");
    let round: u16 = args.get(2).expect("./printer seed round").parse().expect("./printer seed round");
    let entry = ShuffleCacheEntry64::new(seed + round as u32);
    let group_validity = make_groups_array(1000);
    let budget = ((f64::from(round) * 4000.0 - 225_000.0) * entry.budget_mult * 10000.0) as u64;
    // let budget = (f64::from(round) * 4000.0 - 225_000.0) * entry.budget_mult;
    search_single_round(&entry, &group_validity, budget, round);
}