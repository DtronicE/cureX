//! Whole-file copy with an OS-accelerated path and a buffered fallback,
//! plus in-place patching of changed chunks into a temporary file.
use crate::chunker;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufReader, BufWriter, Seek, SeekFrom, Write},
    path::Path,
};

/// What `std::fs::copy` asks the kernel to do here. The OS may still copy
/// through ordinary buffers, so this is not a zero-copy guarantee.
#[cfg(target_os = "linux")]
pub const ACCEL: &str = "linux: copy_file_range/sendfile when supported";
#[cfg(target_os = "macos")]
pub const ACCEL: &str = "macos: clonefile/fcopyfile when supported";
#[cfg(windows)]
pub const ACCEL: &str = "windows: CopyFileExW";
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub const ACCEL: &str = "generic copy";

/// Copy `from` to the not-yet-existing `to`. Returns true if the buffered
/// fallback was used.
pub fn copy(from: &Path, to: &Path, no_accel: bool) -> io::Result<bool> {
    if !no_accel && fs::copy(from, to).is_ok() {
        return Ok(false);
    }
    if to.exists() {
        set_writable(to)?;
    }
    let mut reader = BufReader::new(File::open(from)?);
    let mut writer = BufWriter::new(File::create(to)?);
    io::copy(&mut reader, &mut writer)?;
    writer.flush()?;
    Ok(true)
}

/// Overwrite the listed chunks of `target` with data from `src`.
pub fn patch(target: &Path, src: &[u8], chunks: &[usize], size: usize) -> io::Result<()> {
    let mut file = OpenOptions::new().write(true).open(target)?;
    for &i in chunks {
        let r = chunker::range(i, size, src.len());
        file.seek(SeekFrom::Start(r.start as u64))?;
        file.write_all(&src[r])?;
    }
    file.set_len(src.len() as u64)
}

#[allow(clippy::permissions_set_readonly_false)]
pub fn set_writable(path: &Path) -> io::Result<()> {
    let mut p = fs::metadata(path)?.permissions();
    if p.readonly() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            p.set_mode(p.mode() | 0o200);
        }
        #[cfg(not(unix))]
        p.set_readonly(false);
        fs::set_permissions(path, p)?;
    }
    Ok(())
}
