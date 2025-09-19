# Neutron 测试网快速开始指南

本指南将帮助您快速在 Neutron 测试网上部署和测试小规模NFT抽奖决策系统。

## 🚀 快速开始

### 1. 环境准备

```bash
# 安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown

# 安装 Neutron CLI
# 请参考 Neutron 官方文档安装 neutrond

# 安装其他依赖
cargo install cosmwasm-check wasm-opt
sudo apt-get install jq  # Ubuntu/Debian
```

### 2. 设置测试账号

```bash
# 生成新的测试账号
make test-account-generate

# 将生成的助记词添加到配置文件
vim config/neutron.env
# 设置 NEUTRON_TEST_MNEMONIC 和 NEUTRON_TEST_ACCOUNT_ADDR

# 请求测试代币
make test-account-request
```

### 3. 部署合约

```bash
# 使用测试网配置
make config-testnet

# 部署到测试网
make neutron-deploy
```

### 4. 测试合约

```bash
# 运行所有测试
make neutron-test

# 查询合约状态
make neutron-query
```

## 📋 详细步骤

### 步骤1: 生成测试账号

```bash
# 生成新账号
./scripts/setup-test-account.sh config/neutron.env generate
```

输出示例：
```
[INFO] 测试账号创建成功！
[INFO] 账号名称: test-account
[INFO] 账号地址: neutron1abc123...
[WARN] 请妥善保存以下助记词：
abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about
```

### 步骤2: 配置环境

编辑 `config/neutron.env` 文件：

```bash
# 设置测试账号助记词
NEUTRON_TEST_MNEMONIC="abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"

# 设置测试账号地址
NEUTRON_TEST_ACCOUNT_ADDR="neutron1abc123..."

# 启用自动恢复
AUTO_RECOVER_TEST_ACCOUNT=true
```

### 步骤3: 获取测试代币

```bash
# 检查账号状态
make test-account-status

# 请求测试代币
make test-account-request
```

按照提示在 Neutron Discord #testnet-faucet 频道请求代币：
```
$request neutron1abc123...
```

### 步骤4: 部署合约

```bash
# 编译合约
make build

# 部署到测试网
make neutron-deploy
```

### 步骤5: 验证部署

```bash
# 查询合约状态
make neutron-query

# 运行测试
make neutron-test
```

## 🔧 高级配置

### 使用自定义配置

```bash
# 创建自定义配置文件
cp config/neutron.env config/my-config.env

# 编辑配置
vim config/my-config.env

# 使用自定义配置部署
./scripts/deploy.sh config/my-config.env
```

### 主网部署

```bash
# 切换到主网配置
make config-mainnet

# 编辑主网配置
vim config/neutron-mainnet.env

# 部署到主网
make neutron-deploy-mainnet
```

## 🐛 故障排除

### 常见问题

1. **账号创建失败**
   ```bash
   # 检查 neutrond 是否正确安装
   neutrond version
   
   # 检查密钥环后端
   neutrond keys list --keyring-backend file
   ```

2. **代币余额不足**
   ```bash
   # 检查账号余额
   make test-account-status
   
   # 请求更多代币
   make test-account-request
   ```

3. **合约部署失败**
   ```bash
   # 检查网络连接
   neutrond status --node https://rpc.testnet.neutron.org:443
   
   # 检查 Gas 设置
   echo $NEUTRON_GAS_PRICES
   echo $NEUTRON_GAS_ADJUSTMENT
   ```

### 调试命令

```bash
# 查看网络状态
neutrond status --node https://rpc.testnet.neutron.org:443

# 查看账号余额
neutrond query bank balances $NEUTRON_TEST_ACCOUNT_ADDR --node https://rpc.testnet.neutron.org:443

# 查看交易详情
neutrond query tx $TX_HASH --node https://rpc.testnet.neutron.org:443
```

## 📚 更多信息

- [Neutron 官方文档](https://docs.neutron.org)
- [CosmWasm 文档](https://docs.cosmwasm.com)
- [项目配置说明](config/README.md)
- [部署指南](部署指南.md)

## 🆘 获取帮助

如果遇到问题，请：

1. 查看本文档的故障排除部分
2. 检查 Neutron 官方文档
3. 在项目 Issues 中提问
4. 联系项目维护者
