# NFT参与者管理方案设计文档

本文档描述小规模NFT抽奖决策系统（等权，<100人）中基于NFT的参与者合法性管理方案。核心目标是：由抽奖合约负责流程与状态机（承诺/揭示/执行），由NFT合约负责元数据与参与者资格的外部管理，创建者通过分发NFT自主管理参与者规模与时间控制间的平衡。

## 1. 设计目标与限制

- 用 NFT 控制参与者资格：创建者通过分发 NFT 决定谁具备参与本次会话的资格。
- 等权参与：所有持有合法 NFT 的地址等权（不涉及 FT 权重）。
  - 规模限制：本合约面向小规模（建议 <100 人）场景；更大规模与带权重由后续专门合约处理。
- 流程与数据分层：
  - 抽奖合约：状态机与安全校验（承诺 → 揭示 → 执行）。
  - NFT 合约：会话元数据（标题/描述/时间参数等）与参与者资格（通过持有/白名单/默克尔根）。
  - 最小侵入：保留当前承诺-揭示-执行流程与查询接口，新增从 NFT 创建会话的路径。

## 2. 范围与设定

- 承诺-揭示流程与安全性假设成立。
- 抽奖/计票为等权逻辑（不引入 FT 权重）。
- 提供两种会话创建方式：
  - 直接提供 `participants`（等权，小规模便捷路径）；
  - 基于 NFT 元数据（From-NFT）创建并固化来源与时间窗（建议配合小规模名单或 Merkle）。

## 3. 目标架构

- NFT 合约（基于 cw721 扩展/自定义）：
  - 存储会话元数据（title、description、commitment/reveal 时间参数等）。
  - 表达参与者资格：
    - 模式 A（推荐，用于大规模）：`merkle_root` + `total_count` + 可选标签；
    - 模式 B（小规模）：`participants: Vec<Addr>`；
    - 模式 C（谨慎）：指定系列下的当前持有人（仅在创建时快照，见下）。
  - 管理员/创建者：NFT 合约的 `admin/minter`，即业务管理员。

- 抽奖合约（当前合约）：
  - 新增一个创建入口，从 NFT 读取会话元数据与参与者来源定义，并"固化"到 `LotterySession`。
  - 等权承诺/揭示/执行逻辑不变；参与者合法性校验改用固化来源规则（见第 6 节）。

## 4. 接口变更（建议）

### 4.1 ExecuteMsg（新增）

```rust
CreateLotteryFromNft {
  nft_contract: String,          // NFT 合约地址
  metadata_token_id: String,     // 会话元数据 NFT 的 token_id
  snapshot_height: Option<u64>,  // 可选快照高度（无则使用当前）
  use_merkle: Option<bool>,      // 元数据是否使用 Merkle 列表
  // 可选：小规模名单模式分页上限，或导入份额设置
  page_limit: Option<u32>
}
```

说明：保留现有 `CreateLottery{ participants }`（无权重），与 NFT 路径并存，便于灰度迁移。

### 4.2 LotterySession（新增字段）

```rust
participants_source: Option<String>,   // "nft_metadata_snapshot" | "manual"
nft_contract: Option<String>,
metadata_token_id: Option<String>,
snapshot_height: Option<u64>,
merkle_root: Option<String>,           // 当 use_merkle=true 时保存
```

## 5. 会话创建流程（From NFT）

1) 权限校验：查询 `nft_contract` 的 `admin/minter`（或元数据指定 admin），要求 `info.sender` 为业务管理员。

2) 读取元数据：
- `title`、`description`；
- 时间配置：`commitment_duration` 与 `reveal_duration`（或绝对时间）；
- 参与者来源：
  - `merkle_root`（推荐用于大规模），或
  - 小规模 `participants: Vec<Addr>`（直接固化），或
  - 持有人快照（分页枚举 owner 列表，仅“创建时”快照，之后不再变动）。

3) 固化：
- 将来源标识、快照高度、时间窗固定到 `LotterySession`；
- 若是小规模名单：将 `participants` 直接固化。
- 若是 Merkle：仅固化 `merkle_root`，不固化全量列表。

