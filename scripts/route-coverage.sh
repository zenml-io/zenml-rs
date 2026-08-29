#!/usr/bin/env bash
# Compile and run the route-coverage dev tool with rustc (no cargo, so it is
# never part of the crate build and never shipped to users). The compiled
# binary lands in a temp dir and is discarded after the run.
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(dirname "$script_dir")"

out_dir="$(mktemp -d)"
trap 'rm -rf "$out_dir"' EXIT

rustc -O "$script_dir/route_coverage.rs" -o "$out_dir/route_coverage"
exec "$out_dir/route_coverage" "$repo_root"
