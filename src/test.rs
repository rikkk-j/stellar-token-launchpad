#![cfg(test)]

use soroban_sdk::{testutils::Address as _, token, Address, Env};
use crate::{errors::LaunchpadError, launch::LaunchpadContract, launch::LaunchpadContractClient};

fn create_token<'a>(
    env: &Env,
    admin: &Address,
) -> (Address, token::Client<'a>, token::StellarAssetClient<'a>) {
    let id = env.register_stellar_asset_contract_v2(admin.clone()).address();
    (id.clone(), token::Client::new(env, &id), token::StellarAssetClient::new(env, &id))
}

struct Fixture<'a> {
    env: Env,
    pad: LaunchpadContractClient<'a>,
    project_token: token::Client<'a>,
    project_token_admin: token::StellarAssetClient<'a>,
    sale_token: token::Client<'a>,
    sale_token_admin: token::StellarAssetClient<'a>,
    admin: Address,
    creator: Address,
    alice: Address,
    bob: Address,
}

impl<'a> Fixture<'a> {
    fn new() -> Self {
        let env = Env::default();
        env.mock_all_auths();

        let admin = Address::generate(&env);
        let creator = Address::generate(&env);
        let alice = Address::generate(&env);
        let bob = Address::generate(&env);

        let (pt_addr, project_token, project_token_admin) = create_token(&env, &creator);
        let (st_addr, sale_token, sale_token_admin) = create_token(&env, &admin);

        // Mint project tokens to creator (for escrowing in launch)
        project_token_admin.mint(&creator, &1_000_000);
        // Mint sale tokens to contributors
        sale_token_admin.mint(&alice, &500_000);
        sale_token_admin.mint(&bob, &500_000);

        let pad_id = env.register(LaunchpadContract, ());
        let pad = LaunchpadContractClient::new(&env, &pad_id);
        pad.initialize(&admin);

        Fixture { env, pad, project_token, project_token_admin, sale_token, sale_token_admin, admin, creator, alice, bob }
    }

    fn advance(&self, n: u32) {
        self.env.ledger().with_mut(|l| l.sequence_number += n);
    }

    fn create_default_launch(&self) -> u32 {
        let now = self.env.ledger().sequence();
        self.pad.create_launch(
            &self.creator,
            &self.project_token.address,
            &100_000,      // total_supply
            &10,           // price: 10 sale tokens per project token
            &self.sale_token.address,
            &(now + 1),    // start next ledger
            &(now + 1000), // end
            &100,          // min contribution
            &50_000,       // max contribution
        )
    }
}

#[test]
fn test_initialize_sets_launch_count_zero() {
    let f = Fixture::new();
    assert_eq!(f.pad.launch_count(), 0);
}

#[test]
fn test_double_initialize_fails() {
    let f = Fixture::new();
    let result = f.pad.try_initialize(&f.admin);
    assert_eq!(result, Err(Ok(LaunchpadError::AlreadyInitialized)));
}

#[test]
fn test_create_launch_increments_count() {
    let f = Fixture::new();
    f.create_default_launch();
    assert_eq!(f.pad.launch_count(), 1);
}

#[test]
fn test_create_launch_escrows_tokens() {
    let f = Fixture::new();
    let before = f.project_token.balance(&f.creator);
    f.create_default_launch();
    let after = f.project_token.balance(&f.creator);
    assert_eq!(before - after, 100_000);
}

#[test]
fn test_contribute_within_bounds() {
    let f = Fixture::new();
    let id = f.create_default_launch();
    f.advance(2);
    let tokens = f.pad.contribute(&id, &f.alice, &1_000);
    assert_eq!(tokens, 100); // 1000 / 10 = 100 tokens
    assert_eq!(f.pad.get_allocation(&id, &f.alice), 1_000);
}

#[test]
fn test_contribute_below_minimum_fails() {
    let f = Fixture::new();
    let id = f.create_default_launch();
    f.advance(2);
    let result = f.pad.try_contribute(&id, &f.alice, &10);
    assert_eq!(result, Err(Ok(LaunchpadError::BelowMinContribution)));
}

#[test]
fn test_contribute_above_maximum_fails() {
    let f = Fixture::new();
    let id = f.create_default_launch();
    f.advance(2);
    let result = f.pad.try_contribute(&id, &f.alice, &60_000);
    assert_eq!(result, Err(Ok(LaunchpadError::AboveMaxContribution)));
}

#[test]
fn test_contribute_before_start_fails() {
    let f = Fixture::new();
    let id = f.create_default_launch();
    // Don't advance — still before start_ledger
    let result = f.pad.try_contribute(&id, &f.alice, &1_000);
    assert_eq!(result, Err(Ok(LaunchpadError::LaunchNotActive)));
}

#[test]
fn test_finalize_transfers_funds_to_creator() {
    let f = Fixture::new();
    let id = f.create_default_launch();
    f.advance(2);
    f.pad.contribute(&id, &f.alice, &10_000);
    f.advance(1000);
    let before = f.sale_token.balance(&f.creator);
    f.pad.finalize_launch(&id);
    let after = f.sale_token.balance(&f.creator);
    assert_eq!(after - before, 10_000);
}

#[test]
fn test_finalize_before_end_fails() {
    let f = Fixture::new();
    let id = f.create_default_launch();
    f.advance(2);
    f.pad.contribute(&id, &f.alice, &10_000);
    let result = f.pad.try_finalize_launch(&id);
    assert_eq!(result, Err(Ok(LaunchpadError::SaleNotEnded)));
}

#[test]
fn test_cancel_returns_tokens_to_creator() {
    let f = Fixture::new();
    let id = f.create_default_launch();
    let before = f.project_token.balance(&f.creator);
    f.pad.cancel_launch(&id);
    let after = f.project_token.balance(&f.creator);
    assert_eq!(after - before, 100_000);
}

#[test]
fn test_refund_on_cancelled_launch() {
    let f = Fixture::new();
    let id = f.create_default_launch();
    f.advance(2);
    f.pad.contribute(&id, &f.alice, &5_000);
    f.pad.cancel_launch(&id);
    let before = f.sale_token.balance(&f.alice);
    f.pad.claim_refund(&id, &f.alice);
    let after = f.sale_token.balance(&f.alice);
    assert_eq!(after - before, 5_000);
}

#[test]
fn test_pause_blocks_contributions() {
    let f = Fixture::new();
    let id = f.create_default_launch();
    f.advance(2);
    f.pad.pause();
    let result = f.pad.try_contribute(&id, &f.alice, &1_000);
    assert_eq!(result, Err(Ok(LaunchpadError::Paused)));
}

#[test]
fn test_is_paused_reflects_state() {
    let f = Fixture::new();
    assert!(!f.pad.is_paused());
    f.pad.pause();
    assert!(f.pad.is_paused());
    f.pad.unpause();
    assert!(!f.pad.is_paused());
}
