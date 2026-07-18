use soroban_sdk::{contracttype, Address, String};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    LaunchCount,
    Launch(u32),
    Allocation(u32, Address), // (launch_id, contributor)
    Claimed(u32, Address),
    Paused,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct LaunchConfig {
    pub id: u32,
    pub creator: Address,
    pub token: Address,
    pub total_supply: i128,
    pub price_per_token: i128,    // in XLM stroops
    pub sale_token: Address,       // token accepted for payment
    pub start_ledger: u32,
    pub end_ledger: u32,
    pub min_contribution: i128,
    pub max_contribution: i128,
    pub total_raised: i128,
    pub finalized: bool,
    pub cancelled: bool,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct VestingSchedule {
    pub cliff_ledger: u32,
    pub vesting_end_ledger: u32,
    pub claimed_amount: i128,
}
