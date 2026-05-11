#!/usr/bin/env bash
set -euo pipefail

# ---------------------------------------------------------------------------
# baselight-contracts deploy script
# Deploys funding_pool and project_registry to Stellar Testnet
# ---------------------------------------------------------------------------

source .env 2>/dev/null || true

NETWORK="${STELLAR_NETWORK:-testnet}"
RPC_URL="${SOROBAN_RPC_URL:-https://soroban-testnet.stellar.org}"
ADMIN_KEY="${ADMIN_SECRET_KEY:?ADMIN_SECRET_KEY must be set in .env}"

WASM_DIR="target/wasm32-unknown-unknown/release"
FUNDING_POOL_WASM="$WASM_DIR/funding_pool.wasm"
REGISTRY_WASM="$WASM_DIR/project_registry.wasm"

echo "==> Building contracts..."
cargo build --target wasm32-unknown-unknown --release

echo "==> Deploying funding_pool..."
FUNDING_POOL_ID=$(stellar contract deploy \
  --wasm "$FUNDING_POOL_WASM" \
  --source "$ADMIN_KEY" \
  --network "$NETWORK" \
  --rpc-url "$RPC_URL")
echo "    funding_pool contract ID: $FUNDING_POOL_ID"

echo "==> Deploying project_registry..."
REGISTRY_ID=$(stellar contract deploy \
  --wasm "$REGISTRY_WASM" \
  --source "$ADMIN_KEY" \
  --network "$NETWORK" \
  --rpc-url "$RPC_URL")
echo "    project_registry contract ID: $REGISTRY_ID"

echo "==> Initialising project_registry..."
ADMIN_ADDRESS=$(stellar keys address "$ADMIN_KEY" --network "$NETWORK" --rpc-url "$RPC_URL")
stellar contract invoke \
  --id "$REGISTRY_ID" \
  --source "$ADMIN_KEY" \
  --network "$NETWORK" \
  --rpc-url "$RPC_URL" \
  -- init \
  --admin "$ADMIN_ADDRESS"

echo ""
echo "Deployment complete."
echo "  FUNDING_POOL_CONTRACT_ID=$FUNDING_POOL_ID"
echo "  REGISTRY_CONTRACT_ID=$REGISTRY_ID"
