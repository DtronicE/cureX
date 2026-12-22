//! Parallel BLAKE3 hashing of fixed-size chunks.
use crate::chunker;
use rayon::prelude::*;
use std::{io, path::Path};

#[derive(PartialEq, Eq)]
pub struct FileHashes {
    pub size: u64,
    pub chunks: Vec<String>,
}

pub fn hash_bytes(data: &[u8], chunk: usize) -> FileHashes {
    FileHashes {
        size: data.len() as u64,
        chunks: data
            .par_chunks(chunk)
            .map(|c| blake3::hash(c).to_hex().to_string())
            .collect(),
    }
}

pub fn hash_file(path: &Path, chunk: usize) -> io::Result<FileHashes> {
    Ok(hash_bytes(&chunker::map(path)?, chunk))
}

/// Indices of source chunks that differ from, or are absent in, the destination.
pub fn changed(src: &FileHashes, dest: &FileHashes) -> Vec<usize> {
    (0..src.chunks.len())
        .filter(|&i| dest.chunks.get(i) != Some(&src.chunks[i]))
        .collect()
}
