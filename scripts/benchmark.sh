#!/bin/bash
# Run performance benchmarks for IronGuard AI

set -e

echo "⚡ IronGuard AI - Performance Benchmarks"
echo "========================================="
echo ""

# Color codes
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}📊 Running benchmarks...${NC}"
echo ""

# Run criterion benchmarks
cargo bench --all

echo ""
echo -e "${GREEN}✅ Benchmarks complete${NC}"
echo ""
echo "Results saved to target/criterion/"
echo "Open target/criterion/report/index.html to view detailed results"
echo ""

