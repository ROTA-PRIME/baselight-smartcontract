# baselight-contracts

> On-chain funding infrastructure for open source projects — built with Soroban on Stellar

![Build Status](https://img.shields.io/github/actions/workflow/status/your-org/baselight-contracts/ci.yml?branch=main&style=flat-square)
![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)
![Network: Testnet](https://img.shields.io/badge/stellar-testnet-blueviolet?style=flat-square)
![Language: Rust](https://img.shields.io/badge/language-Rust-orange?style=flat-square)

---

## Overview

`baselight-contracts` is the smart contract layer for Baselight, a decentralized funding platform for open source projects built on the Stellar blockchain. It contains two Soroban smart contracts — `funding_pool` and `project_registry` — that together handle the full lifecycle of on-chain project funding. Funders lock XLM into escrow pools tied to registered open source projects, and maintainers can withdraw once their funding goal is reached. If a deadline passes without hitting the goal, funders are automatically eligible for a refund.

---

## Contracts

| Contract | Description |
|---|---|
| `funding_pool` | Manages XLM escrow pools, funder deposits, goal tracking, withdrawals, and refunds |
| `project_registry` | Registers open source projects on-chain, stores maintainer address, repo URL, and verification status |

---

## Contract Functions

### `funding_pool`

| Function | Description |
|---|---|
| `create_pool(project_id, maintainer, goal_xlm, deadline_ledger)` | Creates a new escrow pool for a registered project with a funding goal and deadline |
| `fund(funder, project_id, amount_xlm)` | Deposits XLM into a project's escrow pool on behalf of a funder |
| `withdraw(maintainer, project_id)` | Allows the maintainer to withdraw funds once the goal is met |
| `refund(funder, project_id)` | Returns a funder's deposit if the pool deadline has passed without reaching the goal |
| `get_pool(project_id) → Pool` | Returns the current state of a funding pool |

### `project_registry`

| Function | Description |
|---|---|
| `register_project(maintainer, name, repo_url) → project_id` | Registers a new open source project on-chain and returns its generated ID |
| `get_project(project_id) → Project` | Returns the stored data for a registered project |
| `list_projects() → Vec<Project>` | Returns all registered projects |
| `verify_project(admin, project_id)` | Marks a project as verified by a platform admin |

---

## Data Types

```rust
pub struct Pool {
    pub project_id: Symbol,
    pub maintainer: Address,
    pub goal_xlm: i128,
    pub raised_xlm: i128,
    pub deadline_ledger: u32,
    pub status: PoolStatus, // Open | GoalMet | Expired
}

pub struct Project {
    pub project_id: Symbol,
    pub maintainer: Address,
    pub name: Symbol,
    pub repo_url: Bytes,
    pub verified: bool,
    pub created_ledger: u32,
}
```

---

## Getting Started

### Prerequisites

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked stellar-cli
```

### Setup

```bash
# Clone
git clone https://github.com/your-org/baselight-contracts
cd baselight-contracts

# Build contracts
cargo build --target wasm32-unknown-unknown --release

# Run tests
cargo test

# Deploy to Stellar Testnet
./deploy.sh
```

---

## Environment

```env
STELLAR_NETWORK=testnet
SOROBAN_RPC_URL=https://soroban-testnet.stellar.org
ADMIN_SECRET_KEY=S...
```

> **Never commit your `ADMIN_SECRET_KEY`.** Use a `.env` file and ensure it is listed in `.gitignore`.

---

## Project Structure

```
baselight-contracts/
├── contracts/
│   ├── funding_pool/
│   │   ├── src/
│   │   │   ├── lib.rs          # Contract entry point
│   │   │   ├── pool.rs         # Pool logic and state
│   │   │   └── types.rs        # Pool and PoolStatus types
│   │   └── Cargo.toml
│   └── project_registry/
│       ├── src/
│       │   ├── lib.rs          # Contract entry point
│       │   ├── registry.rs     # Registration and verification logic
│       │   └── types.rs        # Project type
│       └── Cargo.toml
├── tests/
│   ├── funding_pool_test.rs
│   └── project_registry_test.rs
├── deploy.sh
├── Cargo.toml
├── Cargo.lock
└── README.md
```

---

## Tech Stack

| Layer | Technology |
|---|---|
| Language | Rust |
| Runtime | Soroban (Stellar smart contracts) |
| SDK | `soroban-sdk` |
| CLI | `stellar-cli` |
| Network | Stellar Testnet |

---

## License

[MIT](./LICENSE)
