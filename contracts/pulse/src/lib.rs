#![no_std]

use soroban_sdk::{contract, contractimpl, Env, Address, Symbol};

/// Stores the latest pulse (ENERGIZED, NEUTRAL, LOW) per user.
#[contract]
pub struct PulseContract;

#[contractimpl]
impl PulseContract {
    /// Records the caller's current pulse. Overwrites any previous value.
    pub fn record_pulse(env: Env, user: Address, pulse: Symbol) {
        env.storage().persistent().set(&user, &pulse);
        env.storage().persistent().extend_ttl(&user, 1000, 5000);
    }

    /// Returns the latest recorded pulse for a user, or None if none recorded.
    pub fn get_pulse(env: Env, user: Address) -> Option<Symbol> {
        env.storage().persistent().get(&user)
    }
}

#[cfg(test)]
mod test;
