#!/usr/bin/env bash

set -euo pipefail

cd "$(dirname "$0")/.."

cargo build-sbf \
  --manifest-path programs/nft-staking-core/Cargo.toml \
  --sbf-out-dir "$PWD/target/deploy" \
  --arch v2

echo "Build completed successfully."
