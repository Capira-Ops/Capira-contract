# Capira Registry Contract (Soroban)

*Capital, in cadence.* Immutable on-chain distribution commitment anchoring and verification smart contract for the **Capira** RWA Tokenization & Yield Distribution Engine on Stellar/Soroban.

[![License: MIT](https://img.shields.io/badge/License-MIT-indigo.svg)](./LICENSE)

## Related Repositories

| Repository | Stack | Responsibility |
|---|---|---|
| **Capira-contract** *(this repo)* | Rust · Soroban SDK 29 | Immutable on-chain `CapiraRegistryContract` anchoring SHA-256 distribution commitments |
| [Capira-backend](https://github.com/Capira-Ops/Capira-backend) | Python 3.12 · FastAPI · PostgreSQL · Celery | 5-module RWA lifecycle engine, Proof-of-Transaction API, Horizon/Soroban integration |
| [Capira-frontend](https://github.com/Truphile/Capira-frontend) | Next.js 15 · TypeScript · Tailwind CSS | Institutional operations dashboard & Proof-of-Transaction audit console |

---

## Product Purpose & Anchoring Flow

When an RWA issuer finalizes a dividend, coupon, or redemption in Capira, the raw holder-level payout list stays off-chain for privacy, while its deterministic SHA-256 fingerprint is anchored immutably on Soroban:

```mermaid
sequenceDiagram
    participant M3 as Capira Backend (Module 3)
    participant CR as CapiraRegistryContract (Soroban)
    participant M5 as Capira Backend (Module 5)
    participant Ext as Auditor / Holder / Frontend

    M3->>M3: Sort payment array & compute SHA-256 hash
    M3->>CR: commit_distribution(action_id, DistributionCommitment)
    CR->>CR: Verify operator auth & reject duplicates
    CR-->>M3: Emit DistributionCommittedEvent
    M5->>CR: verify_commitment(action_id, hash)
    CR-->>M5: true (exact match)
    Ext->>CR: get_commitment(action_id) / verify_commitment(...)
    CR-->>Ext: Commitment metadata & verification bool
```

## Contract Structure

- [`src/lib.rs`](./src/lib.rs) — `CapiraRegistryContract`, `CapiraRegistryTrait`, events (`DistributionCommittedEvent`, `OperatorUpdatedEvent`), governance (`initialize`, `set_operator`, `transfer_admin`)
- [`src/types.rs`](./src/types.rs) — `DistributionCommitment` and `DataKey`
- [`src/storage.rs`](./src/storage.rs) — Instance & persistent storage helpers with TTL extension
- [`src/error.rs`](./src/error.rs) — Typed `ContractError` enum
- [`src/test.rs`](./src/test.rs) — Unit tests + `proptest` fuzz suite on `commit_distribution` and `verify_commitment`
- [`scripts/deploy.sh`](./scripts/deploy.sh) — Build & deploy script for Stellar Testnet/Mainnet

## Build & Test

```bash
cargo test
stellar contract build
```

## Contributing & Governance

- Read [CONTRIBUTING.md](./CONTRIBUTING.md) for contract invariants, commitment hash rules, and PR guidelines.
- Review [CODE_OF_CONDUCT.md](./CODE_OF_CONDUCT.md) and [SECURITY.md](./SECURITY.md).

## Copyright & License

Copyright (c) 2026 Capira Ops (Capira Contributors). Licensed under the **MIT License** — see [LICENSE](./LICENSE) and [NOTICE](./NOTICE).
