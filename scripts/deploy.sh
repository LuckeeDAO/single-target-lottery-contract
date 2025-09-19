#!/bin/bash

# 单目标抽奖决策智能合约部署脚本（Neutron 优先）

set -e

# 配置文件加载
load_config() {
    local config_file="${1:-config/neutron.env}"
    
    if [ -f "$config_file" ]; then
        log_info "加载配置文件: $config_file"
        source "$config_file"
    else
        log_warn "配置文件 $config_file 不存在，使用默认配置"
    fi
}

# 配置变量（默认使用 Neutron 测试网 pion-1，可用环境变量覆盖）
CHAIN_ID="${CHAIN_ID:-pion-1}"
NODE="${NODE:-https://rpc.testnet.neutron.org:443}"
GAS_PRICES="${GAS_PRICES:-0.025untrn}"
GAS_ADJUSTMENT="${GAS_ADJUSTMENT:-1.4}"
ADMIN_ADDRESS="${ADMIN_ADDRESS:-neutron1admin...}"
KEYRING_BACKEND="${KEYRING_BACKEND:-file}"
KEYRING_PASSWORD="${KEYRING_PASSWORD:-}"

# 合约配置
LOTTERY_CONTRACT_NAME="${LOTTERY_CONTRACT_NAME:-small-scale-single-target-contract}"
NFT_META_CONTRACT_NAME="${NFT_META_CONTRACT_NAME:-single-target-nft-meta}"
LOTTERY_LABEL="${LOTTERY_LABEL:-Small Scale Lottery Contract}"
NFT_META_LABEL="${NFT_META_LABEL:-Single Target Decision NFT Contract}"

# 颜色输出
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# 日志函数
log_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

log_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# 检查依赖
check_dependencies() {
    log_info "检查依赖..."
    
    if ! command -v neutrond &> /dev/null; then
        log_error "neutrond 未安装，请先安装 Neutron CLI"
        exit 1
    fi
    
    if ! command -v cosmwasm-opt &> /dev/null; then
        log_warn "cosmwasm-opt 未安装，将跳过合约优化"
    fi
    
    if ! command -v jq &> /dev/null; then
        log_error "jq 未安装，请先安装 jq 工具"
        exit 1
    fi
    
    log_info "依赖检查完成"
}

# 设置测试账号
setup_test_account() {
    if [ "${AUTO_RECOVER_TEST_ACCOUNT:-false}" = "true" ] && [ -n "${NEUTRON_TEST_MNEMONIC:-}" ]; then
        log_info "设置测试账号..."
        
        # 检查测试账号是否已存在
        if neutrond keys show "${NEUTRON_TEST_ACCOUNT_NAME:-test-account}" --keyring-backend "${KEYRING_BACKEND:-file}" &>/dev/null; then
            log_info "测试账号已存在，跳过创建"
        else
            # 从助记词恢复账号
            echo "${NEUTRON_TEST_MNEMONIC}" | neutrond keys add "${NEUTRON_TEST_ACCOUNT_NAME:-test-account}" \
                --recover \
                --keyring-backend "${KEYRING_BACKEND:-file}" \
                --output json > /dev/null 2>&1
            
            if [ $? -eq 0 ]; then
                log_info "测试账号创建成功: ${NEUTRON_TEST_ACCOUNT_NAME:-test-account}"
                
                # 获取账号地址
                local test_addr=$(neutrond keys show "${NEUTRON_TEST_ACCOUNT_NAME:-test-account}" \
                    --keyring-backend "${KEYRING_BACKEND:-file}" \
                    --address --output json | jq -r '.')
                
                log_info "测试账号地址: $test_addr"
                
                # 更新环境变量
                export NEUTRON_TEST_ACCOUNT_ADDR="$test_addr"
            else
                log_error "测试账号创建失败"
                exit 1
            fi
        fi
    else
        log_info "跳过测试账号设置"
    fi
}

