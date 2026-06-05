# Contributing to Baselight

Welcome to Baselight — a decentralized open source funding platform built on the Stellar blockchain. We are glad you are here.

This guide covers everything you need to start contributing — from setting up your environment to submitting your first pull request.

---

## Table of Contents
- [About the Project](#about-the-project)
- [Project Architecture](#project-architecture)
- [The Wave Program](#the-wave-program)
- [Getting Started](#getting-started)
- [How to Contribute](#how-to-contribute)
- [Code Standards](#code-standards)
- [Pull Request Guidelines](#pull-request-guidelines)
- [Quality Standards](#quality-standards)
- [Community](#community)
- [Recognition](#recognition)

---

## About the Project

Baselight lets funders pool XLM into escrow contracts tied to open source projects. Maintainers withdraw when funding goals are met. Everything is transparent, trustless, and on-chain.

The project is split into three repos:

| Repo | Description |
|---|---|
| `baselight-contracts` | Rust/Soroban smart contracts on Stellar |
| `baselight-backend` | Node.js/TypeScript Express API and Horizon indexer |
| `baselight-frontend` | React/TypeScript web app with Freighter wallet integration |

---

## Project Architecture

```
baselight-contracts  ←  source of truth (Soroban on Stellar)
        ↓
baselight-backend    ←  REST API + event indexer
        ↓
baselight-frontend   ←  web UI for funders and maintainers
```

---

## The Wave Program

Baselight uses the **Wave Program** sprint model for contributions:

- Sprints run in fixed cycles announced in Discord
- At the start of each sprint, maintainers post scoped issues with clear acceptance criteria
- Contributors comment to express interest, get assigned, build, and submit a PR within the sprint window
- Completed contributions are rewarded in XLM via Baselight's own funding infrastructure
- High-quality contributors get priority access to higher-value bounties in future sprints

---

## Getting Started

### Prerequisites

- Node.js v20+
- Rust + wasm32 target
- Stellar CLI
- Freighter browser wallet extension
- PostgreSQL (for backend)

### Install Rust WASM target

```bash
rustup target add wasm32-unknown-unknown
```

### Install Stellar CLI

```bash
cargo install --locked stellar-cli
```

### Clone and set up contracts

```bash
git clone https://github.com/baselight-labs/baselight-contracts
cd baselight-contracts
cargo build --target wasm32-unknown-unknown --release
cargo test
```

### Clone and set up backend

```bash
git clone https://github.com/baselight-labs/baselight-backend
cd baselight-backend
npm install
cp .env.example .env   # fill in CONTRACT_ID and other values
npx prisma migrate dev
npm run dev
```

### Clone and set up frontend

```bash
git clone https://github.com/baselight-labs/baselight-frontend
cd baselight-frontend
npm install
cp .env.example .env   # fill in VITE_API_URL
npm run dev
```

Open `http://localhost:5173` and connect your Freighter wallet set to Stellar Testnet.

---

## How to Contribute

### 1. Find an issue
Browse open issues labeled `available` or `good-first-issue`. Do not work on unscoped or unlabeled issues.

### 2. Comment before you start
Leave a comment on the issue expressing your interest. A maintainer will review your profile and assign the issue to you. Do not start work before being assigned.

### 3. Fork and branch

```bash
git checkout -b feat/your-feature-name
# or
git checkout -b fix/your-bug-name
```

### 4. Build and test
Make your changes, write tests, and ensure everything passes before submitting.

### 5. Submit a pull request
Open a PR against the `main` branch. Reference the issue number in your PR description:

```
Closes #42
```

Fill in the PR template completely. Incomplete PRs will be closed.

---

## Code Standards

### All repos
- Follow conventional commits: `feat:`, `fix:`, `docs:`, `test:`, `chore:`
- No commented-out code
- No console.log left in production code
- All functions must have clear, descriptive names

### Contracts (Rust)
- Run `cargo fmt` before committing
- Run `cargo clippy` and resolve all warnings
- All new functions must have unit tests
- Include a security note in your PR for any contract logic change

### Backend (TypeScript)
- Run `npm run lint` before committing
- Typed strictly — no `any`
- All new routes must have error handling
- New endpoints must be documented in the README

### Frontend (TypeScript/React)
- Components must be functional with hooks
- No inline styles — use Tailwind classes only
- All data-fetching components must have loading and error states
- Mobile responsive by default

---

## Pull Request Guidelines

- One PR per issue
- PRs must pass all CI checks before review
- PRs that do not reference a scoped issue are closed immediately
- Two rejected low-quality PRs result in removal from the Wave Program
- Be responsive — maintainers may request changes; respond within 48 hours

---

## Quality Standards

All contributions must:
- Pass existing test suites
- Include new tests for new functionality
- Follow linting and formatting rules
- Include clear commit messages

Smart contract contributions additionally require:
- Full `cargo test` pass with coverage of new functions
- A brief security note explaining edge case handling

---

## Community

Join our Discord to connect with maintainers and other contributors:

- `#announcements` — sprint cycles, new issues, releases
- `#baselight-dev` — technical questions
- `#general` — introductions and open discussion
- `#showcase` — share your merged contributions

---

## Recognition

Every merged contributor is:
- Added to `CONTRIBUTORS.md`
- Shouted out in the sprint summary post
- Ranked on the contributor leaderboard
- Eligible for XLM rewards via Baselight funding pools
- Eligible for higher-value bounties in future sprints

---

## License

By contributing to Baselight you agree that your contributions will be licensed under the MIT License.