4) 进入承诺阶段：设置 `status=CommitmentPhase`，允许参与者按规则提交承诺。

## 6. 参与者合法性与权限控制

- 小规模名单模式：
  - 合法性：`session.participants.contains(&info.sender)`。
  - 成本低，简单直观。

- Merkle 列表模式（大规模推荐）：
  - 合法性验证：提交承诺/揭示时，参与者额外提供 Merkle 证明；合约用固化的 `merkle_root` 验证其在集合内。
  - 优点：不需在链上保存/枚举全量名单，性能与成本优。

- 持有人快照模式（谨慎）：
  - 仅在创建时枚举 owner 并固化地址集合；之后不再根据实时持有人变化。
  - 目的：避免承诺-揭示期间的所有权迁移导致的混乱与争议。

## 7. 时间与流程

- 时间窗来自 NFT 元数据（或在创建时覆盖），在会话固化后不可变更：
  - 承诺阶段：到 `commitment_deadline` 前允许 `SubmitCommitment`；
  - 揭示阶段：到 `reveal_deadline` 前允许 `RevealVote`；
  - 执行：`env.block.time > reveal_deadline` 时可执行（谁都可触发，或仅管理员）。

## 8. 安全性与审计要点

- 固化一切与公平性相关的输入：时间窗、来源、快照高度、Merkle 根。
- 承诺-揭示保持“先承诺后揭示”的抗操纵性质。
- 避免投票期读取实时 owner 的动态模式（除非另有强约束如 soulbound）。
- 对大规模名单使用 Merkle，减少链上存储与查询压力。
- 管理员权限：使用 NFT 的 admin/minter 作为业务管理员来源，或双重校验（NFT admin 与合约全局 admin）。

## 8.1 投票开始后的 NFT 禁止转移（时间窗口方案）

### 可行性结论
- 可行，建议在 NFT 合约侧原生约束“投票期内不可转移”。
- 两种实现路径：
  1) 基于时间窗的本地校验（推荐）：
     - 在元数据中定义 `commitment_start` 与 `reveal_end`（或 `commitment_duration/reveal_duration` 与 `start_time`）。
     - NFT 合约在 `transfer/mint/burn/approve` 等涉及所有权变更的入口处校验：若 `now ∈ [commitment_start, reveal_end]`，则拒绝转移。
     - 优点：不依赖外部合约状态、健壮且简单。
  2) 基于抽奖合约信号的锁定：
     - 抽奖合约在会话创建/开启时向 NFT 合约发送 `NotifyVotingStarted{session_id}`，结束时发送 `NotifyVotingEnded{session_id}`。
     - NFT 合约维护每个会话/系列的 `locked` 标记，并在转移时检查。
     - 优点：与流程强绑定；缺点：需要跨合约调用/权限管理，复杂度更高。

### 推荐做法（时间窗本地校验）
- 元数据字段（示例）：
  - `start_time: u64`（会话起始时间，秒）
  - `commitment_duration: u64`、`reveal_duration: u64`
  - `commitment_start = start_time`
  - `reveal_end = start_time + commitment_duration + reveal_duration`
- NFT 合约在 `transfer_from`, `send_nft`, `approve` 等函数内部：
  - 读取上述时间参数，若 `block_time` 落在 `[commitment_start, reveal_end]` 则 `return Err("TRANSFER_LOCKED_DURING_VOTING")`。
- 兼容性：不影响抽奖合约；抽奖合约仅在创建时读取/固化元数据。

### 投票结束后的自由转让
- 当 `block_time > reveal_end`，NFT 合约自动恢复允许转移与授权，无需额外操作。
- 该设计满足：投票期内确保参与者集合稳定，投票结束后不再限制资产的自由流转。

