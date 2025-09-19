# 小规模单目标决策智能合约（等权，<100人）

这是一个独立的智能合约，实现n个人抽奖分给一个人的去中心化算法。基于比特承诺模型，确保抽奖过程的公平性和不可预测性。

## 功能特性

- **去中心化抽奖**: 实现n个人抽奖分给一个人的公平算法
- **比特承诺协议**: 确保投票隐私保护，支持承诺-揭示两阶段流程
- **等权抽奖**: 当前版本仅支持等权重抽奖（< 100 人的小规模场景）
- **时间控制**: 可配置的承诺期和揭示期
- **结果验证**: 提供完整的结果验证和审计跟踪
- **管理员功能**: 支持合约暂停、配置更新等管理功能
- **多链支持**: 优先支持 Neutron 网络，同时兼容 Luckee DAO 与 Archway

## 使用限制（重要）

- 仅支持等权重投票/抽奖，不支持权重；权重与大规模场景将由后续专门合约处理。
- 参与者规模建议 < 100 人；超出将可能导致 Gas 成本或分页导入复杂度增加。
- 推荐结合外部 NFT 合约进行参与者资格管理；抽奖期内可采用时间窗口锁转移的 NFT 约束（详见 doc/NFT参与者管理方案设计文档.md）。

## 合约接口

### 实例化消息 (InstantiateMsg)

```rust
pub struct InstantiateMsg {
    pub admin: String,                           // 管理员地址
    pub min_participants: u32,                  // 最小参与者数量
    pub max_participants: u32,                  // 最大参与者数量
    pub default_commitment_duration: u64,       // 默认承诺期（秒）
    pub default_reveal_duration: u64,           // 默认揭示期（秒）
    pub fee_amount: Option<Uint128>,            // 可选的手续费
}
```

### 执行消息 (ExecuteMsg)

#### 基于NFT创建抽奖会话
```rust
CreateLotteryFromNft {
    title: String,                              // 抽奖标题
    description: String,                        // 抽奖描述
    nft_contract: String,                       // NFT合约地址
}
```

#### 提交承诺
```rust
SubmitCommitment {
    session_id: String,                         // 会话ID
    commitment_hash: String,                    // 承诺哈希
    salt: String,                              // 随机盐值
}
```

#### 揭示投票
```rust
RevealVote {
    session_id: String,                         // 会话ID
    vote_data: Binary,                         // 投票数据
    salt: String,                              // 随机盐值
}
```

#### 执行抽奖
```rust
ExecuteLottery {
    session_id: String,                         // 会话ID
    random_seed: Option<u64>,                  // 随机种子（可选）
}
```

#### 取消抽奖
```rust
CancelLottery {
    session_id: String,                         // 会话ID
}
```

### 查询消息 (QueryMsg)

#### 获取抽奖会话信息
```rust
GetLotterySession { session_id: String }
```

#### 获取参与者承诺
```rust
GetCommitment { 
    session_id: String, 
    participant: String 
}
```

#### 获取抽奖结果
```rust
GetLotteryResult { session_id: String }
```

#### 列出所有会话
```rust
ListSessions { 
    start_after: Option<String>, 
    limit: Option<u32>,
    status: Option<LotteryStatus>,
}
```

#### 获取合约统计
```rust
GetContractStats {}
```

## 抽奖流程

### 1. 创建抽奖会话
- 创建者调用 `CreateLotteryFromNft` 创建抽奖会话
- 指定NFT合约地址，系统会自动分发NFT给参与者
- 设置承诺期和揭示期时间

### 2. 承诺阶段
- 参与者调用 `SubmitCommitment` 提交承诺
- 提交加密的投票数据和随机盐值
- 系统记录承诺哈希值

### 3. 揭示阶段
- 参与者调用 `RevealVote` 揭示投票
- 提交原始投票数据和随机盐值
- 系统验证承诺的有效性

### 4. 执行抽奖
- 在揭示期结束后调用 `ExecuteLottery`
- 使用单目标算法执行抽奖
- 生成随机种子并选择获胜者

