#![allow(unused_parens)]
#![allow(clippy::redundant_field_names)]

use std::{
    error::Error,
    fs::File,
    io::{self, ErrorKind, Read, Seek, Write},
    mem,
};

use zstd::{
    bulk::{Compressor, Decompressor, decompress_to_buffer},
    zstd_safe,
};
use zstd_safe::compress_bound;

pub struct Reader {
    temp_buffer: Vec<u8>,
    file: Option<File>,
    pub buffer: Vec<u8>,
}

impl Reader {
    ///
    /// # Errors
    /// Returns Err if opening the file fails
    ///
    pub fn new(file_name: Option<&str>, buffer_size: Option<usize>) -> io::Result<Self> {
        let (buffer_size, temp_buffer_size) = if let Some(buffer_size) = buffer_size {
            let temp_buffer_size = compress_bound(buffer_size);
            (buffer_size, temp_buffer_size)
        } else {
            (0, 0)
        };
        let file = if let Some(file_name) = file_name {
            Some(File::open(file_name)?)
        } else {
            None
        };
        Ok(Reader {
            temp_buffer: Vec::with_capacity(temp_buffer_size),
            file: file,
            buffer: Vec::with_capacity(buffer_size),
        })
    }
    ///
    /// # Errors
    /// Returns Err if opening the file fails
    ///
    pub fn open_file(&mut self, file_name: &str) -> io::Result<()> {
        self.file = Some(File::open(file_name)?);
        Ok(())
    }
    ///
    /// # Errors
    /// Returns Err if reading from the file fails, or if decompression fails
    ///
    pub fn load_buffer(
        &mut self,
        context: &mut Option<Decompressor>,
    ) -> Result<(), Box<dyn Error>> {
        let file = self
            .file
            .as_mut()
            .ok_or_else(|| io::Error::new(ErrorKind::NotFound, "File is not open"))?;
        let mut buf = [0; mem::size_of::<usize>()];
        file.read_exact(&mut buf)?;
        let size = usize::from_ne_bytes(buf);
        self.temp_buffer.resize(size, 0);
        file.read_exact(&mut self.temp_buffer)?;
        let size = zstd_safe::get_frame_content_size(&self.temp_buffer)
            .map_err(|e| match e {
                zstd_safe::ContentSizeError => io::Error::new(
                    ErrorKind::InvalidData,
                    "Could not find decompressed data size",
                ),
            })?
            .ok_or_else(|| {
                io::Error::new(
                    ErrorKind::InvalidData,
                    "Could not find compressed data size",
                )
            })?;
        self.buffer.resize(size.try_into()?, 0);
        if let Some(context) = context {
            context.decompress_to_buffer(&self.temp_buffer, &mut self.buffer)?;
        } else {
            decompress_to_buffer(&self.temp_buffer, &mut self.buffer)?;
        }
        Ok(())
    }

    ///
    /// # Errors
    /// Returns Err if reading from the file fails
    ///
    pub fn skip_buffer(&mut self) -> Result<(), Box<dyn Error>> {
        let file = self
            .file
            .as_mut()
            .ok_or_else(|| io::Error::new(ErrorKind::NotFound, "File is not open"))?;
        let mut buf = [0; mem::size_of::<usize>()];
        file.read_exact(&mut buf)?;
        let size = usize::from_ne_bytes(buf);
        file.seek_relative(size.try_into()?)?;
        Ok(())
    }
}

pub struct Writer {
    temp_buffer: Vec<u8>,
    file: Option<File>,
    pub buffer: Vec<u8>,
}

impl Writer {
    ///
    /// # Errors
    /// Returns Err if opening the file fails
    /// 
    pub fn new(file_name: Option<&str>, buffer_size: Option<usize>) -> io::Result<Self> {
        let (buffer_size, temp_buffer_size) = if let Some(buffer_size) = buffer_size {
            let temp_buffer_size = compress_bound(buffer_size);
            (buffer_size, temp_buffer_size)
        } else {
            (0, 0)
        };
        let file = if let Some(file_name) = file_name {
            Some(File::create(file_name)?)
        } else {
            None
        };
        Ok(Writer {
            temp_buffer: Vec::with_capacity(temp_buffer_size),
            file: file,
            buffer: Vec::with_capacity(buffer_size),
        })
    }
    ///
    /// # Errors
    /// Returns Err if opening the file fails
    ///
    pub fn open_file(&mut self, file_name: &str) -> io::Result<()> {
        self.file = Some(File::create(file_name)?);
        Ok(())
    }
    ///
    /// # Panics
    /// Panics if nbytes is greater than 4
    ///
    pub fn push4_le(&mut self, mut value: u32, mut nbytes: u8) {
        assert!(nbytes <= 4, "nbytes must be less than or equal to 4");
        while (nbytes != 0) {
            nbytes -= 1;
            self.buffer.push((value & 0xff) as u8);
            value >>= 8;
        }
    }
    ///
    /// # Panics
    /// Panics if nbytes is greater than 4
    ///
    pub fn push4_be(&mut self, value: u32, mut nbytes: u8) {
        assert!(nbytes <= 4, "nbytes must be less than or equal to 4");
        while (nbytes != 0) {
            nbytes -= 1;
            self.buffer.push(((value >> (8 * nbytes)) & 0xff) as u8);
        }
    }
    ///
    /// # Errors
    /// Return Err if reading from the file fails
    ///
    pub fn write_buffer(&mut self, compressor: &mut Compressor) -> io::Result<()> {
        let file = self
            .file
            .as_mut()
            .ok_or_else(|| io::Error::new(ErrorKind::NotFound, "File is not open"))?;
        let current_bytes = self.buffer.len();
        let bytes_out = compress_bound(current_bytes);
        self.temp_buffer.resize(bytes_out, 0);
        let compressed_size = compressor.compress_to_buffer(&self.buffer, &mut self.temp_buffer)?;
        file.write_all(&compressed_size.to_ne_bytes())?;
        file.write_all(&self.temp_buffer[0..compressed_size])?;
        self.buffer.clear();
        Ok(())
    }
}
