use std::convert::TryFrom;
use std::fmt::Debug;
use std::ops::{Add, Sub};

macro_rules! from {
    ($t: ty, $e: expr) => {
        <$t>::try_from($e).unwrap()
    };
}

fn bitsize(x: u32) -> u32 {
    if x == 0 {
        1
    } else {
        let floor_log = x.ilog2();
        if (x & (x - 1)) == 0 {
            //perfect square
            floor_log
        } else {
            floor_log + 1
        }
    }
}

struct DeltaCompression<T> {
    largest_increase: T,
    largest_decrease: T,
}

fn get_deltas<T>(vector: &[T]) -> DeltaCompression<T>
where
    T: Clone + Ord + Sub<Output = T> + TryFrom<u64>,
    <T as TryFrom<u64>>::Error: Debug,
{
    let mut largest_increase = from!(T, 0);
    let mut largest_decrease = from!(T, 0);
    let mut current = vector[0].clone();
    for val in &vector[1..] {
        if (*val) == vector[369] {
            std::hint::black_box(());
        }
        if (*val) >= current {
            let increase = (val.clone()) - current;
            if increase > largest_increase {
                largest_increase = increase;
            }
        } else {
            let decrease = current - (val.clone());
            if decrease > largest_decrease {
                largest_decrease = decrease;
            }
        }
        current = val.clone();
    }
    return DeltaCompression {
        largest_increase,
        largest_decrease,
    };
}

pub struct BitVec {
    buffer: Vec<u8>,
    index: usize,
}

impl BitVec {
    pub fn new() -> Self {
        BitVec {
            buffer: Vec::new(),
            index: 0,
        }
    }
    pub fn with_capacity(capacity: usize) -> Self {
        BitVec {
            buffer: Vec::with_capacity(capacity),
            index: 0,
        }
    }
    pub fn from_vec(buffer: Vec<u8>) -> Self {
        let len  = buffer.len();
        BitVec { buffer: buffer, index: 8 * len }
    }
    pub fn reserve(&mut self, additional: usize) {
        self.buffer.reserve(additional);
        self.buffer.resize(self.buffer.capacity(), 0);
    }
    pub fn push56(&mut self, mut value: u64, bit_size: usize) {
        if self.index + bit_size > (self.buffer.len() * 8) {
            self.reserve(std::cmp::max((bit_size + 7) / 8, self.buffer.len()));
        }
        assert!(bit_size <= 56, "bit_size must be less than 56");

        let mask = (1u64 << bit_size) - 1;
        value &= mask;

        let nbytes = (bit_size + (self.index % 8) + 7) / 8;
        let index = self.index / 8;

        value <<= self.index % 8;

        for i in 0..nbytes {
            self.buffer[index + i] += value as u8;
            value >>= 8;
        }

        self.index += bit_size;
    }
    pub fn read56(&self, index: usize, bit_size: usize) -> u64 {
        assert!(bit_size <= 56, "bit_size must be less than 56");
        let mut value = 0u64;
        let nbytes = (bit_size + (index % 8) + 7) / 8;
        let downshift = index % 8;
        let byte_index = index / 8;
        let mask = (1u64 << bit_size) - 1;
        for i in 0..nbytes {
            let byte = self.buffer[byte_index + i];
            value += u64::from(byte) << (i * 8);
        }
        (value >> downshift) & mask
    }
    pub fn push(&mut self, value: &[u8], bit_size: usize) {
        if self.index + bit_size > (self.buffer.len() * 8) {
            self.reserve(self.buffer.len());
        }
        let offset: usize = self.index % 8;
        let index: usize = self.index / 8;
        let mut i: usize = 0;
        let mut remaining_bits: usize = bit_size;
        let mut current: u16 = 0;
        while remaining_bits + offset >= 8 {
            current += (value[i] as u16) << offset;
            self.buffer[index + i] += current as u8;
            current >>= 8;
            remaining_bits -= 8;
            i += 1;
        }
        if remaining_bits + offset != 0 {
            let mask = (1 << (remaining_bits + offset)) - 1;
            current += (value[i] as u16) << offset;
            self.buffer[index + i] += (current & mask) as u8;
        }
    }
    pub fn read(&mut self, index: usize, bit_size: usize) -> Vec<u8> {
        let mut result = vec![0; (bit_size + 7) / 8];

        let offset = index % 8;
        let byte_index = index / 8;

        let mut current_value: u16 = self.buffer[byte_index] as u16;
        let mut i = 1;
        while bit_size + offset >= 8 {
            current_value += (self.buffer[byte_index + i] as u16) << 8;
            result[i - 1] = current_value as u8;
            current_value >>= 8;
            i += 1;
        }
        if current_value != 0 {
            result[i - 1] = current_value as u8;
        }

        result
    }
    pub fn clear(&mut self) {
        self.buffer.clear();
        self.index = 0;
    }
    // pub fn diff_compress(&mut self, array: &[u8]) {
    //     let DeltaCompression {
    //         largest_increase,
    //         largest_decrease,
    //     } = get_deltas(&array);
    //     let size = usize::from(
    //         u8::try_from(bitsize((largest_increase + largest_decrease).into())).unwrap(),
    //     );
    //     let length = u16::try_from(array.len()).unwrap();
    //     let mut current: i16 = array[0].into();

