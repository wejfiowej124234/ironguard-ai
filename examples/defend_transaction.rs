//! Example: Defend a transaction
//! 
//! Run with: cargo run --example defend_transaction

use defensive_ai::DefenseAgent;
use common::WalletState;
use burn::backend::NdArray;

fn main() {
    let device = Default::default();
    let agent = DefenseAgent::<NdArray<f32>>::new(device);
    
    let state = WalletState {
        balance: 10.0,
        gas_price: 50.0,
        value: 1.0,
        contract_interaction: false,
        recent_tx_count: 5,
        approval_count: 0,
        to_address_age: 100,
        to_address_is_contract: false,
    };
    
    let defense = agent.select_defense(&state);
    
    println!("✅ Defense action: {:?}", defense);
}

// TODO: Implement after Day 4

