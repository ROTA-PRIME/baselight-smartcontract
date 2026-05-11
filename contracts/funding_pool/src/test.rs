#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{Client as TokenClient, StellarAssetClient},
    Address, Env, Symbol,
};

fn setup_env() -> (Env, Address, Address, Symbol) {
    let env = Env::default();
    env.mock_all_auths();

    let maintainer = Address::generate(&env);
    let funder = Address::generate(&env);
    let project_id = Symbol::new(&env, "proj1");

    (env, maintainer, funder, project_id)
}

fn create_xlm_token(env: &Env, admin: &Address) -> Address {
    let token_id = env.register_stellar_asset_contract_v2(admin.clone());
    token_id.address()
}

fn mint_xlm(env: &Env, token: &Address, admin: &Address, to: &Address, amount: i128) {
    StellarAssetClient::new(env, token).mint(to, &amount);
    let _ = admin;
}

#[test]
fn test_create_pool() {
    let (env, maintainer, _funder, project_id) = setup_env();
    let contract_id = env.register_contract(None, FundingPoolContract);
    let client = FundingPoolContractClient::new(&env, &contract_id);

    let deadline = env.ledger().sequence() + 1000;
    client.create_pool(&project_id, &maintainer, &100i128, &deadline);

    let pool = client.get_pool(&project_id);
    assert_eq!(pool.goal_xlm, 100);
    assert_eq!(pool.raised_xlm, 0);
    assert_eq!(pool.status, types::PoolStatus::Open);
}

#[test]
#[should_panic(expected = "pool already exists")]
fn test_create_pool_duplicate() {
    let (env, maintainer, _funder, project_id) = setup_env();
    let contract_id = env.register_contract(None, FundingPoolContract);
    let client = FundingPoolContractClient::new(&env, &contract_id);

    let deadline = env.ledger().sequence() + 1000;
    client.create_pool(&project_id, &maintainer, &100i128, &deadline);
    client.create_pool(&project_id, &maintainer, &100i128, &deadline);
}

#[test]
fn test_fund_and_goal_met() {
    let (env, maintainer, funder, project_id) = setup_env();
    let admin = Address::generate(&env);
    let token = create_xlm_token(&env, &admin);

    // Mint enough XLM to the funder (in stroops: 100 XLM = 1_000_000_000 stroops)
    mint_xlm(&env, &token, &admin, &funder, 1_000_000_000);

    let contract_id = env.register_contract(None, FundingPoolContract);
    let client = FundingPoolContractClient::new(&env, &contract_id);

    let deadline = env.ledger().sequence() + 1000;
    client.create_pool(&project_id, &maintainer, &100i128, &deadline);
    client.fund(&funder, &project_id, &100i128);

    let pool = client.get_pool(&project_id);
    assert_eq!(pool.raised_xlm, 100);
    assert_eq!(pool.status, types::PoolStatus::GoalMet);
}

#[test]
fn test_refund_after_expiry() {
    let (env, maintainer, funder, project_id) = setup_env();
    let admin = Address::generate(&env);
    let token = create_xlm_token(&env, &admin);
    mint_xlm(&env, &token, &admin, &funder, 1_000_000_000);

    let contract_id = env.register_contract(None, FundingPoolContract);
    let client = FundingPoolContractClient::new(&env, &contract_id);

    let deadline = env.ledger().sequence() + 10;
    client.create_pool(&project_id, &maintainer, &1000i128, &deadline);
    client.fund(&funder, &project_id, &50i128);

    // Advance ledger past deadline
    env.ledger().with_mut(|l| l.sequence_number += 100);

    client.refund(&funder, &project_id);

    // Pool should now be expired and deposit zeroed
    let pool = client.get_pool(&project_id);
    assert_eq!(pool.status, types::PoolStatus::Expired);
}

#[test]
#[should_panic(expected = "pool has not expired")]
fn test_refund_before_expiry_fails() {
    let (env, maintainer, funder, project_id) = setup_env();
    let contract_id = env.register_contract(None, FundingPoolContract);
    let client = FundingPoolContractClient::new(&env, &contract_id);

    let deadline = env.ledger().sequence() + 1000;
    client.create_pool(&project_id, &maintainer, &1000i128, &deadline);

    client.refund(&funder, &project_id);
}
