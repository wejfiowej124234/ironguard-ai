#!/bin/bash
# Run all tests and checks for IronGuard AI

set -e

echo "🦀 IronGuard AI - Complete Test Suite"
echo "======================================"
echo ""

# Color codes
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# 1. Check Rust version
echo -e "${BLUE}📋 Checking Rust version...${NC}"
rustc --version
cargo --version
echo ""

# 2. Format check
echo -e "${BLUE}📏 Checking code formatting...${NC}"
cargo fmt --all -- --check
echo -e "${GREEN}✅ Formatting OK${NC}"
echo ""

# 3. Clippy (linting)
echo -e "${BLUE}🔍 Running Clippy (linter)...${NC}"
cargo clippy --all --all-features -- -D warnings
echo -e "${GREEN}✅ Clippy passed${NC}"
echo ""

# 4. Build all
echo -e "${BLUE}🔨 Building all crates...${NC}"
cargo build --all --all-features
echo -e "${GREEN}✅ Build successful${NC}"
echo ""

# 5. Run tests
echo -e "${BLUE}🧪 Running all tests...${NC}"
cargo test --all --all-features
echo -e "${GREEN}✅ All tests passed${NC}"
echo ""

# 6. Run doc tests
echo -e "${BLUE}📚 Running documentation tests...${NC}"
cargo test --doc --all
echo -e "${GREEN}✅ Doc tests passed${NC}"
echo ""

# 7. Check documentation
echo -e "${BLUE}📖 Generating documentation...${NC}"
cargo doc --all --no-deps
echo -e "${GREEN}✅ Documentation generated${NC}"
echo ""

# Success!
echo ""
echo -e "${GREEN}╔═══════════════════════════════════╗${NC}"
echo -e "${GREEN}║  ✅ All checks passed!           ║${NC}"
echo -e "${GREEN}╚═══════════════════════════════════╝${NC}"
echo ""
echo "Next steps:"
echo "  - Run benchmarks: cargo bench"
echo "  - Run training: cargo run --example train"
echo ""

