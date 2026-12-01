# Capira Registry Contract (Soroban)

On-chain commitment anchoring and verification contract for the **Capira** RWA Tokenization & Yield Distribution Engine (Technical PRD Section 9).

## Purpose

Anchors a cryptographic SHA-256 commitment (`total_distributed_hash`) of each finalized corporate action payment array on Stellar/Soroban without exposing holder-level payout amounts on the public ledger. Auditors, regulators, and Module 5 reconciliation jobs verify off-chain payment arrays against the immutable on-chain record via `verify_commitment`.

## Interface

- `initialize(admin, operator)` — One-time contract setup separating governance (`admin`) from Module 3's ledger-sync signer (`operator`).
- `set_operator(new_operator)` — Admin-gated operator key rotation.
- `commit_distribution(corporate_action_id, commitment)` — Operator-gated, immutable anchoring of a `DistributionCommitment`.
- `get_commitment(corporate_action_id)` — Public read of an anchored commitment.
- `verify_commitment(corporate_action_id, provided_hash)` — Public hash verification returning `bool`.

## Build & Test

```bash
cargo test
stellar contract build
```
