extern crate std;

use proptest::prelude::*;
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::{Address, BytesN, Env, Symbol};

use crate::error::ContractError;
use crate::types::DistributionCommitment;
use crate::{CapiraRegistryContract, CapiraRegistryContractClient};

fn setup_contract() -> (Env, CapiraRegistryContractClient<'static>, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(CapiraRegistryContract, ());
    let client = CapiraRegistryContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let operator = Address::generate(&env);
    client.initialize(&admin, &operator);
    (env, client, admin, operator)
}

#[test]
fn test_initialize_and_prevent_reinit() {
    let (env, client, admin, operator) = setup_contract();
    assert_eq!(client.get_admin(), admin);
    assert_eq!(client.get_operator(), operator);
    assert_eq!(client.get_commitment_count(), 0);

    let result = client.try_initialize(&admin, &operator);
    assert_eq!(result, Err(Ok(ContractError::AlreadyInitialized)));
    let _ = env;
}

#[test]
fn test_commit_get_and_verify_happy_path() {
    let (env, client, _, _) = setup_contract();
    env.ledger().set_timestamp(1_750_000_000);

    let action_id = BytesN::from_array(&env, &[7u8; 32]);
    let hash = BytesN::from_array(&env, &[0xAB; 32]);
    let commitment = DistributionCommitment {
        asset_code: Symbol::new(&env, "CAPNOTE1"),
        corporate_action_id: action_id.clone(),
        snapshot_ledger_sequence: 52_100_000,
        total_distributed_hash: hash.clone(),
        committed_at: 0, // should auto-populate from ledger timestamp
    };

    client.commit_distribution(&action_id, &commitment);
    assert_eq!(client.get_commitment_count(), 1);

    let stored = client.get_commitment(&action_id).expect("commitment must exist");
    assert_eq!(stored.asset_code, Symbol::new(&env, "CAPNOTE1"));
    assert_eq!(stored.snapshot_ledger_sequence, 52_100_000);
    assert_eq!(stored.total_distributed_hash, hash);
    assert_eq!(stored.committed_at, 1_750_000_000);

    assert!(client.verify_commitment(&action_id, &hash));

    let wrong_hash = BytesN::from_array(&env, &[0xCD; 32]);
    assert!(!client.verify_commitment(&action_id, &wrong_hash));

    let missing_action = BytesN::from_array(&env, &[9u8; 32]);
    assert!(!client.verify_commitment(&missing_action, &hash));
    assert_eq!(client.get_commitment(&missing_action), None);
}

#[test]
fn test_rejects_duplicate_commitment() {
    let (env, client, _, _) = setup_contract();
    let action_id = BytesN::from_array(&env, &[1u8; 32]);
    let commitment = DistributionCommitment {
        asset_code: Symbol::new(&env, "CP2026"),
        corporate_action_id: action_id.clone(),
        snapshot_ledger_sequence: 100,
        total_distributed_hash: BytesN::from_array(&env, &[2u8; 32]),
        committed_at: 1_750_000_001,
    };

    client.commit_distribution(&action_id, &commitment);
    let duplicate = client.try_commit_distribution(&action_id, &commitment);
    assert_eq!(duplicate, Err(Ok(ContractError::CommitmentAlreadyExists)));
}

