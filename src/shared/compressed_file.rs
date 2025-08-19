#![allow(dead_code)]
use std::io;
use std::io::Write;
use std::io::Read;
use std::io::Seek;
use std::mem;
use std::fs;
use std::fs::OpenOptions;

use zstd::bulk::decompress_to_buffer;


pub struct CompressedFile {
    file: fs::File,
    buffer: Vec<u8>,
    index: usize
}

#[derive(PartialEq)]
pub enum FileMode {
    Read,
    Write
}

impl CompressedFile {
    pub fn new_from_seeds(file_name: &str, mode: FileMode, num_rounds: usize, num_seeds: usize) -> Self {
        let size: usize = (7usize + (96usize + 33usize * num_rounds) * num_seeds) / 8usize;
        CompressedFile::new(file_name, mode, size)
    }
    pub fn new(file_name: &str, mode: FileMode, size: usize) -> Self {
        let file: fs::File = if mode == FileMode::Read {
            OpenOptions::new()
                .read(true)
                .open(file_name)
        } else {
            OpenOptions::new()
                .create(true)
                .write(true)
                .open(file_name)
        }.unwrap();
        let buffer: Vec<u8> = vec![0; size];
        CompressedFile { file: file, buffer: buffer, index: 0 }
    }
    pub fn flush(&mut self, compression_level: i32) -> io::Result<()> {
        let n_bytes = (7 + self.index) / 8;
        let mut encoded_data: Vec<u8> = zstd::bulk::compress(&self.buffer[..n_bytes], compression_level)?;
        self.file.write_all(&encoded_data.len().to_ne_bytes())?;
        self.file.write_all(&mut encoded_data)?;
        self.buffer.fill(0);
        self.index = 0;
        Ok(())
    }
    pub fn skip_buffer(&mut self) -> io::Result<()> {
        let mut buf = vec![0u8; mem::size_of::<usize>()];
        self.file.read_exact(&mut buf)?;

        let size = usize::from_ne_bytes(buf.try_into().map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "Failed to convert bytes to usize")
        })?);

        self.file.seek(io::SeekFrom::Current(size.try_into().map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "Failed to convert usize to seek offset")
        })?))?;

        Ok(())
    }
    pub fn load_buffer(&mut self) -> io::Result<()> {
        let size = {
            let mut buf = vec![0u8; mem::size_of::<usize>()];
            self.file.read_exact(&mut buf)?;
            usize::from_ne_bytes(buf.try_into().map_err(|_| {
                io::Error::new(io::ErrorKind::InvalidData, "Failed to convert bytes to usize")
            })?)
        };
        
        let mut compressed_buffer = vec![0u8; size];
        self.file.read_exact(&mut compressed_buffer)?;

        decompress_to_buffer(&compressed_buffer, &mut self.buffer)?;
        
        Ok(())
    }
    pub fn write56(&mut self, mut data: u64, nbits: usize) {
        if nbits > 56 {
            panic!("nbits must not be more than 56")
        }
        let mask = (1u64 << nbits) - 1;
        data &= mask;

        let nbytes = (nbits + (self.index % 8) + 7) / 8;
        let index = self.index / 8;

        data <<= self.index % 8;
        self.buffer[index] += data as u8;

        for i in 1..nbytes {
            data >>= 8;
            self.buffer[index + i] += data as u8;
        }

        self.index += nbits;
    }
    pub fn read56(&mut self, nbits: usize) -> u64 {
        if nbits > 56 {
            panic!("nbits must not be more than 56")
        }
        let mut data = 0;
        
        let nbytes = (nbits + (self.index % 8) + 7) / 8;
        let offset = self.index / 8;

        for i in 0..=nbytes {
            let byte = self.buffer[offset + i];
            if (data != 0) && (byte != 0) && (i == 1){
                std::hint::black_box(());
            }
            data += (byte as u64) << (i * 8);
        }

        
        let shift = self.index % 8;
        let mask = (1u64 << nbits) - 1;
        
        self.index += nbits;

        (data >> shift) & mask 
    }
}
