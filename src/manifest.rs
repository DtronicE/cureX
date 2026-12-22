//! Destination state, directory scanning and path safety.
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Component, Path, PathBuf},
};

pub const META: &str = ".curex";

#[derive(Serialize, Deserialize)]
pub struct Manifest {
    pub version: u32,
    pub chunk_size: usize,
    /// Files cureX has written, keyed by '/'-separated relative path.
    pub files: BTreeMap<String, Entry>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Entry {
    pub size: u64,
    pub chunks: Vec<String>,
}

fn file(dest: &Path) -> PathBuf {
    dest.join(META).join("manifest.json")
}

impl Manifest {
    pub fn init(dest: &Path, chunk_size: usize) -> io::Result<()> {
        if file(dest).exists() {
            return Err(io::Error::other("destination is already initialized"));
        }
        fs::create_dir_all(dest.join(META))?;
        Manifest {
            version: 1,
            chunk_size,
            files: BTreeMap::new(),
        }
        .save(dest)
    }

    pub fn load(dest: &Path) -> io::Result<Manifest> {
        let bytes = fs::read(file(dest)).map_err(|e| {
            io::Error::other(format!(
                "not a cureX destination (run `curex init` first): {e}"
            ))
        })?;
        let m: Manifest = serde_json::from_slice(&bytes)?;
        if m.version != 1 || m.chunk_size == 0 {
            return Err(io::Error::other("unsupported or damaged manifest"));
        }
        Ok(m)
    }

    pub fn save(&self, dest: &Path) -> io::Result<()> {
        let tmp = dest.join(META).join("manifest.tmp");
        let f = fs::File::create(&tmp)?;
        serde_json::to_writer(&f, self)?;
        f.sync_all()?;
        fs::rename(tmp, file(dest))
    }
}

pub struct Scan {
    pub files: BTreeMap<String, PathBuf>,
    /// Symlinks and special files, which are never followed or copied.
    pub skipped: BTreeSet<String>,
}

pub fn scan(root: &Path) -> io::Result<Scan> {
    let mut out = Scan {
        files: BTreeMap::new(),
        skipped: BTreeSet::new(),
    };
    let mut stack = vec![(root.to_path_buf(), String::new())];
    while let Some((dir, prefix)) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|n| io::Error::other(format!("file name is not valid Unicode: {n:?}")))?;
            if prefix.is_empty() && name.eq_ignore_ascii_case(META) {
                continue;
            }
            let rel = format!("{prefix}{name}");
            let kind = entry.file_type()?;
            if kind.is_dir() {
                stack.push((entry.path(), format!("{rel}/")));
            } else if kind.is_file() {
                out.files.insert(rel, entry.path());
            } else {
                out.skipped.insert(rel);
            }
        }
    }
    Ok(out)
}

/// Join a relative path to `root`, refusing traversal and symlinked parents.
/// With `create`, missing parent directories are made.
pub fn safe_join(root: &Path, rel: &str, create: bool) -> io::Result<PathBuf> {
    let path = Path::new(rel);
    if !path.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(io::Error::other("unsafe path"));
    }
    let mut cur = root.to_path_buf();
    let mut parts = path.components().peekable();
    while let Some(part) = parts.next() {
        cur.push(part);
        if parts.peek().is_none() {
            break;
        }
        match fs::symlink_metadata(&cur) {
            Ok(m) if m.is_dir() => {}
            Ok(_) => return Err(io::Error::other("a parent is a file or symlink")),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                if create {
                    match fs::create_dir(&cur) {
                        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e),
                        _ => {}
                    }
                }
            }
            Err(e) => return Err(e),
        }
    }
    Ok(root.join(path))
}
