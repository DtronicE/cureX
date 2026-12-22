mod chunker;
mod cli;
mod hasher;
mod manifest;
mod transfer;

use clap::Parser;
use cli::{Cli, Command};
use manifest::{safe_join, scan, Entry, Manifest, META};
use rayon::prelude::*;
use serde::Serialize;
use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
    process::ExitCode,
    sync::atomic::{AtomicUsize, Ordering},
    time::Instant,
};

#[derive(Serialize, Default)]
struct Report {
    dry_run: bool,
    threads: usize,
    accel_path: &'static str,
    files_scanned: usize,
    files_new: usize,
    files_updated: usize,
    files_unchanged: usize,
    files_deleted: usize,
    /// Gone from the source but kept in the destination.
    files_stale: usize,
    links_skipped: usize,
    bytes_total: u64,
    bytes_transferred: u64,
    bytes_skipped: u64,
    fallback_count: usize,
    elapsed_ms: f64,
    errors: Vec<String>,
}

struct Outcome {
    rel: String,
    entry: Entry,
    existed: bool,
    transferred: u64,
    changed: bool,
    fallback: bool,
}

struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        if self.0.exists() {
            let _ = transfer::set_writable(&self.0);
            let _ = fs::remove_file(&self.0);
        }
    }
}

static NEXT_TEMP: AtomicUsize = AtomicUsize::new(0);

struct Opts {
    chunk: usize,
    dry_run: bool,
    no_accel: bool,
}

fn sync_file(rel: &str, from: &Path, root: &Path, o: &Opts) -> io::Result<Outcome> {
    let data = chunker::map(from)?;
    let want = hasher::hash_bytes(&data, o.chunk);
    let to = safe_join(root, rel, !o.dry_run)?;
    let have = match fs::symlink_metadata(&to) {
        Ok(m) if m.is_dir() => return Err(io::Error::other("destination is a directory")),
        Ok(m) if m.is_file() => Some(hasher::hash_file(&to, o.chunk)?),
        Ok(_) => None, // a symlink is replaced, never followed
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    let existed = have.is_some();
    let changed = have.as_ref() != Some(&want);
    let dirty = match &have {
        Some(h) => hasher::changed(&want, h),
        None => (0..want.chunks.len()).collect(),
    };
    let transferred: u64 = dirty
        .iter()
        .map(|&i| chunker::range(i, o.chunk, data.len()).len() as u64)
        .sum();
    let mut fallback = false;

    if changed && !o.dry_run {
        let n = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let tmp = Temp(to.with_file_name(format!(".curex-tmp-{}-{n}", std::process::id())));
        // Reuse the old destination only if at least one chunk survives.
        if existed && dirty.len() < want.chunks.len() {
            fallback = transfer::copy(&to, &tmp.0, o.no_accel)?;
            transfer::set_writable(&tmp.0)?;
            transfer::patch(&tmp.0, &data, &dirty, o.chunk)?;
        } else {
            fallback = transfer::copy(from, &tmp.0, o.no_accel)?;
        }
        if hasher::hash_file(&tmp.0, o.chunk)? != want {
            return Err(io::Error::other(
                "verification failed (did the source change?)",
            ));
        }
        let meta = fs::metadata(from)?;
        transfer::set_writable(&tmp.0)?;
        let file = fs::OpenOptions::new().write(true).open(&tmp.0)?;
        file.set_modified(meta.modified()?)?;
        file.sync_all()?;
        drop(file);
        fs::set_permissions(&tmp.0, meta.permissions())?;
        #[cfg(windows)]
        if existed {
            transfer::set_writable(&to)?; // Windows cannot replace read-only files
        }
        fs::rename(&tmp.0, &to)?;
    }

    Ok(Outcome {
        rel: rel.to_string(),
        entry: Entry {
            size: want.size,
            chunks: want.chunks,
        },
        existed,
        transferred,
        changed,
        fallback,
    })
}

/// Canonical paths of both roots; refuses nested or identical directories.
fn roots(src: &Path, dest: &Path) -> io::Result<(PathBuf, PathBuf)> {
    let s = fs::canonicalize(src)?;
    let d = fs::canonicalize(dest)?;
    if !s.is_dir() || !d.is_dir() {
        return Err(io::Error::other(
            "source and destination must be directories",
        ));
    }
    if s.starts_with(&d) || d.starts_with(&s) {
        return Err(io::Error::other("source and destination must not overlap"));
    }
    Ok((s, d))
}

fn sync(
    src: &Path,
    dest: &Path,
    dry_run: bool,
    delete: bool,
    no_accel: bool,
) -> io::Result<Report> {
    let start = Instant::now();
    let (src, dest) = roots(src, dest)?;
    let mut man = Manifest::load(&dest)?;

    let _lock = if dry_run {
        None
    } else {
        let f = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dest.join(META).join("lock"))?;
        f.try_lock()
            .map_err(|_| io::Error::other("another sync is using this destination"))?;
        man = Manifest::load(&dest)?;
        Some(f)
    };

    let found = scan(&src)?;
    let opts = Opts {
        chunk: man.chunk_size,
        dry_run,
        no_accel,
    };
    let results: Vec<_> = found
        .files
        .par_iter()
        .map(|(rel, path)| sync_file(rel, path, &dest, &opts).map_err(|e| format!("{rel}: {e}")))
        .collect();

    let mut r = Report {
        dry_run,
        threads: rayon::current_num_threads(),
        accel_path: transfer::ACCEL,
        files_scanned: found.files.len(),
        links_skipped: found.skipped.len(),
        ..Default::default()
    };
    for result in results {
        match result {
            Ok(o) => {
                match (o.changed, o.existed) {
                    (false, _) => r.files_unchanged += 1,
                    (true, true) => r.files_updated += 1,
                    (true, false) => r.files_new += 1,
                }
                r.bytes_total += o.entry.size;
                r.bytes_transferred += o.transferred;
                r.bytes_skipped += o.entry.size - o.transferred;
                r.fallback_count += o.fallback as usize;
                man.files.insert(o.rel, o.entry);
            }
            Err(e) => r.errors.push(e),
        }
    }

    // Deletion candidates are only files cureX itself wrote earlier.
    let gone: Vec<String> = man
        .files
        .keys()
        .filter(|k| !found.files.contains_key(*k) && !found.skipped.contains(*k))
        .cloned()
        .collect();
    // Guards case-insensitive filesystems against a rename such as A.txt -> a.txt.
    let live: HashSet<String> = found.files.keys().map(|k| k.to_lowercase()).collect();
    for rel in gone {
        if !delete || !r.errors.is_empty() {
            r.files_stale += 1;
            continue;
        }
        if live.contains(&rel.to_lowercase()) {
            r.files_stale += 1;
            continue;
        }
        let removed = safe_join(&dest, &rel, false).and_then(|p| match fs::symlink_metadata(&p) {
            Ok(m) if m.is_file() => {
                if !dry_run {
                    #[cfg(windows)]
                    transfer::set_writable(&p)?;
                    fs::remove_file(&p)?;
                }
                Ok(true)
            }
            Ok(_) => Ok(false),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
        });
        match removed {
            Ok(did) => {
                r.files_deleted += did as usize;
                man.files.remove(&rel);
            }
            Err(e) => r.errors.push(format!("{rel}: {e}")),
        }
    }

    if !dry_run {
        man.save(&dest)?;
    }
    r.elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    Ok(r)
}

