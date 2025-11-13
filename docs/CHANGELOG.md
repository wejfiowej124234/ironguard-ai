# Changelog

All notable changes to IronGuard AI will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

### Added
- Core project structure with 4 crates (common, offensive-ai, defensive-ai, self-play)
- Unified error handling (`common::Error` and `common::Result`)
- Trait abstractions (`Agent`, `Sandbox`, `SaveableModel`, `Configurable`)
- Configuration management (`TrainingConfig`, `InferenceConfig`)
- Constants module for centralized magic numbers
- Feature flags for conditional compilation
- Testing infrastructure (fixtures, helpers, integration tests)
- Development scripts (test-all.sh, benchmark.sh, setup.sh)
- Comprehensive documentation (API.md, CONTRIBUTING.md)

### Changed
- N/A (initial version)

### Deprecated
- N/A (initial version)

### Removed
- N/A (initial version)

### Fixed
- N/A (initial version)

### Security
- N/A (initial version)

---

## [0.1.0] - TBD (MVP 1.0)

### Planned
- DQN network implementation
- Attack agent (6 core attacks)
- Defense agent (6 core defenses)
- Self-play training arena
- 10,000 episode training
- Target: 60% defender win rate, 85% accuracy

---

## [0.2.0] - TBD (MVP 2.0)

### Planned
- TinyCodeBERT integration (50MB LLM)
- Code vulnerability understanding
- Natural language explanations
- Target: 92% accuracy

---

## [0.3.0] - TBD (MVP 3.0)

### Planned
- WASM compilation
- TEE (Trusted Execution Environment) support
- Multi-language SDKs (Swift, Kotlin, TypeScript)
- Cross-platform deployment

---

## [0.4.0] - TBD (MVP 4.0)

### Planned
- Threat intelligence DAO
- NFT-based threat ownership
- Contributor incentives
- V1.0 production release

---

## Version History

- **[Unreleased]** - Setup and infrastructure
- **[0.1.0]** - MVP 1.0 (Adversarial core)
- **[0.2.0]** - MVP 2.0 (+Small LLM)
- **[0.3.0]** - MVP 3.0 (+Cross-platform)
- **[0.4.0]** - MVP 4.0 (+DAO ecosystem)

---

[Unreleased]: https://github.com/DarkCrab-Rust/ironguard-ai/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/DarkCrab-Rust/ironguard-ai/releases/tag/v0.1.0

