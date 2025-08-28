use crate::shared::{bits_array::BitsArray, freeplay_groups::NUM_GROUPS};
use std::pin::Pin;

pub const MAX_COUNT: usize = 76;
pub const R511END: u16 = 0xffff;

fn get_next_seed(rand: &mut u32) -> f32 {
    *rand = ((*rand as u64 * 0x41a7u64) % 0x7FFFFFFFu64) as u32;
    (*rand as f32) / 2147483646.0f32
}

fn _get_next_seed_bounded(rand: &mut u32, lo: i64, hi: i64) -> i64 {
    let inv_range = lo - hi;
    *rand = ((*rand as u64 * 0x41a7u64) % 0x7FFFFFFFu64) as u32;
    let mut shift = (*rand as i64) % inv_range;
    if shift >= 0 {
        shift += inv_range;
    }
    return hi + shift;
}

fn get_next_seed_bounded(rand: &mut u32, lo: i64, hi: i64) -> i64 {
    if lo == hi {
        return hi;
    }
    if lo > hi {
        return _get_next_seed_bounded(rand, hi, lo);
    }
    _get_next_seed_bounded(rand, lo, hi)
}

pub struct ShuffleCacheEntry {
    pub seed: u32,
    pub budget_mult: f32,
    pub array: [u16; NUM_GROUPS],
    pub r511_groups: [u16; MAX_COUNT],
    pub validity_set: bool
}

impl ShuffleCacheEntry {
    pub fn new() -> Self {
        ShuffleCacheEntry {
            seed: 0,
            budget_mult: 0.0,
            array: [0u16; NUM_GROUPS],
            r511_groups: [R511END; MAX_COUNT],
            validity_set: false
        }
    }
    pub fn new_from_seed(seed: u32, v44: bool, groups_array: Option<&BitsArray>) -> Self {
        let mut self_ = ShuffleCacheEntry::new();
        self_.set_seed(seed, v44, groups_array);
        self_
    }
    pub fn set_seed(&mut self, seed: u32, v44: bool, groups_array: Option<&BitsArray>){
        if v44 {
            self._set_seed_v44(seed, groups_array);
        } else {
            self._set_seed(seed, groups_array);
        }
    }
    fn _set_seed(&mut self, seed: u32, groups_array: Option<&BitsArray>) {
        for i in 0..NUM_GROUPS {
            self.array[i] = i.try_into().unwrap();
        }
        self.seed = seed;
        let mut rand = seed;
        self.shuffle(&mut rand);
        self.set_validity(groups_array);
        self.budget_mult = 1.5 - get_next_seed(&mut rand);
    }
    fn _set_seed_v44(&mut self, seed: u32, groups_array: Option<&BitsArray>) {
        for i in 0..NUM_GROUPS {
            self.array[i] = i as u16;
        }
        self.seed = seed;
        let mut rand = seed;
        self.shuffle_v44(&mut rand);
        self.set_validity(groups_array);
        rand = seed;
        self.budget_mult = 1.5 - get_next_seed(&mut rand);
    }
    fn shuffle(&mut self, rand: &mut u32) {
        for i in 0..NUM_GROUPS {
            let index: usize = get_next_seed_bounded(rand, i.try_into().unwrap(), NUM_GROUPS.try_into().unwrap()).try_into().unwrap();
            let tmp = self.array[i];
            self.array[i] = self.array[index];
            self.array[index] = tmp;
        }
    }
    fn shuffle_v44(&mut self, rand: &mut u32) {
        for i in (0..NUM_GROUPS).rev() {
            let value = get_next_seed(rand);
            let index = (value * (NUM_GROUPS as f32 - 1.0)).round() as usize;
            let tmp = self.array[i];
            self.array[i] = self.array[index];
            self.array[index] = tmp;
        }
    }
    fn set_validity(&mut self, _groups_array: Option<&BitsArray>) {
        if _groups_array.is_none() {
            return;
        }
        let groups_array = _groups_array.expect("UNREACHABLE");
        let mut groups = 0;
        let offset = 512 * NUM_GROUPS;
        for i in 0..MAX_COUNT {
            self.r511_groups[i] = R511END;
        }
        for i in 0..NUM_GROUPS {
            if 0 == groups_array.bit_get(offset + self.array[i] as usize){
                continue;
            }
            if groups >= MAX_COUNT {
                panic!("groups are out of bounds");
            }
            self.r511_groups[groups] = self.array[i];
            groups += 1;
        }
        self.validity_set = true;
    }
}

pub struct ShuffleCache {
    // cache: Vec<ShuffleCacheEntry>,
    cache: Pin<Box<[ShuffleCacheEntry]>>,
    v44: bool
}

impl ShuffleCache {
    pub fn new(cache_size: usize, v44: bool, groups_array: Option<&BitsArray>) -> Self {
        let cache_vec: Vec<ShuffleCacheEntry> = (0..cache_size)
            .map(|i| ShuffleCacheEntry::new_from_seed(i.try_into().unwrap(), v44, groups_array))
            .collect();
        ShuffleCache {
            cache: Box::into_pin(cache_vec.into_boxed_slice()),
            v44
        }
    }
    pub fn request(&mut self, seed: u32, groups_array: Option<&BitsArray>) -> &ShuffleCacheEntry {
        let index = (seed as usize) % self.cache.len();
        if self.cache[index].seed != seed {
            self.cache[index].set_seed(seed, self.v44, groups_array);
        }
        &self.cache[index]
    }
}
