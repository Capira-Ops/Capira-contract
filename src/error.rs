use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ContractError {
    /// Contract has already been initialized.
    AlreadyInitialized = 1,
    /// Contract has not been initialized yet.
    NotInitialized = 2,
    /// Caller is not authorized for this operation.
    Unauthorized = 3,
    /// A commitment already exists for this corporate_action_id (immutable once anchored).
    CommitmentAlreadyExists = 4,
    /// commitment.corporate_action_id does not match the corporate_action_id argument.
    MismatchedActionId = 5,
    /// snapshot_ledger_sequence must be strictly greater than zero.
    InvalidSnapshotSequence = 6,
    /// total_distributed_hash cannot be all zeroes.
    InvalidCommitmentHash = 7,
}
