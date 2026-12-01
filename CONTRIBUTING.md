# Contributing to Capira Contract (Soroban)

Welcome to **Capira-contract**, the on-chain Soroban commitment anchoring and verification layer for the Capira RWA Tokenization & Yield Distribution Engine.

---

## 1. How This Contract Fits Into Capira

Capira keeps sensitive holder-level payout amounts **off-chain** while proving distribution integrity **on-chain**:

```mermaid
flowchart LR
    M3["Capira-backend (Module 3)<br/>Finalize Distribution"] -->|"SHA-256(sorted holder:amount)"| COMMIT["commit_distribution()<br/>Operator Auth Required"]
    COMMIT -->|"Persistent Storage + TTL"| LEDGER[("Soroban Ledger<br/>DistributionCommitment")]
    M5["Capira-backend (Module 5)<br/>3-Way Reconciliation"] -->|"verify_commitment(id, hash)"| LEDGER
    AUD["Auditor / Investor / Frontend<br/>Proof of Transaction"] -->|"get_commitment(id)<br/>verify_commitment(id, hash)"| LEDGER
```

### Contract Lifecycle & Access Control
1. **`initialize(admin, operator)`** — One-time setup separating governance (`admin`) from Module 3's automated ledger-sync signer (`operator`). Re-initialization is strictly rejected (`AlreadyInitialized`).
2. **`commit_distribution(corporate_action_id, commitment)`** — Requires `operator.require_auth()`. Rejects mismatched action IDs, zero ledger sequences, zero hashes, and duplicate commits (`CommitmentAlreadyExists`), making every commitment an immutable audit anchor.
3. **`get_commitment(corporate_action_id)`** & **`verify_commitment(corporate_action_id, provided_hash)`** — Public read-only entrypoints allowing any auditor, regulator, investor, or Module 5 reconciliation job to verify that an off-chain payment array matches the anchored hash.
4. **`set_operator` / `transfer_admin`** — Admin-gated key rotation.

### Commitment Hash Specification (Off-Chain ↔ On-Chain)
Both `Capira-backend` and independent verifiers compute `total_distributed_hash` identically:
1. Sort eligible `PaymentArrayBatch` items lexicographically by `holder_account_id`.
2. Concatenate `"{holder_account_id}:{pro_rata_amount}"` UTF-8 bytes for each item.
3. Compute `SHA-256` (32 bytes → `BytesN<32>`).

---

## 2. Smart Contract Invariants

- **`#![no_std]`**: Never introduce `std` into non-test contract code.
- **Immutable Commitments**: Never allow overwriting an existing `DataKey::Commitment(action_id)`.
- **Explicit Authorization**: Every state-mutating entrypoint must enforce `admin.require_auth()` or `operator.require_auth()`.
- **Storage TTL Hygiene**: Always extend instance/persistent storage TTLs on write and read (`src/storage.rs`).
- **Property / Fuzz Coverage**: Any new entrypoint or validation rule must include both unit tests and `proptest` invariants in `src/test.rs`.

---

## 3. Local Build & Test

```bash
# Install WASM target (once)
rustup target add wasm32v1-none

# Run unit + 64-case proptest fuzz suite
cargo test

# Build optimized Soroban WASM binary (requires stellar-cli v25.2.0+)
stellar contract build
```

---

## 4. Pull Request Workflow & Copyright

1. Branch off `main` (`feat/...` or `fix/...`).
2. Use Conventional Commits (`feat(contract): ...`, `test(fuzz): ...`).
3. Ensure `cargo test` and `stellar contract build` pass with zero warnings.
4. By submitting a PR, you agree that your contribution is licensed under the **MIT License** (see [LICENSE](./LICENSE) and [NOTICE](./NOTICE)).