# 请求测试代币
request_test_tokens() {
    if [ -n "${NEUTRON_FAUCET:-}" ] && [ -n "${NEUTRON_TEST_ACCOUNT_ADDR:-}" ]; then
        log_info "请求测试代币..."
        
        # 检查账户余额
        local balance=$(neutrond query bank balances "${NEUTRON_TEST_ACCOUNT_ADDR}" \
            --node "${NODE}" \
            --output json 2>/dev/null | jq -r '.balances[] | select(.denom=="'${NEUTRON_DENOM:-untrn}'") | .amount // "0"')
        
        if [ "${balance:-0}" -lt 1000000 ]; then
            log_info "账户余额不足，请求测试代币..."
            log_info "请在 Neutron Discord #testnet-faucet 频道使用以下命令请求代币:"
            log_info "\$request ${NEUTRON_TEST_ACCOUNT_ADDR}"
            log_info "或者访问水龙头: ${NEUTRON_FAUCET}"
            
            # 等待用户确认
            read -p "是否已获取测试代币？(y/n): " -n 1 -r
            echo
            if [[ ! $REPLY =~ ^[Yy]$ ]]; then
                log_warn "请先获取测试代币后再继续"
                exit 1
            fi
        else
            log_info "账户余额充足: ${balance} ${NEUTRON_DENOM:-untrn}"
        fi
    fi
}

# 编译合约
build_contract() {
    log_info "开始编译合约..."
    
    # 进入合约目录
    cd "$(dirname "$0")/.."
    
    # 编译所有合约
    cargo build --release --target wasm32-unknown-unknown
    
    if [ $? -eq 0 ]; then
        log_info "合约编译成功"
    else
        log_error "合约编译失败"
        exit 1
    fi
    
    # 优化主合约
    if command -v wasm-opt &> /dev/null; then
        log_info "优化主合约..."
        wasm-opt -Oz target/wasm32-unknown-unknown/release/small_scale_single_target_contract.wasm \
            -o target/wasm32-unknown-unknown/release/small_scale_single_target_contract_optimized.wasm
        
        if [ $? -eq 0 ]; then
            log_info "主合约优化成功"
            CONTRACT_WASM="target/wasm32-unknown-unknown/release/small_scale_single_target_contract_optimized.wasm"
        else
            log_warn "主合约优化失败，使用未优化版本"
            CONTRACT_WASM="target/wasm32-unknown-unknown/release/small_scale_single_target_contract.wasm"
        fi
    else
        CONTRACT_WASM="target/wasm32-unknown-unknown/release/small_scale_single_target_contract.wasm"
    fi
    
    # 优化NFT合约
    if command -v wasm-opt &> /dev/null; then
        log_info "优化NFT合约..."
        wasm-opt -Oz target/wasm32-unknown-unknown/release/single_target_nft_meta.wasm \
            -o target/wasm32-unknown-unknown/release/single_target_nft_meta_optimized.wasm
        
        if [ $? -eq 0 ]; then
            log_info "NFT合约优化成功"
            NFT_CONTRACT_WASM="target/wasm32-unknown-unknown/release/single_target_nft_meta_optimized.wasm"
        else
            log_warn "NFT合约优化失败，使用未优化版本"
            NFT_CONTRACT_WASM="target/wasm32-unknown-unknown/release/single_target_nft_meta.wasm"
        fi
    else
        NFT_CONTRACT_WASM="target/wasm32-unknown-unknown/release/single_target_nft_meta.wasm"
    fi
}

# 上传主合约代码
upload_contract() {
    log_info "上传主合约代码..."
    
    # 上传主合约
    UPLOAD_RESULT=$(neutrond tx wasm store "$CONTRACT_WASM" \
        --from "$ADMIN_ADDRESS" \
        --chain-id "$CHAIN_ID" \
        --node "$NODE" \
        --gas auto \
        --gas-adjustment "$GAS_ADJUSTMENT" \
        --gas-prices "$GAS_PRICES" \
        --keyring-backend "$KEYRING_BACKEND" \
        --yes \
        --output json)
    
    if [ $? -eq 0 ]; then
        # 提取代码ID
        CODE_ID=$(echo "$UPLOAD_RESULT" | jq -r '.logs[0].events[] | select(.type == "store_code") | .attributes[] | select(.key == "code_id") | .value')
        
        if [ "$CODE_ID" != "null" ] && [ "$CODE_ID" != "" ]; then
            log_info "主合约上传成功，代码ID: $CODE_ID"
            echo "$CODE_ID" > .code_id
        else
            log_error "无法提取主合约代码ID"
            exit 1
        fi
    else
        log_error "主合约上传失败"
        exit 1
    fi
}

