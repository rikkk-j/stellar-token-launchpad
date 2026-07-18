use soroban_sdk::{symbol_short, Address, Env};

pub fn launch_created(env: &Env, launch_id: u32, creator: &Address, token: &Address) {
    env.events().publish((symbol_short!("created"), launch_id), (creator, token));
}

pub fn contributed(env: &Env, launch_id: u32, contributor: &Address, amount: i128) {
    env.events().publish((symbol_short!("contrib"), launch_id), (contributor, amount));
}

pub fn finalized(env: &Env, launch_id: u32, total_raised: i128) {
    env.events().publish((symbol_short!("final"), launch_id), total_raised);
}

pub fn cancelled(env: &Env, launch_id: u32) {
    env.events().publish((symbol_short!("cancel"), launch_id), ());
}

pub fn claimed(env: &Env, launch_id: u32, claimant: &Address, amount: i128) {
    env.events().publish((symbol_short!("claimed"), launch_id), (claimant, amount));
}

pub fn refunded(env: &Env, launch_id: u32, contributor: &Address, amount: i128) {
    env.events().publish((symbol_short!("refund"), launch_id), (contributor, amount));
}
