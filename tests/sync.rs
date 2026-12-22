use serde_json::Value;
use std::{fs, path::Path, process::Command};
use tempfile::TempDir;

fn curex(args: &[&str]) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_curex"))
        .args(args)
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into(),
    )
}

struct Env {
    _tmp: TempDir,
    src: String,
    dst: String,
}

impl Env {
    fn new() -> Env {
        let tmp = TempDir::new().unwrap();
        let src = tmp.path().join("src");
        let dst = tmp.path().join("dst");
        fs::create_dir_all(src.join("sub")).unwrap();
        fs::write(src.join("big.bin"), vec![1u8; 20_000]).unwrap();
        fs::write(src.join("sub/a.txt"), "hello").unwrap();
        fs::write(src.join("empty"), "").unwrap();
        let src = src.to_str().unwrap().to_string();
        let dst = dst.to_str().unwrap().to_string();
        assert_eq!(curex(&["init", &dst, "--chunk-kib", "4"]).0, 0);
        Env {
            _tmp: tmp,
            src,
            dst,
        }
    }
    fn sync(&self, extra: &[&str]) -> Value {
        let mut args = vec!["sync", &self.src, &self.dst, "--json"];
        args.extend(extra);
        let (code, out) = curex(&args);
        assert_eq!(code, 0, "{out}");
        serde_json::from_str(&out).unwrap()
    }
    fn s(&self, p: &str) -> std::path::PathBuf {
        Path::new(&self.src).join(p)
    }
    fn d(&self, p: &str) -> std::path::PathBuf {
        Path::new(&self.dst).join(p)
    }
}

#[test]
fn unchanged_files_transfer_nothing() {
    let e = Env::new();
    assert_eq!(e.sync(&[])["files_new"], 3);
    let r = e.sync(&[]);
    assert_eq!(r["files_unchanged"], 3);
    assert_eq!(r["bytes_transferred"], 0);
}

#[test]
fn only_modified_chunk_is_transferred() {
    let e = Env::new();
    e.sync(&[]);
    let mut data = fs::read(e.s("big.bin")).unwrap();
    data[5000] = 9;
    fs::write(e.s("big.bin"), &data).unwrap();
    let r = e.sync(&[]);
    assert_eq!(r["bytes_transferred"], 4096);
    assert_eq!(fs::read(e.d("big.bin")).unwrap(), data);
}

#[test]
fn growing_and_shrinking_files() {
    let e = Env::new();
    e.sync(&[]);
    for len in [30_000, 6_000, 0, 9_000] {
        fs::write(e.s("big.bin"), vec![1u8; len]).unwrap();
        e.sync(&[]);
        assert_eq!(fs::read(e.d("big.bin")).unwrap().len(), len);
    }
}

#[test]
fn delete_is_opt_in_and_spares_unmanaged_files() {
    let e = Env::new();
    e.sync(&[]);
    fs::write(e.d("mine.txt"), "keep").unwrap();
    fs::remove_file(e.s("sub/a.txt")).unwrap();
    assert_eq!(e.sync(&[])["files_stale"], 1);
    assert!(e.d("sub/a.txt").exists());
    assert_eq!(e.sync(&["--delete", "--dry-run"])["files_deleted"], 1);
    assert!(e.d("sub/a.txt").exists());
    assert_eq!(e.sync(&["--delete"])["files_deleted"], 1);
    assert!(!e.d("sub/a.txt").exists());
    assert!(e.d("mine.txt").exists());
}

#[test]
fn dry_run_writes_nothing() {
    let e = Env::new();
    let before = fs::read(e.d(".curex/manifest.json")).unwrap();
    let r = e.sync(&["--dry-run"]);
    assert_eq!(r["files_new"], 3);
    assert!(!e.d("big.bin").exists() && !e.d("sub").exists() && !e.d(".curex/lock").exists());
    assert_eq!(fs::read(e.d(".curex/manifest.json")).unwrap(), before);
}

#[test]
fn verify_detects_corruption_and_sync_repairs_it() {
    let e = Env::new();
    e.sync(&[]);
    assert_eq!(curex(&["verify", &e.src, &e.dst]).0, 0);
    let mut data = fs::read(e.d("big.bin")).unwrap();
    data[100] = 0;
    fs::write(e.d("big.bin"), data).unwrap();
    let (code, out) = curex(&["verify", &e.src, &e.dst]);
    assert_eq!(code, 1);
    assert!(out.contains("big.bin"));
    e.sync(&[]);
    assert_eq!(curex(&["verify", &e.src, &e.dst]).0, 0);
}

#[test]
fn buffered_fallback_is_counted_and_correct() {
    let e = Env::new();
    assert_eq!(e.sync(&["--no-accel"])["fallback_count"], 3);
    assert_eq!(curex(&["verify", &e.src, &e.dst]).0, 0);
}

#[test]
fn unsafe_destinations_are_refused() {
    let e = Env::new();
    let plain = TempDir::new().unwrap();
    assert_eq!(
        curex(&["sync", &e.src, plain.path().to_str().unwrap()]).0,
        2
    );
    let nested = e.s("backup");
    let nested = nested.to_str().unwrap();
    curex(&["init", nested]);
    assert_eq!(curex(&["sync", &e.src, nested]).0, 2);
}

#[cfg(unix)]
#[test]
fn read_only_files_can_be_updated() {
    use std::os::unix::fs::PermissionsExt;
    let e = Env::new();
    let mode = |m| fs::Permissions::from_mode(m);
    fs::set_permissions(e.s("big.bin"), mode(0o444)).unwrap();
    e.sync(&[]);
    fs::set_permissions(e.s("big.bin"), mode(0o644)).unwrap();
    let mut data = vec![1u8; 20_000];
    data[0] = 2;
    fs::write(e.s("big.bin"), &data).unwrap();
    fs::set_permissions(e.s("big.bin"), mode(0o444)).unwrap();
    e.sync(&[]);
    assert_eq!(fs::read(e.d("big.bin")).unwrap(), data);
}
