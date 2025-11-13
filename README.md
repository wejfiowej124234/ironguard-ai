# IronGuard-AI - AI Security Layer

> 🤖 AI-powered blockchain security using Deep Q-Network reinforcement learning

---

## 🌐 Iron Blockchain Wallet Ecosystem

| # | Project | Description | Repository |
|---|---------|-------------|------------|
| 1️⃣ | **IronCore** | 🎯 钱包后端 - Backend API Server | [→ Visit](https://github.com/wejfiowej124234/IronCore) |
| 2️⃣ | **IronForge** | 🌐 前端钱包 - Web Wallet | [→ Visit](https://github.com/wejfiowej124234/IronForge) |
| 3️⃣ | **IronLink-DApp** | 📱 移动端 - Mobile DApp Wallet | [→ Visit](https://github.com/wejfiowej124234/IronLink-DApp) |
| 4️⃣ | **IronGuard-AI** | 🤖 AI安全 - AI Security Layer | 👉 **[You are here]** |
| 5️⃣ | **IronVault-XR** | 🥽 智能眼镜 - AR/VR Wallet | [→ Visit](https://github.com/wejfiowej124234/IronVault-XR) |
| 6️⃣ | **Attack-Defense** | ⚔️ 攻防知识库 - Security Knowledge Base | [→ Visit](https://github.com/wejfiowej124234/Attack-Defense) |

---

## Overview

IronGuard-AI uses Deep Q-Network (DQN) reinforcement learning to detect potential security threats in blockchain wallet interactions through adversarial self-play training.

## Features

- **Threat Detection**: Real-time security threat identification using DQN
- **Adversarial Training**: Red team vs blue team self-play learning
- **Attack Coverage**: Protection against [77+ attack types](https://github.com/wejfiowej124234/Attack-Defense)
- **Low Latency**: <10ms inference time
- **WASM Integration**: Browser deployment support
- **Continuous Learning**: Model improves through adversarial competition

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
git clone https://github.com/wejfiowej124234/ironguard-ai.git
cd ironguard-ai

# Run self-play training
cargo run --release --example train

# Results will be saved to models/
```

### Inference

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

## Training Process

The system uses adversarial self-play:

1. **Red Team (Attacker)**: Learns to find vulnerabilities
2. **Blue Team (Defender)**: Learns to detect and prevent attacks
3. **Self-Play**: Both agents improve through competition
4. **Result**: Defender achieves ~60% win rate after training

## Attack Types Supported

See [Attack-Defense Knowledge Base](https://github.com/wejfiowej124234/Attack-Defense) for complete list:

- Phishing URLs
- Malicious smart contracts
- Replay attacks
- Man-in-the-middle
- Social engineering
- And 72+ more attack types...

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

### With IronCore Backend

```rust
use ironguard_ai::ThreatDetector;

let detector = ThreatDetector::new()?;
let result = detector.check_transaction(&tx)?;
```

### With IronForge (WASM)

```javascript
import init, { detect_threat } from './ironguard_ai.js';

await init();
const risk = detect_threat(transactionData);
if (risk > 0.7) {
  showWarning("High risk transaction detected");
}
```

## Performance

- **Inference**: <10ms per evaluation
- **Memory**: ~50MB loaded model
- **Training**: ~2 hours on modern CPU (100K episodes)

## Development Status

Currently in development. Not recommended for production use without additional testing.

## License

MIT License - see [LICENSE](LICENSE) for details

## Contributing

Contributions welcome via pull requests. Please include tests for new features.

## Contact

- Issues: https://github.com/wejfiowej124234/ironguard-ai/issues
- Repository: https://github.com/wejfiowej124234/ironguard-ai

---

**Built with ❤️ to secure Web3**
