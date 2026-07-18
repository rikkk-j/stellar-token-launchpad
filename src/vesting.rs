use soroban_sdk::Env;
use crate::errors::LaunchpadError;
use crate::storage::{DataKey, VestingSchedule};

/// Calculate how many tokens are currently unlocked for a contributor.
/// Linear vesting between cliff and vesting_end, with a hard cliff.
pub fn unlocked_amount(
    env: &Env,
    total_allocated: i128,
    schedule: &VestingSchedule,
) -> Result<i128, LaunchpadError> {
    let now = env.ledger().sequence();

    if now < schedule.cliff_ledger {
        return Ok(0);
    }

    if now >= schedule.vesting_end_ledger {
        return Ok(total_allocated);
    }

    let vesting_duration = (schedule.vesting_end_ledger - schedule.cliff_ledger) as i128;
    let elapsed = (now - schedule.cliff_ledger) as i128;

    total_allocated
        .checked_mul(elapsed)
        .ok_or(LaunchpadError::ArithmeticError)?
        .checked_div(vesting_duration)
        .ok_or(LaunchpadError::ArithmeticError)
}
