#!/bin/bash
# release.sh: makes the files for the users: dist/factorio-autosplitter-linux.zip (with fields for the triggers, for LiveSplit One and OBS)
# and dist/factorio-autosplitter-windows.zip (for LiveSplit, which cannot load the build with fields). Each has one factorio_autosplitter.wasm.
set -e; cd "$(dirname "$0")"; PATH=$PATH:~/.cargo/bin; D=$PWD/dist; mkdir -p "$D"
export RUSTFLAGS="--remap-path-prefix=$HOME=~"   # no names of folders of this computer in the files
B=target/dist
cargo build --release -q --target-dir $B
cargo build --release -q --target-dir $B/fields --features fields
L=$(mktemp)
echo "factorio_autosplitter.wasm has parts of these libraries in it:" > "$L"
cargo metadata --format-version 1 --filter-platform wasm32-wasip1 | python3 -c '
import json, sys, os, glob, subprocess
d = json.load(sys.stdin)
used = {tuple(l.split()[:2]) for l in subprocess.run("cargo tree -e normal --prefix none", shell=True, capture_output=True, text=True, check=True).stdout.splitlines() if "proc-macro" not in l}
for p in sorted(d["packages"], key=lambda p: p["name"]):
    if (p["name"], "v" + p["version"]) not in used or p["name"] == "factorio-autosplitter": continue
    f = sorted(glob.glob(os.path.dirname(p["manifest_path"]) + "/LICENSE*"), key=lambda f: ("MIT" not in f, f))
    if not f: sys.exit("no license file: " + p["name"])
    print("\n" + "=" * 70 + "\n" + p["name"], p["version"], "-", p["license"], "\n\n" + open(f[0]).read())' >> "$L"
pack() { # name, folder of the build, more files
  local n=factorio-autosplitter-$1 t; t=$(mktemp -d); mkdir "$t/$n"
  cp -r "$2/wasm32-wasip1/release/factorio_autosplitter.wasm" README.md LICENSE "${@:3}" "$t/$n/"; cp "$L" "$t/$n/LICENSES-libraries.txt"; chmod 644 "$t/$n"/*.{md,txt,wasm}
  ! grep -q "$HOME" "$t/$n/factorio_autosplitter.wasm" || { echo "the name of the home folder is in the file" >&2; exit 1; }
  (cd "$t" && zip -qr new.zip "$n") && mv "$t/new.zip" "$D/$n.zip"; rm -r "${t:?}"; unzip -l "$D/$n.zip"; }
pack linux $B/fields linux-start.sh
pack windows $B windows/setup.bat windows/setup
rm "$L"
