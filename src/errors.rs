use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum LaunchpadError {
    NotInitialized = 1,
    AlreadyInitialized = 2,
    Unauthorized = 3,
    LaunchNotFound = 4,
    LaunchNotActive = 5,
    LaunchAlreadyFinalized = 6,
    LaunchCancelled = 7,
    SaleNotEnded = 8,
    BelowMinContribution = 9,
    AboveMaxContribution = 10,
    InsufficientTokenSupply = 11,
    AlreadyClaimed = 12,
    VestingNotMatured = 13,
    ArithmeticError = 14,
    Paused = 15,
    InvalidLedgerRange = 16,
    ZeroAmount = 17,
}
