#!/bin/sh
set -eu

harness=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
repo=$(CDPATH= cd -- "$harness/../../../.." && pwd)
reference=${TALA_REFERENCE:-"$repo/references/d2-rs"}
reference=$(CDPATH= cd -- "$reference" && pwd)
revision=3d5c615d23b8b567373c6f9fedc28df4adac03c8
test "$(git -C "$reference" rev-parse HEAD)" = "$revision"
test -z "$(git -C "$reference" status --porcelain --untracked-files=no)"

mode=${1:?usage: run.sh native|wasm SCRATCH [spring.puml enterprise.puml]}
scratch=${2:?expected scratch output directory outside Git}
shift 2
mkdir -p "$scratch"
scratch=$(CDPATH= cd -- "$scratch" && pwd)
case "$scratch/" in
    "$repo/"*) echo "Use a scratch directory outside the project checkout" >&2; exit 2 ;;
esac
mkdir -p "$scratch/src"
cp "$harness/"*.rs "$scratch/src/"
cp -R "$harness/fixtures" "$scratch/src/"
cp "$harness/Cargo.lock" "$scratch/Cargo.lock"

export DIAGRS_EVAL_FONT="$repo/crates/apps/diagrs-cli/assets/GolosText.ttf"
python3 - "$repo" "$reference" "$scratch" <<'PY'
import json
from pathlib import Path
import sys

repo, reference, scratch = map(Path, sys.argv[1:])
(scratch / "Cargo.toml").write_text(f"""
[package]
name = "diagrs-tala-evaluation"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["rlib", "cdylib"]

[dependencies]
diagrs = {{ path = {json.dumps(str(repo / 'crates/diagrs'))}, features = ["graphviz-rust", "svg", "png"] }}
d2-rs-tala = {{ path = {json.dumps(str(reference / 'crates/d2-rs-tala'))} }}
serde_json = "1"

[features]
traces = ["d2-rs-tala/diagnostic-traces"]

[target.'cfg(target_arch = "wasm32")'.dependencies]
wasm-bindgen = "=0.2.130"

[profile.dev]
debug = 0
incremental = false
opt-level = 1
""")
PY
cd "$scratch"
case "$mode" in
    native)
        case "$#" in
            0) ;;
            2) set -- spring "$1" enterprise "$2" ;;
            *) echo "Supply both Spring and Enterprise inputs, or omit both" >&2; exit 2 ;;
        esac
        cargo +1.99.0 build --locked --features traces --target-dir "$scratch/target" -j "${JOBS:-5}"
        "$scratch/target/debug/diagrs-tala-evaluation" "$scratch/gallery" \
            layered "$harness/fixtures/layered.puml" nested "$harness/fixtures/nested.puml" \
            anchor "$harness/fixtures/anchor.puml" \
            fan "$harness/fixtures/fan.puml" styles "$harness/fixtures/styles.puml" "$@"
        python3 "$harness/gallery.py" "$scratch/gallery"
        ;;
    wasm)
        cargo +1.99.0 build --locked --target-dir "$scratch/target" -j "${JOBS:-5}" \
            --lib --target wasm32-unknown-unknown
        wasm="$scratch/target/wasm32-unknown-unknown/debug/diagrs_tala_evaluation.wasm"
        bindgen=${WASM_BINDGEN:-wasm-bindgen}
        test "$("$bindgen" --version)" = "wasm-bindgen 0.2.130"
        mkdir -p "$scratch/browser"
        "$bindgen" --target web --out-dir "$scratch/browser" --out-name evaluation "$wasm"
        cp "$scratch/browser/evaluation.js" "$scratch/browser/evaluation.mjs"
        cp "$harness/smoke.html" "$scratch/browser/index.html"
        node --input-type=module - "$scratch/browser" <<'JS'
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const root = pathToFileURL(process.argv[2] + "/");
const { initSync, evaluate } = await import(new URL("evaluation.mjs", root));
initSync({ module: await readFile(new URL("evaluation_bg.wasm", root)) });
const status = evaluate();
console.log(`TALA + structural WASM smoke status: ${status}`);
if (status !== 0) process.exitCode = 1;
JS
        ;;
    *) echo "Unknown mode: $mode" >&2; exit 2 ;;
esac
