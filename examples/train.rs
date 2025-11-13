//! Training example
//! 
//! Run with: cargo run --release --example train

use self_play::Trainer;
use burn::backend::NdArray;

fn main() {
    // Initialize logging
    tracing_subscriber::fmt::init();
    
    // Create trainer
    let device = Default::default();
    let mut trainer = Trainer::<NdArray<f32>>::new(device);
    
    // Train 100 episodes
    println!("🎮 Starting training: 100 episodes");
    trainer.train(100);
    
    println!("✅ Training complete!");
}

// TODO: Implement after Day 6

