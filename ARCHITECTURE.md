# 决策NFT合约架构设计

## 🎯 设计理念

本项目采用模块化设计，支持多种决策类型的NFT合约，每种类型都有其特定的应用场景和功能特性。

## 📁 项目结构

```
luckee_dao/
├── small-scale-single-target-contract/          # 单目标决策系统
│   ├── src/                                     # 抽奖合约源码
│   ├── single-target-nft-meta/                  # 单目标决策NFT元数据合约
│   ├── config/                                  # 配置文件
│   └── scripts/                                 # 部署脚本
├── multi-target-decision-contract/              # 多目标决策系统（未来）
│   ├── src/                                     # 多目标决策合约源码
│   ├── multi-target-nft-meta/                   # 多目标决策NFT元数据合约
│   └── ...
├── multi-level-decision-contract/               # 多等级决策系统（未来）
│   ├── src/                                     # 多等级决策合约源码
│   ├── multi-level-nft-meta/                    # 多等级决策NFT元数据合约
│   └── ...
└── shared/                                      # 共享组件
    ├── algorithms/                              # 决策算法
    ├── interfaces/                              # 接口定义
    └── utils/                                   # 工具函数
```

## 🔧 合约类型设计

### 1. 单目标决策NFT (`single-target-nft-meta`)

**应用场景**: 小规模等权投票，选择一个目标
- 参与者: <100人
- 权重: 等权
- 目标: 单一选择
- 特点: 简单、快速、公平

**功能特性**:
- 基于cw721-base标准
- 投票期间禁止转移
- 固化参与者列表和时间窗口
- 支持承诺-揭示机制

### 2. 多目标决策NFT (`multi-target-nft-meta`) - 未来

**应用场景**: 多选项投票，支持排序和权重
- 参与者: 100-1000人
- 权重: 支持代币权重
- 目标: 多个选项排序
- 特点: 复杂决策、支持偏好排序

**功能特性**:
- 支持多选项投票
- 代币权重机制
- 偏好排序算法
- 更复杂的元数据结构

### 3. 多等级决策NFT (`multi-level-nft-meta`) - 未来

**应用场景**: 分层决策，支持不同权限等级
- 参与者: 分层结构
- 权重: 等级权重
- 目标: 分层决策
- 特点: 组织决策、权限管理

**功能特性**:
- 分层参与者管理
- 等级权限控制
- 复杂决策流程
- 组织治理支持

## 🏗️ 技术架构

### 共享组件

#### 1. 决策算法 (`shared/algorithms/`)
```
algorithms/
├── single-target/           # 单目标算法
├── multi-target/            # 多目标算法
├── multi-level/             # 多等级算法
└── common/                  # 通用算法
```

#### 2. 接口定义 (`shared/interfaces/`)
```
interfaces/
├── voting-interface/        # 投票接口
├── nft-interface/           # NFT接口
├── decision-interface/      # 决策接口
└── governance-interface/    # 治理接口
```

#### 3. 工具函数 (`shared/utils/`)
```
utils/
├── crypto/                  # 加密工具
├── time/                    # 时间管理
├── validation/              # 验证工具
└── serialization/           # 序列化工具
```

### 合约命名规范

#### 主合约命名
- 格式: `{规模}-{类型}-{功能}-contract`
- 示例:
  - `small-scale-single-target-contract`
  - `medium-scale-multi-target-contract`
  - `large-scale-multi-level-contract`

#### NFT元数据合约命名
- 格式: `{类型}-nft-meta`
- 示例:
  - `single-target-nft-meta`
  - `multi-target-nft-meta`
  - `multi-level-nft-meta`

#### 配置文件命名
- 格式: `{类型}-{网络}.env`
- 示例:
  - `single-target-neutron.env`
  - `multi-target-neutron.env`
  - `multi-level-neutron.env`

## 🚀 部署策略

### 1. 单目标决策系统（当前）
- 状态: ✅ 开发完成
- 网络: Neutron 测试网/主网
- 特点: 简单、稳定、已验证

### 2. 多目标决策系统（规划中）
- 状态: 📋 规划中
- 预计时间: Q2 2024
- 特点: 复杂决策、权重支持

### 3. 多等级决策系统（规划中）
- 状态: 📋 规划中
- 预计时间: Q3 2024
- 特点: 组织治理、权限管理

## 🔄 迁移策略

### 从单目标到多目标
1. 保持API兼容性
2. 扩展元数据结构
3. 添加权重支持
4. 渐进式迁移

### 从多目标到多等级
1. 引入权限概念
2. 分层决策机制
3. 组织治理支持
4. 复杂流程管理

## 📊 性能考虑

### 单目标决策
- 参与者: <100人
- 响应时间: <1秒
- Gas消耗: 低
- 存储需求: 小

### 多目标决策
- 参与者: 100-1000人
- 响应时间: <5秒
- Gas消耗: 中等
- 存储需求: 中等

### 多等级决策
- 参与者: 1000+人
- 响应时间: <10秒
- Gas消耗: 高
- 存储需求: 大

## 🛡️ 安全考虑

### 通用安全措施
- 时间窗口锁定
- 权限验证
- 输入验证
- 审计日志

### 类型特定安全
- 单目标: 简单验证
- 多目标: 权重验证
- 多等级: 权限验证

## 📈 扩展性设计

### 水平扩展
- 支持多链部署
- 跨链互操作
- 分片处理

### 垂直扩展
- 算法优化
- 存储优化
- 性能提升

## 🎯 总结

通过模块化设计和清晰的命名规范，本项目能够支持多种决策类型的NFT合约，每种类型都有其特定的应用场景和技术特性。当前的单目标决策系统为后续扩展奠定了坚实的基础。
