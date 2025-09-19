# 小规模单目标决策智能合约（等权，<100人）

这是一个独立的智能合约，实现n个人抽奖分给一个人的去中心化算法。基于比特承诺模型，确保抽奖过程的公平性和不可预测性。

## 功能特性

- **去中心化抽奖**: 实现n个人抽奖分给一个人的公平算法
- **比特承诺协议**: 确保投票隐私保护，支持承诺-揭示两阶段流程
- **等权抽奖**: 当前版本仅支持等权重抽奖（< 100 人的小规模场景）
- **时间控制**: 可配置的承诺期和揭示期
- **结果验证**: 提供完整的结果验证和审计跟踪
- **管理员功能**: 支持合约暂停、配置更新等管理功能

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

#### 创建抽奖会话
```rust
CreateLottery {
    title: String,                              // 抽奖标题
    description: String,                        // 抽奖描述
    participants: Vec<String>,                  // 参与者列表
    commitment_duration: Option<u64>,           // 承诺期（可选）
    reveal_duration: Option<u64>,              // 揭示期（可选）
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
- 创建者调用 `CreateLottery` 创建抽奖会话
- 指定参与者列表（等权重）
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

## 部署说明

### 1. 编译合约

```bash
# 进入合约目录
cd small-scale-single-target-contract

# 编译合约
cargo wasm

# 优化合约（可选）
cosmwasm-opt target/wasm32-unknown-unknown/release/small_scale_single_target_contract.wasm
```

### 2. 部署合约

```bash
# 上传合约代码
wasmd tx wasm store target/wasm32-unknown-unknown/release/small_scale_single_target_contract.wasm \
  --from admin \
  --chain-id luckee-dao \
  --gas auto \
  --gas-adjustment 1.3

# 实例化合约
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

### 3. 使用合约

```bash
# 创建抽奖会话
wasmd tx wasm execute $CONTRACT_ADDR \
  '{
    "create_lottery": {
      "title": "Test Lottery",
      "description": "A test lottery",
      "participants": ["alice", "bob", "charlie"],
      "commitment_duration": 3600,
      "reveal_duration": 3600
    }
  }' \
  --from admin

# 提交承诺
wasmd tx wasm execute $CONTRACT_ADDR \
  '{
    "submit_commitment": {
      "session_id": "lottery_000001",
      "commitment_hash": "abc123...",
      "salt": "random_salt"
    }
  }' \
  --from alice

# 执行抽奖
wasmd tx wasm execute $CONTRACT_ADDR \
  '{
    "execute_lottery": {
      "session_id": "lottery_000001"
    }
  }' \
  --from admin
```

## 安全特性

- **权限控制**: 只有管理员可以更新配置和暂停合约
- **时间验证**: 严格的时间窗口控制
- **状态检查**: 确保操作在正确的状态下执行
- **输入验证**: 完整的参数验证和边界检查
- **事件记录**: 详细的事件日志和审计跟踪

## 测试

```bash
# 运行单元测试
cargo test

# 运行集成测试
cargo test --test integration_tests
```

## 许可证

MIT License
