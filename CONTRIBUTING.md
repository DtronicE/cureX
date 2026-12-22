# Contributing to cureX

Thanks for checking out **cureX**.

## Development & Verification
- Run tests with locked dependencies:
  cargo test --locked
- Check formatting and lints before opening a PR:
  cargo fmt --check
  cargo clippy --all-targets --locked

## Scope & Design Principles
- Keep changes focused on deterministic backup, sync, verification, and CLI ergonomics.
- Do not add background telemetry or phone-home behavior.
- Match existing README.md and CLI documentation when adding flags or subcommands.

## Pull Requests
- Keep PRs small and include tests for new behavior or edge cases.
- Verify CI passes on main before cutting release tags.