use std::{fs::OpenOptions, io::Write};
use rand::{Rng, SeedableRng};

use fpdb_rs::shared::{
    bitbuffer::BitVec,
    bits_array::BitsArray,
    seed_searching::{SeedResults, search_single_seed},
    shuffle::ShuffleCache,
};

fn data(
    cash_buffer: &mut BitVec,
    fbads_buffer: &mut BitVec,
    bads_buffer: &mut BitVec,
    seed_begin: u32,
    version_44: bool,
) {
    let fragment_size = 100;
    let round_start = 141;
    let round_end = 1000;
    let groups = BitsArray::from_groups(round_end.into());
    let mut cache = ShuffleCache::new(round_end.into(), version_44, Some(&&groups));
    for seed in 0..fragment_size {
        let current_seed = seed + seed_begin;
        let results: SeedResults =
            search_single_seed(current_seed, round_start, round_end, &mut cache, &groups);
        results.write_cash(cash_buffer);
        results.write_fbads(fbads_buffer);
        results.write_bads(bads_buffer);
    }
}

fn compress_test(dict: Vec<u8>) {
    let mut cash_buffer = BitVec::new();
    let mut fbads_buffer = BitVec::new();
    let mut bads_buffer = BitVec::new();
    data(
        &mut cash_buffer,
        &mut fbads_buffer,
        &mut bads_buffer,
        1000000,
        false,
    );

    let mut compressor = zstd::bulk::Compressor::with_dictionary(14, &dict).unwrap();
    let compressed_cash_dict = compressor.compress(cash_buffer.get_buffer()).unwrap();
    let compressed_cash = zstd::bulk::compress(cash_buffer.get_buffer(), 14).unwrap();
    let mut decompressor = zstd::bulk::Decompressor::with_dictionary(&dict).unwrap();
    let decompressed_cash_dict = decompressor
        .decompress(&compressed_cash, cash_buffer.get_buffer().len())
        .unwrap();
    let decompressed_cash = zstd::bulk::decompress(&compressed_cash, cash_buffer.get_buffer().len()).unwrap();
    println!(
        "regular size {} compressed size {} cash is correct: {}",
        decompressed_cash.len(),
        compressed_cash.len(),
        decompressed_cash == cash_buffer.get_buffer()
    );
    println!(
        "dict compressed size {} cash is correct: {}",
        compressed_cash_dict.len(),
        decompressed_cash_dict == cash_buffer.get_buffer()
    );
}

fn main() {
    let mut rng  = rand::rngs::StdRng::seed_from_u64(0xDEADBEEF);
    let _samples = (0..500).map(|_| {
        let mut cash_buffer = BitVec::new();
        let mut fbads_buffer = BitVec::new();
        let mut bads_buffer = BitVec::new();
        data(
            &mut cash_buffer,
            &mut fbads_buffer,
            &mut bads_buffer,
            100 * rng.random_range(0..10_000_000),
            false,
        );
        cash_buffer.get_buffer().to_vec()
    });
    let samples: Vec<Vec<u8>> = _samples.collect();
    // let samples = vec![cash_buffer.get_buffer().clone()];

    let dict = zstd::dict::from_samples(&samples, 200000).unwrap();
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open("zstd-dict")
        .unwrap();
    file.write_all(&dict).unwrap();
    compress_test(dict);
}
