# IronGuard-AI

An AI-based security layer for blockchain wallet applications using reinforcement learning.

## Overview

IronGuard-AI uses Deep Q-Network (DQN) reinforcement learning to detect potential security threats in blockchain wallet interactions through adversarial self-play training.

## Features

- Threat detection using DQN reinforcement learning
- Adversarial self-play training (red team vs blue team)
- Support for common attack vectors (phishing, malicious contracts, etc.)
- Integration with blockchain wallet applications
- Low latency inference (<10ms)

## Architecture

```
┌─────────────────┐
│  Wallet App     │
└────────┬────────┘
         ↓
┌─────────────────┐
│  IronGuard-AI   │
│  ├─ DQN Model   │
│  ├─ Inference   │
│  └─ Detection   │
└─────────────────┘
```

## Technology Stack

- **Language**: Rust
- **ML Framework**: Custom DQN implementation
- **Training**: Self-play reinforcement learning
- **Deployment**: WASM for web integration

## Project Structure

```
ironguard-ai/
├── crates/
│   ├── common/         # Shared types and utilities
│   ├── offensive-ai/   # Attack agent (red team)
│   ├── defensive-ai/   # Defense agent (blue team)
│   └── self-play/      # Training framework
├── configs/            # Training configurations
├── examples/           # Usage examples
└── tests/              # Integration tests
```

## Quick Start

### Prerequisites
- Rust 1.75+
- 4GB+ RAM for training

### Training

```bash
# Clone repository
git clone https://github.com/DarkCrab-Rust/ironguard-ai.git
cd ironguard-ai

# Run self-play training
cargo run --release --example self_play

# Results will be saved to models/
```

### Inference

```rust
use ironguard_ai::InferenceEngine;

let engine = InferenceEngine::load("models/best_defender.bin")?;
let threat_score = engine.evaluate(&wallet_state)?;

if threat_score > 0.7 {
    // High risk detected, take defensive action
}
```

## Training Process

The system uses adversarial self-play:

1. **Red Team (Attacker)**: Learns to find vulnerabilities
2. **Blue Team (Defender)**: Learns to detect and prevent attacks
3. **Self-Play**: Both agents improve through competition
4. **Result**: Defender achieves ~60% win rate after training

## Attack Types Supported

- Phishing URLs
- Malicious smart contracts
- Replay attacks
- Man-in-the-middle
- Social engineering
- And more...

## Defense Actions

- Block transaction
- Request additional verification
- Show security warning
- Allow with monitoring
- Escalate to manual review
- Safe execution

## Configuration

Training parameters in `configs/training.toml`:

```toml
[training]
episodes = 100000
learning_rate = 0.001
gamma = 0.95
epsilon_start = 1.0
epsilon_end = 0.01
```

## Testing

```bash
# Run all tests
cargo test --workspace

# Run with coverage
cargo tarpaulin --workspace --out Html
```

Current test coverage: 96%+

## Integration

### With Rust Backend

```rust
use ironguard_ai::ThreatDetector;

let detector = ThreatDetector::new()?;
let result = detector.check_transaction(&tx)?;

match result.risk_level {
    RiskLevel::Low => proceed(),
    RiskLevel::Medium => warn_user(),
    RiskLevel::High => block_transaction(),
}
```

### With Web Frontend (WASM)

```javascript
import init, { detect_threat } from './ironguard_ai.js';

await init();
const risk = detect_threat(transactionData);
if (risk > 0.7) {
  showWarning("High risk transaction detected");
}
```

## Performance

- Inference: <10ms per evaluation
- Memory: ~50MB loaded model
- Training: ~2 hours on modern CPU (100K episodes)

## Development Status

Currently in development. Not recommended for production use without additional testing.

## License

MIT License - see [LICENSE](LICENSE) for details

## Contributing

Contributions welcome via pull requests. Please include tests for new features.

## Related Projects

- **Backend API**: [Rust-Blockchain-Secure-Wallet](https://github.com/DarkCrab-Rust/Rust-Blockchain-Secure-Wallet)
- **Mobile DApp**: [IronLink-DApp](https://github.com/DarkCrab-Rust/IronLink-DApp)
- **Web Wallet**: [IronForge](https://github.com/DarkCrab-Rust/IronForge)

## Contact

GitHub Issues: https://github.com/DarkCrab-Rust/ironguard-ai/issues
