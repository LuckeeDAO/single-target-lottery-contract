#!/bin/bash
# check-env.sh - 环境检查脚本

set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo -e "${BLUE}🔍 检查部署环境...${NC}"

# 检查 Rust
echo -e "${YELLOW}检查 Rust...${NC}"
if command -v cargo &> /dev/null; then
    RUST_VERSION=$(cargo --version)
    echo -e "${GREEN}✅ Rust: $RUST_VERSION${NC}"
else
    echo -e "${RED}❌ Rust 未安装${NC}"
    echo -e "${YELLOW}💡 安装方法: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh${NC}"
    exit 1
fi

# 检查 wasm32 目标
echo -e "${YELLOW}检查 wasm32 目标...${NC}"
if rustup target list --installed | grep -q "wasm32-unknown-unknown"; then
    echo -e "${GREEN}✅ wasm32-unknown-unknown 目标已安装${NC}"
else
    echo -e "${YELLOW}⚠️ wasm32-unknown-unknown 目标未安装，正在安装...${NC}"
    rustup target add wasm32-unknown-unknown
    echo -e "${GREEN}✅ wasm32-unknown-unknown 目标安装完成${NC}"
fi

# 检查 Neutron CLI
echo -e "${YELLOW}检查 Neutron CLI...${NC}"
NEUTROND_PATH="/home/lc/neutron/build/neutrond"
if [ -f "$NEUTROND_PATH" ]; then
    NEUTRON_VERSION=$($NEUTROND_PATH version 2>/dev/null || echo "版本未知")
    echo -e "${GREEN}✅ Neutron CLI: $NEUTRON_VERSION${NC}"
else
    echo -e "${RED}❌ Neutron CLI 未找到: $NEUTROND_PATH${NC}"
    echo -e "${YELLOW}💡 请确保 Neutron CLI 已正确安装${NC}"
    exit 1
fi

# 检查 Go
echo -e "${YELLOW}检查 Go...${NC}"
if command -v go &> /dev/null; then
    GO_VERSION=$(go version)
    echo -e "${GREEN}✅ Go: $GO_VERSION${NC}"
else
    echo -e "${YELLOW}⚠️ Go 未安装（可选）${NC}"
fi

# 检查 jq
echo -e "${YELLOW}检查 jq...${NC}"
if command -v jq &> /dev/null; then
    JQ_VERSION=$(jq --version)
    echo -e "${GREEN}✅ jq: $JQ_VERSION${NC}"
else
    echo -e "${RED}❌ jq 未安装${NC}"
    echo -e "${YELLOW}💡 安装方法: sudo apt-get install jq${NC}"
    exit 1
fi

# 检查网络连接
echo -e "${YELLOW}检查网络连接...${NC}"
TESTNET_URL="https://rpc-palvus.pion-1.ntrn.tech:443"
MAINNET_URL="https://rpc-neutron.whispernode.com:443"

# 检查测试网
if $NEUTROND_PATH query status --node $TESTNET_URL >/dev/null 2>&1; then
    echo -e "${GREEN}✅ Neutron 测试网连接正常${NC}"
else
    echo -e "${YELLOW}⚠️ Neutron 测试网连接失败${NC}"
fi

# 检查主网
if $NEUTROND_PATH query status --node $MAINNET_URL >/dev/null 2>&1; then
    echo -e "${GREEN}✅ Neutron 主网连接正常${NC}"
else
    echo -e "${YELLOW}⚠️ Neutron 主网连接失败${NC}"
fi

# 检查项目结构
echo -e "${YELLOW}检查项目结构...${NC}"
if [ -f "Cargo.toml" ]; then
    echo -e "${GREEN}✅ 找到 Cargo.toml${NC}"
    
    # 检查包名
    PACKAGE_NAME=$(grep '^name =' Cargo.toml | sed 's/name = "\(.*\)"/\1/')
    echo -e "${BLUE}📦 包名: $PACKAGE_NAME${NC}"
else
    echo -e "${RED}❌ 未找到 Cargo.toml 文件${NC}"
    echo -e "${YELLOW}💡 请确保在项目根目录中运行此脚本${NC}"
    exit 1
fi

# 检查 src 目录
if [ -d "src" ]; then
    echo -e "${GREEN}✅ 找到 src 目录${NC}"
else
    echo -e "${RED}❌ 未找到 src 目录${NC}"
    exit 1
fi

# 检查是否有 Rust 源文件
if find src -name "*.rs" | grep -q .; then
    echo -e "${GREEN}✅ 找到 Rust 源文件${NC}"
else
    echo -e "${RED}❌ 未找到 Rust 源文件${NC}"
    exit 1
fi

echo -e "${GREEN}🎉 环境检查完成！${NC}"
echo -e "${BLUE}项目: $PACKAGE_NAME${NC}"
echo -e "${BLUE}目录: $(pwd)${NC}"