## 算法实现

合约集成了 `single-target-algorithm` 库，实现了以下算法特性：

- **均匀选择**: 等权重随机选择
- **结果验证**: 提供完整的结果验证机制
- **随机性保证**: 基于区块哈希和时间戳的随机种子生成

## 部署指南

### 支持的区块链网络

- **Neutron（主推荐）**: 主网 neutron-1、测试网 pion-1
- **Luckee DAO**: 主网和测试网
 

### 1. 编译合约

```bash
# 进入合约目录
cd small-scale-single-target-contract

# 编译合约
cargo build --release --target wasm32-unknown-unknown

# 优化合约（可选）
# 使用 Docker 运行 cosmwasm-opt 优化器
docker run --rm -v "$(pwd)":/code \
  --mount type=volume,source="$(basename "$(pwd)")_cache",target=/target \
  --mount type=volume,source=registry_cache,target=/usr/local/cargo/registry \
  cosmwasm/rust-optimizer:0.14.0

# 优化后的文件将生成在 artifacts/ 目录中
```

### 2. Neutron 链部署（主推荐）

#### 前置要求

```bash
# 安装 Neutron CLI（neutrond），参考官方文档或通过包管理器安装
# 下面示例假设已安装 neutrond

# 配置网络（主网）
neutrond config node https://rpc.mainnet.neutron.org:443
neutrond config chain-id neutron-1

# 或者配置测试网（pion-1）
neutrond config node https://rpc.testnet.neutron.org:443
neutrond config chain-id pion-1

# 创建钱包（建议 file 后端）
neutrond keys add admin --keyring-backend file
```

#### 部署合约

##### 测试网部署（pion-1）
```bash
# 上传合约代码（测试网）
neutrond tx wasm store target/wasm32-unknown-unknown/release/small_scale_single_target_contract.wasm \
  --from admin \
  --chain-id pion-1 \
  --node https://rpc.testnet.neutron.org:443 \
  --gas auto --gas-adjustment 1.4 \
  --gas-prices 0.025untrn \
  --keyring-backend file \
  --yes

# 实例化合约（测试网）
neutrond tx wasm instantiate $CODE_ID \
  '{
    "admin": "neutron1...",
    "min_participants": 2,
    "max_participants": 100,
    "default_commitment_duration": 86400,
    "default_reveal_duration": 86400,
    "fee_amount": null
  }' \
  --from admin \
  --chain-id pion-1 \
  --node https://rpc.testnet.neutron.org:443 \
  --gas auto --gas-adjustment 1.4 \
  --gas-prices 0.025untrn \
  --keyring-backend file \
  --label "Single Target Lottery Contract" \
  --yes
```

##### 主网部署（neutron-1）
```bash
# 上传合约代码（主网）
neutrond tx wasm store target/wasm32-unknown-unknown/release/small_scale_single_target_contract.wasm \
  --from admin \
  --chain-id neutron-1 \
  --node https://rpc.mainnet.neutron.org:443 \
  --gas auto --gas-adjustment 1.4 \
  --gas-prices 0.025untrn \
  --keyring-backend file \
  --yes

# 实例化合约（主网）
neutrond tx wasm instantiate $CODE_ID \
  '{
    "admin": "neutron1...",
    "min_participants": 2,
    "max_participants": 100,
    "default_commitment_duration": 86400,
    "default_reveal_duration": 86400,
    "fee_amount": null
  }' \
  --from admin \
  --chain-id neutron-1 \
  --node https://rpc.mainnet.neutron.org:443 \
  --gas auto --gas-adjustment 1.4 \
  --gas-prices 0.025untrn \
  --keyring-backend file \
  --label "Single Target Lottery Contract" \
  --yes
```

### 3. Luckee DAO 链部署

#### 上传合约代码
```bash
wasmd tx wasm store target/wasm32-unknown-unknown/release/small_scale_single_target_contract.wasm \
  --from admin \
  --chain-id luckee-dao \
  --gas auto \
  --gas-adjustment 1.3
```