#[test]
fn test_rejects_mismatched_action_id_and_invalid_inputs() {
    let (env, client, _, _) = setup_contract();
    let action_a = BytesN::from_array(&env, &[1u8; 32]);
    let action_b = BytesN::from_array(&env, &[2u8; 32]);
    let valid_hash = BytesN::from_array(&env, &[3u8; 32]);

    let mismatched = DistributionCommitment {
        asset_code: Symbol::new(&env, "BOND1"),
        corporate_action_id: action_b,
        snapshot_ledger_sequence: 500,
        total_distributed_hash: valid_hash.clone(),
        committed_at: 100,
    };
    assert_eq!(
        client.try_commit_distribution(&action_a, &mismatched),
        Err(Ok(ContractError::MismatchedActionId))
    );

    let zero_seq = DistributionCommitment {
        asset_code: Symbol::new(&env, "BOND1"),
        corporate_action_id: action_a.clone(),
        snapshot_ledger_sequence: 0,
        total_distributed_hash: valid_hash,
        committed_at: 100,
    };
    assert_eq!(
        client.try_commit_distribution(&action_a, &zero_seq),
        Err(Ok(ContractError::InvalidSnapshotSequence))
    );

    let zero_hash = DistributionCommitment {
        asset_code: Symbol::new(&env, "BOND1"),
        corporate_action_id: action_a.clone(),
        snapshot_ledger_sequence: 10,
        total_distributed_hash: BytesN::from_array(&env, &[0u8; 32]),
        committed_at: 100,
    };
    assert_eq!(
        client.try_commit_distribution(&action_a, &zero_hash),
        Err(Ok(ContractError::InvalidCommitmentHash))
    );
}

#[test]
fn test_operator_rotation() {
    let (env, client, _, _) = setup_contract();
    let new_operator = Address::generate(&env);
    client.set_operator(&new_operator);
    assert_eq!(client.get_operator(), new_operator);
}

#[test]
#[should_panic]
fn test_commit_requires_operator_auth() {
    let env = Env::default();
    let contract_id = env.register(CapiraRegistryContract, ());
    let client = CapiraRegistryContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let operator = Address::generate(&env);

    env.mock_all_auths();
    client.initialize(&admin, &operator);

    // Clear auth mocks so commit_distribution must fail auth check
    env.set_auths(&[]);
    let action_id = BytesN::from_array(&env, &[5u8; 32]);
    let commitment = DistributionCommitment {
        asset_code: Symbol::new(&env, "CAPNOTE"),
        corporate_action_id: action_id.clone(),
        snapshot_ledger_sequence: 42,
        total_distributed_hash: BytesN::from_array(&env, &[9u8; 32]),
        committed_at: 1_750_000_000,
    };
    client.commit_distribution(&action_id, &commitment);
}

// Technical PRD Section 10: Fuzz / property-based testing on commit_distribution and verify_commitment
proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn prop_commit_and_verify_roundtrip(
        action_bytes in any::<[u8; 32]>(),
        hash_bytes in any::<[u8; 32]>().prop_filter("non-zero hash", |h| h != &[0u8; 32]),
        other_hash_bytes in any::<[u8; 32]>(),
        ledger_seq in 1u32..u32::MAX,
        committed_at in 1u64..u64::MAX,
    ) {
        let (env, client, _, _) = setup_contract();
        let action_id = BytesN::from_array(&env, &action_bytes);
        let hash = BytesN::from_array(&env, &hash_bytes);
        let other_hash = BytesN::from_array(&env, &other_hash_bytes);

        let commitment = DistributionCommitment {
            asset_code: Symbol::new(&env, "CAPRWA"),
            corporate_action_id: action_id.clone(),
            snapshot_ledger_sequence: ledger_seq,
            total_distributed_hash: hash.clone(),
            committed_at,
        };

        client.commit_distribution(&action_id, &commitment);

        // Exact retrieval invariant
        let fetched = client.get_commitment(&action_id).unwrap();
        prop_assert_eq!(fetched, commitment.clone());

        // Verification matches iff hashes are identical
        prop_assert!(client.verify_commitment(&action_id, &hash));
        prop_assert_eq!(
            client.verify_commitment(&action_id, &other_hash),
            hash_bytes == other_hash_bytes
        );

        // Immutability invariant: second commit for same action_id always fails
        let dup = client.try_commit_distribution(&action_id, &commitment);
        prop_assert_eq!(dup, Err(Ok(ContractError::CommitmentAlreadyExists)));
    }
}
