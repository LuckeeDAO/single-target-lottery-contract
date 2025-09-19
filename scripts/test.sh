#!/bin/bash

# 单目标抽奖决策智能合约测试脚本（Neutron 优先）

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

# 配置变量
CHAIN_ID="${CHAIN_ID:-pion-1}"
NODE="${NODE:-https://rpc.testnet.neutron.org:443}"
GAS_PRICES="${GAS_PRICES:-0.025untrn}"
GAS_ADJUSTMENT="${GAS_ADJUSTMENT:-1.4}"
ADMIN_ADDRESS="${ADMIN_ADDRESS:-neutron1admin...}"
ALICE_ADDRESS="${ALICE_ADDRESS:-neutron1alice...}"
BOB_ADDRESS="${BOB_ADDRESS:-neutron1bob...}"
CHARLIE_ADDRESS="${CHARLIE_ADDRESS:-neutron1charlie...}"
KEYRING_BACKEND="${KEYRING_BACKEND:-file}"

# 测试账号配置
TEST_ACCOUNT_NAME="${NEUTRON_TEST_ACCOUNT_NAME:-test-account}"
TEST_ACCOUNT_ADDR="${NEUTRON_TEST_ACCOUNT_ADDR:-}"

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

# 检查合约地址
check_contract() {
    if [ ! -f .contract_addr ]; then
        log_error "未找到合约地址文件，请先部署合约"
        exit 1
    fi
    
    CONTRACT_ADDR=$(cat .contract_addr)
    log_info "使用合约地址: $CONTRACT_ADDR"
}

# 测试1: 创建抽奖会话
test_create_lottery() {
    log_test "测试1: 创建抽奖会话"
    
    CREATE_MSG='{
        "create_lottery": {
            "title": "Test Lottery 1",
            "description": "A test lottery for unit testing",
            "participants": ["'$ALICE_ADDRESS'", "'$BOB_ADDRESS'", "'$CHARLIE_ADDRESS'"],
            "weights": [1, 2, 3],
            "commitment_duration": 300,
            "reveal_duration": 300
        }
    }'
    
    RESULT=$(neutrond tx wasm execute "$CONTRACT_ADDR" "$CREATE_MSG" \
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
        SESSION_ID=$(echo "$RESULT" | jq -r '.logs[0].events[] | select(.type == "wasm") | .attributes[] | select(.key == "session_id") | .value')
        log_info "抽奖会话创建成功，会话ID: $SESSION_ID"
        echo "$SESSION_ID" > .test_session_id
    else
        log_error "抽奖会话创建失败"
        return 1
    fi
}

