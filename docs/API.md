# IronGuard AI - API Documentation

## Overview

IronGuard AI provides a modular API for training and deploying adversarial AI agents for Web3 wallet security.

---

## Crate: `common`

Core types and utilities shared across all crates.

### Types

#### `AttackType`

Enumeration of attack methods.

```rust
pub enum AttackType {
    Reentrancy,
    FlashLoan,
    FrontRunning,
    PhishingSignature,
    UnlimitedApproval,
    ClipboardHijack,
}
```

#### `DefenseAction`

Enumeration of defense actions.

```rust
pub enum DefenseAction {
    BlockTransaction,
    Require2FA,
    LimitAmount,
    DelayExecution,
    RequireMultiSig,
    WarnUser,
}
```

#### `WalletState`

Represents the state of a wallet for AI decision-making.

```rust
pub struct WalletState {
    pub balance: f64,
    pub gas_price: f64,
    pub value: f64,
    pub contract_interaction: bool,
    pub recent_tx_count: u32,
    pub approval_count: u32,
    pub to_address_age: u32,
    pub to_address_is_contract: bool,
}
```

### Error Handling

#### `Error`

Unified error type for all operations.

```rust
pub enum Error {
    TrainingError(String),
    InferenceError(String),
    ModelLoadError(String),
    ConfigError(String),
    // ... more variants
}
```

#### `Result<T>`

Type alias for results: `std::result::Result<T, Error>`

### Configuration

#### `TrainingConfig`

Configuration for training adversarial agents.

```rust
pub struct TrainingConfig {
    pub episodes: usize,
    pub epsilon_start: f32,
    pub epsilon_min: f32,
    pub epsilon_decay: f32,
    pub learning_rate: f32,
    pub batch_size: usize,
    pub gamma: f32,
    pub target_update_freq: usize,
    pub replay_capacity: usize,
}
```

**Example:**

```rust
use common::TrainingConfig;

// Load from file
let config = TrainingConfig::from_file("configs/training.toml")?;

// Or use defaults
let config = TrainingConfig::default();
```

### Traits

#### `Agent`

Interface for AI agents (attack and defense).

```rust
pub trait Agent {
    fn select_action(&self, state: &WalletState) -> usize;
    fn learn(&mut self, reward: f32);
    fn epsilon(&self) -> f32;
    fn set_epsilon(&mut self, epsilon: f32);
}
```

#### `SaveableModel`

Interface for models that can be persisted.

```rust
pub trait SaveableModel {
    fn save(&self, path: &str) -> Result<()>;
    fn load(path: &str) -> Result<Self> where Self: Sized;
}
```

---

## Crate: `offensive-ai`

Red Team AI for attack simulation.

### Types

#### `AttackAgent`

DQN-based attack agent.

```rust
pub struct AttackAgent {
    // Implementation details hidden
}
```

**Usage:**

```rust
use offensive_ai::AttackAgent;
use common::WalletState;

let mut agent = AttackAgent::new(device);
let state = WalletState::default();

// Select attack
let attack = agent.select_action(&state);

// Update based on reward
agent.learn(10.0);
```

---

## Crate: `defensive-ai`

Blue Team AI for defense.

### Types

#### `DefenseAgent`

DQN-based defense agent.

```rust
pub struct DefenseAgent {
    // Implementation details hidden
}
```

**Usage:**

```rust
use defensive_ai::DefenseAgent;
use common::WalletState;

let mut agent = DefenseAgent::new(device);
let state = WalletState::default();

// Select defense
let defense = agent.select_action(&state);

// Update based on reward
agent.learn(10.0);
```

---

## Crate: `self-play`

Training arena for adversarial self-play.

### Types

#### `Trainer`

Orchestrates training between attack and defense agents.

```rust
pub struct Trainer {
    // Implementation details hidden
}
```

**Usage:**

```rust
use self_play::Trainer;
use common::TrainingConfig;

let config = TrainingConfig::default();
let mut trainer = Trainer::new(device);

// Train for N episodes
trainer.train(config.episodes);
```

#### `SimpleSandbox`

Sandbox environment for simulating battles.

```rust
pub struct SimpleSandbox {
    // Implementation details hidden
}
```

---

## Feature Flags

### `offensive-ai`

- `training` (default): Full attack library for training
- `inference`: Minimal detection only (production safe)
- `advanced-attacks`: 100+ attack variants (MVP 2.0)

### `defensive-ai`

- `training` (default): Full training capabilities
- `inference`: Optimized for production
- `llm`: LLM-enhanced code understanding (MVP 2.0)

### `self-play`

- `training` (default): Full training capabilities
- `metrics`: Detailed metrics collection
- `parallel`: Multi-threaded training

---

## Examples

### Training

```bash
cargo run --example train
```

### Defense Demo

```bash
cargo run --example defend_transaction
```

### Custom Training

```rust
use common::{TrainingConfig, WalletState};
use self_play::Trainer;

fn main() -> common::Result<()> {
    // Load configuration
    let config = TrainingConfig::from_file("my_config.toml")?;
    
    // Create trainer
    let device = Default::default();
    let mut trainer = Trainer::new(device);
    
    // Train
    trainer.train(config.episodes);
    
    Ok(())
}
```

---

## Performance Targets

| Metric | Target |
|--------|--------|
| Inference latency | < 1ms |
| Memory usage | < 100MB |
| Accuracy | > 85% |
| Defender win rate | > 60% |

---

## Further Reading

- [Architecture Overview](ARCHITECTURE.md)
- [Development Guide](../DEVELOPMENT_GUIDE.md)
- [Contributing](CONTRIBUTING.md)

