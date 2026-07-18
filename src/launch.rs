use soroban_sdk::{contract, contractimpl, token, Address, Env};

use crate::{
    admin,
    errors::LaunchpadError,
    events,
    storage::{DataKey, LaunchConfig, VestingSchedule},
    vesting,
};

#[contract]
pub struct LaunchpadContract;

#[contractimpl]
impl LaunchpadContract {
    /// Initialize the launchpad with an admin address.
    pub fn initialize(env: Env, admin: Address) -> Result<(), LaunchpadError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(LaunchpadError::AlreadyInitialized);
        }
        admin::set_admin(&env, &admin);
        env.storage().instance().set(&DataKey::LaunchCount, &0u32);
        env.storage().instance().set(&DataKey::Paused, &false);
        Ok(())
    }

    /// Create a new token launch.
    pub fn create_launch(
        env: Env,
        creator: Address,
        token: Address,
        total_supply: i128,
        price_per_token: i128,
        sale_token: Address,
        start_ledger: u32,
        end_ledger: u32,
        min_contribution: i128,
        max_contribution: i128,
    ) -> Result<u32, LaunchpadError> {
        creator.require_auth();
        Self::require_not_paused(&env)?;

        if total_supply <= 0 || price_per_token <= 0 {
            return Err(LaunchpadError::ZeroAmount);
        }
        if end_ledger <= start_ledger {
            return Err(LaunchpadError::InvalidLedgerRange);
        }
        if min_contribution > max_contribution {
            return Err(LaunchpadError::BelowMinContribution);
        }

        let launch_id: u32 = env
            .storage()
            .instance()
            .get(&DataKey::LaunchCount)
            .unwrap_or(0);

        // Transfer total token supply from creator to launchpad for escrow
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&creator, &env.current_contract_address(), &total_supply);

        let config = LaunchConfig {
            id: launch_id,
            creator: creator.clone(),
            token: token.clone(),
            total_supply,
            price_per_token,
            sale_token,
            start_ledger,
            end_ledger,
            min_contribution,
            max_contribution,
            total_raised: 0,
            finalized: false,
            cancelled: false,
        };

        env.storage().persistent().set(&DataKey::Launch(launch_id), &config);
        env.storage().instance().set(&DataKey::LaunchCount, &(launch_id + 1));

        events::launch_created(&env, launch_id, &creator, &token);
        Ok(launch_id)
    }

    /// Contribute to an active launch.
    pub fn contribute(
        env: Env,
        launch_id: u32,
        contributor: Address,
        amount: i128,
    ) -> Result<i128, LaunchpadError> {
        contributor.require_auth();
        Self::require_not_paused(&env)?;

        if amount <= 0 {
            return Err(LaunchpadError::ZeroAmount);
        }

        let mut config: LaunchConfig = env
            .storage()
            .persistent()
            .get(&DataKey::Launch(launch_id))
            .ok_or(LaunchpadError::LaunchNotFound)?;

        if config.cancelled {
            return Err(LaunchpadError::LaunchCancelled);
        }
        if config.finalized {
            return Err(LaunchpadError::LaunchAlreadyFinalized);
        }

        let now = env.ledger().sequence();
        if now < config.start_ledger || now > config.end_ledger {
            return Err(LaunchpadError::LaunchNotActive);
        }

        if amount < config.min_contribution {
            return Err(LaunchpadError::BelowMinContribution);
        }

        let existing: i128 = env
            .storage()
            .persistent()
            .get(&DataKey::Allocation(launch_id, contributor.clone()))
            .unwrap_or(0);

        if existing + amount > config.max_contribution {
            return Err(LaunchpadError::AboveMaxContribution);
        }

        // Calculate tokens to allocate
        let tokens_allocated = amount
            .checked_div(config.price_per_token)
            .ok_or(LaunchpadError::ArithmeticError)?;

        if config.total_raised + amount > config.total_supply
            .checked_mul(config.price_per_token)
            .ok_or(LaunchpadError::ArithmeticError)?
        {
            return Err(LaunchpadError::InsufficientTokenSupply);
        }

        // Transfer sale token from contributor to launchpad
        let sale_token_client = token::Client::new(&env, &config.sale_token);
        sale_token_client.transfer(&contributor, &env.current_contract_address(), &amount);

        config.total_raised += amount;
        env.storage().persistent().set(&DataKey::Launch(launch_id), &config);
        env.storage().persistent().set(
            &DataKey::Allocation(launch_id, contributor.clone()),
            &(existing + amount),
        );

        events::contributed(&env, launch_id, &contributor, amount);
        Ok(tokens_allocated)
    }

    /// Finalize a completed launch. Creator receives the raised funds.
    pub fn finalize_launch(env: Env, launch_id: u32) -> Result<(), LaunchpadError> {
        let mut config: LaunchConfig = env
            .storage()
            .persistent()
            .get(&DataKey::Launch(launch_id))
            .ok_or(LaunchpadError::LaunchNotFound)?;

        config.creator.require_auth();

        if config.cancelled {
            return Err(LaunchpadError::LaunchCancelled);
        }
        if config.finalized {
            return Err(LaunchpadError::LaunchAlreadyFinalized);
        }
        if env.ledger().sequence() <= config.end_ledger {
            return Err(LaunchpadError::SaleNotEnded);
        }

        // Transfer raised funds to creator
        let sale_token_client = token::Client::new(&env, &config.sale_token);
        sale_token_client.transfer(
            &env.current_contract_address(),
            &config.creator,
            &config.total_raised,
        );

        config.finalized = true;
        env.storage().persistent().set(&DataKey::Launch(launch_id), &config);

        events::finalized(&env, launch_id, config.total_raised);
        Ok(())
    }

    /// Cancel a launch before it ends. Returns tokens to creator.
    pub fn cancel_launch(env: Env, launch_id: u32) -> Result<(), LaunchpadError> {
        let mut config: LaunchConfig = env
            .storage()
            .persistent()
            .get(&DataKey::Launch(launch_id))
            .ok_or(LaunchpadError::LaunchNotFound)?;

        config.creator.require_auth();

        if config.finalized {
            return Err(LaunchpadError::LaunchAlreadyFinalized);
        }
        if config.cancelled {
            return Err(LaunchpadError::LaunchCancelled);
        }

        // Return unsold tokens to creator
        let token_client = token::Client::new(&env, &config.token);
        token_client.transfer(
            &env.current_contract_address(),
            &config.creator,
            &config.total_supply,
        );

        config.cancelled = true;
        env.storage().persistent().set(&DataKey::Launch(launch_id), &config);

        events::cancelled(&env, launch_id);
        Ok(())
    }

    /// Claim purchased tokens after a finalized launch (with optional vesting).
    pub fn claim_tokens(
        env: Env,
        launch_id: u32,
        claimant: Address,
        cliff_ledger: u32,
        vesting_end_ledger: u32,
    ) -> Result<i128, LaunchpadError> {
        claimant.require_auth();

        let config: LaunchConfig = env
            .storage()
            .persistent()
            .get(&DataKey::Launch(launch_id))
            .ok_or(LaunchpadError::LaunchNotFound)?;

        if !config.finalized {
            return Err(LaunchpadError::LaunchAlreadyFinalized);
        }

        let paid: i128 = env
            .storage()
            .persistent()
            .get(&DataKey::Allocation(launch_id, claimant.clone()))
            .unwrap_or(0);

        if paid == 0 {
            return Err(LaunchpadError::AlreadyClaimed);
        }

        let total_tokens = paid
            .checked_div(config.price_per_token)
            .ok_or(LaunchpadError::ArithmeticError)?;

        let schedule_key = DataKey::Claimed(launch_id, claimant.clone());
        let mut schedule: VestingSchedule = env
            .storage()
            .persistent()
            .get(&schedule_key)
            .unwrap_or(VestingSchedule {
                cliff_ledger,
                vesting_end_ledger,
                claimed_amount: 0,
            });

        let unlocked = vesting::unlocked_amount(&env, total_tokens, &schedule)?;
        let claimable = unlocked - schedule.claimed_amount;

        if claimable <= 0 {
            return Err(LaunchpadError::VestingNotMatured);
        }

        schedule.claimed_amount += claimable;
        env.storage().persistent().set(&schedule_key, &schedule);

        let token_client = token::Client::new(&env, &config.token);
        token_client.transfer(&env.current_contract_address(), &claimant, &claimable);

        events::claimed(&env, launch_id, &claimant, claimable);
        Ok(claimable)
    }

    /// Claim a refund if the launch was cancelled.
    pub fn claim_refund(
        env: Env,
        launch_id: u32,
        contributor: Address,
    ) -> Result<i128, LaunchpadError> {
        contributor.require_auth();

        let config: LaunchConfig = env
            .storage()
            .persistent()
            .get(&DataKey::Launch(launch_id))
            .ok_or(LaunchpadError::LaunchNotFound)?;

        if !config.cancelled {
            return Err(LaunchpadError::LaunchNotActive);
        }

        let paid: i128 = env
            .storage()
            .persistent()
            .get(&DataKey::Allocation(launch_id, contributor.clone()))
            .unwrap_or(0);

        if paid == 0 {
            return Err(LaunchpadError::AlreadyClaimed);
        }

        // Clear allocation so it can't be double-refunded
        env.storage()
            .persistent()
            .remove(&DataKey::Allocation(launch_id, contributor.clone()));

        let sale_token_client = token::Client::new(&env, &config.sale_token);
        sale_token_client.transfer(&env.current_contract_address(), &contributor, &paid);

        events::refunded(&env, launch_id, &contributor, paid);
        Ok(paid)
    }

    // --- Read-only queries ---

    pub fn get_launch(env: Env, launch_id: u32) -> Result<LaunchConfig, LaunchpadError> {
        env.storage()
            .persistent()
            .get(&DataKey::Launch(launch_id))
            .ok_or(LaunchpadError::LaunchNotFound)
    }

    pub fn get_allocation(env: Env, launch_id: u32, contributor: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Allocation(launch_id, contributor))
            .unwrap_or(0)
    }

    pub fn launch_count(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::LaunchCount).unwrap_or(0)
    }

    pub fn is_paused(env: Env) -> bool {
        env.storage().instance().get(&DataKey::Paused).unwrap_or(false)
    }

    // --- Admin ---

    pub fn pause(env: Env) -> Result<(), LaunchpadError> {
        admin::require_admin(&env)?;
        env.storage().instance().set(&DataKey::Paused, &true);
        Ok(())
    }

    pub fn unpause(env: Env) -> Result<(), LaunchpadError> {
        admin::require_admin(&env)?;
        env.storage().instance().set(&DataKey::Paused, &false);
        Ok(())
    }

    pub fn transfer_admin(env: Env, new_admin: Address) -> Result<(), LaunchpadError> {
        admin::require_admin(&env)?;
        admin::set_admin(&env, &new_admin);
        Ok(())
    }

    // --- Internal ---

    fn require_not_paused(env: &Env) -> Result<(), LaunchpadError> {
        let paused: bool = env.storage().instance().get(&DataKey::Paused).unwrap_or(false);
        if paused { Err(LaunchpadError::Paused) } else { Ok(()) }
    }
}
