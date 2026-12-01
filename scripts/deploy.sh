#!/usr/bin/env bash
set -euo pipefail

NETWORK="${STELLAR_NETWORK:-testnet}"
SOURCE_IDENTITY="${STELLAR_SOURCE_IDENTITY:-capira-deployer}"

echo "Building Capira Registry Soroban contract..."
stellar contract build

WASM_PATH="target/wasm32v1-none/release/capira_registry.wasm"
if [ ! -f "$WASM_PATH" ]; then
  WASM_PATH="target/wasm32-unknown-unknown/release/capira_registry.wasm"
fi

echo "Deploying $WASM_PATH to $NETWORK..."
CONTRACT_ID=$(stellar contract deploy \
  --wasm "$WASM_PATH" \
  --source "$SOURCE_IDENTITY" \
  --network "$NETWORK")

echo "Deployed Capira Registry Contract ID: $CONTRACT_ID"
