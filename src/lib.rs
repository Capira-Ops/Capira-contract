#![no_std]

pub mod error;
mod storage;
pub mod types;

#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractevent, contractimpl, Address, BytesN, Env, Symbol};

pub use crate::error::ContractError;
pub use crate::types::DistributionCommitment;

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DistributionCommittedEvent {
    #[topic]
    pub asset_code: Symbol,
    #[topic]
    pub corporate_action_id: BytesN<32>,
    pub snapshot_ledger_sequence: u32,
    pub total_distributed_hash: BytesN<32>,
    pub committed_at: u64,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperatorUpdatedEvent {
    pub old_operator: Address,
    pub new_operator: Address,
}

/// Public trait mirroring Capira Technical PRD Section 9.
pub trait CapiraRegistryTrait {
    /// Called by Module 3's ledger-sync worker once a distribution_calculation is finalized.
    /// Only callable by the configured issuer/operator signing key.
    fn commit_distribution(
        env: Env,
        corporate_action_id: BytesN<32>,
        commitment: DistributionCommitment,
    ) -> Result<(), ContractError>;

    /// Public read — any lender, auditor, or holder can verify a commitment exists
    /// and matches a given hash, without the raw payment data ever touching the ledger.
    fn get_commitment(
        env: Env,
        corporate_action_id: BytesN<32>,
    ) -> Option<DistributionCommitment>;

    /// Verifies that a provided hash matches the on-chain commitment for a given action.
    /// Used by Module 5's reconciliation reports to produce a verifiable audit artifact.
    fn verify_commitment(
        env: Env,
        corporate_action_id: BytesN<32>,
        provided_hash: BytesN<32>,
    ) -> bool;
}

#[contract]
pub struct CapiraRegistryContract;

#[contractimpl]
impl CapiraRegistryContract {
    /// Initializes the registry with an admin (governance) and operator (Module 3 ledger-sync signer).
    pub fn initialize(
        env: Env,
        admin: Address,
        operator: Address,
    ) -> Result<(), ContractError> {
        if storage::has_admin(&env) {
            return Err(ContractError::AlreadyInitialized);
        }
        admin.require_auth();
        storage::set_admin(&env, &admin);
        storage::set_operator(&env, &operator);
        Ok(())
    }

    /// Rotates the authorized operator key. Requires admin authorization.
    pub fn set_operator(env: Env, new_operator: Address) -> Result<(), ContractError> {
        let admin = storage::get_admin(&env)?;
        admin.require_auth();
        let old_operator = storage::get_operator(&env)?;
        storage::set_operator(&env, &new_operator);
        OperatorUpdatedEvent {
            old_operator,
            new_operator,
        }
        .publish(&env);
        Ok(())
    }

    /// Transfers admin authority to a new address. Requires current admin authorization.
    pub fn transfer_admin(env: Env, new_admin: Address) -> Result<(), ContractError> {
        let admin = storage::get_admin(&env)?;
        admin.require_auth();
        storage::set_admin(&env, &new_admin);
        Ok(())
    }

    pub fn get_admin(env: Env) -> Result<Address, ContractError> {
        storage::get_admin(&env)
    }

    pub fn get_operator(env: Env) -> Result<Address, ContractError> {
        storage::get_operator(&env)
    }

    pub fn get_commitment_count(env: Env) -> u64 {
        storage::get_commitment_count(&env)
    }
}

#[contractimpl]
impl CapiraRegistryTrait for CapiraRegistryContract {
    fn commit_distribution(
        env: Env,
        corporate_action_id: BytesN<32>,
        mut commitment: DistributionCommitment,
    ) -> Result<(), ContractError> {
        let operator = storage::get_operator(&env)?;
        operator.require_auth();

        if commitment.corporate_action_id != corporate_action_id {
            return Err(ContractError::MismatchedActionId);
        }

        if commitment.snapshot_ledger_sequence == 0 {
            return Err(ContractError::InvalidSnapshotSequence);
        }

        let zero_hash = BytesN::from_array(&env, &[0u8; 32]);
        if commitment.total_distributed_hash == zero_hash {
            return Err(ContractError::InvalidCommitmentHash);
        }

        if storage::has_commitment(&env, &corporate_action_id) {
            return Err(ContractError::CommitmentAlreadyExists);
        }

        if commitment.committed_at == 0 {
            commitment.committed_at = env.ledger().timestamp();
        }

        storage::set_commitment(&env, &corporate_action_id, &commitment);
        storage::increment_commitment_count(&env);

        DistributionCommittedEvent {
            asset_code: commitment.asset_code.clone(),
            corporate_action_id: commitment.corporate_action_id.clone(),
            snapshot_ledger_sequence: commitment.snapshot_ledger_sequence,
            total_distributed_hash: commitment.total_distributed_hash.clone(),
            committed_at: commitment.committed_at,
        }
        .publish(&env);

        Ok(())
    }

    fn get_commitment(
        env: Env,
        corporate_action_id: BytesN<32>,
    ) -> Option<DistributionCommitment> {
        storage::get_commitment(&env, &corporate_action_id)
    }

    fn verify_commitment(
        env: Env,
        corporate_action_id: BytesN<32>,
        provided_hash: BytesN<32>,
    ) -> bool {
        match storage::get_commitment(&env, &corporate_action_id) {
            Some(commitment) => commitment.total_distributed_hash == provided_hash,
            None => false,
        }
    }
}
