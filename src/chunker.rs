//! Read-only memory mapping and fixed-size chunk boundaries.
use memmap2::Mmap;
use std::{fs::File, io, ops::Deref, path::Path};

pub enum Data {
    Empty,
    Mapped(Mmap),
}

impl Deref for Data {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        match self {
            Data::Empty => &[],
            Data::Mapped(m) => m,
        }
    }
}

pub fn map(path: &Path) -> io::Result<Data> {
    let file = File::open(path)?;
    if file.metadata()?.len() == 0 {
        return Ok(Data::Empty); // zero-length mappings fail on some systems
    }
    // SAFETY: the mapping is read-only. Another process truncating the file while
    // it is mapped can still crash the program; this is documented in the README.
    Ok(Data::Mapped(unsafe { Mmap::map(&file)? }))
}

/// Byte range of chunk `index` in a file of `len` bytes.
pub fn range(index: usize, chunk: usize, len: usize) -> std::ops::Range<usize> {
    let start = index * chunk;
    start..(start + chunk).min(len)
}
