# 配置文件说明

本目录包含项目的各种网络配置文件，用于不同环境的部署。

## 配置文件列表

### Neutron 网络配置

#### `neutron.env` - Neutron 测试网配置
- **网络**: Neutron 测试网 (pion-1)
- **用途**: 开发和测试
- **特点**: 免费代币，快速部署

#### `neutron-mainnet.env` - Neutron 主网配置
- **网络**: Neutron 主网 (neutron-1)
- **用途**: 生产环境
- **特点**: 真实代币，需要谨慎操作

## 使用方法

### 1. 选择配置文件
```bash
# 使用测试网配置
make config-testnet

# 使用主网配置
make config-mainnet
```

### 2. 部署合约
```bash
# 部署到测试网
make neutron-deploy

# 部署到主网
make neutron-deploy-mainnet
```

### 3. 手动配置
```bash
# 复制配置文件
cp config/neutron.env .env

# 编辑配置文件
vim .env

# 运行部署脚本
./scripts/deploy.sh config/neutron.env
```

### 4. 测试账号管理
```bash
# 生成新的测试账号
make test-account-generate

# 从助记词恢复测试账号
make test-account-recover

# 检查测试账号状态
make test-account-status

# 请求测试代币
make test-account-request

# 或者直接使用脚本
./scripts/setup-test-account.sh config/neutron.env generate
./scripts/setup-test-account.sh config/neutron.env recover
./scripts/setup-test-account.sh config/neutron.env status
./scripts/setup-test-account.sh config/neutron.env request
```

## 配置项说明

### 网络配置
- `NEUTRON_CHAIN_ID`: 链ID
- `NEUTRON_RPC`: RPC节点地址
- `NEUTRON_REST`: REST API地址
- `NEUTRON_GAS_PRICES`: Gas价格
- `NEUTRON_GAS_ADJUSTMENT`: Gas调整系数
- `NEUTRON_DENOM`: 代币单位

### 账户配置
- `NEUTRON_ADMIN_KEY`: 管理员密钥名称
- `NEUTRON_ADMIN_ADDR`: 管理员地址
- `KEYRING_BACKEND`: 密钥存储后端

### 测试账号配置
- `NEUTRON_TEST_MNEMONIC`: 测试账号助记词
- `NEUTRON_TEST_ACCOUNT_NAME`: 测试账号名称
- `NEUTRON_TEST_ACCOUNT_ADDR`: 测试账号地址
- `AUTO_RECOVER_TEST_ACCOUNT`: 是否自动恢复测试账号

### 合约配置
- `LOTTERY_CONTRACT_NAME`: 抽奖合约名称
- `NFT_META_CONTRACT_NAME`: NFT元数据合约名称
- `LOTTERY_LABEL`: 抽奖合约标签
- `NFT_META_LABEL`: NFT合约标签

### 开发配置
- `RUST_LOG`: Rust日志级别
- `CARGO_TARGET_DIR`: 编译目标目录
- `TX_TIMEOUT`: 交易超时时间
- `BROADCAST_MODE`: 广播模式

## 安全注意事项

1. **主网部署前务必在测试网验证**
2. **妥善保管管理员私钥**
3. **定期备份重要配置**
4. **使用多重签名保护重要操作**

## 故障排除

### 常见问题
1. **RPC连接失败**: 检查网络连接和RPC地址
2. **Gas不足**: 增加Gas限制或调整Gas价格
3. **权限错误**: 检查管理员地址和密钥配置
4. **合约部署失败**: 检查合约代码和参数

### 调试命令
```bash
# 检查网络状态
neutrond status --node $NEUTRON_RPC

# 查看账户余额
neutrond query bank balances $NEUTRON_ADMIN_ADDR --node $NEUTRON_RPC

# 查看交易详情
neutrond query tx $TX_HASH --node $NEUTRON_RPC
```