### 价值分层与元数据建议（赢家 NFT 更有价值）
- 业务预期：投票结束后，大部分 NFT 仅具纪念性，只有“中奖者”对应的 NFT 具备更高价值。
- 建议：
  1) 在抽奖结束后，由抽奖合约或管理工具对"赢家地址"进行标记：
     - 方式 A：抽奖合约事件中包含 `winner`，前端/索引服务更新 NFT 标签；
     - 方式 B：NFT 合约暴露 `set_winner(token_id)`（仅管理员或授权方可调用），为对应 `token_id` 写入 `is_winner=true` 的扩展属性；
  2) 可选的元数据升级：为赢家 NFT 更新 `token_uri` 或扩展字段（如勋章、徽章），提升其可识别度与市场价值；
  3) 非赢家 NFT 不做强制处理，允许自由转让与二级流通。

### 二级市场与索引兼容
- 建议在文档中公开：
  - 锁定规则（时间窗）、解锁条件（`block_time > reveal_end`）；
  - 赢家识别字段（如 `is_winner` 或专用属性键），便于市场与索引统一展示。

### 注意事项
- 若同一 NFT 系列用于多场会话：
  - 建议“每场会话一个子系列/collection”，或为每个 `token_id` 标注唯一 `session_id` 与专用时间窗。
  - 避免不同会话时间窗重叠导致锁定规则冲突。
- 若需要管理员在极端情况下解锁：
  - 可增加 `admin_can_unlock: bool` 与 `unlock_admin` 字段，并限定仅在投票结束后或特定条件下可解锁。

## 9. 兼容性与迁移

- 向后兼容：保留现有 `CreateLottery{ participants }` 等权路径（< 100 人）。
- 新增 NFT 路径逐步引入，允许同链并存两种创建方式。
- 文档与前端更新：
  - 新增“从 NFT 创建会话”的使用指南；
  - 对 Merkle 模式提供命令行与前端支持（生成 root、构造证明）。

## 10. 合约改动清单（实施指引）

1) 类型与消息：
- 在 `ExecuteMsg` 中新增 `CreateLotteryFromNft`；
- 在 `LotterySession` 中新增来源、快照与可选 `merkle_root` 字段；
- 在 `QueryMsg::GetLotterySession` 返回内容中暴露新增字段。

2) 逻辑：
- 新增 `execute_create_lottery_from_nft`：
  - 校验 NFT 管理员；
  - 读取并解析会话元数据与参与者来源；
  - 固化时间窗与来源；
  - 小规模：固化 `participants`；Merkle：固化根。
- `execute_submit_commitment` / `execute_reveal_vote`：
  - 小规模模式：保持现有 `participants` 校验；
  - Merkle 模式：新增证明参数与验证逻辑（建议新增变体消息或扩展字段）。

3) 文档与示例：
- README 增加 NFT 路径说明；
- examples 增加 `create_lottery_from_nft` 的用法示例；
- tests 增加：
  - 小规模名单 NFT 测试用例；
  - Merkle 根模式的承诺/揭示验证用例。

4) NFT 合约（非本仓库）配套改动建议：
- 元数据增加投票时间窗字段（`start_time/commitment_duration/reveal_duration`，或 `commitment_start/reveal_end`）。
- 在 `transfer/approve/send/burn` 路径增加“投票期内禁止转移”的校验。
- 若选“合约信号锁定”方案，则实现 `NotifyVotingStarted/NotifyVotingEnded` 接口并维护 `locked` 标志。
 - 增加可选的赢家标记与元数据升级接口（如 `set_winner(token_id)` 或 `set_token_meta(token_id, attrs)`），仅限管理员/授权方在投票结束后调用。

## 11. 非目标与后续

- 本次不涉及 FT/权重，未来如需：可在 NFT 元数据加入 `ft_contract` 与 `weight_rule`，创建时快照为权重或使用 Merkle 带权项；
- 不在本次引入跨链/IBC 场景，后续可扩展。

---

如需，我方可按本说明书先落地：
1) 新增 `CreateLotteryFromNft` 消息与执行函数骨架；
2) `LotterySession` 字段与查询结果更新；
3) 小规模名单模式的完整单元/集成测试；
4) Merkle 模式的结构与校验接口（可先占位，第二阶段补齐）。


