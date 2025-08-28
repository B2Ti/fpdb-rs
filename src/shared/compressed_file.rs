#![allow(dead_code)]
use std::io;
use std::io::Write;
use std::io::Read;
use std::mem;
use std::fs;
use std::fs::OpenOptions;

use zstd::bulk::decompress_to_buffer;

// use crate::shared::bitbuffer::BitVec;

// pub struct BitVec {
//     buffer: Vec<u8>,
//     index: usize
// }

// impl BitVec {
//     pub fn new() -> Self {
//         BitVec {
//             buffer: Vec::new(),
//             index: 0
//         }
//     }
//     pub fn reserve(&mut self, additional: usize) {
//         self.buffer.reserve(additional);
//         self.buffer.resize(self.buffer.len(), 0);
//     }
//     pub fn with_capacity(capacity: usize) -> Self {
//         BitVec {
//             buffer: Vec::with_capacity(capacity),
//             index: 0
//         }
//     }
//     pub fn push_56(&mut self, mut value: u64, size: usize) {
//         if size + self.index > self.buffer.len() {
//             self.reserve(self.buffer.len());
//         }
//         assert!(size <= 56, "nbits must not be more than 56");

//         let mask: u64 = (1u64 << size) - 1;
//         value &= mask;

//         let nbytes: usize = (size + (self.index % 8) + 7) / 8;
//         let index: usize = self.index / 8;

//         value <<= self.index % 8;
//         self.buffer[index] += value as u8;

//         for i in 1..nbytes {
//             value >>= 8;
//             self.buffer[index + i] += value as u8;
//         }

//         self.index += size;
//     }
//     pub fn push(&mut self, value: &[u8], size: usize) {
//         if size + self.index > self.buffer.len() {
//             self.reserve(self.buffer.len());
//         }
//         let mut remaining_bits = size;
//         let mut index = self.index / 8;
//         let up = self.index % 8;
//         let down = 8 - up;

//         let mut current_data: u16 = 0;
//         let mut i = 0;
//         while remaining_bits >= 8 {
//             current_data = u16::from(value[i]);
//             i += 1;
//             current_data <<= up;

//             //least significant 8 bits
//             self.buffer[index] += current_data as u8;
//             index += 1;
//             //most significant 8 bits
//             self.buffer[index] += (current_data >> 8) as u8;
//             remaining_bits -= 8;
//         }

//         let mask = (1 << remaining_bits) - 1;


//         // let mut mask = 0xff;
//         // if remaining_bits < 8 {
//         //     mask = (1 << remaining_bits) - 1;
//         // }
        
//         // let mut current_data = value[0] & mask;

//         self.index += size;
//     }
// }

pub struct CompressedFile {
    file: fs::File
}

#[derive(PartialEq)]
pub enum FileMode {
    Read,
    Write
}

