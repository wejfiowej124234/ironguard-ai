# 🦀 IronGuard AI Development Guide

## 🚀 Quick Start (Day 1 Morning)

```bash
# 1. Verify Rust installation
rustc --version  # Should be >= 1.75

# 2. Clone repository
cd /path/to/ironguard-ai

# 3. Build all crates
cargo build --all

# 4. Run tests
cargo test --all

# 5. Check code quality
cargo fmt --all
cargo clippy --all
```

## 📂 Project Structure Overview

```
ironguard-ai/
├── crates/
│   ├── common/          → Shared types (Day 1)
│   ├── offensive-ai/    → Attack AI (Day 2-3)
│   ├── defensive-ai/    → Defense AI (Day 4)
│   └── self-play/       → Training arena (Day 5-6)
│
├── examples/            → Usage demos (Day 7)
├── benches/             → Performance tests (Day 12)
├── tests/               → Integration tests
├── configs/             → Configuration files
├── docs/                → Documentation
├── models/              → Saved models (gitignored)
└── logs/                → Training logs (gitignored)
```

## 🎯 Development Workflow (Daily)

### **Morning Routine**
```bash
# 1. Sync with remote
git pull origin main

# 2. Check dependencies
cargo update --workspace

# 3. Run tests
cargo test --all
```

### **Coding Session**
```bash
# 1. Create feature branch
git checkout -b feature/day1-common-types

# 2. Code with auto-rebuild
cargo watch -x check -x test

# 3. Commit frequently
git add .
git commit -m "feat(common): implement AttackType enum"
```

### **Evening Routine**
```bash
# 1. Format code
cargo fmt --all

# 2. Lint check
cargo clippy --all -- -D warnings

# 3. Run all tests
cargo test --all

# 4. Push changes
git push origin feature/day1-common-types

# 5. Update daily log
echo "Day 1: Completed common types" >> logs/daily.log
```

## 📝 Coding Standards

### **Naming Conventions**
- Types: `PascalCase` (e.g., `AttackAgent`, `DQNNetwork`)
- Functions: `snake_case` (e.g., `select_attack`, `compute_rewards`)
- Constants: `SCREAMING_SNAKE_CASE` (e.g., `MAX_EPISODES`)
- Files: `snake_case.rs` (e.g., `attack_library.rs`)

### **Documentation**
```rust
/// Public API documentation (required)
/// 
/// # Examples
/// ```
/// let agent = AttackAgent::new(device);
/// ```
pub fn public_function() {}

// Private function comments (optional)
fn private_function() {}
```

### **Error Handling**
```rust
// Use Result for fallible operations
pub fn risky_operation() -> Result<T, Error> {
    // ...
}

// Use Option for nullable values
pub fn find_item() -> Option<T> {
    // ...
}
```

### **Testing**
```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_function_name() {
        // Arrange
        let input = setup();
        
        // Act
        let result = function_under_test(input);
        
        // Assert
        assert_eq!(result, expected);
    }
}
```

## 🔧 Useful Commands

### **Development**
```bash
# Watch mode (auto-rebuild on save)
cargo watch -x check -x test -x run

# Build specific crate
cargo build -p offensive-ai

# Test specific crate
cargo test -p common

# Run example
cargo run --example train

# Check without building
cargo check --all
```

### **Performance**
```bash
# Release build (optimized)
cargo build --release

# Benchmarks
cargo bench

# Flamegraph profiling
cargo flamegraph --example train

# Check binary size
cargo bloat --release
```

### **Quality**
```bash
# Format code
cargo fmt --all

# Lint
cargo clippy --all

# Security audit
cargo audit

# Code coverage
cargo tarpaulin --out Html
```

## 📊 Module Dependencies

```
common (no deps)
   ↑
   ├─→ offensive-ai
   ├─→ defensive-ai
   └─→ self-play
           ↑
           ├─→ offensive-ai
           └─→ defensive-ai
```

**Dependency Rules**:
- ✅ `common` has NO dependencies on other crates
- ✅ `offensive-ai` and `defensive-ai` are independent
- ✅ `self-play` depends on all others
- ❌ NO circular dependencies

## 🎯 Day-by-Day Tasks

### **Day 1: Common Types**
- [ ] Implement `AttackType` enum
- [ ] Implement `DefenseAction` enum
- [ ] Implement `WalletState` struct
- [ ] Implement `to_features()` method
- [ ] Write unit tests
- [ ] Achieve 100% test coverage

### **Day 2: DQN Network**
- [ ] Implement `DQNNetwork` struct
- [ ] Implement `forward()` method
- [ ] Implement `ε-greedy` selection
- [ ] Write unit tests
- [ ] Benchmark inference (<1ms target)

### **Day 3: Attack Agent**
- [ ] Implement `AttackAgent` struct
- [ ] Implement `select_attack()` method
- [ ] Implement `learn()` method
- [ ] Write unit tests

### **Day 4: Defense Agent**
- [ ] Implement `DefenseAgent` struct
- [ ] Implement `select_defense()` method
- [ ] Implement `predict_threat()` method
- [ ] Write unit tests

### **Day 5: Sandbox**
- [ ] Implement `SimpleSandbox` struct
- [ ] Implement 6 attack simulations
- [ ] Implement `battle()` method
- [ ] Write unit tests

### **Day 6: Training Arena**
- [ ] Implement `SelfPlayArena` struct
- [ ] Implement `train_episode()` method
- [ ] Implement reward computation
- [ ] Write unit tests

### **Day 7: First Training**
- [ ] Complete training script
- [ ] Run 100 episodes
- [ ] Debug and fix issues
- [ ] Document results

## 💡 Best Practices

### **Code Quality**
- Write tests FIRST (TDD)
- Keep functions small (<50 lines)
- Use meaningful variable names
- Add TODO comments with task references

### **Performance**
- Use `&` references instead of cloning
- Prefer stack allocation over heap
- Use `const` for compile-time values
- Profile before optimizing

### **Safety**
- Minimize `unsafe` code
- Use `clippy` to catch issues
- Handle all `Result` and `Option` types
- Write property tests for critical functions

---

**Last Updated**: November 12, 2025  
**Ready for**: Day 1 development