# 上传NFT合约代码
upload_nft_contract() {
    log_info "上传NFT合约代码..."
    
    # 上传NFT合约
    NFT_UPLOAD_RESULT=$(neutrond tx wasm store "$NFT_CONTRACT_WASM" \
        --from "$ADMIN_ADDRESS" \
        --chain-id "$CHAIN_ID" \
        --node "$NODE" \
        --gas auto \
        --gas-adjustment "$GAS_ADJUSTMENT" \
        --gas-prices "$GAS_PRICES" \
        --keyring-backend "$KEYRING_BACKEND" \
        --yes \
        --output json)
    
    if [ $? -eq 0 ]; then
        # 提取代码ID
        NFT_CODE_ID=$(echo "$NFT_UPLOAD_RESULT" | jq -r '.logs[0].events[] | select(.type == "store_code") | .attributes[] | select(.key == "code_id") | .value')
        
        if [ "$NFT_CODE_ID" != "null" ] && [ "$NFT_CODE_ID" != "" ]; then
            log_info "NFT合约上传成功，代码ID: $NFT_CODE_ID"
            echo "$NFT_CODE_ID" > .nft_code_id
        else
            log_error "无法提取NFT合约代码ID"
            exit 1
        fi
    else
        log_error "NFT合约上传失败"
        exit 1
    fi
}

# 实例化NFT合约
instantiate_nft_contract() {
    log_info "实例化NFT合约..."
    
    # 读取NFT代码ID
    if [ -f .nft_code_id ]; then
        NFT_CODE_ID=$(cat .nft_code_id)
    else
        log_error "未找到NFT代码ID文件"
        exit 1
    fi
    
    # NFT合约实例化参数（示例参与者列表）
    local participants='["'$ADMIN_ADDRESS'", "neutron1test1...", "neutron1test2..."]'
    
    INSTANTIATE_NFT_MSG='{
        "name": "Single Target Decision NFT",
        "symbol": "STD",
        "minter": "'$ADMIN_ADDRESS'",
        "participants": '$participants',
        "commitment_duration": 3600,
        "reveal_duration": 3600,
        "max_participants": 100
    }'
    
    # 实例化NFT合约
    INSTANTIATE_NFT_RESULT=$(neutrond tx wasm instantiate "$NFT_CODE_ID" "$INSTANTIATE_NFT_MSG" \
        --from "$ADMIN_ADDRESS" \
        --chain-id "$CHAIN_ID" \
        --node "$NODE" \
        --gas auto \
        --gas-adjustment "$GAS_ADJUSTMENT" \
        --gas-prices "$GAS_PRICES" \
        --keyring-backend "$KEYRING_BACKEND" \
        --label "Single Target Decision NFT Contract" \
        --yes \
        --output json)
    
    if [ $? -eq 0 ]; then
        # 提取NFT合约地址
        NFT_CONTRACT_ADDR=$(echo "$INSTANTIATE_NFT_RESULT" | jq -r '.logs[0].events[] | select(.type == "instantiate") | .attributes[] | select(.key == "_contract_address") | .value')
        
        if [ "$NFT_CONTRACT_ADDR" != "null" ] && [ "$NFT_CONTRACT_ADDR" != "" ]; then
            log_info "NFT合约实例化成功，地址: $NFT_CONTRACT_ADDR"
            echo "$NFT_CONTRACT_ADDR" > .nft_contract_addr
        else
            log_error "无法提取NFT合约地址"
            exit 1
        fi
    else
        log_error "NFT合约实例化失败"
        exit 1
    fi
}

# 实例化主合约
instantiate_contract() {
    log_info "实例化主合约..."
    
    # 读取代码ID
    if [ -f .code_id ]; then
        CODE_ID=$(cat .code_id)
    else
        log_error "未找到代码ID文件"
        exit 1
    fi
    
    # 实例化参数
    INSTANTIATE_MSG='{
        "admin": "'$ADMIN_ADDRESS'",
        "min_participants": 2,
        "max_participants": 1000,
        "default_commitment_duration": 86400,
        "default_reveal_duration": 86400,
        "fee_amount": null
    }'
    
    # 实例化合约
    INSTANTIATE_RESULT=$(neutrond tx wasm instantiate "$CODE_ID" "$INSTANTIATE_MSG" \
        --from "$ADMIN_ADDRESS" \
        --chain-id "$CHAIN_ID" \
        --node "$NODE" \
        --gas auto \
        --gas-adjustment "$GAS_ADJUSTMENT" \
        --gas-prices "$GAS_PRICES" \
        --keyring-backend "$KEYRING_BACKEND" \
        --label "Single Target Lottery Contract" \
        --yes \
        --output json)
    
    if [ $? -eq 0 ]; then
        # 提取合约地址
        CONTRACT_ADDR=$(echo "$INSTANTIATE_RESULT" | jq -r '.logs[0].events[] | select(.type == "instantiate") | .attributes[] | select(.key == "_contract_address") | .value')
        
        if [ "$CONTRACT_ADDR" != "null" ] && [ "$CONTRACT_ADDR" != "" ]; then
            log_info "主合约实例化成功，地址: $CONTRACT_ADDR"
            echo "$CONTRACT_ADDR" > .contract_addr
        else
            log_error "无法提取主合约地址"
            exit 1
        fi
    else
        log_error "主合约实例化失败"
        exit 1
    fi
}