    //     self.push56(length.into(), 16);
    //     self.push56(size.try_into().unwrap(), 8);
    //     self.push56(largest_decrease.into(), 8);
    //     self.push56(current.try_into().unwrap(), 8);

    //     for val_ in &array[1..] {
    //         let val: i16 = (*val_).into();
    //         let delta = u8::try_from(current - val + i16::from(largest_decrease)).unwrap();

    //         self.push56(delta.into(), size);

    //         current = val;
    //     }
    // }
    pub fn diff_compress<T>(&mut self, array: &[T])
    where
        T: Clone + Ord + Sub<Output = T> + Add<Output = T> + TryFrom<u64> + Into<u32> + Into<u64>,
        <T as TryFrom<u64>>::Error: Debug,
    {
        {
            let v1: u32 = array[369].clone().into();
            let v2: u32 = array[370].clone().into();
            if v1 == 26 && v2 == 37 {
                std::hint::black_box(())
            }
        }
        let DeltaCompression {
            largest_increase,
            largest_decrease,
        } = get_deltas(&array);
        let size = usize::from(
            u8::try_from(bitsize(
                u32::try_from(largest_increase + largest_decrease.clone()).unwrap(),
            ))
            .unwrap(),
        );
        let length = u16::try_from(array.len()).unwrap();
        let mut current = array[0].clone();

        self.push56(length.into(), 16);
        self.push56(size.try_into().unwrap(), 8);
        self.push56(largest_decrease.clone().into(), 8);
        self.push56(current.clone().try_into().unwrap(), 8);

        for val in &array[1..] {
            let offset = val.clone() + largest_decrease.clone();
            if offset < *val {
                let v: u32 = val.clone().into();
                let c: u32 = current.clone().into();
                let l: u32 = largest_decrease.into();
                panic!("{v}, {c}, {l}")
            }
            let delta = offset - current.clone();

            self.push56(delta.into(), size);

            current = val.clone();
        }
    }
    // pub fn read_diff_compress(&self, mut index: usize) -> Vec<u8> {
    //     // let length = usize::try_from(self.read56(index, 16)).unwrap();
    //     let length = from!(usize, self.read56(index, 16));
    //     index += 16;
    //     // let size = usize::try_from(self.read56(index + 16, 8)).unwrap();
    //     let size = from!(usize, self.read56(index, 8));
    //     index += 8;
    //     // let offset = u8::try_from(self.read56(index, 8)).unwrap();
    //     let offset = from!(u8, self.read56(index, 8));
    //     index += 8;
    //     // let mut current = u8::try_from(self.read56(index, 8)).unwrap();
    //     let mut current = from!(u8, self.read56(index, 8));
    //     index += 8;
    //     let mut result = vec![current];
    //     for _ in 0..length {
    //         // let delta = u8::try_from(self.read56(index, size)).unwrap();
    //         let delta = from!(u8, self.read56(index, size));
    //         index += size;
    //         current = current + delta - offset;
    //         result.push(current);
    //     }
    //     result
    // }
    pub fn read_diff_compress<T>(&self, mut index: usize) -> Vec<T>
    where
        T: TryFrom<u64> + Add<Output = T> + Sub<Output = T> + Clone,
        <T as TryFrom<u64>>::Error: Debug,
    {
        let t_size = size_of::<T>();
        let length = from!(usize, self.read56(index, 16));
        index += 16;
        let size = from!(usize, self.read56(index, 8));
        index += 8;
        let offset = from!(T, self.read56(index, t_size));
        index += t_size;
        let mut current = from!(T, self.read56(index, t_size));
        index += t_size;
        let mut result = vec![current.clone()];
        for _ in 0..length {
            let delta = from!(T, self.read56(index, size));
            index += size;
            current = current + delta - offset.clone();
            result.push(current.clone());
        }
        result
    }
    pub fn get_buffer(&self) -> &[u8] {
        let max_index = (self.index + 7) / 8;
        &self.buffer[0..max_index]
    }
}
