$ErrorActionPreference = "Stop"
cargo build --release --locked -q
if ($LASTEXITCODE) { exit $LASTEXITCODE }
$b = "target/release/curex.exe"
Remove-Item -Recurse -Force target/demo -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force target/demo/src, target/demo/dst | Out-Null
Set-Content target/demo/src/note.txt "hello cureX"
& $b init target/demo/dst
& $b sync target/demo/src target/demo/dst --dry-run
& $b sync target/demo/src target/demo/dst
Add-Content target/demo/src/note.txt "second line"
& $b sync target/demo/src target/demo/dst --json
& $b verify target/demo/src target/demo/dst
