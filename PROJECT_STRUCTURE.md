# IronGuard AI Project Structure

## 📁 Directory Layout

```
ironguard-ai/
├── Cargo.toml                      # Workspace configuration
├── .gitignore                      # Git ignore rules
├── LICENSE                         # MIT License
├── README.md                       # Project overview (public)
├── rustfmt.toml                    # Code formatting config
├── .editorconfig                   # Editor settings
│
├── crates/                         # Workspace crates
│   ├── common/                     # Shared types (Day 1)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── types.rs           # AttackType, DefenseAction
│   │       ├── state.rs           # WalletState
│   │       └── result.rs          # BattleResult, EpisodeResult
│   │
│   ├── offensive-ai/               # Red Team AI (Day 2-3)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── dqn.rs             # DQN Network
│   │       ├── agent.rs           # Attack Agent
│   │       └── attack_library.rs  # 100+ attack methods
│   │
│   ├── defensive-ai/               # Blue Team AI (Day 4)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── dqn.rs             # DQN Network
│   │       ├── agent.rs           # Defense Agent
│   │       └── defense_library.rs # Defense strategies
│   │
│   └── self-play/                  # Training arena (Day 5-6)
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           ├── sandbox.rs         # WASM sandbox
│           ├── arena.rs           # Self-play arena
│           ├── trainer.rs         # Training orchestrator
│           └── replay.rs          # Experience replay
│
├── examples/                       # Usage examples (Day 7)
│   ├── train.rs                   # Training script
│   └── defend_transaction.rs      # Defense demo
│
├── benches/                        # Performance benchmarks (Day 12)
│   └── dqn_benchmark.rs
│
├── tests/                          # Integration tests
│   └── integration_test.rs
│
├── configs/                        # Configuration files
│   └── training.toml              # Training parameters
│
├── docs/                           # Documentation
│   └── ARCHITECTURE.md            # Architecture overview
│
├── models/                         # Saved models (gitignored)
│   └── .gitkeep
│
└── logs/                           # Training logs (gitignored)
    └── .gitkeep
```

## 🎯 Module Responsibilities

### **common**
- Shared data structures
- Type definitions
- No business logic
- Pure data + utils

### **offensive-ai**
- Attack agent (DQN)
- Attack library (100+ methods)
- Red team strategies
- Independent from defensive-ai

### **defensive-ai**
- Defense agent (DQN)
- Defense library
- Blue team strategies
- Independent from offensive-ai

### **self-play**
- Orchestrates battles
- Manages training loop
- Sandbox simulation
- Depends on both offensive and defensive

## 📅 Implementation Timeline

| Week | Focus | Crates |
|------|-------|--------|
| Week 1 | Core DQN | common, offensive-ai, defensive-ai |
| Week 2 | Training | self-play |
| Week 3 | Large-scale | All |
| Week 4 | Optimization | All |

## 🔧 Development Workflow

```bash
# Build all crates
cargo build --all

# Test all crates
cargo test --all

# Run specific crate tests
cargo test -p common
cargo test -p offensive-ai

# Run examples
cargo run --example train
cargo run --example defend_transaction

# Benchmarks
cargo bench

# Format code
cargo fmt --all

# Lint
cargo clippy --all
```

## 📊 Code Organization Principles

1. **Separation of Concerns**: Each crate has clear responsibility
2. **Minimal Dependencies**: common has no external deps
3. **Testability**: Each module has unit tests
4. **Documentation**: All public APIs documented
5. **Examples**: Demonstrate usage patterns

---

**Status**: ✅ Structure ready for Day 1 implementation

