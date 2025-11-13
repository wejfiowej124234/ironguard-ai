# Contributing to IronGuard AI

Thank you for your interest in contributing to IronGuard AI! 🦀⚔️🛡️

---

## Getting Started

### Prerequisites

- Rust 1.75 or higher
- Git
- Basic understanding of reinforcement learning (helpful but not required)

### Setup

1. Fork the repository
2. Clone your fork:
   ```bash
   git clone https://github.com/YOUR_USERNAME/ironguard-ai.git
   cd ironguard-ai
   ```
3. Run setup script:
   ```bash
   ./scripts/setup.sh
   ```

---

## Development Workflow

### 1. Create a Branch

```bash
git checkout -b feature/your-feature-name
```

### 2. Make Changes

Follow our coding standards (see below).

### 3. Run Tests

```bash
./scripts/test-all.sh
```

This script runs:
- Code formatting check
- Clippy (linter)
- All tests
- Documentation tests

### 4. Commit Changes

```bash
git add .
git commit -m "feat: add your feature"
```

We follow [Conventional Commits](https://www.conventionalcommits.org/):
- `feat:` - New feature
- `fix:` - Bug fix
- `docs:` - Documentation changes
- `test:` - Test additions/changes
- `refactor:` - Code refactoring
- `perf:` - Performance improvements

### 5. Push and Create PR

```bash
git push origin feature/your-feature-name
```

Then create a Pull Request on GitHub.

---

## Coding Standards

### Rust Style

We follow the official Rust style guide:

```bash
# Format code
cargo fmt --all

# Check with clippy
cargo clippy --all -- -D warnings
```

### Documentation

- All public APIs must have doc comments
- Include examples in doc comments
- Use `///` for public items, `//` for internal comments

Example:

```rust
/// Select an action based on the current wallet state
/// 
/// # Arguments
/// * `state` - The current wallet state
/// 
/// # Returns
/// The index of the selected action (0-5)
/// 
/// # Examples
/// ```
/// use common::WalletState;
/// let state = WalletState::default();
/// let action = agent.select_action(&state);
/// ```
pub fn select_action(&self, state: &WalletState) -> usize {
    // ...
}
```

### Testing

- Write unit tests for all new functions
- Add integration tests for complex features
- Aim for > 80% code coverage

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_your_function() {
        // Arrange
        let input = setup();
        
        // Act
        let result = your_function(input);
        
        // Assert
        assert_eq!(result, expected);
    }
}
```

### Error Handling

- Use `Result<T>` for fallible operations
- Provide meaningful error messages
- Use `common::Error` for cross-crate errors

```rust
use common::{Result, Error};

pub fn risky_operation() -> Result<T> {
    // ... do work
    if something_wrong {
        return Err(Error::TrainingError("Detailed message".to_string()));
    }
    Ok(result)
}
```

---

## Project Structure

```
ironguard-ai/
├── crates/
│   ├── common/          # Shared types and utilities
│   ├── offensive-ai/    # Attack AI (Red Team)
│   ├── defensive-ai/    # Defense AI (Blue Team)
│   └── self-play/       # Training arena
├── examples/            # Usage examples
├── tests/               # Integration tests
├── benches/             # Performance benchmarks
├── docs/                # Documentation
└── scripts/             # Development scripts
```

---

## What to Contribute

### Good First Issues

- Documentation improvements
- Test coverage
- Bug fixes
- Performance optimizations

### Feature Contributions

Before working on major features:
1. Open an issue to discuss the feature
2. Get approval from maintainers
3. Follow the development plan if exists

### Areas We Need Help With

- [ ] Additional attack types
- [ ] Defense strategies
- [ ] Performance optimizations
- [ ] Documentation
- [ ] Test coverage
- [ ] Benchmarks

---

## Code Review Process

1. **Automated Checks**: Your PR must pass all CI checks
2. **Peer Review**: At least one maintainer will review
3. **Feedback**: Address review comments
4. **Approval**: Maintainer approves and merges

---

## Testing Guidelines

### Unit Tests

Test individual functions in isolation:

```rust
#[test]
fn test_epsilon_decay() {
    let mut agent = Agent::new();
    agent.set_epsilon(1.0);
    
    agent.decay_epsilon(0.99);
    
    assert_eq!(agent.epsilon(), 0.99);
}
```

### Integration Tests

Test interaction between crates:

```rust
// tests/integration/training_flow.rs
#[test]
fn test_training_cycle() {
    let trainer = Trainer::new();
    let result = trainer.train(100);
    assert!(result.is_ok());
}
```

### Benchmarks

Add benchmarks for performance-critical code:

```rust
// benches/dqn_benchmark.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_forward_pass(c: &mut Criterion) {
    let network = DQNNetwork::new();
    let state = [0.0; 10];
    
    c.bench_function("dqn_forward", |b| {
        b.iter(|| network.forward(black_box(&state)))
    });
}

criterion_group!(benches, bench_forward_pass);
criterion_main!(benches);
```

---

## Documentation

### README Updates

If your change affects:
- Installation
- Usage
- API

Please update the main README.md

### API Documentation

Update `docs/API.md` when:
- Adding public APIs
- Changing function signatures
- Adding new crates

---

## License

By contributing, you agree that your contributions will be licensed under the MIT License.

---

## Questions?

- Open an issue for bugs
- Use discussions for questions
- Join our community (link TBD)

---

Thank you for contributing to IronGuard AI! 🦀✨

