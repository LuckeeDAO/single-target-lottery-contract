#!/bin/bash

# NFT合约测试脚本
# 用于测试单目标决策NFT合约的max_participants参数

set -e

# 颜色输出
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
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

log_test() {
    echo -e "${BLUE}[TEST]${NC} $1"
}

# 配置变量
CHAIN_ID="${CHAIN_ID:-pion-1}"
NODE="${NODE:-https://rpc.testnet.neutron.org:443}"
GAS_PRICES="${GAS_PRICES:-0.025untrn}"
GAS_ADJUSTMENT="${GAS_ADJUSTMENT:-1.4}"
ADMIN_ADDRESS="${ADMIN_ADDRESS:-neutron1admin...}"
KEYRING_BACKEND="${KEYRING_BACKEND:-file}"

# 检查NFT合约地址
check_nft_contract() {
    if [ ! -f .nft_contract_addr ]; then
        log_error "未找到NFT合约地址文件，请先部署NFT合约"
        exit 1
    fi
    
    NFT_CONTRACT_ADDR=$(cat .nft_contract_addr)
    log_info "使用NFT合约地址: $NFT_CONTRACT_ADDR"
}

# 测试1: 查询最大参与者数量
test_get_max_participants() {
    log_test "测试1: 查询最大参与者数量"
    
    RESULT=$(neutrond query wasm contract-state smart "$NFT_CONTRACT_ADDR" \
        '{"get_max_participants": {}}' \
        --node "$NODE" \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "最大参与者数量查询成功"
        echo "$RESULT" | jq '.'
    else
        log_error "最大参与者数量查询失败"
        return 1
    fi
}

# 测试2: 查询当前参与者数量
test_get_participant_count() {
    log_test "测试2: 查询当前参与者数量"
    
    RESULT=$(neutrond query wasm contract-state smart "$NFT_CONTRACT_ADDR" \
        '{"get_participant_count": {}}' \
        --node "$NODE" \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "当前参与者数量查询成功"
        echo "$RESULT" | jq '.'
    else
        log_error "当前参与者数量查询失败"
        return 1
    fi
}

# 测试3: 查询会话元数据
test_get_session_meta() {
    log_test "测试3: 查询会话元数据"
    
    RESULT=$(neutrond query wasm contract-state smart "$NFT_CONTRACT_ADDR" \
        '{"get_session_meta": {}}' \
        --node "$NODE" \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "会话元数据查询成功"
        echo "$RESULT" | jq '.'
    else
        log_error "会话元数据查询失败"
        return 1
    fi
}

# 测试4: 查询参与者索引
test_get_participant_index() {
    log_test "测试4: 查询参与者索引"
    
    # 使用管理员地址查询
    RESULT=$(neutrond query wasm contract-state smart "$NFT_CONTRACT_ADDR" \
        '{"get_participant_index": {"address": "'$ADMIN_ADDRESS'"}}' \
        --node "$NODE" \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "参与者索引查询成功"
        echo "$RESULT" | jq '.'
    else
        log_error "参与者索引查询失败"
        return 1
    fi
}

# 测试5: 查询NFT拥有者
test_get_owner_of() {
    log_test "测试5: 查询NFT拥有者"
    
    # 查询第一个NFT的拥有者
    RESULT=$(neutrond query wasm contract-state smart "$NFT_CONTRACT_ADDR" \
        '{"owner_of": {"token_id": "SN-1"}}' \
        --node "$NODE" \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "NFT拥有者查询成功"
        echo "$RESULT" | jq '.'
    else
        log_error "NFT拥有者查询失败"
        return 1
    fi
}

# 运行所有测试
run_all_tests() {
    log_info "开始运行NFT合约测试..."
    
    local failed_tests=0
    
    # 运行测试
    test_get_max_participants || ((failed_tests++))
    test_get_participant_count || ((failed_tests++))
    test_get_session_meta || ((failed_tests++))
    test_get_participant_index || ((failed_tests++))
    test_get_owner_of || ((failed_tests++))
    
    # 输出测试结果
    if [ $failed_tests -eq 0 ]; then
        log_info "所有NFT合约测试通过！"
    else
        log_error "$failed_tests 个NFT合约测试失败"
        exit 1
    fi
}

# 主函数
main() {
    log_info "开始测试单目标决策NFT合约..."
    
    check_nft_contract
    
    # 检查参数
    if [ "$1" = "all" ]; then
        run_all_tests
    elif [ "$1" = "max" ]; then
        test_get_max_participants
    elif [ "$1" = "count" ]; then
        test_get_participant_count
    elif [ "$1" = "meta" ]; then
        test_get_session_meta
    elif [ "$1" = "index" ]; then
        test_get_participant_index
    elif [ "$1" = "owner" ]; then
        test_get_owner_of
    else
        log_info "用法: $0 [all|max|count|meta|index|owner]"
        log_info "  all   - 运行所有测试"
        log_info "  max   - 测试查询最大参与者数量"
        log_info "  count - 测试查询当前参与者数量"
        log_info "  meta  - 测试查询会话元数据"
        log_info "  index - 测试查询参与者索引"
        log_info "  owner - 测试查询NFT拥有者"
        exit 1
    fi
}

# 运行主函数
main "$@"