# 验证部署
verify_deployment() {
    log_info "验证部署..."
    
    # 读取合约地址
    if [ -f .contract_addr ]; then
        CONTRACT_ADDR=$(cat .contract_addr)
    else
        log_error "未找到合约地址文件"
        exit 1
    fi
    
    # 查询合约配置
    CONFIG_RESULT=$(neutrond query wasm contract-state smart "$CONTRACT_ADDR" \
        '{"get_config": {}}' \
        --node "$NODE" \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "合约配置查询成功"
        echo "$CONFIG_RESULT" | jq '.'
    else
        log_error "合约配置查询失败"
        exit 1
    fi
    
    # 查询合约统计
    STATS_RESULT=$(neutrond query wasm contract-state smart "$CONTRACT_ADDR" \
        '{"get_contract_stats": {}}' \
        --node "$NODE" \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "合约统计查询成功"
        echo "$STATS_RESULT" | jq '.'
    else
        log_error "合约统计查询失败"
        exit 1
    fi
}

# 创建示例抽奖
create_example_lottery() {
    log_info "创建示例抽奖..."
    
    # 读取合约地址
    if [ -f .contract_addr ]; then
        CONTRACT_ADDR=$(cat .contract_addr)
    else
        log_error "未找到合约地址文件"
        exit 1
    fi
    
    # 创建抽奖消息
    CREATE_MSG='{
        "create_lottery": {
            "title": "Example Lottery",
            "description": "An example lottery for testing",
            "participants": ["alice", "bob", "charlie"],
            "weights": [1, 2, 3],
            "commitment_duration": 3600,
            "reveal_duration": 3600
        }
    }'
    
    # 创建抽奖
    CREATE_RESULT=$(neutrond tx wasm execute "$CONTRACT_ADDR" "$CREATE_MSG" \
        --from "$ADMIN_ADDRESS" \
        --chain-id "$CHAIN_ID" \
        --node "$NODE" \
        --gas auto \
        --gas-adjustment "$GAS_ADJUSTMENT" \
        --gas-prices "$GAS_PRICES" \
        --keyring-backend "$KEYRING_BACKEND" \
        --yes \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "示例抽奖创建成功"
        echo "$CREATE_RESULT" | jq '.'
    else
        log_error "示例抽奖创建失败"
        exit 1
    fi
}

# 主函数
main() {
    log_info "开始部署单目标抽奖决策智能合约..."
    
    # 加载配置文件
    load_config "${1:-config/neutron.env}"
    
    check_dependencies
    setup_test_account
    request_test_tokens
    build_contract
    
    # 部署NFT合约
    upload_nft_contract
    instantiate_nft_contract
    
    # 部署主合约
    upload_contract
    instantiate_contract
    verify_deployment
    
    # 可选：创建示例抽奖
    read -p "是否创建示例抽奖？(y/n): " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        create_example_lottery
    fi
    
    log_info "部署完成！"
    log_info "主合约代码ID: $(cat .code_id 2>/dev/null || echo 'N/A')"
    log_info "主合约地址: $(cat .contract_addr 2>/dev/null || echo 'N/A')"
    log_info "NFT合约代码ID: $(cat .nft_code_id 2>/dev/null || echo 'N/A')"
    log_info "NFT合约地址: $(cat .nft_contract_addr 2>/dev/null || echo 'N/A')"
    if [ -n "${NEUTRON_TEST_ACCOUNT_ADDR:-}" ]; then
        log_info "测试账号地址: ${NEUTRON_TEST_ACCOUNT_ADDR}"
    fi
}

# 运行主函数
main "$@"
