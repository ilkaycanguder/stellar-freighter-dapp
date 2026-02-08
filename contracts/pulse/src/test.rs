#![cfg(test)]

use crate::{PulseContract, PulseContractClient};
use soroban_sdk::{symbol_short, Address, Env};

#[test]
fn test_record_and_get_pulse() {
    let env = Env::default();
    let contract_id = env.register(PulseContract, ());
    let client = PulseContractClient::new(&env, &contract_id);

    let user = Address::generate(&env);
    client.record_pulse(&user, &symbol_short!("ENERGIZED"));

    let pulse = client.get_pulse(&user).unwrap();
    assert_eq!(pulse, symbol_short!("ENERGIZED"));

    client.record_pulse(&user, &symbol_short!("LOW"));
    let pulse = client.get_pulse(&user).unwrap();
    assert_eq!(pulse, symbol_short!("LOW"));
}
