#!/bin/bash
# Setup script for IronGuard AI development environment

set -e

echo "🦀 IronGuard AI - Development Setup"
echo "====================================="
echo ""

# Color codes
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# 1. Check Rust installation
echo -e "${BLUE}📋 Checking Rust installation...${NC}"
if ! command -v rustc &> /dev/null; then
    echo -e "${YELLOW}Rust not found. Installing...${NC}"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    source $HOME/.cargo/env
fi

echo "Rust version: $(rustc --version)"
echo "Cargo version: $(cargo --version)"
echo ""

# 2. Check Rust version requirement
echo -e "${BLUE}📋 Checking Rust version (requires 1.75+)...${NC}"
RUST_VERSION=$(rustc --version | cut -d' ' -f2)
echo "Current version: $RUST_VERSION"
echo ""

# 3. Install development tools
echo -e "${BLUE}🔧 Installing development tools...${NC}"
echo ""

echo "Installing cargo-watch (auto-rebuild)..."
cargo install cargo-watch || true

echo "Installing cargo-tarpaulin (code coverage)..."
cargo install cargo-tarpaulin || true

echo "Installing flamegraph (profiling)..."
cargo install flamegraph || true

echo ""

# 4. Create necessary directories
echo -e "${BLUE}📁 Creating directories...${NC}"
mkdir -p models
mkdir -p logs
echo -e "${GREEN}✅ Directories created${NC}"
echo ""

# 5. Build all crates
echo -e "${BLUE}🔨 Building all crates...${NC}"
cargo build --all
echo -e "${GREEN}✅ Build successful${NC}"
echo ""

# 6. Run tests
echo -e "${BLUE}🧪 Running tests...${NC}"
cargo test --all
echo -e "${GREEN}✅ Tests passed${NC}"
echo ""

# 7. Generate documentation
echo -e "${BLUE}📖 Generating documentation...${NC}"
cargo doc --all --no-deps
echo -e "${GREEN}✅ Documentation generated${NC}"
echo ""

# Success!
echo ""
echo -e "${GREEN}╔═══════════════════════════════════╗${NC}"
echo -e "${GREEN}║  ✅ Setup complete!              ║${NC}"
echo -e "${GREEN}╚═══════════════════════════════════╝${NC}"
echo ""
echo "Quick start commands:"
echo "  - Run tests:    ./scripts/test-all.sh"
echo "  - Run training: cargo run --example train"
echo "  - View docs:    cargo doc --open"
echo "  - Watch mode:   cargo watch -x check -x test"
echo ""

