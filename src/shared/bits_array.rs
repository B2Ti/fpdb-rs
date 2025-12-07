use crate::shared::freeplay_groups::{FREEPLAY_GROUPS, NUM_BOUNDS, NUM_GROUPS};

pub struct BitsArray {
    bits: Vec<u8>,
}

impl BitsArray {
    pub fn new(num_bits: usize) -> Self {
        let num_bytes = (7 + num_bits) / 8;
        BitsArray {
            bits: vec![0; num_bytes],
        }
    }
    pub fn from_groups(max_round: usize) -> Self {
        let num_bits = max_round * NUM_GROUPS;
        let i_max_round: i32 = max_round.try_into().unwrap();
        let mut array = BitsArray::new(num_bits);
        for group_index in 0..NUM_GROUPS {
            let group = FREEPLAY_GROUPS[group_index];
            for round in 0..i_max_round {
                let in_bounds = (0..NUM_BOUNDS).any(|bound_index| {
                    let lbound = group.bounds[bound_index * 2];
                    let ubound = group.bounds[bound_index * 2 + 1];
                    (lbound <= round) && (round <= ubound)
                });
                let u_round: usize = round.try_into().unwrap();
                array.bit_set(u_round * NUM_GROUPS + group_index, in_bounds);
            }
        }
        array
    }
    pub fn bit_set(&mut self, index: usize, value: bool) {
        if value {
            self.bits[index / 8] |= 1u8 << (index % 8);
        } else {
            self.bits[index / 8] &= !(1u8 << (index % 8));
        }
    }
    pub fn bit_get(&self, index: usize) -> u8 {
        (self.bits[index / 8] >> (index % 8)) & 1
    }
}