impl CompressedFile {
    pub fn new(file_name: &str, mode: FileMode) -> Self {
        let file: fs::File = if mode == FileMode::Read {
            OpenOptions::new()
                .read(true)
                .open(file_name)
        } else {
            OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(file_name)
        }.unwrap();
        CompressedFile { file: file }
    }
    pub fn write_buffer(&mut self, buffer: &[u8], level: i32) -> io::Result<()> {
        // let data_size = data.len();
        let mut encoded_data: Vec<u8> = zstd::bulk::compress(&buffer, level)?;
        // let encoded_size = encoded_data.len();
        // println!("\ndatasize: {data_size}, encodedsize: {encoded_size}");
        self.file.write_all(&encoded_data.len().to_ne_bytes())?;
        self.file.write_all(&buffer.len().to_ne_bytes())?;
        self.file.write_all(&mut encoded_data)?;
        Ok(())
    }
    pub fn read_buffer(&mut self) -> io::Result<Vec<u8>> {
        let encoded_size = {
            let mut buf = vec![0u8; mem::size_of::<usize>()];
            self.file.read_exact(&mut buf)?;
            usize::from_ne_bytes(buf.try_into().map_err(|_| {
                io::Error::new(io::ErrorKind::InvalidData, "Failed to convert bytes to usize")
            })?)
        };
        let decoded_size = {
            let mut buf = vec![0u8; mem::size_of::<usize>()];
            self.file.read_exact(&mut buf)?;
            usize::from_ne_bytes(buf.try_into().map_err(|_| {
                io::Error::new(io::ErrorKind::InvalidData, "Failed to convert bytes to usize")
            })?)
        };
        
        let mut compressed_buffer = vec![0u8; encoded_size];
        let mut result_buffer = vec![0u8; decoded_size];
        self.file.read_exact(&mut compressed_buffer)?;

        decompress_to_buffer(&compressed_buffer, &mut result_buffer)?;
        
        Ok(result_buffer)
    }
    // pub fn flush(&mut self, compression_level: i32) -> io::Result<()> {
    //     let n_bytes = (7 + self.index) / 8;
    //     let mut encoded_data: Vec<u8> = zstd::bulk::compress(&self.buffer[..n_bytes], compression_level)?;
    //     self.file.write_all(&encoded_data.len().to_ne_bytes())?;
    //     self.file.write_all(&mut encoded_data)?;
    //     self.buffer.fill(0);
    //     self.index = 0;
    //     Ok(())
    // }
    // pub fn skip_buffer(&mut self) -> io::Result<()> {
    //     let mut buf = vec![0u8; mem::size_of::<usize>()];
    //     self.file.read_exact(&mut buf)?;

    //     let size = usize::from_ne_bytes(buf.try_into().map_err(|_| {
    //         io::Error::new(io::ErrorKind::InvalidData, "Failed to convert bytes to usize")
    //     })?);

    //     self.file.seek(io::SeekFrom::Current(size.try_into().map_err(|_| {
    //         io::Error::new(io::ErrorKind::InvalidData, "Failed to convert usize to seek offset")
    //     })?))?;

    //     Ok(())
    // }
    // pub fn load_buffer(&mut self) -> io::Result<()> {
    //     let size = {
    //         let mut buf = vec![0u8; mem::size_of::<usize>()];
    //         self.file.read_exact(&mut buf)?;
    //         usize::from_ne_bytes(buf.try_into().map_err(|_| {
    //             io::Error::new(io::ErrorKind::InvalidData, "Failed to convert bytes to usize")
    //         })?)
    //     };
        
    //     let mut compressed_buffer = vec![0u8; size];
    //     self.file.read_exact(&mut compressed_buffer)?;

    //     decompress_to_buffer(&compressed_buffer, &mut self.buffer)?;
        
    //     Ok(())
    // }
    // pub fn write56(&mut self, mut data: u64, nbits: usize) {
    //     if nbits > 56 {
    //         panic!("nbits must not be more than 56")
    //     }
    //     let mask = (1u64 << nbits) - 1;
    //     data &= mask;

    //     let nbytes = (nbits + (self.index % 8) + 7) / 8;
    //     let index = self.index / 8;

    //     data <<= self.index % 8;
    //     self.buffer[index] += data as u8;

    //     for i in 1..nbytes {
    //         data >>= 8;
    //         self.buffer[index + i] += data as u8;
    //     }

    //     self.index += nbits;
    // }
    // pub fn read56(&mut self, nbits: usize) -> u64 {
    //     if nbits > 56 {
    //         panic!("nbits must not be more than 56")
    //     }
    //     let mut data = 0;
        
    //     let nbytes = (nbits + (self.index % 8) + 7) / 8;
    //     let offset = self.index / 8;

    //     for i in 0..=nbytes {
    //         let byte = self.buffer[offset + i];
    //         if (data != 0) && (byte != 0) && (i == 1){
    //             std::hint::black_box(());
    //         }
    //         data += (byte as u64) << (i * 8);
    //     }

        
    //     let shift = self.index % 8;
    //     let mask = (1u64 << nbits) - 1;
        
    //     self.index += nbits;

    //     (data >> shift) & mask 
    // }
}
