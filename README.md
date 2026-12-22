# cureX

A command-line backup tool written in Rust. It syncs one folder into another,
copies only the chunks that changed, and verifies each file before replacing it.

## Build and use

Requires Rust 1.89 or newer.

    cargo build --release --locked
    cargo test

Windows PowerShell (on Linux or macOS use ./target/release/curex):

    .\target\release\curex.exe init .\backup
    .\target\release\curex.exe sync .\media .\backup --dry-run
    .\target\release\curex.exe sync .\media .\backup
    .\target\release\curex.exe verify .\media .\backup

Options for sync: `--dry-run`, `--json`, `--delete`, `--no-accel`.
Exit codes: 0 success, 1 verify found differences, 2 error.

## How it stays safe

- Only writes into a folder prepared with `init`; overlapping folders are refused.
- Builds a temporary copy, checks its BLAKE3 hashes, then renames it into place.
- Deletes only with `--delete`, and only files cureX copied earlier.
- Does not follow or copy symlinks.

## Status

| System  | Status |
|---------|--------|
| Windows | Built and tested |
| Linux   | Built and tested |
| macOS   | Not yet tested locally |

## Performance

Measured on Linux (ext4, 1 CPU thread) with one 1 GiB file: the first copy took
about 1.4 s, and updating a few bytes took 1.5 to 2.4 s. The update is slower
because the whole file is rewritten and re-checked for safety.

## Limits

Fixed-size chunks (inserting data shifts later chunks), local or mounted folders
only, and not a full metadata mirror. Do not edit source files during a sync.

## Website

Source is in `front_end/` (`npm install`, then `npm run dev`). The built page is
`docs/index.html`.

## Author

Elipenda - [GitHub](https://github.com/DtronicE) -
[Email](mailto:mzirayelipenda18@gmail.com) - [WhatsApp](https://wa.me/255748549365)
**Destination:** Currently syncs between local and mounted filesystem paths (e.g., internal directories, external USB/NVMe drives, or mounted NAS/SMB shares). Remote object storage / SSH transports are not built in yet.

```bash
curex sync <SOURCE_DIR> <DEST_DIR>
```
