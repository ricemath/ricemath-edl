#!/usr/bin/env bash
# Fetch what the offline gate needs from the repository. The tools come from the shared gate image.
set -euo pipefail
# The random reference check needs mpmath 1.3.0; another version fails the gate step.
python3 -m pip install --quiet 'mpmath==1.3.0'
cd "$(dirname "$0")/../.."
for lock in $(git ls-files '*Cargo.lock'); do
  folder=$(dirname "$lock")
  cargo fetch --locked --manifest-path "$folder/Cargo.toml"
done
