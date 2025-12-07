#![allow(dead_code)]
use std::fs;
use std::fs::OpenOptions;
use std::io;
use std::io::Read;
use std::io::Write;
use std::mem;

use zstd::bulk::decompress_to_buffer;

pub struct CompressedFile {
    file: fs::File,
}

#[derive(PartialEq)]
pub enum FileMode {
    Read,
    Write,
}

impl CompressedFile {
    pub fn new(file_name: &str, mode: FileMode) -> Self {
        let file: fs::File = if mode == FileMode::Read {
            OpenOptions::new().read(true).open(file_name)
        } else {
            OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(file_name)
        }
        .unwrap();
        CompressedFile { file: file }
    }
    pub fn write_buffer(&mut self, buffer: &[u8], level: i32) -> io::Result<()> {
        let mut encoded_data: Vec<u8> = zstd::bulk::compress(&buffer, level)?;
        #[cfg(debug_assertions)]
        {
            let data_size = buffer.len();
            let encoded_size = encoded_data.len();
            dbg!(format!(
                "\ndatasize: {data_size}, encodedsize: {encoded_size}"
            ));
        }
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
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Failed to convert bytes to usize",
                )
            })?)
        };
        let decoded_size = {
            let mut buf = vec![0u8; mem::size_of::<usize>()];
            self.file.read_exact(&mut buf)?;
            usize::from_ne_bytes(buf.try_into().map_err(|_| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Failed to convert bytes to usize",
                )
            })?)
        };

        let mut compressed_buffer = vec![0u8; encoded_size];
        let mut result_buffer = vec![0u8; decoded_size];
        self.file.read_exact(&mut compressed_buffer)?;

        decompress_to_buffer(&compressed_buffer, &mut result_buffer)?;

        Ok(result_buffer)
    }
}
