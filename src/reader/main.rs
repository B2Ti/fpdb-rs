#![allow(dead_code)]

use std::{
    error::Error,
    fs,
};

use fpdb_rs::shared::{
    compressed_file::Reader,
    seed_searching::{ROUND_END, ROUND_START},
};

// const TOTAL_SEEDS: u32 = 1_000_000_000;
const FRAGMENT_SIZE: usize = 100;
const NUM_FRAGMENTS: usize = 1000;

type TotalBadResults = Vec<Vec<(u8, u8)>>;

fn read_bad_result(chunk_num: usize, db_path: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let file_num = chunk_num / NUM_FRAGMENTS;
    let chunk = chunk_num % NUM_FRAGMENTS;
    let lower_seed = 100_000 * file_num;
    let upper_seed = 100_000 * (file_num + 1);
    let mut reader = Reader::new(
        Some(&format!("{db_path}bads_{lower_seed}-{upper_seed}.bin")),
        None,
    )?;
    for _ in 0..chunk {
        reader.skip_buffer()?;
    }
    reader.load_buffer(&mut None)?;
    assert_eq!(reader.buffer.len(), FRAGMENT_SIZE * usize::from(ROUND_END - ROUND_START));
    Ok(reader.buffer)
}

fn read_fbad_result(chunk_num: usize, db_path: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let file_num = chunk_num / NUM_FRAGMENTS;
    let chunk = chunk_num % NUM_FRAGMENTS;
    let lower_seed = 100_000 * file_num;
    let upper_seed = 100_000 * (file_num + 1);
    let mut reader = Reader::new(
        Some(&format!("{db_path}fbads_{lower_seed}-{upper_seed}.bin")),
        None,
    )?;
    for _ in 0..chunk {
        reader.skip_buffer()?;
    }
    reader.load_buffer(&mut None)?;
    assert_eq!(reader.buffer.len(), FRAGMENT_SIZE * usize::from(ROUND_END - ROUND_START));
    Ok(reader.buffer)
}

fn read_bads(chunk_num: usize, db_path: &str) -> Result<Vec<Vec<u8>>, Box<dyn Error>> {
    let buffer = read_bad_result(chunk_num, db_path)?;
    let mut result = Vec::new();
    let mut inner = Vec::new();
    for n_bads in &buffer {
        inner.push(*n_bads);
        if inner.len() == usize::from(ROUND_END - ROUND_START) {
            result.push(inner);
            inner = Vec::new();
        }
    }

    Ok(result)
}

fn read_fbads(chunk_num: usize, db_path: &str) -> Result<Vec<Vec<u8>>, Box<dyn Error>> {
    let buffer = read_fbad_result(chunk_num, db_path)?;
    let mut result = Vec::new();
    let mut inner = Vec::new();
    for n_bads in &buffer {
        inner.push(*n_bads);
        if inner.len() == usize::from(ROUND_END - ROUND_START) {
            result.push(inner);
            inner = Vec::new();
        }
    }

    Ok(result)
}

fn read_combined_bads(chunk_num: usize, db_path: &str) -> Result<TotalBadResults, Box<dyn Error>> {
    let fbad_buffer = read_fbad_result(chunk_num, db_path)?;
    let bad_buffer = read_bad_result(chunk_num, db_path)?;
    let mut result = Vec::new();
    let mut inner = Vec::new();
    for n_bads in bad_buffer.iter().zip(fbad_buffer.iter()) {
        inner.push((*n_bads.0, *n_bads.1));
        if inner.len() == usize::from(ROUND_END - ROUND_START) {
            result.push(inner);
            inner = Vec::new();
        }
    }

    Ok(result)
}

fn main() {
    let db_path = if fs::exists("database-results/").unwrap() {
        "database-results/"
    } else if fs::exists("target/database-results/").unwrap() {
        "target/database-results/"
    } else if fs::exists("database/").unwrap() {
        "database/"
    } else if fs::exists("target/database/").unwrap() {
        "target/database/"
    } else {
        panic!("cannot find database path");
    };
    // let bads = read_bads(0, db_path).unwrap();
    // let fbads = read_fbads(0, db_path).unwrap();
    let bad_results = read_combined_bads(0, db_path).unwrap();
    for (seed, bads) in bad_results.iter().enumerate() {
        let r = bads
            .iter()
            .enumerate()
            .rev()
            .find(|(r, bads)| (*(*bads) == (0, 0)) && (*r + usize::from(ROUND_START) != 263));
        if let Some((r, _)) = r {
            println!("round {} is the last that has no bads for seed {seed}", r + usize::from(ROUND_START));
        } else {
            println!("seed {seed} has no badless rounds?");
        }
    }
}
