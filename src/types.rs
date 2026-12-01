use soroban_sdk::{contracttype, BytesN, Symbol};

/// Immutable on-chain anchor for a finalized Capira corporate action distribution.
/// Stores the SHA-256 hash of the deterministically sorted payment array without
/// exposing holder-level payout amounts on the public ledger.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DistributionCommitment {
    pub asset_code: Symbol,
    pub corporate_action_id: BytesN<32>,
    pub snapshot_ledger_sequence: u32,
    pub total_distributed_hash: BytesN<32>,
    pub committed_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,
    Operator,
    Commitment(BytesN<32>),
    CommitmentCount,
}
