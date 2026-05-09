#![allow(unused_parens)]
#![allow(clippy::redundant_field_names)]

use crate::shared::freeplay_groups::{NUM_GROUPS, NUM_GROUPS_U16};

pub const CACHE_END: u8 = 0xff;

pub mod r171_cache {
    pub const OFFSET: u16 = 313;
    pub const BOUND: u16 = 190;
    pub const COUNT: usize = 30;
    pub struct Cache {
        pub groups: [u8; COUNT],
        pub set: bool,
    }
}

pub mod r511_cache {
    pub const OFFSET: u16 = 313;
    pub const BOUND: u16 = 1000;
    pub const COUNT: usize = 76;
    pub struct Cache {
        pub groups: [u8; COUNT],
        pub set: bool,
    }
    pub mod max_budget {
        pub const BUDGET: f64 = 3_158_397.0;
        pub const BADS: u8 = 41;
        pub const FBADS: u8 = 38;
        pub const CASH: u32 = 1_688_731;
    }
    pub mod max_budget64 {
        pub const BUDGET: u64 = 31_583_970_000;
        pub const BADS: u8 = 41;
        pub const FBADS: u8 = 38;
        pub const CASH: u32 = 1_688_731;
    }
}

pub struct ShuffleCacheEntry {
    pub r171_cache: r171_cache::Cache,
    pub r511_cache: r511_cache::Cache,
    pub budget_mult: f64,
    pub seed: u32,
    pub groups: [u16; NUM_GROUPS],
}

#[allow(clippy::cast_precision_loss)]
pub fn get_next_seed(rand: &mut u32) -> f32 {
    *rand = ((u64::from(*rand) * 0x41a7u64) % 0x7FFF_FFFFu64) as u32;
    (*rand as f32) / 2_147_483_646f32
}

fn get_next_seed_bounded_internal(rand: &mut u32, lo: i64, hi: i64) -> i64 {
    let inv_range = lo - hi;
    *rand = ((u64::from(*rand) * 0x41a7u64) % 0x7FFF_FFFFu64) as u32;
    let mut shift = i64::from(*rand) % inv_range;
    if shift >= 0 {
        shift += inv_range;
    }
    hi + shift
}

pub fn get_next_seed_bounded(rand: &mut u32, lo: i64, hi: i64) -> i64 {
    if lo == hi {
        return hi;
    }
    if lo > hi {
        get_next_seed_bounded_internal(rand, hi, lo)
    } else {
        get_next_seed_bounded_internal(rand, lo, hi)
    }
}

///
/// # Panics
/// Panics if `array.len()` cannot fit in a i64
///
pub fn shuffle_in_place(rand: &mut u32, array: &mut [u16]) {
    let size: i64 = array.len().try_into().expect("array size too large");
    for i in 0..size {
        let index = get_next_seed_bounded(rand, i, size);
        array.swap(
            i.try_into().expect("i < array.len()"),
            index.try_into().expect("index < array.len()"),
        );
    }
}

impl ShuffleCacheEntry {
    #[must_use]
    pub fn new(seed: u32) -> Self {
        let mut this = ShuffleCacheEntry {
            r171_cache: r171_cache::Cache {
                groups: [CACHE_END; r171_cache::COUNT],
                set: false,
            },
            r511_cache: r511_cache::Cache {
                groups: [CACHE_END; r511_cache::COUNT],
                set: false,
            },
            budget_mult: 0.0,
            seed: seed,
            groups: [0; NUM_GROUPS],
        };

        this.set_seed(seed);

        this
    }
    pub fn set_seed(&mut self, mut seed: u32) {
        self.seed = seed;
        for i in 0..NUM_GROUPS_U16 {
            self.groups[usize::from(i)] = i;
        }
        shuffle_in_place(&mut seed, &mut self.groups);
        self.budget_mult = (1.5f64 - f64::from(get_next_seed(&mut seed)));
        self.r171_cache.groups = [CACHE_END; r171_cache::COUNT];
        self.r511_cache.groups = [CACHE_END; r511_cache::COUNT];
        self.r171_cache.set = false;
        self.r511_cache.set = false;
    }
    pub fn get_budget(&self, round: u16) -> f64 {
        (f64::from(round) * 4000.0 - 225_000.0) * self.budget_mult
    }
}

pub struct ShuffleCache {
    cache: Box<[ShuffleCacheEntry]>,
}

impl ShuffleCache {
    #[must_use]
    ///
    /// # Panics
    /// If size cannot fit into a usize
    ///
    pub fn new(size: u32) -> Self {
        let mut cache: Vec<ShuffleCacheEntry> =
            Vec::with_capacity(size.try_into().expect("u32 cannot fit in usize"));
        for i in 0..size {
            cache.push(ShuffleCacheEntry::new(i));
        }
        ShuffleCache {
            cache: cache.into_boxed_slice(),
        }
    }
    /// 
    /// # Panics
    /// Panics if u32 cannot fit in a usize
    /// 
    pub fn request(&mut self, seed: u32) -> &mut ShuffleCacheEntry {
        let seed_usize = usize::try_from(seed).expect("seed fits in usize");
        let index: usize = (seed_usize % self.cache.len());
        if (self.cache[index].seed != seed) {
            self.cache[index].set_seed(seed);
        }
        &mut self.cache[index]
    }
}
