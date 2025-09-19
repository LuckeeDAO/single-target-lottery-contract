#!/bin/bash
# deploy-neutron-testnet.sh - Luckee DAO Neutron 测试网部署脚本

set -e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# 配置
NEUTROND_PATH="/home/lc/neutron/build/neutrond"
NODE_URL="https://rpc-palvus.pion-1.ntrn.tech:443"
CHAIN_ID="pion-1"
ADMIN_ADDRESS="neutron1m9l358xunhhwds0568za49mzhvuxx9ux8xafx2"
PROJECT_NAME="luckee_dao"

echo -e "${GREEN}🚀 开始部署 Luckee DAO 到 Neutron 测试网...${NC}"
echo -e "${BLUE}项目目录: $(pwd)${NC}"

# 检查是否在项目目录中
if [ ! -f "Cargo.toml" ]; then
    echo -e "${RED}❌ 未找到 Cargo.toml 文件，请确保在项目根目录中运行此脚本${NC}"
    echo -e "${YELLOW}💡 使用方法:${NC}"
    echo "  cd /home/lc/luckee_dao"
    echo "  ./scripts/deploy-neutron-testnet.sh"
    exit 1
fi

# 检查 neutrond
if [ ! -f "$NEUTROND_PATH" ]; then
    echo -e "${RED}❌ neutrond 未找到: $NEUTROND_PATH${NC}"
    echo -e "${YELLOW}💡 请确保 Neutron CLI 已正确安装${NC}"
    exit 1
fi

# 设置 neutrond 函数
neutrond() {
    "$NEUTROND_PATH" "$@"
}

# 检查网络连接
echo -e "${YELLOW}🌐 检查网络连接...${NC}"
if ! neutrond query status --node $NODE_URL >/dev/null 2>&1; then
    echo -e "${RED}❌ 无法连接到 Neutron 测试网络${NC}"
    echo -e "${YELLOW}💡 请检查网络连接或尝试其他 RPC 端点${NC}"
    exit 1
fi
echo -e "${GREEN}✅ 网络连接正常${NC}"

# 添加部署账户
echo -e "${YELLOW}👤 检查部署账户...${NC}"
if ! neutrond keys list --keyring-backend test | grep -q "deployer"; then
    echo -e "${YELLOW}🔑 添加部署账户...${NC}"
    echo "banner spread envelope side kite person disagree path silver will brother under couch edit food venture squirrel civil budget number acquire point work mass" | \
    neutrond keys add deployer --keyring-backend test --recover --no-backup
fi

# 检查账户余额
echo -e "${YELLOW}💰 检查账户余额...${NC}"
BALANCE=$(neutrond query bank balances neutron1m9l358xunhhwds0568za49mzhvuxx9ux8xafx2 --node $NODE_URL --output json | jq -r '.balances[] | select(.denom=="untrn") | .amount // "0"')
echo "账户余额: $BALANCE untrn"

if ! [[ "$BALANCE" =~ ^[0-9]+$ ]] || [ "$BALANCE" -lt 100000 ]; then
    echo -e "${YELLOW}⚠️ 账户余额不足，尝试使用其他测试账户...${NC}"
    # 使用 demowallet2
    echo "veteran try aware erosion drink dance decade comic dawn museum release episode original list ability owner size tuition surface ceiling depth seminar capable only" | \
    neutrond keys add demowallet2 --keyring-backend test --recover --no-backup 2>/dev/null || true
    
    # 检查 demowallet2 余额
    DEMO2_ADDRESS="neutron1c2m7a238dy20h3xrnv0l3dpkce0d0kdmgtw3zh"
    BALANCE=$(neutrond query bank balances $DEMO2_ADDRESS --node $NODE_URL --output json | jq -r '.balances[] | select(.denom=="untrn") | .amount // "0"')
    echo "demowallet2 余额: $BALANCE untrn"
    
    if [[ "$BALANCE" =~ ^[0-9]+$ ]] && [ "$BALANCE" -gt 100000 ]; then
        echo -e "${GREEN}✅ 使用 demowallet2 进行部署${NC}"
        DEPLOYER_KEY="demowallet2"
    else
        echo -e "${RED}❌ 所有测试账户余额都不足，无法继续部署${NC}"
        exit 1
    fi
else
    echo -e "${GREEN}✅ 账户余额充足${NC}"
    DEPLOYER_KEY="deployer"
fi

# 编译合约
echo -e "${YELLOW}🔨 编译合约...${NC}"
cargo build --target wasm32-unknown-unknown --release

# 检查 WASM 文件
WASM_FILE="target/wasm32-unknown-unknown/release/${PROJECT_NAME}.wasm"
if [ ! -f "$WASM_FILE" ]; then
    echo -e "${RED}❌ WASM 文件未找到: $WASM_FILE${NC}"
    echo -e "${YELLOW}💡 请检查 Cargo.toml 中的包名是否正确${NC}"
    exit 1
fi

echo -e "${GREEN}✅ 合约编译成功${NC}"
echo -e "${BLUE}📁 WASM 文件: $WASM_FILE${NC}"
echo -e "${BLUE}📏 文件大小: $(ls -lh $WASM_FILE | awk '{print $5}')${NC}"