# 测试2: 查询抽奖会话
test_query_lottery() {
    log_test "测试2: 查询抽奖会话"
    
    if [ ! -f .test_session_id ]; then
        log_error "未找到测试会话ID"
        return 1
    fi
    
    SESSION_ID=$(cat .test_session_id)
    
    RESULT=$(neutrond query wasm contract-state smart "$CONTRACT_ADDR" \
        '{"get_lottery_session": {"session_id": "'$SESSION_ID'"}}' \
        --node "$NODE" \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "抽奖会话查询成功"
        echo "$RESULT" | jq '.'
    else
        log_error "抽奖会话查询失败"
        return 1
    fi
}

# 测试3: 提交承诺
test_submit_commitment() {
    log_test "测试3: 提交承诺"
    
    if [ ! -f .test_session_id ]; then
        log_error "未找到测试会话ID"
        return 1
    fi
    
    SESSION_ID=$(cat .test_session_id)
    
    # Alice 提交承诺
    ALICE_MSG='{
        "submit_commitment": {
            "session_id": "'$SESSION_ID'",
            "commitment_hash": "alice_commitment_hash_123",
            "salt": "alice_salt_456"
        }
    }'
    
    RESULT=$(neutrond tx wasm execute "$CONTRACT_ADDR" "$ALICE_MSG" \
        --from "$ALICE_ADDRESS" \
        --chain-id "$CHAIN_ID" \
        --node "$NODE" \
        --gas auto \
        --gas-adjustment "$GAS_ADJUSTMENT" \
        --gas-prices "$GAS_PRICES" \
        --keyring-backend "$KEYRING_BACKEND" \
        --yes \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "Alice 承诺提交成功"
    else
        log_error "Alice 承诺提交失败"
        return 1
    fi
    
    # Bob 提交承诺
    BOB_MSG='{
        "submit_commitment": {
            "session_id": "'$SESSION_ID'",
            "commitment_hash": "bob_commitment_hash_789",
            "salt": "bob_salt_012"
        }
    }'
    
    RESULT=$(neutrond tx wasm execute "$CONTRACT_ADDR" "$BOB_MSG" \
        --from "$BOB_ADDRESS" \
        --chain-id "$CHAIN_ID" \
        --node "$NODE" \
        --gas auto \
        --gas-adjustment "$GAS_ADJUSTMENT" \
        --gas-prices "$GAS_PRICES" \
        --keyring-backend "$KEYRING_BACKEND" \
        --yes \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "Bob 承诺提交成功"
    else
        log_error "Bob 承诺提交失败"
        return 1
    fi
    
    # Charlie 提交承诺
    CHARLIE_MSG='{
        "submit_commitment": {
            "session_id": "'$SESSION_ID'",
            "commitment_hash": "charlie_commitment_hash_345",
            "salt": "charlie_salt_678"
        }
    }'
    
    RESULT=$(neutrond tx wasm execute "$CONTRACT_ADDR" "$CHARLIE_MSG" \
        --from "$CHARLIE_ADDRESS" \
        --chain-id "$CHAIN_ID" \
        --node "$NODE" \
        --gas auto \
        --gas-adjustment "$GAS_ADJUSTMENT" \
        --gas-prices "$GAS_PRICES" \
        --keyring-backend "$KEYRING_BACKEND" \
        --yes \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "Charlie 承诺提交成功"
    else
        log_error "Charlie 承诺提交失败"
        return 1
    fi
}

# 测试4: 查询承诺
test_query_commitment() {
    log_test "测试4: 查询承诺"
    
    if [ ! -f .test_session_id ]; then
        log_error "未找到测试会话ID"
        return 1
    fi
    
    SESSION_ID=$(cat .test_session_id)
    
    # 查询 Alice 的承诺
    RESULT=$(wasmd query wasm contract-state smart "$CONTRACT_ADDR" \
        '{"get_commitment": {"session_id": "'$SESSION_ID'", "participant": "'$ALICE_ADDRESS'"}}' \
        --node "$NODE" \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "Alice 承诺查询成功"
        echo "$RESULT" | jq '.'
    else
        log_error "Alice 承诺查询失败"
        return 1
    fi
}

# 测试5: 揭示投票
test_reveal_vote() {
    log_test "测试5: 揭示投票"
    
    if [ ! -f .test_session_id ]; then
        log_error "未找到测试会话ID"
        return 1
    fi
    
    SESSION_ID=$(cat .test_session_id)
    
    # Alice 揭示投票
    ALICE_MSG='{
        "reveal_vote": {
            "session_id": "'$SESSION_ID'",
            "vote_data": "YWxpY2Vfdm90ZV9kYXRh",
            "salt": "alice_salt_456"
        }
    }'
    
    RESULT=$(wasmd tx wasm execute "$CONTRACT_ADDR" "$ALICE_MSG" \
        --from "$ALICE_ADDRESS" \
        --chain-id "$CHAIN_ID" \
        --node "$NODE" \
        --gas auto \
        --gas-adjustment "$GAS_ADJUSTMENT" \
        --gas-prices "$GAS_PRICES" \
        --keyring-backend "$KEYRING_BACKEND" \
        --yes \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "Alice 投票揭示成功"
    else
        log_error "Alice 投票揭示失败"
        return 1
    fi
    
    # Bob 揭示投票
    BOB_MSG='{
        "reveal_vote": {
            "session_id": "'$SESSION_ID'",
            "vote_data": "Ym9iX3ZvdGVfZGF0YQ==",
            "salt": "bob_salt_012"
        }
    }'
    
    RESULT=$(wasmd tx wasm execute "$CONTRACT_ADDR" "$BOB_MSG" \
        --from "$BOB_ADDRESS" \
        --chain-id "$CHAIN_ID" \
        --node "$NODE" \
        --gas auto \
        --gas-adjustment "$GAS_ADJUSTMENT" \
        --gas-prices "$GAS_PRICES" \
        --keyring-backend "$KEYRING_BACKEND" \
        --yes \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "Bob 投票揭示成功"
    else
        log_error "Bob 投票揭示失败"
        return 1
    fi
    
    # Charlie 揭示投票
    CHARLIE_MSG='{
        "reveal_vote": {
            "session_id": "'$SESSION_ID'",
            "vote_data": "Y2hhcmxpZV92b3RlX2RhdGE=",
            "salt": "charlie_salt_678"
        }
    }'
    
    RESULT=$(wasmd tx wasm execute "$CONTRACT_ADDR" "$CHARLIE_MSG" \
        --from "$CHARLIE_ADDRESS" \
        --chain-id "$CHAIN_ID" \
        --node "$NODE" \
        --gas auto \
        --gas-adjustment "$GAS_ADJUSTMENT" \
        --gas-prices "$GAS_PRICES" \
        --keyring-backend "$KEYRING_BACKEND" \
        --yes \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "Charlie 投票揭示成功"
    else
        log_error "Charlie 投票揭示失败"
        return 1
    fi
}

# 测试6: 执行抽奖
test_execute_lottery() {
    log_test "测试6: 执行抽奖"
    
    if [ ! -f .test_session_id ]; then
        log_error "未找到测试会话ID"
        return 1
    fi
    
    SESSION_ID=$(cat .test_session_id)
    
    # 等待揭示期结束（在实际测试中可能需要等待）
    log_info "等待揭示期结束..."
    sleep 5
    
    EXECUTE_MSG='{
        "execute_lottery": {
            "session_id": "'$SESSION_ID'"
        }
    }'
    
    RESULT=$(neutrond tx wasm execute "$CONTRACT_ADDR" "$EXECUTE_MSG" \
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
        log_info "抽奖执行成功"
        echo "$RESULT" | jq '.'
    else
        log_error "抽奖执行失败"
        return 1
    fi
}

# 测试7: 查询抽奖结果
test_query_result() {
    log_test "测试7: 查询抽奖结果"
    
    if [ ! -f .test_session_id ]; then
        log_error "未找到测试会话ID"
        return 1
    fi
    
    SESSION_ID=$(cat .test_session_id)
    
    RESULT=$(neutrond query wasm contract-state smart "$CONTRACT_ADDR" \
        '{"get_lottery_result": {"session_id": "'$SESSION_ID'"}}' \
        --node "$NODE" \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "抽奖结果查询成功"
        echo "$RESULT" | jq '.'
    else
        log_error "抽奖结果查询失败"
        return 1
    fi
}

# 测试8: 查询合约统计
test_query_stats() {
    log_test "测试8: 查询合约统计"
    
    RESULT=$(neutrond query wasm contract-state smart "$CONTRACT_ADDR" \
        '{"get_contract_stats": {}}' \
        --node "$NODE" \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "合约统计查询成功"
        echo "$RESULT" | jq '.'
    else
        log_error "合约统计查询失败"
        return 1
    fi
}

# 测试9: 列出所有会话
test_list_sessions() {
    log_test "测试9: 列出所有会话"
    
    RESULT=$(neutrond query wasm contract-state smart "$CONTRACT_ADDR" \
        '{"list_sessions": {"start_after": null, "limit": 10}}' \
        --node "$NODE" \
        --output json)
    
    if [ $? -eq 0 ]; then
        log_info "会话列表查询成功"
        echo "$RESULT" | jq '.'
    else
        log_error "会话列表查询失败"
        return 1
    fi
}

# 测试10: 错误处理测试
test_error_handling() {
    log_test "测试10: 错误处理测试"
    
    # 测试重复提交承诺
    if [ -f .test_session_id ]; then
        SESSION_ID=$(cat .test_session_id)
        
        ALICE_MSG='{
            "submit_commitment": {
                "session_id": "'$SESSION_ID'",
                "commitment_hash": "alice_duplicate_commitment",
                "salt": "alice_duplicate_salt"
            }
        }'
        
        RESULT=$(neutrond tx wasm execute "$CONTRACT_ADDR" "$ALICE_MSG" \
            --from "$ALICE_ADDRESS" \
            --chain-id "$CHAIN_ID" \
            --node "$NODE" \
            --gas auto \
            --gas-adjustment "$GAS_ADJUSTMENT" \
            --gas-prices "$GAS_PRICES" \
            --keyring-backend "$KEYRING_BACKEND" \
            --yes \
            --output json 2>&1)
        
        if echo "$RESULT" | grep -q "Commitment already submitted"; then
            log_info "重复提交承诺错误处理测试通过"
        else
            log_warn "重复提交承诺错误处理测试未通过"
        fi
    fi
}

# 运行所有测试
run_all_tests() {
    log_info "开始运行所有测试..."
    
    local failed_tests=0
    
    # 运行测试
    test_create_lottery || ((failed_tests++))
    test_query_lottery || ((failed_tests++))
    test_submit_commitment || ((failed_tests++))
    test_query_commitment || ((failed_tests++))
    test_reveal_vote || ((failed_tests++))
    test_execute_lottery || ((failed_tests++))
    test_query_result || ((failed_tests++))
    test_query_stats || ((failed_tests++))
    test_list_sessions || ((failed_tests++))
    test_error_handling || ((failed_tests++))
    
    # 输出测试结果
    if [ $failed_tests -eq 0 ]; then
        log_info "所有测试通过！"
    else
        log_error "$failed_tests 个测试失败"
        exit 1
    fi
}

# 主函数
main() {
    log_info "开始测试单目标抽奖决策智能合约..."
    
    # 加载配置文件
    load_config "${2:-config/neutron.env}"
    
    check_contract
    
    # 检查参数
    if [ "$1" = "all" ]; then
        run_all_tests
    elif [ "$1" = "create" ]; then
        test_create_lottery
    elif [ "$1" = "query" ]; then
        test_query_lottery
    elif [ "$1" = "commit" ]; then
        test_submit_commitment
    elif [ "$1" = "reveal" ]; then
        test_reveal_vote
    elif [ "$1" = "execute" ]; then
        test_execute_lottery
    elif [ "$1" = "result" ]; then
        test_query_result
    elif [ "$1" = "stats" ]; then
        test_query_stats
    elif [ "$1" = "list" ]; then
        test_list_sessions
    elif [ "$1" = "error" ]; then
        test_error_handling
    else
        log_info "用法: $0 [all|create|query|commit|reveal|execute|result|stats|list|error] [config_file]"
        log_info "  all     - 运行所有测试"
        log_info "  create  - 测试创建抽奖"
        log_info "  query   - 测试查询抽奖"
        log_info "  commit  - 测试提交承诺"
        log_info "  reveal  - 测试揭示投票"
        log_info "  execute - 测试执行抽奖"
        log_info "  result  - 测试查询结果"
        log_info "  stats   - 测试查询统计"
        log_info "  list    - 测试列出会话"
        log_info "  error   - 测试错误处理"
        log_info "  config_file - 可选，指定配置文件路径"
        exit 1
    fi
}

# 运行主函数
main "$@"
