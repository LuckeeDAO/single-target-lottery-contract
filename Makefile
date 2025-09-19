# 单目标抽奖决策智能合约 Makefile

# 配置
CONTRACT_NAME = small-scale-small-scale-single-target-contract
WASM_FILE = target/wasm32-unknown-unknown/release/$(CONTRACT_NAME).wasm
OPTIMIZED_WASM = target/wasm32-unknown-unknown/release/$(CONTRACT_NAME)_optimized.wasm

# 默认链配置 (Neutron 测试网 pion-1)
CHAIN_ID = pion-1
NODE = https://rpc.testnet.neutron.org:443
GAS_PRICES = 0.025untrn
GAS_ADJUSTMENT = 1.4
KEYRING_BACKEND = file

# 管理员地址（示例）
ADMIN_ADDRESS = neutron1admin...

# Neutron 主网（示例，可在调用时覆盖）
NEUTRON_MAINNET_CHAIN_ID = neutron-1
NEUTRON_MAINNET_NODE = https://rpc.mainnet.neutron.org:443
NEUTRON_MAINNET_GAS_PRICES = 0.025untrn
NEUTRON_MAINNET_GAS_ADJUSTMENT = 1.4

# 颜色输出
GREEN = \033[0;32m
YELLOW = \033[1;33m
RED = \033[0;31m
NC = \033[0m

.PHONY: help build optimize test clean deploy instantiate query create-lottery submit-commitment reveal-vote execute-lottery query-result query-stats neutron-deploy neutron-test neutron-query

# 默认目标
help:
	@echo "$(GREEN)小规模单目标决策合约 Makefile$(NC)"
	@echo ""
	@echo "可用命令:"
	@echo "  build              - 编译合约"
	@echo "  optimize           - 优化合约"
	@echo "  test               - 运行测试"
	@echo "  clean              - 清理构建文件"
	@echo ""
@echo "$(YELLOW)Neutron 链命令:$(NC)"
	@echo "  deploy             - 部署合约"
	@echo "  instantiate        - 实例化合约"
	@echo "  query              - 查询合约状态"
	@echo "  create-lottery     - 创建示例抽奖"
	@echo "  submit-commitment  - 提交承诺"
	@echo "  reveal-vote        - 揭示投票"
	@echo "  execute-lottery    - 执行抽奖"
	@echo "  query-result       - 查询抽奖结果"
	@echo "  query-stats        - 查询合约统计"
	@echo ""
	@echo "  neutron-deploy     - 使用脚本部署到 Neutron 测试网"
	@echo "  neutron-deploy-mainnet - 使用脚本部署到 Neutron 主网"
	@echo "  neutron-test       - 使用脚本测试 Neutron 合约"
	@echo "  neutron-test-nft   - 使用脚本测试 NFT 合约"
	@echo "  neutron-query      - 查询 Neutron 合约状态"
	@echo "  config-testnet     - 切换到测试网配置"
	@echo "  config-mainnet     - 切换到主网配置"
	@echo ""
	@echo "$(YELLOW)测试账号管理:$(NC)"
	@echo "  test-account-generate - 生成新的测试账号"
	@echo "  test-account-recover  - 从助记词恢复测试账号"
	@echo "  test-account-status   - 检查测试账号状态"
	@echo "  test-account-request  - 请求测试代币"
	@echo ""

# 编译合约
build:
	@echo "$(GREEN)编译合约...$(NC)"
	cargo build --release --target wasm32-unknown-unknown
	@echo "$(GREEN)编译完成$(NC)"

# 优化合约
optimize: build
    @echo "$(GREEN)优化合约...$(NC)"
    @if command -v wasm-opt >/dev/null 2>&1; then \
        wasm-opt -Oz $(WASM_FILE) -o $(OPTIMIZED_WASM); \
        echo "$(GREEN)优化完成$(NC)"; \
    else \
        echo "$(YELLOW)wasm-opt 未安装，跳过优化$(NC)"; \
    fi

# 运行测试
test:
	@echo "$(GREEN)运行测试...$(NC)"
	cargo test
	@echo "$(GREEN)测试完成$(NC)"

# 清理构建文件
clean:
	@echo "$(GREEN)清理构建文件...$(NC)"
	cargo clean
	rm -f .code_id .contract_addr
	@echo "$(GREEN)清理完成$(NC)"

# 部署合约（Neutron）
deploy: optimize
	@echo "$(GREEN)部署合约...$(NC)"
	@if [ -f $(OPTIMIZED_WASM) ]; then \
		WASM_FILE=$(OPTIMIZED_WASM); \
	else \
		WASM_FILE=$(WASM_FILE); \
	fi; \
	neutrond tx wasm store $$WASM_FILE \
		--from $(ADMIN_ADDRESS) \
		--chain-id $(CHAIN_ID) \
		--node $(NODE) \
		--gas auto \
		--gas-adjustment $(GAS_ADJUSTMENT) \
		--gas-prices $(GAS_PRICES) \
		--keyring-backend $(KEYRING_BACKEND) \
		--yes \
		--output json | jq -r '.logs[0].events[] | select(.type == "store_code") | .attributes[] | select(.key == "code_id") | .value' > .code_id; \
	if [ $$? -eq 0 ]; then \
		echo "$(GREEN)合约部署成功，代码ID: $$(cat .code_id)$(NC)"; \
	else \
		echo "$(RED)合约部署失败$(NC)"; \
		exit 1; \
	fi

# 实例化合约
instantiate: deploy
	@echo "$(GREEN)实例化合约...$(NC)"
	@if [ ! -f .code_id ]; then \
		echo "$(RED)未找到代码ID文件$(NC)"; \
		exit 1; \
	fi; \
	CODE_ID=$$(cat .code_id); \
	neutrond tx wasm instantiate $$CODE_ID \
		'{"admin":"$(ADMIN_ADDRESS)","min_participants":2,"max_participants":100,"default_commitment_duration":86400,"default_reveal_duration":86400,"fee_amount":null}' \
		--from $(ADMIN_ADDRESS) \
		--chain-id $(CHAIN_ID) \
		--node $(NODE) \
		--gas auto \
		--gas-adjustment $(GAS_ADJUSTMENT) \
		--gas-prices $(GAS_PRICES) \
		--keyring-backend $(KEYRING_BACKEND) \
		--label "Small Scale Single Target Contract" \
		--yes \
		--output json | jq -r '.logs[0].events[] | select(.type == "instantiate") | .attributes[] | select(.key == "_contract_address") | .value' > .contract_addr; \
	if [ $$? -eq 0 ]; then \
		echo "$(GREEN)合约实例化成功，地址: $$(cat .contract_addr)$(NC)"; \
	else \
		echo "$(RED)合约实例化失败$(NC)"; \
		exit 1; \
	fi

# 查询合约状态
query:
	@echo "$(GREEN)查询合约状态...$(NC)"
	@if [ ! -f .contract_addr ]; then \
		echo "$(RED)未找到合约地址文件$(NC)"; \
		exit 1; \
	fi; \
	CONTRACT_ADDR=$$(cat .contract_addr); \
	echo "$(GREEN)合约地址: $$CONTRACT_ADDR$(NC)"; \
	echo ""; \
	echo "$(GREEN)合约配置:$(NC)"; \
	neutrond query wasm contract-state smart $$CONTRACT_ADDR '{"get_config":{}}' --node $(NODE) --output json | jq '.'; \
	echo ""; \
	echo "$(GREEN)合约统计:$(NC)"; \
	neutrond query wasm contract-state smart $$CONTRACT_ADDR '{"get_contract_stats":{}}' --node $(NODE) --output json | jq '.'

# 创建示例抽奖
create-lottery:
	@echo "$(GREEN)创建示例抽奖...$(NC)"
	@if [ ! -f .contract_addr ]; then \
		echo "$(RED)未找到合约地址文件$(NC)"; \
		exit 1; \
	fi; \
	CONTRACT_ADDR=$$(cat .contract_addr); \
	neutrond tx wasm execute $$CONTRACT_ADDR \
		'{"create_lottery_from_nft":{"title":"Example Lottery","description":"An example lottery for testing","nft_contract":"neutron1nft_contract_address..."}}' \
		--from $(ADMIN_ADDRESS) \
		--chain-id $(CHAIN_ID) \
		--node $(NODE) \
		--gas auto \
		--gas-adjustment $(GAS_ADJUSTMENT) \
		--gas-prices $(GAS_PRICES) \
		--keyring-backend $(KEYRING_BACKEND) \
		--yes \
		--output json | jq '.'

# 提交承诺
submit-commitment:
	@echo "$(GREEN)提交承诺...$(NC)"
	@if [ ! -f .contract_addr ]; then \
		echo "$(RED)未找到合约地址文件$(NC)"; \
		exit 1; \
	fi; \
	CONTRACT_ADDR=$$(cat .contract_addr); \
    SESSION_ID=$$(neutrond query wasm contract-state smart $$CONTRACT_ADDR '{"list_sessions":{"start_after":null,"limit":1}}' --node $(NODE) --output json | jq -r '.data[0].session_id'); \
	if [ "$$SESSION_ID" = "null" ] || [ -z "$$SESSION_ID" ]; then \
		echo "$(RED)未找到抽奖会话$(NC)"; \
		exit 1; \
	fi; \
	echo "$(GREEN)使用会话ID: $$SESSION_ID$(NC)"; \
	neutrond tx wasm execute $$CONTRACT_ADDR \
		'{"submit_commitment":{"session_id":"'$$SESSION_ID'","commitment_hash":"alice_commitment_hash","salt":"alice_salt"}}' \
		--from alice \
		--chain-id $(CHAIN_ID) \
		--node $(NODE) \
		--gas auto \
		--gas-adjustment $(GAS_ADJUSTMENT) \
		--gas-prices $(GAS_PRICES) \
		--keyring-backend $(KEYRING_BACKEND) \
		--yes \
		--output json | jq '.'

# 揭示投票
reveal-vote:
	@echo "$(GREEN)揭示投票...$(NC)"
	@if [ ! -f .contract_addr ]; then \
		echo "$(RED)未找到合约地址文件$(NC)"; \
		exit 1; \
	fi; \
	CONTRACT_ADDR=$$(cat .contract_addr); \
    SESSION_ID=$$(neutrond query wasm contract-state smart $$CONTRACT_ADDR '{"list_sessions":{"start_after":null,"limit":1}}' --node $(NODE) --output json | jq -r '.data[0].session_id'); \
	if [ "$$SESSION_ID" = "null" ] || [ -z "$$SESSION_ID" ]; then \
		echo "$(RED)未找到抽奖会话$(NC)"; \
		exit 1; \
	fi; \
	echo "$(GREEN)使用会话ID: $$SESSION_ID$(NC)"; \
	neutrond tx wasm execute $$CONTRACT_ADDR \
		'{"reveal_vote":{"session_id":"'$$SESSION_ID'","vote_data":"YWxpY2Vfdm90ZV9kYXRh","salt":"alice_salt"}}' \
		--from alice \
		--chain-id $(CHAIN_ID) \
		--node $(NODE) \
		--gas auto \
		--gas-adjustment $(GAS_ADJUSTMENT) \
		--gas-prices $(GAS_PRICES) \
		--keyring-backend $(KEYRING_BACKEND) \
		--yes \
		--output json | jq '.'

# 执行抽奖
execute-lottery:
	@echo "$(GREEN)执行抽奖...$(NC)"
	@if [ ! -f .contract_addr ]; then \
		echo "$(RED)未找到合约地址文件$(NC)"; \
		exit 1; \
	fi; \
	CONTRACT_ADDR=$$(cat .contract_addr); \
    SESSION_ID=$$(neutrond query wasm contract-state smart $$CONTRACT_ADDR '{"list_sessions":{"start_after":null,"limit":1}}' --node $(NODE) --output json | jq -r '.data[0].session_id'); \
	if [ "$$SESSION_ID" = "null" ] || [ -z "$$SESSION_ID" ]; then \
		echo "$(RED)未找到抽奖会话$(NC)"; \
		exit 1; \
	fi; \
	echo "$(GREEN)使用会话ID: $$SESSION_ID$(NC)"; \
	neutrond tx wasm execute $$CONTRACT_ADDR \
		'{"execute_lottery":{"session_id":"'$$SESSION_ID'"}}' \
		--from $(ADMIN_ADDRESS) \
		--chain-id $(CHAIN_ID) \
		--node $(NODE) \
		--gas auto \
		--gas-adjustment $(GAS_ADJUSTMENT) \
		--gas-prices $(GAS_PRICES) \
		--keyring-backend $(KEYRING_BACKEND) \
		--yes \
		--output json | jq '.'

# 查询抽奖结果
query-result:
	@echo "$(GREEN)查询抽奖结果...$(NC)"
	@if [ ! -f .contract_addr ]; then \
		echo "$(RED)未找到合约地址文件$(NC)"; \
		exit 1; \
	fi; \
	CONTRACT_ADDR=$$(cat .contract_addr); \
    SESSION_ID=$$(neutrond query wasm contract-state smart $$CONTRACT_ADDR '{"list_sessions":{"start_after":null,"limit":1}}' --node $(NODE) --output json | jq -r '.data[0].session_id'); \
	if [ "$$SESSION_ID" = "null" ] || [ -z "$$SESSION_ID" ]; then \
		echo "$(RED)未找到抽奖会话$(NC)"; \
		exit 1; \
	fi; \
	echo "$(GREEN)使用会话ID: $$SESSION_ID$(NC)"; \
	neutrond query wasm contract-state smart $$CONTRACT_ADDR '{"get_lottery_result":{"session_id":"'$$SESSION_ID'"}}' --node $(NODE) --output json | jq '.'

# 查询合约统计
query-stats:
	@echo "$(GREEN)查询合约统计...$(NC)"
	@if [ ! -f .contract_addr ]; then \
		echo "$(RED)未找到合约地址文件$(NC)"; \
		exit 1; \
	fi; \
	CONTRACT_ADDR=$$(cat .contract_addr); \
	neutrond query wasm contract-state smart $$CONTRACT_ADDR '{"get_contract_stats":{}}' --node $(NODE) --output json | jq '.'

# 完整部署流程
deploy-full: clean build test deploy instantiate query
	@echo "$(GREEN)完整部署流程完成$(NC)"

# 运行完整测试
test-full: build test
	@echo "$(GREEN)完整测试流程完成$(NC)"

# ==================== Neutron 脚本命令 ====================

neutron-deploy:
	@./scripts/deploy.sh config/neutron.env

neutron-deploy-mainnet:
	@./scripts/deploy.sh config/neutron-mainnet.env

neutron-test:
	@./scripts/test.sh all

neutron-test-nft:
	@./scripts/test-nft-contract.sh all

neutron-query:
	@echo "$(GREEN)查询 Neutron 合约状态...$(NC)"
	@if [ ! -f .contract_addr ]; then \
		echo "$(RED)未找到合约地址，请先部署$(NC)"; \
		exit 1; \
	fi
	@CONTRACT_ADDR=$$(cat .contract_addr); \
	echo "$(GREEN)合约地址: $$CONTRACT_ADDR$(NC)"; \
	echo ""; \
	echo "$(GREEN)合约配置:$(NC)"; \
	neutrond query wasm contract-state smart $$CONTRACT_ADDR '{"get_config":{}}' --node $(NODE) --output json | jq '.'; \
	echo ""; \
	echo "$(GREEN)合约统计:$(NC)"; \
	neutrond query wasm contract-state smart $$CONTRACT_ADDR '{"get_contract_stats":{}}' --node $(NODE) --output json | jq '.'

# 配置文件管理
config-testnet:
	@echo "$(GREEN)使用测试网配置...$(NC)"
	@cp config/neutron.env .env

config-mainnet:
	@echo "$(GREEN)使用主网配置...$(NC)"
	@cp config/neutron-mainnet.env .env

# 测试账号管理
test-account-generate:
	@./scripts/setup-test-account.sh config/neutron.env generate

test-account-recover:
	@./scripts/setup-test-account.sh config/neutron.env recover

test-account-status:
	@./scripts/setup-test-account.sh config/neutron.env status

test-account-request:
	@./scripts/setup-test-account.sh config/neutron.env request