# 上传合约
echo -e "${YELLOW}📤 上传合约到 Neutron 测试网络...${NC}"
UPLOAD_RESULT=$(neutrond tx wasm store $WASM_FILE \
  --from $DEPLOYER_KEY \
  --keyring-backend test \
  --node $NODE_URL \
  --chain-id $CHAIN_ID \
  --gas auto \
  --gas-adjustment 1.5 \
  --fees 1000untrn \
  -y --output json)

# 检查上传结果
if [ $? -ne 0 ]; then
    echo -e "${RED}❌ 合约上传失败${NC}"
    echo -e "${YELLOW}💡 可能的原因:${NC}"
    echo "  - WASM 兼容性问题（最常见）"
    echo "  - 账户余额不足"
    echo "  - 网络连接问题"
    echo -e "${YELLOW}💡 建议使用预编译合约或查看故障排除指南${NC}"
    exit 1
fi

# 获取代码 ID
CODE_ID=$(echo $UPLOAD_RESULT | jq -r '.logs[0].events[] | select(.type=="store_code") | .attributes[] | select(.key=="code_id") | .value')

if [ "$CODE_ID" = "null" ] || [ -z "$CODE_ID" ]; then
    echo -e "${RED}❌ 无法获取代码 ID${NC}"
    echo -e "${YELLOW}上传结果: $UPLOAD_RESULT${NC}"
    exit 1
fi

echo -e "${GREEN}✅ 合约上传成功${NC}"
echo -e "${BLUE}📋 代码 ID: $CODE_ID${NC}"

# 等待确认
echo -e "${YELLOW}⏳ 等待区块确认...${NC}"
sleep 5

# 询问是否实例化
echo -e "${YELLOW}❓ 是否要实例化合约？(y/n)${NC}"
read -p "请输入选择: " INSTANTIATE

if [ "$INSTANTIATE" = "y" ] || [ "$INSTANTIATE" = "Y" ]; then
    echo -e "${YELLOW}🏗️ 实例化合约...${NC}"
    
    # 创建基本的实例化消息
    INSTANTIATE_MSG='{"admin":"'$ADMIN_ADDRESS'","name":"Luckee DAO","description":"A decentralized autonomous organization for Luckee ecosystem"}'
    
    INSTANTIATE_RESULT=$(neutrond tx wasm instantiate $CODE_ID \
      "$INSTANTIATE_MSG" \
      --from $DEPLOYER_KEY \
      --keyring-backend test \
      --node $NODE_URL \
      --chain-id $CHAIN_ID \
      --gas auto \
      --gas-adjustment 1.5 \
      --fees 1000untrn \
      --label "Luckee DAO v1.0" \
      --admin $ADMIN_ADDRESS \
      -y --output json)

    if [ $? -eq 0 ]; then
        CONTRACT_ADDRESS=$(echo $INSTANTIATE_RESULT | jq -r '.logs[0].events[] | select(.type=="instantiate") | .attributes[] | select(.key=="_contract_address") | .value')
        
        if [ "$CONTRACT_ADDRESS" != "null" ] && [ -n "$CONTRACT_ADDRESS" ]; then
            echo -e "${GREEN}✅ 合约实例化成功${NC}"
            echo -e "${BLUE}📍 合约地址: $CONTRACT_ADDRESS${NC}"
        else
            echo -e "${YELLOW}⚠️ 实例化完成，但无法获取合约地址${NC}"
        fi
    else
        echo -e "${YELLOW}⚠️ 实例化失败，但代码已上传成功${NC}"
    fi
else
    echo -e "${BLUE}ℹ️ 跳过实例化，合约代码已上传${NC}"
fi

# 输出部署结果
echo -e "${GREEN}🎉 部署完成！${NC}"
echo "=================================="
echo -e "${GREEN}📋 部署信息:${NC}"
echo "项目名称: $PROJECT_NAME"
echo "代码 ID: $CODE_ID"
if [ -n "$CONTRACT_ADDRESS" ]; then
    echo "合约地址: $CONTRACT_ADDRESS"
fi
echo "管理员: $ADMIN_ADDRESS"
echo "网络: $CHAIN_ID (测试网)"
echo "RPC: $NODE_URL"
echo "部署账户: $DEPLOYER_KEY"
echo "=================================="

# 保存部署信息
cat > deployment-testnet.json << EOF
{
  "project_name": "$PROJECT_NAME",
  "code_id": "$CODE_ID",
  "contract_address": "$CONTRACT_ADDRESS",
  "admin": "$ADMIN_ADDRESS",
  "chain_id": "$CHAIN_ID",
  "node_url": "$NODE_URL",
  "deployer_key": "$DEPLOYER_KEY",
  "deployment_time": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "deployment_directory": "$(pwd)",
  "network": "testnet"
}
EOF

echo -e "${GREEN}💾 部署信息已保存到 deployment-testnet.json${NC}"

# 提供有用的命令
echo -e "${YELLOW}📚 有用的命令:${NC}"
echo "查询合约信息:"
echo "neutrond query wasm contract $CONTRACT_ADDRESS --node $NODE_URL"
echo ""
echo "查询合约代码:"
echo "neutrond query wasm code $CODE_ID --node $NODE_URL"
echo ""
echo "查看所有代码:"
echo "neutrond query wasm list-code --node $NODE_URL"
echo ""
echo "查询网络状态:"
echo "neutrond query status --node $NODE_URL"
