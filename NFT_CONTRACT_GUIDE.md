# 单目标决策NFT合约使用指南

## 📋 概述

单目标决策NFT合约 (`single-target-nft-meta`) 是专门为小规模等权投票场景设计的NFT元数据管理合约。该合约基于cw721-base标准，支持参与者人数限制，确保只适用于小规模场景。

## 🔧 主要特性

### 1. 参与者人数限制
- **最大参与者数量**: 通过 `max_participants` 参数限制
- **最小参与者数量**: 至少2个参与者
- **小规模场景**: 建议最大参与者数量 < 100

### 2. 投票期间转移锁定
- **承诺阶段**: 禁止NFT转移
- **揭示阶段**: 禁止NFT转移
- **投票结束后**: 恢复自由转移

### 3. 自动NFT分发
- **实例化时**: 为每个参与者自动铸造NFT
- **Token ID格式**: `SN-{序号}` (如 SN-1, SN-2, SN-3...)
- **直接分发**: 自动分发给参与者地址

## 📝 合约接口

### 实例化消息 (InstantiateMsg)

```rust
{
    "name": "Single Target Decision NFT",           // NFT名称
    "symbol": "STD",                               // NFT符号
    "minter": "neutron1admin...",                  // 铸造者地址
    "participants": [                              // 参与者地址列表
        "neutron1participant1...",
        "neutron1participant2...",
        "neutron1participant3..."
    ],
    "commitment_duration": 3600,                   // 承诺阶段时长（秒）
    "reveal_duration": 3600,                       // 揭示阶段时长（秒）
    "max_participants": 100                        // 最大参与者数量限制
}
```

### 查询消息 (QueryMsg)

#### 1. 获取会话元数据
```rust
{
    "get_session_meta": {}
}
```

**返回**:
```rust
{
    "participants": ["neutron1p1...", "neutron1p2..."],
    "commitment_duration": 3600,
    "reveal_duration": 3600,
    "max_participants": 100
}
```

#### 2. 获取最大参与者数量
```rust
{
    "get_max_participants": {}
}
```

**返回**: `100`

#### 3. 获取当前参与者数量
```rust
{
    "get_participant_count": {}
}
```

**返回**: `3`

#### 4. 获取参与者索引
```rust
{
    "get_participant_index": {
        "address": "neutron1participant1..."
    }
}
```

**返回**: `1` (从1开始的序号)

#### 5. 查询NFT拥有者
```rust
{
    "owner_of": {
        "token_id": "SN-1"
    }
}
```

**返回**: `"neutron1participant1..."`

### 执行消息 (ExecuteMsg)

#### 转移NFT
```rust
{
    "transfer_nft": {
        "recipient": "neutron1newowner...",
        "token_id": "SN-1"
    }
}
```

**注意**: 在投票期间（承诺期+揭示期）此操作会被拒绝。

## 🚀 部署和使用

### 1. 部署合约

```bash
# 使用测试网配置
make config-testnet

# 部署所有合约（包括NFT合约）
make neutron-deploy
```

### 2. 测试NFT合约

```bash
# 运行所有NFT合约测试
make neutron-test-nft

# 或者直接使用脚本
./scripts/test-nft-contract.sh all
```

### 3. 查询合约状态

```bash
# 查询最大参与者数量
./scripts/test-nft-contract.sh max

# 查询当前参与者数量
./scripts/test-nft-contract.sh count

# 查询会话元数据
./scripts/test-nft-contract.sh meta
```

## 🔒 安全特性

### 1. 参与者数量验证
- **实例化时**: 验证参与者数量不超过 `max_participants`
- **最小限制**: 至少需要2个参与者
- **双重验证**: 主合约和NFT合约都会验证参与者数量

### 2. 时间窗口锁定
- **锁定期间**: 从实例化开始到投票结束
- **锁定操作**: 禁止 `transfer_nft` 操作
- **自动解锁**: 投票结束后自动恢复转移功能

### 3. 权限控制
- **铸造权限**: 只有指定的 `minter` 可以铸造NFT
- **转移权限**: 只有NFT拥有者可以转移
- **查询权限**: 所有查询接口都是公开的

## 📊 使用场景

### 1. 小规模决策
- **参与者**: 2-100人
- **决策类型**: 单一选择
- **权重**: 等权（每人一票）

### 2. 社区治理
- **提案投票**: 社区提案的简单投票
- **资源分配**: 小规模资源分配决策
- **活动选择**: 社区活动选择

### 3. 团队决策
- **项目选择**: 团队项目方向选择
- **技术方案**: 技术方案决策
- **合作伙伴**: 合作伙伴选择

## ⚠️ 注意事项

### 1. 参与者数量限制
- **硬限制**: 不能超过 `max_participants` 设置
- **建议值**: 小规模场景建议 < 100人
- **性能考虑**: 参与者过多可能影响性能

### 2. 时间窗口管理
- **时间设置**: 合理设置承诺和揭示阶段时长
- **锁定期间**: 确保参与者了解锁定规则
- **解锁条件**: 投票结束后自动解锁

### 3. 地址验证
- **地址格式**: 确保参与者地址格式正确
- **地址唯一性**: 参与者地址不能重复
- **地址有效性**: 确保地址在目标网络上有效

## 🔄 与其他合约的集成

### 1. 主合约集成
- **元数据查询**: 主合约通过查询接口获取参与者信息
- **数量验证**: 主合约验证参与者数量是否符合要求
- **时间同步**: 确保时间窗口设置一致

### 2. 前端集成
- **NFT显示**: 显示参与者的NFT信息
- **状态查询**: 查询投票状态和参与者信息
- **转移操作**: 投票结束后的NFT转移操作

## 📈 未来扩展

### 1. 多目标决策NFT
- **多选项支持**: 支持多个选项的投票
- **偏好排序**: 支持偏好排序功能
- **权重支持**: 支持代币权重投票

### 2. 多等级决策NFT
- **分层结构**: 支持不同权限等级
- **复杂治理**: 支持复杂的治理流程
- **组织管理**: 支持大型组织治理

## 🛠️ 故障排除

### 常见问题

1. **参与者数量超限**
   - 检查 `max_participants` 设置
   - 确认参与者列表长度

2. **NFT转移失败**
   - 检查是否在投票期间
   - 确认拥有者权限

3. **查询失败**
   - 检查合约地址是否正确
   - 确认网络连接状态

### 调试命令

```bash
# 检查合约状态
neutrond query wasm contract-state smart $NFT_CONTRACT_ADDR '{"get_session_meta":{}}' --node $NODE

# 检查参与者数量
neutrond query wasm contract-state smart $NFT_CONTRACT_ADDR '{"get_participant_count":{}}' --node $NODE

# 检查最大参与者数量
neutrond query wasm contract-state smart $NFT_CONTRACT_ADDR '{"get_max_participants":{}}' --node $NODE
```

## 📚 相关文档

- [主合约使用指南](README.md)
- [部署指南](部署指南.md)
- [架构设计](ARCHITECTURE.md)
- [快速开始](QUICKSTART.md)
