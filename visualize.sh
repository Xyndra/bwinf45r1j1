#!/usr/bin/env bash
cd "$(dirname "$0")"
set -euo pipefail
cargo run -q > output.txt
typst compile visualize.typ 'visualisierung-{p}.png'