#### 实例化合约
```bash
wasmd tx wasm instantiate $CODE_ID \
  '{
    "admin": "luckee1...",
    "min_participants": 2,
    "max_participants": 1000,
    "default_commitment_duration": 86400,
    "default_reveal_duration": 86400,
    "fee_amount": null
  }' \
  --from admin \
  --chain-id luckee-dao \
  --label "Single Target Lottery Contract"
```


## 使用示例

### Luckee DAO 链示例

#### 创建抽奖会话
```bash
wasmd tx wasm execute $CONTRACT_ADDR \
  '{
    "create_lottery_from_nft": {
      "title": "Test Lottery",
      "description": "A test lottery",
      "nft_contract": "nft_contract_address"
    }
  }' \
  --from admin
```

#### 提交承诺
```bash
wasmd tx wasm execute $CONTRACT_ADDR \
  '{
    "submit_commitment": {
      "session_id": "lottery_000001",
      "commitment_hash": "abc123...",
      "salt": "random_salt"
    }
  }' \
  --from alice
```

#### 执行抽奖
```bash
wasmd tx wasm execute $CONTRACT_ADDR \
  '{
    "execute_lottery": {
      "session_id": "lottery_000001"
    }
  }' \
  --from admin
```

### Neutron 链示例（主推荐）

#### 测试网示例（pion-1）
```bash
# 创建抽奖会话（测试网）
neutrond tx wasm execute $CONTRACT_ADDR \
  '{
    "create_lottery_from_nft": {
      "title": "Neutron Test Lottery",
      "description": "Test lottery on Neutron testnet",
      "nft_contract": "nft_contract_address"
    }
  }' \
  --from admin \
  --chain-id pion-1 \
  --node https://rpc.testnet.neutron.org:443 \
  --gas auto --gas-adjustment 1.4 \
  --gas-prices 0.025untrn \
  --keyring-backend file \
  --yes
```

#### 主网示例（neutron-1）
```bash
# 创建抽奖会话（主网）
neutrond tx wasm execute $CONTRACT_ADDR \
  '{
    "create_lottery_from_nft": {
      "title": "Neutron Mainnet Lottery",
      "description": "Production lottery on Neutron mainnet",
      "nft_contract": "nft_contract_address"
    }
  }' \
  --from admin \
  --chain-id neutron-1 \
  --node https://rpc.mainnet.neutron.org:443 \
  --gas auto --gas-adjustment 1.4 \
  --gas-prices 0.025untrn \
  --keyring-backend file \
  --yes
```

### （已移除）Archway 示例
为统一 Neutron 优先的部署与示例，本节已移除。如需参考 Archway，请查阅历史归档文档于 `doc/archive/`。

## 查询操作

### 查询合约配置

#### Luckee DAO 链
```bash
wasmd query wasm contract-state smart $CONTRACT_ADDR '{"get_config":{}}' --output json
```

#### Neutron 链（测试网）
```bash
neutrond query wasm contract-state smart $CONTRACT_ADDR \
  '{"get_config":{}}' \
  --node https://rpc.testnet.neutron.org:443 \
  --output json
```

#### Neutron 链（主网）
```bash
neutrond query wasm contract-state smart $CONTRACT_ADDR \
  '{"get_config":{}}' \
  --node https://rpc.mainnet.neutron.org:443 \
  --output json
```

### 查询合约统计

#### Luckee DAO 链
```bash
wasmd query wasm contract-state smart $CONTRACT_ADDR '{"get_contract_stats":{}}' --output json
```

#### Neutron 链
```bash
neutrond query wasm contract-state smart $CONTRACT_ADDR \
  '{"get_contract_stats":{}}' \
  --node https://rpc.mainnet.neutron.org:443 \
  --output json
```

### 查询抽奖会话

#### Luckee DAO 链
```bash
wasmd query wasm contract-state smart $CONTRACT_ADDR '{"get_lottery_session":{"session_id":"lottery_000001"}}' --output json
```

