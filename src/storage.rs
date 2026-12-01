use soroban_sdk::{Address, BytesN, Env};

use crate::error::ContractError;
use crate::types::{DataKey, DistributionCommitment};

const INSTANCE_TTL_THRESHOLD: u32 = 17_280; // ~1 day of ledgers
const INSTANCE_TTL_EXTEND_TO: u32 = 518_400; // ~30 days of ledgers
const PERSISTENT_TTL_THRESHOLD: u32 = 17_280;
const PERSISTENT_TTL_EXTEND_TO: u32 = 3_110_400; // ~180 days of ledgers

pub fn bump_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_TTL_THRESHOLD, INSTANCE_TTL_EXTEND_TO);
}

pub fn has_admin(env: &Env) -> bool {
    env.storage().instance().has(&DataKey::Admin)
}

pub fn get_admin(env: &Env) -> Result<Address, ContractError> {
    env.storage()
        .instance()
        .get(&DataKey::Admin)
        .ok_or(ContractError::NotInitialized)
}

pub fn set_admin(env: &Env, admin: &Address) {
    env.storage().instance().set(&DataKey::Admin, admin);
    bump_instance(env);
}

pub fn get_operator(env: &Env) -> Result<Address, ContractError> {
    env.storage()
        .instance()
        .get(&DataKey::Operator)
        .ok_or(ContractError::NotInitialized)
}

pub fn set_operator(env: &Env, operator: &Address) {
    env.storage().instance().set(&DataKey::Operator, operator);
    bump_instance(env);
}

pub fn has_commitment(env: &Env, corporate_action_id: &BytesN<32>) -> bool {
    env.storage()
        .persistent()
        .has(&DataKey::Commitment(corporate_action_id.clone()))
}

pub fn get_commitment(
    env: &Env,
    corporate_action_id: &BytesN<32>,
) -> Option<DistributionCommitment> {
    let key = DataKey::Commitment(corporate_action_id.clone());
    let val = env.storage().persistent().get(&key);
    if val.is_some() {
        env.storage()
            .persistent()
            .extend_ttl(&key, PERSISTENT_TTL_THRESHOLD, PERSISTENT_TTL_EXTEND_TO);
    }
    val
}

pub fn set_commitment(
    env: &Env,
    corporate_action_id: &BytesN<32>,
    commitment: &DistributionCommitment,
) {
    let key = DataKey::Commitment(corporate_action_id.clone());
    env.storage().persistent().set(&key, commitment);
    env.storage()
        .persistent()
        .extend_ttl(&key, PERSISTENT_TTL_THRESHOLD, PERSISTENT_TTL_EXTEND_TO);
}

pub fn get_commitment_count(env: &Env) -> u64 {
    env.storage()
        .instance()
        .get(&DataKey::CommitmentCount)
        .unwrap_or(0u64)
}

pub fn increment_commitment_count(env: &Env) -> u64 {
    let next = get_commitment_count(env).saturating_add(1);
    env.storage()
        .instance()
        .set(&DataKey::CommitmentCount, &next);
    bump_instance(env);
    next
}
