#!/bin/bash

# 测试账号设置脚本
# 用于设置 Neutron 测试网的测试账号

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

# 配置文件加载
load_config() {
    local config_file="${1:-config/neutron.env}"
    
    if [ -f "$config_file" ]; then
        log_info "加载配置文件: $config_file"
        source "$config_file"
    else
        log_error "配置文件 $config_file 不存在"
        exit 1
    fi
}

# 生成新的测试账号
generate_test_account() {
    log_info "生成新的测试账号..."
    
    local account_name="${NEUTRON_TEST_ACCOUNT_NAME:-test-account}"
    local keyring_backend="${KEYRING_BACKEND:-file}"
    
    # 生成新账号
    local result=$(neutrond keys add "$account_name" \
        --keyring-backend "$keyring_backend" \
        --output json 2>/dev/null)
    
    if [ $? -eq 0 ]; then
        local address=$(echo "$result" | jq -r '.address')
        local mnemonic=$(echo "$result" | jq -r '.mnemonic')
        
        log_info "测试账号创建成功！"
        log_info "账号名称: $account_name"
        log_info "账号地址: $address"
        log_warn "请妥善保存以下助记词："
        echo -e "${YELLOW}$mnemonic${NC}"
        echo ""
        log_info "请将助记词添加到配置文件中："
        echo "NEUTRON_TEST_MNEMONIC=\"$mnemonic\""
        echo "NEUTRON_TEST_ACCOUNT_ADDR=\"$address\""
        
        return 0
    else
        log_error "测试账号创建失败"
        return 1
    fi
}

# 从助记词恢复测试账号
recover_test_account() {
    log_info "从助记词恢复测试账号..."
    
    local account_name="${NEUTRON_TEST_ACCOUNT_NAME:-test-account}"
    local keyring_backend="${KEYRING_BACKEND:-file}"
    local mnemonic="${NEUTRON_TEST_MNEMONIC:-}"
    
    if [ -z "$mnemonic" ]; then
        log_error "未提供助记词，请设置 NEUTRON_TEST_MNEMONIC 环境变量"
        return 1
    fi
    
    # 检查账号是否已存在
    if neutrond keys show "$account_name" --keyring-backend "$keyring_backend" &>/dev/null; then
        log_warn "账号 $account_name 已存在，是否覆盖？(y/n)"
        read -n 1 -r
        echo
        if [[ ! $REPLY =~ ^[Yy]$ ]]; then
            log_info "跳过账号恢复"
            return 0
        fi
    fi
    
    # 从助记词恢复账号
    echo "$mnemonic" | neutrond keys add "$account_name" \
        --recover \
        --keyring-backend "$keyring_backend" \
        --output json > /dev/null 2>&1
    
    if [ $? -eq 0 ]; then
        local address=$(neutrond keys show "$account_name" \
            --keyring-backend "$keyring_backend" \
            --address --output json | jq -r '.')
        
        log_info "测试账号恢复成功！"
        log_info "账号名称: $account_name"
        log_info "账号地址: $address"
        
        return 0
    else
        log_error "测试账号恢复失败"
        return 1
    fi
}

# 检查账号状态
check_account_status() {
    log_info "检查账号状态..."
    
    local account_name="${NEUTRON_TEST_ACCOUNT_NAME:-test-account}"
    local keyring_backend="${KEYRING_BACKEND:-file}"
    local node="${NODE:-https://rpc.testnet.neutron.org:443}"
    
    # 检查账号是否存在
    if ! neutrond keys show "$account_name" --keyring-backend "$keyring_backend" &>/dev/null; then
        log_error "账号 $account_name 不存在"
        return 1
    fi
    
    local address=$(neutrond keys show "$account_name" \
        --keyring-backend "$keyring_backend" \
        --address --output json | jq -r '.')
    
    log_info "账号名称: $account_name"
    log_info "账号地址: $address"
    
    # 检查账号余额
    local balance=$(neutrond query bank balances "$address" \
        --node "$node" \
        --output json 2>/dev/null | jq -r '.balances[] | select(.denom=="'${NEUTRON_DENOM:-untrn}'") | .amount // "0"')
    
    if [ -n "$balance" ] && [ "$balance" != "0" ]; then
        log_info "账号余额: $balance ${NEUTRON_DENOM:-untrn}"
    else
        log_warn "账号余额不足或为0"
        log_info "请通过以下方式获取测试代币："
        log_info "1. Neutron Discord #testnet-faucet 频道: \$request $address"
        log_info "2. 水龙头网站: ${NEUTRON_FAUCET:-https://faucet.testnet.neutron.org}"
    fi
    
    return 0
}

# 请求测试代币
request_test_tokens() {
    log_info "请求测试代币..."
    
    local account_name="${NEUTRON_TEST_ACCOUNT_NAME:-test-account}"
    local keyring_backend="${KEYRING_BACKEND:-file}"
    local node="${NODE:-https://rpc.testnet.neutron.org:443}"
    
    # 获取账号地址
    local address=$(neutrond keys show "$account_name" \
        --keyring-backend "$keyring_backend" \
        --address --output json | jq -r '.')
    
    if [ -z "$address" ]; then
        log_error "无法获取账号地址"
        return 1
    fi
    
    log_info "账号地址: $address"
    log_info "请在 Neutron Discord #testnet-faucet 频道使用以下命令请求代币:"
    echo -e "${YELLOW}\$request $address${NC}"
    echo ""
    log_info "或者访问水龙头网站:"
    echo -e "${YELLOW}${NEUTRON_FAUCET:-https://faucet.testnet.neutron.org}${NC}"
    echo ""
    
    # 等待用户确认
    read -p "是否已获取测试代币？(y/n): " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        log_info "验证账号余额..."
        check_account_status
    else
        log_warn "请先获取测试代币后再继续"
        return 1
    fi
}

# 主函数
main() {
    log_info "Neutron 测试账号设置工具"
    echo ""
    
    # 加载配置文件
    load_config "${1:-config/neutron.env}"
    
    case "${2:-status}" in
        "generate")
            generate_test_account
            ;;
        "recover")
            recover_test_account
            ;;
        "status")
            check_account_status
            ;;
        "request")
            request_test_tokens
            ;;
        "help"|"-h"|"--help")
            echo "用法: $0 [config_file] [command]"
            echo ""
            echo "命令:"
            echo "  generate  - 生成新的测试账号"
            echo "  recover   - 从助记词恢复测试账号"
            echo "  status    - 检查账号状态（默认）"
            echo "  request   - 请求测试代币"
            echo "  help      - 显示此帮助信息"
            echo ""
            echo "示例:"
            echo "  $0 config/neutron.env generate"
            echo "  $0 config/neutron.env recover"
            echo "  $0 config/neutron.env status"
            echo "  $0 config/neutron.env request"
            ;;
        *)
            log_error "未知命令: $2"
            echo "使用 '$0 help' 查看帮助信息"
            exit 1
            ;;
    esac
}

# 运行主函数
main "$@"