#### Neutron 链
```bash
neutrond query wasm contract-state smart $CONTRACT_ADDR \
  '{"get_lottery_session":{"session_id":"lottery_000001"}}' \
  --node https://rpc.mainnet.neutron.org:443 \
  --output json
```

### 查询抽奖结果

#### Luckee DAO 链
```bash
wasmd query wasm contract-state smart $CONTRACT_ADDR '{"get_lottery_result":{"session_id":"lottery_000001"}}' --output json
```

#### Neutron 链
```bash
neutrond query wasm contract-state smart $CONTRACT_ADDR \
  '{"get_lottery_result":{"session_id":"lottery_000001"}}' \
  --node https://rpc.mainnet.neutron.org:443 \
  --output json
```

### 列出所有会话

#### Luckee DAO 链
```bash
wasmd query wasm contract-state smart $CONTRACT_ADDR '{"list_sessions":{"start_after":null,"limit":10}}' --output json
```

#### Neutron 链
```bash
neutrond query wasm contract-state smart $CONTRACT_ADDR \
  '{"list_sessions":{"start_after":null,"limit":10}}' \
  --node https://rpc.mainnet.neutron.org:443 \
  --output json
```

## 安全特性

- **权限控制**: 只有管理员可以更新配置和暂停合约
- **时间验证**: 严格的时间窗口控制
- **状态检查**: 确保操作在正确的状态下执行
- **输入验证**: 完整的参数验证和边界检查
- **事件记录**: 详细的事件日志和审计跟踪

## 测试

### 运行测试

```bash
# 运行单元测试
cargo test

# 运行集成测试
cargo test --test integration_tests
```

### 使用 Makefile（示例）

```bash
# Neutron 链编译与测试（请在 Makefile 中添加相应目标后使用）
# make neutron-build
# make neutron-test
```

## 故障排除

### 常见错误

**错误**: `config/neutron.env not found`
**解决**: 在 `config/` 下创建并正确配置 `neutron.env`（或按 README 中的链参数直接通过命令行传参）

**错误**: `Failed to parse code id`
**解决**: 检查网络连接和 Gas 设置

**错误**: `Insufficient funds`
**解决**: 从水龙头获取更多测试代币

### 调试技巧

#### Luckee DAO 链
```bash
# 检查网络状态
wasmd status

# 检查账户余额
wasmd query bank balances $ADMIN_ADDRESS
```

#### Neutron 链
```bash
# 检查网络状态
neutrond status --node https://rpc.testnet.neutron.org:443 | cat

# 检查账户余额
neutrond query bank balances $(neutrond keys show admin -a --keyring-backend file) \
  --node https://rpc.testnet.neutron.org:443
```

## 生产部署

### 主网配置

#### Luckee DAO 主网
- 使用主网RPC端点
- 设置合适的Gas价格
- 使用硬件钱包存储私钥

#### Neutron 主网
参考：
```bash
NEUTRON_CHAIN_ID=neutron-1
NEUTRON_RPC=https://rpc.mainnet.neutron.org:443
NEUTRON_REST=https://api.mainnet.neutron.org:443
NEUTRON_GAS_PRICES=0.025untrn
NEUTRON_DENOM=untrn
```

### 安全考虑

- 使用硬件钱包存储私钥
- 设置合理的 Gas 限制
- 定期备份合约状态
- 监控合约活动

## 开发工具

### 开发工具
- Neutron CLI（neutrond）
- CosmWasm 工具链（wasm-opt、cosmwasm-check 等）

## 支持

- **Luckee DAO**: [项目文档](./README.md)
- **Neutron**: [Neutron 官方文档](https://docs.neutron.org)
- **社区**: [Neutron Discord](https://discord.gg/neutron)
- **GitHub**: [Neutron GitHub](https://github.com/neutron-org)
- **技术文档**: [Neutron 文档首页](https://docs.neutron.org)

## 许可证

MIT License