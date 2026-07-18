use soroban_sdk::{Address, Env};
use crate::errors::LaunchpadError;
use crate::storage::DataKey;

pub fn set_admin(env: &Env, admin: &Address) {
    env.storage().instance().set(&DataKey::Admin, admin);
}

pub fn get_admin(env: &Env) -> Result<Address, LaunchpadError> {
    env.storage()
        .instance()
        .get(&DataKey::Admin)
        .ok_or(LaunchpadError::NotInitialized)
}

pub fn require_admin(env: &Env) -> Result<(), LaunchpadError> {
    let admin = get_admin(env)?;
    admin.require_auth();
    Ok(())
}
