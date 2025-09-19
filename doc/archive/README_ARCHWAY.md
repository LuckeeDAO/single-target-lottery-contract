# 单目标抽奖决策智能合约 - Archway 部署指南

本文档专门介绍如何在 Archway 网络上部署和使用单目标抽奖决策智能合约。

## Archway 网络信息

- **测试网**: Constantine-3
- **RPC 端点**: https://rpc.constantine.archway.tech:443
- **REST 端点**: https://api.constantine.archway.tech:443
- **代币**: CONST (uconst)
- **Gas 价格**: 0.025uconst
- **水龙头**: https://faucet.constantine.archway.tech

## 前置要求

### 1. 安装 Archway CLI

```bash
# 安装 archwayd
curl -sSfL https://get.archway.io | sh

# 验证安装
archwayd version
```

### 2. 配置网络

```bash
# 添加 Constantine-3 网络
archwayd config node https://rpc.constantine.archway.tech:443
archwayd config chain-id constantine-3

# 创建钱包
archwayd keys add admin --keyring-backend os
```

### 3. 获取测试代币

访问 [Archway 水龙头](https://faucet.constantine.archway.tech) 获取测试代币。

## 快速开始

### 1. 配置环境

```bash
# 复制配置文件
cp config/archway.env .env

# 编辑配置文件
nano .env
```

更新以下配置：
```bash
ARCHWAY_CHAIN_ID=constantine-3
ARCHWAY_RPC=https://rpc.constantine.archway.tech:443
ARCHWAY_REST=https://api.constantine.archway.tech:443
ARCHWAY_GAS_PRICES=0.025uconst
ARCHWAY_GAS_ADJUSTMENT=1.4
ARCHWAY_DENOM=uconst
ARCHWAY_ADMIN_KEY=admin
ARCHWAY_ADMIN_ADDR=archway1your_address_here
```

### 2. 部署合约

```bash
# 使用 Makefile 部署
make archway-deploy

# 或直接使用脚本
./scripts/deploy_archway.sh
```

### 3. 验证部署

```bash
# 查询合约状态
make archway-query

# 或直接查询
archwayd query wasm contract $(cat .contract_addr) --node https://rpc.constantine.archway.tech:443
```

## 使用合约

### 1. 创建抽奖会话

```bash
# 使用 Makefile
make archway-create-lottery

# 或直接执行
archwayd tx wasm execute $(cat .contract_addr) \
  '{"create_lottery_from_nft":{"title":"Archway Lottery","description":"Test lottery on Archway","nft_contract":"nft_contract_address"}}' \
  --from admin \
  --chain-id constantine-3 \
  --node https://rpc.constantine.archway.tech:443 \
  --gas auto --gas-adjustment 1.4 \
  --gas-prices 0.025uconst \
  --keyring-backend os \
  --yes
```

### 2. 提交承诺

```bash
archwayd tx wasm execute $(cat .contract_addr) \
  '{"submit_commitment":{"session_id":"lottery_000001","commitment_hash":"0x1234567890abcdef","salt":"random_salt"}}' \
  --from alice \
  --chain-id constantine-3 \
  --node https://rpc.constantine.archway.tech:443 \
  --gas auto --gas-adjustment 1.4 \
  --gas-prices 0.025uconst \
  --keyring-backend os \
  --yes
```

### 3. 揭示投票

```bash
archwayd tx wasm execute $(cat .contract_addr) \
  '{"reveal_vote":{"session_id":"lottery_000001","vote_data":"YWxpY2Vfdm90ZV9kYXRh","salt":"random_salt"}}' \
  --from alice \
  --chain-id constantine-3 \
  --node https://rpc.constantine.archway.tech:443 \
  --gas auto --gas-adjustment 1.4 \
  --gas-prices 0.025uconst \
  --keyring-backend os \
  --yes
```

### 4. 执行抽奖

```bash
archwayd tx wasm execute $(cat .contract_addr) \
  '{"execute_lottery":{"session_id":"lottery_000001"}}' \
  --from admin \
  --chain-id constantine-3 \
  --node https://rpc.constantine.archway.tech:443 \
  --gas auto --gas-adjustment 1.4 \
  --gas-prices 0.025uconst \
  --keyring-backend os \
  --yes
```

## 查询操作

### 1. 查询合约配置

```bash
archwayd query wasm contract-state smart $(cat .contract_addr) \
  '{"get_config":{}}' \
  --node https://rpc.constantine.archway.tech:443 \
  --output json
```

### 2. 查询合约统计

```bash
archwayd query wasm contract-state smart $(cat .contract_addr) \
  '{"get_contract_stats":{}}' \
  --node https://rpc.constantine.archway.tech:443 \
  --output json
```

### 3. 查询抽奖会话

```bash
archwayd query wasm contract-state smart $(cat .contract_addr) \
  '{"get_lottery_session":{"session_id":"lottery_000001"}}' \
  --node https://rpc.constantine.archway.tech:443 \
  --output json
```

### 4. 查询抽奖结果

```bash
archwayd query wasm contract-state smart $(cat .contract_addr) \
  '{"get_lottery_result":{"session_id":"lottery_000001"}}' \
  --node https://rpc.constantine.archway.tech:443 \
  --output json
```

### 5. 列出所有会话

```bash
archwayd query wasm contract-state smart $(cat .contract_addr) \
  '{"list_sessions":{"start_after":null,"limit":10}}' \
  --node https://rpc.constantine.archway.tech:443 \
  --output json
```

## 测试

### 运行测试

```bash
# 运行单元测试
make test

# 运行 Archway 测试
make archway-test
```

### 测试脚本

```bash
# 运行完整测试
./scripts/test_archway.sh
```

## 故障排除

### 1. 常见错误

**错误**: `config/archway.env not found`
**解决**: 确保配置文件存在并正确配置

**错误**: `Failed to parse code id`
**解决**: 检查网络连接和 Gas 设置

**错误**: `Insufficient funds`
**解决**: 从水龙头获取更多测试代币

### 2. 调试技巧

```bash
# 检查网络状态
archwayd status --node https://rpc.constantine.archway.tech:443

# 检查账户余额
archwayd query bank balances $(archwayd keys show admin -a --keyring-backend os) \
  --node https://rpc.constantine.archway.tech:443

# 查看交易详情
archwayd query tx <tx_hash> --node https://rpc.constantine.archway.tech:443
```

## 生产部署

### 1. 主网配置

更新 `config/archway.env` 中的网络配置：

```bash
ARCHWAY_CHAIN_ID=archway-1
ARCHWAY_RPC=https://rpc.mainnet.archway.io:443
ARCHWAY_REST=https://api.mainnet.archway.io:443
ARCHWAY_GAS_PRICES=0.025uarch
ARCHWAY_DENOM=uarch
```

### 2. 安全考虑

- 使用硬件钱包存储私钥
- 设置合理的 Gas 限制
- 定期备份合约状态
- 监控合约活动

## 支持

- **文档**: [Archway 官方文档](https://docs.archway.io)
- **社区**: [Archway Discord](https://discord.gg/archway)
- **GitHub**: [Archway GitHub](https://github.com/archway-network)

## 许可证

MIT License