#[derive(Serialize)]
struct Verify {
    ok: bool,
    files_checked: usize,
    mismatches: Vec<String>,
}

fn verify(src: &Path, dest: &Path) -> io::Result<Verify> {
    let (src, dest) = roots(src, dest)?;
    let chunk = Manifest::load(&dest)?.chunk_size;
    let found = scan(&src)?;
    let mismatches: Vec<String> = found
        .files
        .par_iter()
        .filter_map(|(rel, path)| {
            let check = || -> io::Result<Option<String>> {
                let want = hasher::hash_file(path, chunk)?;
                let to = safe_join(&dest, rel, false)?;
                if !fs::symlink_metadata(&to).is_ok_and(|m| m.is_file()) {
                    return Ok(Some("missing".into()));
                }
                let have = hasher::hash_file(&to, chunk)?;
                Ok((have != want).then(|| {
                    format!(
                        "differs (size {} vs {}, changed chunks {:?})",
                        want.size,
                        have.size,
                        hasher::changed(&want, &have)
                    )
                }))
            };
            check()
                .unwrap_or_else(|e| Some(e.to_string()))
                .map(|why| format!("{rel}: {why}"))
        })
        .collect();
    Ok(Verify {
        ok: mismatches.is_empty(),
        files_checked: found.files.len(),
        mismatches,
    })
}

fn run(cli: Cli) -> io::Result<u8> {
    match cli.command {
        Command::Init { dest, chunk_kib } => {
            Manifest::init(&dest, chunk_kib as usize * 1024)?;
            println!("Initialized {} ({chunk_kib} KiB chunks)", dest.display());
            Ok(0)
        }
        Command::Sync {
            src,
            dest,
            dry_run,
            json,
            delete,
            no_accel,
        } => {
            let r = sync(&src, &dest, dry_run, delete, no_accel)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&r)?);
            } else {
                println!(
                    "{}",
                    if r.dry_run {
                        "DRY RUN (nothing written)"
                    } else {
                        "SYNC"
                    }
                );
                println!(
                    "files: {} new, {} updated, {} unchanged, {} deleted, {} stale, {} links skipped",
                    r.files_new, r.files_updated, r.files_unchanged, r.files_deleted,
                    r.files_stale, r.links_skipped
                );
                println!(
                    "bytes: {} transferred, {} skipped, {} total",
                    r.bytes_transferred, r.bytes_skipped, r.bytes_total
                );
                println!(
                    "threads: {}  fallbacks: {}  elapsed: {:.1} ms",
                    r.threads, r.fallback_count, r.elapsed_ms
                );
                for e in &r.errors {
                    eprintln!("error: {e}");
                }
            }
            Ok(if r.errors.is_empty() { 0 } else { 2 })
        }
        Command::Verify { src, dest, json } => {
            let v = verify(&src, &dest)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                for m in &v.mismatches {
                    println!("{m}");
                }
                println!(
                    "checked {} files, {} mismatches",
                    v.files_checked,
                    v.mismatches.len()
                );
            }
            Ok(if v.ok { 0 } else { 1 })
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
