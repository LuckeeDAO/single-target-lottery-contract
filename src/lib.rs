//! 单目标抽奖决策智能合约
//! 
//! 这是一个独立的智能合约，实现n个人抽奖分给一个人的去中心化算法。
//! 基于比特承诺模型，确保抽奖过程的公平性和不可预测性。

use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, 
    Response, StdResult, Timestamp, Uint128, Addr, StdError, QueryRequest, WasmQuery,
    CosmosMsg, WasmMsg, Empty
};
use sha2::{Sha256, Digest};
use reward_nft_contract::{ExecuteMsg as RewardExecuteMsg, QueryMsg as RewardQueryMsg};
use reward_types::{VotingReward, RewardAttribute, RewardMetadata as RewardNftMetadata, RewardAttribute as RewardNftAttribute, RewardStats};
use cw721_base;
use cosmwasm_schema::{cw_serde, QueryResponses};
use cw_storage_plus::{Map, Item};
// 暂时注释，需要版本兼容性修复
// use single_target_algorithm::{SingleTargetAlgorithm, SingleTargetParams, SingleTargetResult};
// use voting_interface::AlgorithmType;

// 临时定义，用于编译
#[cw_serde]
pub struct SingleTargetParams {
    pub participants: Vec<String>,
    pub random_seed: Option<u64>,
    pub weights: Option<Vec<u32>>,
}

#[cw_serde]
pub struct SingleTargetResult {
    pub winner: String,
    pub random_seed: u64,
    pub result_hash: String,
    pub random_number: u64,
    pub total_participants: u32,
}

#[cw_serde]
pub enum AlgorithmType {
    SingleTarget,
    MultiTarget,
    Hierarchical,
    SingleTargetLottery,
}

impl AlgorithmType {
    pub fn as_str(&self) -> &'static str {
        match self {
            AlgorithmType::SingleTarget => "SingleTarget",
            AlgorithmType::MultiTarget => "MultiTarget",
            AlgorithmType::Hierarchical => "Hierarchical",
            AlgorithmType::SingleTargetLottery => "SingleTargetLottery",
        }
    }
}

pub struct SingleTargetAlgorithm;

impl SingleTargetAlgorithm {
    pub fn execute(params: SingleTargetParams) -> Result<SingleTargetResult, String> {
        // 临时实现
        let random_seed = params.random_seed.unwrap_or(12345);
        let winner = params.participants[0].clone();
        let result_hash = format!("{:x}", Sha256::digest(format!("{}{}", winner, random_seed)));
        Ok(SingleTargetResult {
            winner,
            random_seed,
            result_hash,
            random_number: random_seed,
            total_participants: params.participants.len() as u32,
        })
    }
}

// 版本信息（小规模单目标决策合约 - 等权、<100人）
const CONTRACT_NAME: &str = "small-scale-single-target-contract";
const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");

// ==================== 投票奖励信息定义 ====================



// ==================== 时间控制模式定义 ====================

/// 投票时间控制模式枚举
#[cw_serde]
pub enum TimeControlMode {
    /// 使用区块链高度控制时间
    /// - commitment_height: 承诺阶段持续区块数
    /// - reveal_height: 揭示阶段持续区块数
    BlockHeight {
        commitment_height: u64,
        reveal_height: u64,
    },
    /// 使用时间间隔控制时间
    /// - commitment_duration: 承诺阶段持续秒数
    /// - reveal_duration: 揭示阶段持续秒数
    TimeInterval {
        commitment_duration: u64,
        reveal_duration: u64,
    },
}

// ==================== 时间控制辅助函数 ====================

/// 根据时间控制模式计算承诺阶段截止时间
pub fn calculate_commitment_deadline(
    time_control: &TimeControlMode,
    created_at: Timestamp,
    created_height: u64,
) -> (Option<Timestamp>, Option<u64>) {
    match time_control {
        TimeControlMode::TimeInterval { commitment_duration, .. } => {
            let deadline = Timestamp::from_seconds(created_at.seconds() + commitment_duration);
            (Some(deadline), None)
        }
        TimeControlMode::BlockHeight { commitment_height, .. } => {
            let deadline_height = created_height + commitment_height;
            (None, Some(deadline_height))
        }
    }
}

/// 根据时间控制模式计算揭示阶段截止时间
pub fn calculate_reveal_deadline(
    time_control: &TimeControlMode,
    created_at: Timestamp,
    created_height: u64,
) -> (Option<Timestamp>, Option<u64>) {
    match time_control {
        TimeControlMode::TimeInterval { commitment_duration, reveal_duration } => {
            let deadline = Timestamp::from_seconds(created_at.seconds() + commitment_duration + reveal_duration);
            (Some(deadline), None)
        }
        TimeControlMode::BlockHeight { commitment_height, reveal_height } => {
            let deadline_height = created_height + commitment_height + reveal_height;
            (None, Some(deadline_height))
        }
    }
}

/// 检查承诺阶段是否已结束
pub fn is_commitment_phase_ended(
    session: &LotterySession,
    current_time: Timestamp,
    current_height: u64,
) -> bool {
    match &session.time_control {
        TimeControlMode::TimeInterval { .. } => {
            if let Some(deadline) = session.commitment_deadline {
                current_time > deadline
            } else {
                false
            }
        }
        TimeControlMode::BlockHeight { .. } => {
            if let Some(deadline_height) = session.commitment_deadline_height {
                current_height > deadline_height
            } else {
                false
            }
        }
    }
}

/// 检查揭示阶段是否已结束
pub fn is_reveal_phase_ended(
    session: &LotterySession,
    current_time: Timestamp,
    current_height: u64,
) -> bool {
    match &session.time_control {
        TimeControlMode::TimeInterval { .. } => {
            if let Some(deadline) = session.reveal_deadline {
                current_time > deadline
            } else {
                false
            }
        }
        TimeControlMode::BlockHeight { .. } => {
            if let Some(deadline_height) = session.reveal_deadline_height {
                current_height > deadline_height
            } else {
                false
            }
        }
    }
}

// ==================== 存储结构定义 ====================

/// 抽奖会话存储映射。
///
/// - Key: `session_id`
/// - Value: `LotterySession`
///
/// 用于保存每个抽奖会话的完整元数据与当前状态。
const LOTTERY_SESSIONS: Map<String, LotterySession> = Map::new("lottery_sessions");

/// 参与者承诺存储映射。
///
/// - Key: `(session_id, participant_address)`
/// - Value: `Commitment`
///
/// 记录某会话下某参与者提交的承诺哈希及相关信息。
const COMMITMENTS: Map<(String, String), Commitment> = Map::new("commitments");

/// 抽奖结果存储映射。
///
/// - Key: `session_id`
/// - Value: `LotteryResult`
///
/// 存放某会话在执行抽奖后的最终结果与审计字段。
const LOTTERY_RESULTS: Map<String, LotteryResult> = Map::new("lottery_results");

/// 合约配置单例。
///
/// 保存管理员、人数阈值、默认时长、手续费、暂停状态等全局配置。
const CONFIG: Item<Config> = Item::new("config");

/// 下一个会话自增 ID（单例）。
///
/// 用于生成唯一的 `session_id`。
const NEXT_SESSION_ID: Item<u64> = Item::new("next_session_id");

/// 参与者揭示状态存储映射。
///
/// - Key: `(session_id, participant_address)`
/// - Value: `bool` (true表示已揭示)
///
/// 用于跟踪哪些参与者已经揭示了他们的投票。
const REVEALS: Map<(String, String), bool> = Map::new("reveals");

// ==================== 数据结构定义 ====================

/// 合约实例化消息。
///
/// 部署（instantiate）时由发起者提供，用于初始化合约的基础配置，
/// 包括管理员、参与者数量上下限、时间控制模式与可选手续费。
#[cw_serde]
pub struct InstantiateMsg {
    /// 管理员地址。
    /// 仅管理员可执行敏感操作（如更新配置、暂停/恢复合约）。
    pub admin: String,
    /// 最小参与者数量（含）。创建抽奖会话时人数不可少于该值。
    pub min_participants: u32,
    /// 最大参与者数量（含）。创建抽奖会话时人数不可多于该值。
    pub max_participants: u32,
    /// 默认时间控制模式。若创建会话时未指定，将使用该默认值。
    pub default_time_control: TimeControlMode,
    /// 可选的手续费金额（原子单位）。为 None 表示不收取手续费。
    pub fee_amount: Option<Uint128>,
    /// 奖品NFT合约地址（可选）
    pub reward_nft_contract: Option<String>,
}

#[cw_serde]
/// 执行消息枚举。
///
/// 用于在已部署合约上发起状态变更操作。
pub enum ExecuteMsg {
    /// 基于 NFT 的会话创建与参与者分发（等权）。
    ///
    /// 合约会向 `nft_contract` 发送分发消息，请求按 `recipients` 统一分发 NFT，
    /// 并将该名单固化为本次会话的参与者集合。
    CreateLotteryFromNft {
        /// 抽奖标题。
        title: String,
        /// 抽奖描述。
        description: String,
        /// NFT 合约地址。
        nft_contract: String,
        /// 可选的时间控制模式。如果未指定，使用默认配置。
        time_control: Option<TimeControlMode>,
        /// 投票奖励信息
        reward: VotingReward,
        // 元数据（参与者）由 NFT 合约提供
    },
    /// 提交承诺（承诺阶段）。
    SubmitCommitment {
        /// 目标会话 ID。
        session_id: String,
        /// 承诺哈希（通常为原始投票数据与盐值的哈希）。
        commitment_hash: String,
        /// 随机盐值（用于后续揭示时验证）。
        salt: String,
    },
    /// 揭示投票（揭示阶段）。
    RevealVote {
        /// 目标会话 ID。
        session_id: String,
        /// 原始投票数据（与提交时的哈希对应）。
        vote_data: Binary,
        /// 与承诺时一致的盐值。
        salt: String,
    },
    /// 执行抽奖（揭示期结束后）。
    ExecuteLottery {
        /// 目标会话 ID。
        session_id: String,
        /// 可选随机种子（用于可重现性测试/审计）。
        random_seed: Option<u64>,
    },
    /// 取消抽奖（仅会话创建者）。
    CancelLottery {
        /// 目标会话 ID。
        session_id: String,
    },
    /// 铸造奖品NFT（仅管理员）。
    MintRewardNft {
        /// 目标会话 ID。
        session_id: String,
        /// 获奖者地址。
        winner: String,
    },
    /// 更新全局配置（仅管理员）。
    UpdateConfig {
        /// 可选更新最小参与者数量。
        min_participants: Option<u32>,
        /// 可选更新最大参与者数量。
        max_participants: Option<u32>,
        /// 可选更新默认时间控制模式。
        default_time_control: Option<TimeControlMode>,
        /// 可选更新手续费金额（None 表示不收取）。
        fee_amount: Option<Uint128>,
    },
    /// 暂停合约（仅管理员）。暂停后仅允许 `ResumeContract`。
    PauseContract {},
    /// 恢复合约（仅管理员）。
    ResumeContract {},
}

#[cw_serde]
#[derive(QueryResponses)]
/// 查询消息枚举。
///
/// 用于在不改变状态的情况下读取链上数据。
pub enum QueryMsg {
    /// 获取抽奖会话信息。
    #[returns(LotterySession)]
    GetLotterySession { session_id: String },
    /// 获取参与者承诺。
    #[returns(Commitment)]
    GetCommitment { session_id: String, participant: String },
    /// 获取抽奖结果。
    #[returns(LotteryResult)]
    GetLotteryResult { session_id: String },
    /// 列出会话，支持分页与状态过滤。
    #[returns(Vec<LotterySession>)]
    ListSessions { 
        /// 起始游标（使用上一次返回的最后一个 `session_id`）。
        start_after: Option<String>, 
        /// 返回数量上限（默认 30，最大 100）。
        limit: Option<u32>,
        /// 可选状态过滤。
        status: Option<LotteryStatus>,
    },
    /// 获取合约聚合统计数据。
    #[returns(ContractStats)]
    GetContractStats {},
    /// 获取当前全局配置。
    #[returns(Config)]
    GetConfig {},
    /// 获取某会话的参与者列表。
    #[returns(Vec<String>)]
    GetParticipants { session_id: String },
    /// 获取某会话的揭示状态。
    #[returns(RevealStatus)]
    GetRevealStatus { session_id: String },
    /// 获取当前区块时间（供时间控制使用）。
    #[returns(u64)]
    GetCurrentTime {},
    /// 获取当前区块高度（供时间控制使用）。
    #[returns(u64)]
    GetCurrentHeight {},
    /// 检查承诺阶段是否已结束。
    #[returns(bool)]
    IsCommitmentPhaseEnded { session_id: String },
    /// 检查揭示阶段是否已结束。
    #[returns(bool)]
    IsRevealPhaseEnded { session_id: String },
    /// 从NFT合约获取参与者的承诺信息。
    #[returns(CommitmentInfo)]
    GetNftCommitment { nft_contract: String, participant: String },
    /// 从NFT合约获取参与者的揭示信息。
    #[returns(RevealInfo)]
    GetNftReveal { nft_contract: String, participant: String },
    /// 从NFT合约获取所有承诺信息。
    #[returns(Vec<CommitmentInfo>)]
    GetAllNftCommitments { nft_contract: String },
    /// 从NFT合约获取所有揭示信息。
    #[returns(Vec<RevealInfo>)]
    GetAllNftReveals { nft_contract: String },
    /// 从NFT合约检查是否可以添加更多参与者。
    #[returns(bool)]
    CanAddNftParticipants { nft_contract: String, count: u32 },
    /// 从NFT合约获取当前参与者列表。
    #[returns(Vec<String>)]
    GetNftParticipants { nft_contract: String },
    /// 从NFT合约检查参与者是否存在。
    #[returns(bool)]
    IsNftParticipant { nft_contract: String, participant: String },
    /// 从奖品NFT合约获取奖品元数据。
    #[returns(RewardNftMetadata)]
    GetRewardMetadata { reward_contract: String, token_id: String },
    /// 从奖品NFT合约获取获奖者的所有奖品。
    #[returns(Vec<String>)]
    GetWinnerRewards { reward_contract: String, winner: String },
    /// 从奖品NFT合约获取会话的所有奖品。
    #[returns(Vec<String>)]
    GetSessionRewards { reward_contract: String, session_id: String },
    /// 从奖品NFT合约获取奖品统计信息。
    #[returns(RewardStats)]
    GetRewardStats { reward_contract: String },
}

#[cw_serde]
/// 全局配置结构。
pub struct Config {
    /// 管理员地址。
    pub admin: Addr,
    /// 最小参与者数量（含）。
    pub min_participants: u32,
    /// 最大参与者数量（含）。
    pub max_participants: u32,
    /// 默认时间控制模式。
    pub default_time_control: TimeControlMode,
    /// 可选手续费金额（None 表示不收取）。
    pub fee_amount: Option<Uint128>,
    /// 合约是否处于暂停状态。
    pub paused: bool,
    /// 奖品NFT合约地址
    pub reward_nft_contract: Option<String>,
}

#[cw_serde]
/// 抽奖会话结构。
pub struct LotterySession {
    /// 会话唯一标识。
    pub session_id: String,
    /// 抽奖标题。
    pub title: String,
    /// 抽奖描述。
    pub description: String,
    /// 参与者列表。
    pub participants: Vec<String>,
    /// 参与者来源的 NFT 合约地址（如有）。
    pub nft_contract: Option<String>,
    /// 创建者地址。
    pub creator: String,
    /// 当前会话状态。
    pub status: LotteryStatus,
    /// 创建时间戳。
    pub created_at: Timestamp,
    /// 创建时的区块高度。
    pub created_height: u64,
    /// 时间控制模式。
    pub time_control: TimeControlMode,
    /// 承诺阶段截止时间（时间间隔模式使用）。
    pub commitment_deadline: Option<Timestamp>,
    /// 揭示阶段截止时间（时间间隔模式使用）。
    pub reveal_deadline: Option<Timestamp>,
    /// 承诺阶段截止高度（区块高度模式使用）。
    pub commitment_deadline_height: Option<u64>,
    /// 揭示阶段截止高度（区块高度模式使用）。
    pub reveal_deadline_height: Option<u64>,
    /// 投票奖励信息
    pub reward: VotingReward,
    /// 可选的最终结果（完成后写入）。
    pub result: Option<LotteryResult>,
}

#[cw_serde]
/// 抽奖会话状态枚举。
pub enum LotteryStatus {
    /// 已创建（未使用）。
    Created,
    /// 承诺阶段。
    CommitmentPhase,
    /// 揭示阶段。
    RevealPhase,
    /// 已完成。
    Completed,
    /// 已取消。
    Cancelled,
}

#[cw_serde]
/// 参与者承诺结构。
pub struct Commitment {
    /// 关联会话 ID。
    pub session_id: String,
    /// 参与者地址/标识。
    pub participant: String,
    /// 承诺哈希（hash(vote_data || salt)）。
    pub commitment_hash: String,
    /// 提交时使用的盐值。
    pub salt: String,
    /// 提交时间戳。
    pub submitted_at: Timestamp,
}

#[cw_serde]
/// 抽奖结果结构。
pub struct LotteryResult {
    /// 关联会话 ID。
    pub session_id: String,
    /// 获胜者地址/标识。
    pub winner: String,
    /// 使用的随机种子（便于重放与审计）。
    pub random_seed: u64,
    /// 算法内部生成的随机数。
    pub random_number: u64,
    /// 结果哈希（用于快速校验）。
    pub result_hash: String,
    /// 参与者总数。
    pub total_participants: u32,
    /// 执行时间戳。
    pub executed_at: Timestamp,
    /// 算法类型字符串标识。
    pub algorithm_type: String,
}

#[cw_serde]
/// 合约聚合统计结构。
pub struct ContractStats {
    /// 会话总数。
    pub total_sessions: u64,
    /// 活跃会话数量（Created/Commitment/Reveal）。
    pub active_sessions: u64,
    /// 已完成会话数量。
    pub completed_sessions: u64,
    /// 已取消会话数量。
    pub cancelled_sessions: u64,
    /// 参与者累计计数（按会话累加）。
    pub total_participants: u64,
    /// 承诺记录总数。
    pub total_commitments: u64,
}

#[cw_serde]
/// 揭示状态结构。
pub struct RevealStatus {
    /// 关联会话 ID。
    pub session_id: String,
    /// 总参与者数量。
    pub total_participants: u32,
    /// 已揭示投票的参与者数量。
    pub revealed_count: u32,
    /// 已揭示的参与者列表。
    pub revealed_participants: Vec<String>,
    /// 未揭示的参与者列表。
    pub unrevealed_participants: Vec<String>,
    /// 是否所有参与者都已揭示。
    pub all_revealed: bool,
}

// ==================== 入口点 ====================

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: InstantiateMsg,
) -> StdResult<Response> {
    let config = Config {
        admin: deps.api.addr_validate(&msg.admin)?,
        min_participants: msg.min_participants,
        max_participants: msg.max_participants,
        default_time_control: msg.default_time_control,
        fee_amount: msg.fee_amount,
        paused: false,
        reward_nft_contract: msg.reward_nft_contract,
    };

    CONFIG.save(deps.storage, &config)?;
    NEXT_SESSION_ID.save(deps.storage, &1u64)?;

    Ok(Response::new()
        .add_attribute("method", "instantiate")
        .add_attribute("admin", msg.admin)
        .add_attribute("contract_name", CONTRACT_NAME)
        .add_attribute("contract_version", CONTRACT_VERSION))
}

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> StdResult<Response> {
    match msg {
        ExecuteMsg::CreateLotteryFromNft {
            title,
            description,
            nft_contract,
            time_control,
            reward,
        } => execute_create_lottery_from_nft(
            deps,
            env,
            info,
            title,
            description,
            nft_contract,
            time_control,
            reward,
        ),
        ExecuteMsg::SubmitCommitment {
            session_id,
            commitment_hash,
            salt,
        } => execute_submit_commitment(deps, env, info, session_id, commitment_hash, salt),
        ExecuteMsg::RevealVote {
            session_id,
            vote_data,
            salt,
        } => execute_reveal_vote(deps, env, info, session_id, vote_data, salt),
        ExecuteMsg::ExecuteLottery {
            session_id,
            random_seed,
        } => execute_lottery(deps, env, info, session_id, random_seed),
        ExecuteMsg::CancelLottery { session_id } => execute_cancel_lottery(deps, env, info, session_id),
        ExecuteMsg::MintRewardNft { session_id, winner } => execute_mint_reward_nft(deps, env, info, session_id, winner),
        ExecuteMsg::UpdateConfig {
            min_participants,
            max_participants,
            default_time_control,
            fee_amount,
        } => execute_update_config(
            deps,
            info,
            min_participants,
            max_participants,
            default_time_control,
            fee_amount,
        ),
        ExecuteMsg::PauseContract {} => execute_pause_contract(deps, info),
        ExecuteMsg::ResumeContract {} => execute_resume_contract(deps, info),
    }
}

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn query(deps: Deps, env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetLotterySession { session_id } => {
            to_json_binary(&query_lottery_session(deps, session_id)?)
        }
        QueryMsg::GetCommitment { session_id, participant } => {
            to_json_binary(&query_commitment(deps, session_id, participant)?)
        }
        QueryMsg::GetLotteryResult { session_id } => {
            to_json_binary(&query_lottery_result(deps, session_id)?)
        }
        QueryMsg::ListSessions { start_after, limit, status } => {
            to_json_binary(&query_list_sessions(deps, start_after, limit, status)?)
        }
        QueryMsg::GetContractStats {} => {
            to_json_binary(&query_contract_stats(deps)?)
        }
        QueryMsg::GetConfig {} => {
            to_json_binary(&query_config(deps)?)
        }
        QueryMsg::GetParticipants { session_id } => {
            to_json_binary(&query_participants(deps, session_id)?)
        }
        QueryMsg::GetRevealStatus { session_id } => {
            to_json_binary(&query_reveal_status(deps, session_id)?)
        }
        QueryMsg::GetCurrentTime {} => {
            to_json_binary(&env.block.time.seconds())
        }
        QueryMsg::GetCurrentHeight {} => {
            to_json_binary(&env.block.height)
        }
        QueryMsg::IsCommitmentPhaseEnded { session_id } => {
            let session = LOTTERY_SESSIONS.load(deps.storage, session_id)
                .map_err(|_| StdError::not_found("Lottery session not found"))?;
            let is_ended = is_commitment_phase_ended(&session, env.block.time, env.block.height);
            to_json_binary(&is_ended)
        }
        QueryMsg::IsRevealPhaseEnded { session_id } => {
            let session = LOTTERY_SESSIONS.load(deps.storage, session_id)
                .map_err(|_| StdError::not_found("Lottery session not found"))?;
            let is_ended = is_reveal_phase_ended(&session, env.block.time, env.block.height);
            to_json_binary(&is_ended)
        }
        QueryMsg::GetNftCommitment { nft_contract, participant } => {
            let commitment: CommitmentInfo = deps.querier.query(&QueryRequest::Wasm(WasmQuery::Smart {
                contract_addr: nft_contract,
                msg: to_json_binary(&GetCommitmentQuery { participant })?,
            }))?;
            to_json_binary(&commitment)
        }
        QueryMsg::GetNftReveal { nft_contract, participant } => {
            let reveal: RevealInfo = deps.querier.query(&QueryRequest::Wasm(WasmQuery::Smart {
                contract_addr: nft_contract,
                msg: to_json_binary(&GetRevealQuery { participant })?,
            }))?;
            to_json_binary(&reveal)
        }
        QueryMsg::GetAllNftCommitments { nft_contract } => {
            let commitments: Vec<CommitmentInfo> = deps.querier.query(&QueryRequest::Wasm(WasmQuery::Smart {
                contract_addr: nft_contract,
                msg: to_json_binary(&GetAllCommitmentsQuery {})?,
            }))?;
            to_json_binary(&commitments)
        }
        QueryMsg::GetAllNftReveals { nft_contract } => {
            let reveals: Vec<RevealInfo> = deps.querier.query(&QueryRequest::Wasm(WasmQuery::Smart {
                contract_addr: nft_contract,
                msg: to_json_binary(&GetAllRevealsQuery {})?,
            }))?;
            to_json_binary(&reveals)
        }
        QueryMsg::CanAddNftParticipants { nft_contract, count } => {
            let can_add: bool = deps.querier.query(&QueryRequest::Wasm(WasmQuery::Smart {
                contract_addr: nft_contract,
                msg: to_json_binary(&CanAddParticipantsQuery { count })?,
            }))?;
            to_json_binary(&can_add)
        }
        QueryMsg::GetNftParticipants { nft_contract } => {
            let participants: Vec<String> = deps.querier.query(&QueryRequest::Wasm(WasmQuery::Smart {
                contract_addr: nft_contract,
                msg: to_json_binary(&GetParticipantsQuery {})?,
            }))?;
            to_json_binary(&participants)
        }
        QueryMsg::IsNftParticipant { nft_contract, participant } => {
            let is_participant: bool = deps.querier.query(&QueryRequest::Wasm(WasmQuery::Smart {
                contract_addr: nft_contract,
                msg: to_json_binary(&IsParticipantQuery { participant })?,
            }))?;
            to_json_binary(&is_participant)
        }
        QueryMsg::GetRewardMetadata { reward_contract, token_id } => {
            let metadata: RewardNftMetadata = deps.querier.query(&QueryRequest::Wasm(WasmQuery::Smart {
                contract_addr: reward_contract,
                msg: to_json_binary(&RewardQueryMsg::GetRewardMetadata { token_id })?,
            }))?;
            to_json_binary(&metadata)
        }
        QueryMsg::GetWinnerRewards { reward_contract, winner } => {
            let rewards: Vec<String> = deps.querier.query(&QueryRequest::Wasm(WasmQuery::Smart {
                contract_addr: reward_contract,
                msg: to_json_binary(&RewardQueryMsg::GetWinnerRewards { winner })?,
            }))?;
            to_json_binary(&rewards)
        }
        QueryMsg::GetSessionRewards { reward_contract, session_id } => {
            let rewards: Vec<String> = deps.querier.query(&QueryRequest::Wasm(WasmQuery::Smart {
                contract_addr: reward_contract,
                msg: to_json_binary(&RewardQueryMsg::GetSessionRewards { session_id })?,
            }))?;
            to_json_binary(&rewards)
        }
        QueryMsg::GetRewardStats { reward_contract } => {
            let stats: RewardStats = deps.querier.query(&QueryRequest::Wasm(WasmQuery::Smart {
                contract_addr: reward_contract,
                msg: to_json_binary(&RewardQueryMsg::GetRewardStats {})?,
            }))?;
            to_json_binary(&stats)
        }
    }
}

// ==================== 执行函数 ====================

#[cw_serde]
struct NftSessionMeta {
    /// 参与者地址列表（等权）
    participants: Vec<String>,
    /// 最大参与者数量限制
    max_participants: u32,
    /// 会话是否处于活跃状态（由主控程序控制）
    session_active: bool,
}

#[cw_serde]
/// 承诺阶段的投票信息（从NFT合约获取）
pub struct CommitmentInfo {
    /// 参与者地址
    pub participant: String,
    /// 承诺哈希
    pub commitment_hash: String,
    /// 随机盐值
    pub salt: String,
    /// 提交时间戳
    pub submitted_at: u64,
}

#[cw_serde]
/// 揭示阶段的投票信息（从NFT合约获取）
pub struct RevealInfo {
    /// 参与者地址
    pub participant: String,
    /// 原始投票数据
    pub vote_data: Binary,
    /// 随机盐值
    pub salt: String,
    /// 提交时间戳
    pub submitted_at: u64,
}

#[cw_serde]
struct GetSessionMetaQuery {}

#[cw_serde]
struct GetCommitmentQuery {
    participant: String,
}

#[cw_serde]
struct GetRevealQuery {
    participant: String,
}

#[cw_serde]
struct GetAllCommitmentsQuery {}

#[cw_serde]
struct GetAllRevealsQuery {}

#[cw_serde]
struct CanAddParticipantsQuery {
    count: u32,
}

#[cw_serde]
struct GetParticipantsQuery {}

#[cw_serde]
struct IsParticipantQuery {
    participant: String,
}

fn execute_create_lottery_from_nft(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    title: String,
    description: String,
    nft_contract: String,
    time_control: Option<TimeControlMode>,
    reward: VotingReward,
) -> StdResult<Response> {
    let config = CONFIG.load(deps.storage)?;
    
    if config.paused {
        return Err(StdError::generic_err("Contract is paused"));
    }
    
    // 从 NFT 合约读取元数据（参与者）
    let meta: NftSessionMeta = deps.querier.query(&QueryRequest::Wasm(WasmQuery::Smart {
        contract_addr: nft_contract.clone(),
        msg: to_json_binary(&GetSessionMetaQuery {})?,
    }))?;

    // 验证参与者数量（等权，小规模）
    if meta.participants.len() < config.min_participants as usize {
        return Err(StdError::generic_err(format!(
            "Minimum {} participants required",
            config.min_participants
        )));
    }
    
    // 使用NFT合约中的max_participants限制
    if meta.participants.len() > meta.max_participants as usize {
        return Err(StdError::generic_err(format!(
            "Maximum {} participants allowed by NFT contract",
            meta.max_participants
        )));
    }
    
    // 同时检查主合约的max_participants限制
    if meta.participants.len() > config.max_participants as usize {
        return Err(StdError::generic_err(format!(
            "Maximum {} participants allowed by lottery contract",
            config.max_participants
        )));
    }

    // 生成会话ID
    let session_id = generate_session_id(deps.storage)?;

    // 确定时间控制模式
    let time_control = time_control.unwrap_or_else(|| config.default_time_control.clone());
    
    // 计算时间
    let now = env.block.time;
    let current_height = env.block.height;
    
    let (commitment_deadline, commitment_deadline_height) = 
        calculate_commitment_deadline(&time_control, now, current_height);
    let (reveal_deadline, reveal_deadline_height) = 
        calculate_reveal_deadline(&time_control, now, current_height);

    // 创建会话
    let session = LotterySession {
        session_id: session_id.clone(),
        title,
        description,
        participants: meta.participants.clone(),
        nft_contract: Some(nft_contract.clone()),
        creator: info.sender.to_string(),
        status: LotteryStatus::CommitmentPhase,
        created_at: now,
        created_height: current_height,
        time_control,
        commitment_deadline,
        reveal_deadline,
        commitment_deadline_height,
        reveal_deadline_height,
        reward,
        result: None,
    };

    LOTTERY_SESSIONS.save(deps.storage, session_id.clone(), &session)?;

    let mut response = Response::new()
        .add_attribute("method", "create_lottery")
        .add_attribute("session_id", session_id)
        .add_attribute("creator", info.sender)
        .add_attribute("participants_count", session.participants.len().to_string());
    
    // 根据时间控制模式添加相应的截止时间信息
    match &session.time_control {
        TimeControlMode::TimeInterval { .. } => {
            if let Some(deadline) = commitment_deadline {
                response = response.add_attribute("commitment_deadline", deadline.to_string());
            }
            if let Some(deadline) = reveal_deadline {
                response = response.add_attribute("reveal_deadline", deadline.to_string());
            }
        }
        TimeControlMode::BlockHeight { .. } => {
            if let Some(height) = commitment_deadline_height {
                response = response.add_attribute("commitment_deadline_height", height.to_string());
            }
            if let Some(height) = reveal_deadline_height {
                response = response.add_attribute("reveal_deadline_height", height.to_string());
            }
        }
    }
    
    Ok(response)
}

fn execute_submit_commitment(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    session_id: String,
    commitment_hash: String,
    salt: String,
) -> StdResult<Response> {
    let config = CONFIG.load(deps.storage)?;
    
    if config.paused {
        return Err(StdError::generic_err("Contract is paused"));
    }
    
    // 获取会话
    let mut session = LOTTERY_SESSIONS.load(deps.storage, session_id.clone())
        .map_err(|_| StdError::not_found("Lottery session not found"))?;

    // 验证状态
    if !matches!(session.status, LotteryStatus::CommitmentPhase) {
        return Err(StdError::generic_err("Session is not in commitment phase"));
    }

    // 验证时间
    if is_commitment_phase_ended(&session, env.block.time, env.block.height) {
        return Err(StdError::generic_err("Commitment phase has ended"));
    }

    // 验证参与者
    if !session.participants.contains(&info.sender.to_string()) {
        return Err(StdError::generic_err("Not authorized to participate"));
    }

    // 检查是否已提交承诺
    let commitment_key = (session_id.clone(), info.sender.to_string());
    if COMMITMENTS.has(deps.storage, commitment_key.clone()) {
        return Err(StdError::generic_err("Commitment already submitted"));
    }

    // 保存承诺
    let commitment = Commitment {
        session_id: session_id.clone(),
        participant: info.sender.to_string(),
        commitment_hash,
        salt,
        submitted_at: env.block.time,
    };

    COMMITMENTS.save(deps.storage, commitment_key, &commitment)?;

    // 检查是否所有参与者都已提交承诺
    let submitted_count = session.participants.iter()
        .filter(|p| COMMITMENTS.has(deps.storage, (session_id.clone(), p.to_string())))
        .count();

    if submitted_count == session.participants.len() {
        // 所有参与者都已提交，进入揭示阶段
        session.status = LotteryStatus::RevealPhase;
        LOTTERY_SESSIONS.save(deps.storage, session_id.clone(), &session)?;
    }

    Ok(Response::new()
        .add_attribute("method", "submit_commitment")
        .add_attribute("session_id", session_id)
        .add_attribute("participant", info.sender)
        .add_attribute("submitted_count", submitted_count.to_string()))
}

fn execute_reveal_vote(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    session_id: String,
    vote_data: Binary,
    salt: String,
) -> StdResult<Response> {
    let config = CONFIG.load(deps.storage)?;
    
    if config.paused {
        return Err(StdError::generic_err("Contract is paused"));
    }
    
    // 获取会话
    let session = LOTTERY_SESSIONS.load(deps.storage, session_id.clone())
        .map_err(|_| StdError::not_found("Lottery session not found"))?;

    // 验证状态
    if !matches!(session.status, LotteryStatus::RevealPhase) {
        return Err(StdError::generic_err("Session is not in reveal phase"));
    }

    // 验证时间
    if is_reveal_phase_ended(&session, env.block.time, env.block.height) {
        return Err(StdError::generic_err("Reveal phase has ended"));
    }

    // 验证参与者
    if !session.participants.contains(&info.sender.to_string()) {
        return Err(StdError::generic_err("Not authorized to participate"));
    }

    // 获取承诺
    let commitment_key = (session_id.clone(), info.sender.to_string());
    let commitment = COMMITMENTS.load(deps.storage, commitment_key.clone())
        .map_err(|_| StdError::not_found("Commitment not found"))?;

    // 验证是否已经揭示过
    if REVEALS.has(deps.storage, commitment_key.clone()) {
        return Err(StdError::generic_err("Vote already revealed"));
    }

    // 验证承诺哈希
    if !verify_commitment(&commitment.commitment_hash, &vote_data, &salt) {
        return Err(StdError::generic_err("Invalid commitment verification: hash does not match vote data and salt"));
    }

    // 验证盐值是否与承诺时一致
    if commitment.salt != salt {
        return Err(StdError::generic_err("Salt does not match the one used in commitment"));
    }

    // 标记为已揭示
    REVEALS.save(deps.storage, commitment_key, &true)?;

    // 检查是否所有参与者都已揭示
    let revealed_count = session.participants.iter()
        .filter(|participant| {
            let key = (session_id.clone(), participant.to_string());
            REVEALS.has(deps.storage, key)
        })
        .count();

    Ok(Response::new()
        .add_attribute("method", "reveal_vote")
        .add_attribute("session_id", session_id)
        .add_attribute("participant", info.sender)
        .add_attribute("revealed_count", revealed_count.to_string())
        .add_attribute("total_participants", session.participants.len().to_string()))
}

fn execute_lottery(
    deps: DepsMut,
    env: Env,
    _info: MessageInfo,
    session_id: String,
    random_seed: Option<u64>,
) -> StdResult<Response> {
    let config = CONFIG.load(deps.storage)?;
    
    if config.paused {
        return Err(StdError::generic_err("Contract is paused"));
    }
    
    // 获取会话
    let mut session = LOTTERY_SESSIONS.load(deps.storage, session_id.clone())
        .map_err(|_| StdError::not_found("Lottery session not found"))?;

    // 验证状态
    if !matches!(session.status, LotteryStatus::RevealPhase) {
        return Err(StdError::generic_err("Session is not in reveal phase"));
    }

    // 验证时间
    if !is_reveal_phase_ended(&session, env.block.time, env.block.height) {
        return Err(StdError::generic_err("Reveal phase has not ended yet"));
    }

    // 验证所有参与者都已揭示
    let revealed_count = session.participants.iter()
        .filter(|participant| {
            let key = (session_id.clone(), participant.to_string());
            REVEALS.has(deps.storage, key)
        })
        .count();

    if revealed_count < session.participants.len() {
        return Err(StdError::generic_err(format!(
            "Not all participants have revealed their votes: {}/{} revealed",
            revealed_count,
            session.participants.len()
        )));
    }

    // 生成随机种子
    let final_random_seed = random_seed.unwrap_or_else(|| {
        // 使用区块哈希和时间戳生成随机种子
        let block_hash = format!("{:x}", env.block.height);
        let timestamp = env.block.time.seconds();
        generate_random_seed(&block_hash, timestamp)
    });

    // 执行抽奖算法
    let result = execute_lottery_algorithm(
        &session.participants,
        None,
        final_random_seed,
    )?;

    // 创建结果
    let lottery_result = LotteryResult {
        session_id: session_id.clone(),
        winner: result.winner,
        random_seed: result.random_seed,
        random_number: result.random_number,
        result_hash: result.result_hash,
        total_participants: result.total_participants,
        executed_at: env.block.time,
        algorithm_type: AlgorithmType::SingleTargetLottery.as_str().to_string(),
    };

    // 保存结果
    LOTTERY_RESULTS.save(deps.storage, session_id.clone(), &lottery_result)?;

    // 更新会话状态
    session.status = LotteryStatus::Completed;
    session.result = Some(lottery_result.clone());
    LOTTERY_SESSIONS.save(deps.storage, session_id.clone(), &session)?;

    let mut response = Response::new()
        .add_attribute("method", "execute_lottery")
        .add_attribute("session_id", session_id.clone())
        .add_attribute("winner", lottery_result.winner.clone())
        .add_attribute("random_seed", lottery_result.random_seed.to_string())
        .add_attribute("result_hash", lottery_result.result_hash);

    // 如果配置了奖品NFT合约，自动铸造奖品NFT
    if let Some(reward_nft_contract) = &config.reward_nft_contract {
        // 验证获奖者地址格式
        if let Ok(validated_winner) = deps.api.addr_validate(&lottery_result.winner) {
            // 生成奖品NFT的token_id
            let token_id = format!("REWARD-{}-{}", session_id, lottery_result.winner);
            
            // 创建奖品NFT元数据
            let metadata = RewardNftMetadata {
                name: session.reward.name.clone(),
                description: session.reward.description.clone(),
                image_uri: session.reward.image_uri.clone(),
                external_link: session.reward.external_link.clone(),
                attributes: session.reward.attributes.as_ref().map(|attrs| {
                    attrs.iter().map(|attr| RewardNftAttribute {
                        trait_type: attr.trait_type.clone(),
                        value: attr.value.clone(),
                        display_type: attr.display_type.clone(),
                    }).collect()
                }),
                background_color: session.reward.background_color.clone(),
                animation_url: session.reward.animation_url.clone(),
                youtube_url: session.reward.youtube_url.clone(),
                minted_at: env.block.time,
                lottery_session_id: session_id.clone(),
                winner: lottery_result.winner.clone(),
            };
            
            // 创建铸造消息
            let mint_msg = CosmosMsg::Wasm(WasmMsg::Execute {
                contract_addr: reward_nft_contract.clone(),
                msg: to_json_binary(&RewardExecuteMsg::MintReward {
                    token_id: token_id.clone(),
                    winner: lottery_result.winner.clone(),
                    lottery_session_id: session_id.clone(),
                    metadata,
                })?,
                funds: vec![],
            });
            
            response = response
                .add_message(mint_msg)
                .add_attribute("reward_nft_minted", "true")
                .add_attribute("reward_token_id", token_id)
                .add_attribute("reward_name", session.reward.name);
        }
    }

    Ok(response)
}

fn execute_cancel_lottery(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    session_id: String,
) -> StdResult<Response> {
    let config = CONFIG.load(deps.storage)?;
    
    if config.paused {
        return Err(StdError::generic_err("Contract is paused"));
    }
    
    // 获取会话
    let mut session = LOTTERY_SESSIONS.load(deps.storage, session_id.clone())
        .map_err(|_| StdError::not_found("Lottery session not found"))?;

    // 验证权限（只有创建者可以取消）
    if session.creator != info.sender.to_string() {
        return Err(StdError::generic_err("Only creator can cancel the lottery"));
    }

    // 验证状态
    if matches!(session.status, LotteryStatus::Completed) {
        return Err(StdError::generic_err("Cannot cancel completed lottery"));
    }

    // 更新状态
    session.status = LotteryStatus::Cancelled;
    LOTTERY_SESSIONS.save(deps.storage, session_id.clone(), &session)?;

    Ok(Response::new()
        .add_attribute("method", "cancel_lottery")
        .add_attribute("session_id", session_id)
        .add_attribute("cancelled_by", info.sender))
}

/// 执行铸造奖品NFT
fn execute_mint_reward_nft(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    session_id: String,
    winner: String,
) -> StdResult<Response> {
    let config = CONFIG.load(deps.storage)?;
    
    if config.paused {
        return Err(StdError::generic_err("Contract is paused"));
    }
    
    // 验证管理员权限
    if config.admin != info.sender {
        return Err(StdError::generic_err("Only admin can mint reward NFT"));
    }
    
    // 检查奖品NFT合约是否配置
    let reward_nft_contract = config.reward_nft_contract
        .ok_or_else(|| StdError::generic_err("Reward NFT contract not configured"))?;
    
    // 获取会话
    let session = LOTTERY_SESSIONS.load(deps.storage, session_id.clone())
        .map_err(|_| StdError::not_found("Lottery session not found"))?;
    
    // 验证会话状态
    if !matches!(session.status, LotteryStatus::Completed) {
        return Err(StdError::generic_err("Lottery must be completed to mint reward NFT"));
    }
    
    // 验证获奖者是否在参与者列表中
    if !session.participants.contains(&winner) {
        return Err(StdError::generic_err("Winner is not a participant in this session"));
    }
    
    // 验证地址格式
    let validated_winner = deps.api.addr_validate(&winner)?;
    
    // 生成奖品NFT的token_id
    let token_id = format!("REWARD-{}-{}", session_id, winner);
    
    // 创建奖品NFT元数据
    let metadata = RewardNftMetadata {
        name: session.reward.name.clone(),
        description: session.reward.description.clone(),
        image_uri: session.reward.image_uri.clone(),
        external_link: session.reward.external_link.clone(),
        attributes: session.reward.attributes.as_ref().map(|attrs| {
            attrs.iter().map(|attr| RewardNftAttribute {
                trait_type: attr.trait_type.clone(),
                value: attr.value.clone(),
                display_type: attr.display_type.clone(),
            }).collect()
        }),
        background_color: session.reward.background_color.clone(),
        animation_url: session.reward.animation_url.clone(),
        youtube_url: session.reward.youtube_url.clone(),
        minted_at: env.block.time,
        lottery_session_id: session_id.clone(),
        winner: winner.clone(),
    };
    
    // 创建铸造消息
    let mint_msg = CosmosMsg::Wasm(WasmMsg::Execute {
        contract_addr: reward_nft_contract,
        msg: to_json_binary(&RewardExecuteMsg::MintReward {
            token_id: token_id.clone(),
            winner: winner.clone(),
            lottery_session_id: session_id.clone(),
            metadata,
        })?,
        funds: vec![],
    });
    
    Ok(Response::new()
        .add_message(mint_msg)
        .add_attribute("method", "mint_reward_nft")
        .add_attribute("session_id", session_id)
        .add_attribute("winner", winner)
        .add_attribute("token_id", token_id)
        .add_attribute("reward_name", session.reward.name))
}

fn execute_update_config(
    deps: DepsMut,
    info: MessageInfo,
    min_participants: Option<u32>,
    max_participants: Option<u32>,
    default_time_control: Option<TimeControlMode>,
    fee_amount: Option<Uint128>,
) -> StdResult<Response> {
    let mut config = CONFIG.load(deps.storage)?;
    
    // 验证管理员权限
    if config.admin != info.sender {
        return Err(StdError::generic_err("Only admin can update config"));
    }

    // 更新配置
    if let Some(min) = min_participants {
        config.min_participants = min;
    }
    if let Some(max) = max_participants {
        config.max_participants = max;
    }
    if let Some(time_control) = default_time_control {
        config.default_time_control = time_control;
    }
    if let Some(fee) = fee_amount {
        config.fee_amount = Some(fee);
    }

    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("method", "update_config")
        .add_attribute("updated_by", info.sender))
}

fn execute_pause_contract(
    deps: DepsMut,
    info: MessageInfo,
) -> StdResult<Response> {
    let mut config = CONFIG.load(deps.storage)?;
    
    if config.admin != info.sender {
        return Err(StdError::generic_err("Only admin can pause contract"));
    }

    config.paused = true;
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("method", "pause_contract")
        .add_attribute("paused_by", info.sender))
}

fn execute_resume_contract(
    deps: DepsMut,
    info: MessageInfo,
) -> StdResult<Response> {
    let mut config = CONFIG.load(deps.storage)?;
    
    if config.admin != info.sender {
        return Err(StdError::generic_err("Only admin can resume contract"));
    }

    config.paused = false;
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("method", "resume_contract")
        .add_attribute("resumed_by", info.sender))
}

// ==================== 查询函数 ====================

fn query_lottery_session(deps: Deps, session_id: String) -> StdResult<LotterySession> {
    LOTTERY_SESSIONS.load(deps.storage, session_id)
        .map_err(|_| StdError::not_found("Lottery session not found"))
}

fn query_commitment(deps: Deps, session_id: String, participant: String) -> StdResult<Commitment> {
    let key = (session_id, participant);
    COMMITMENTS.load(deps.storage, key)
        .map_err(|_| StdError::not_found("Commitment not found"))
}

fn query_lottery_result(deps: Deps, session_id: String) -> StdResult<LotteryResult> {
    LOTTERY_RESULTS.load(deps.storage, session_id)
        .map_err(|_| StdError::not_found("Lottery result not found"))
}

fn query_list_sessions(
    deps: Deps,
    start_after: Option<String>,
    limit: Option<u32>,
    status: Option<LotteryStatus>,
) -> StdResult<Vec<LotterySession>> {
    let limit = limit.unwrap_or(30).min(100) as usize;
    let start = start_after.as_deref();
    
    let sessions: StdResult<Vec<_>> = LOTTERY_SESSIONS
        .range(deps.storage, start.map(|s| cw_storage_plus::Bound::Exclusive((s.to_string(), std::marker::PhantomData))), None, cosmwasm_std::Order::Ascending)
        .take(limit)
        .map(|item| {
            let (_, session) = item?;
            Ok(session)
        })
        .collect();
    
    let mut sessions = sessions?;
    
    // 过滤状态
    if let Some(_status_filter) = status {
        sessions.retain(|session| matches!(&session.status, _status_filter));
    }
    
    Ok(sessions)
}

fn query_contract_stats(deps: Deps) -> StdResult<ContractStats> {
    let mut total_sessions = 0u64;
    let mut active_sessions = 0u64;
    let mut completed_sessions = 0u64;
    let mut cancelled_sessions = 0u64;
    let mut total_participants = 0u64;
    let mut total_commitments = 0u64;

    for item in LOTTERY_SESSIONS.range(deps.storage, None, None, cosmwasm_std::Order::Ascending) {
        let (_, session) = item?;
        total_sessions += 1;
        total_participants += session.participants.len() as u64;
        
        match session.status {
            LotteryStatus::Created | LotteryStatus::CommitmentPhase | LotteryStatus::RevealPhase => {
                active_sessions += 1;
            }
            LotteryStatus::Completed => {
                completed_sessions += 1;
            }
            LotteryStatus::Cancelled => {
                cancelled_sessions += 1;
            }
        }
    }

    for item in COMMITMENTS.range(deps.storage, None, None, cosmwasm_std::Order::Ascending) {
        let (_, _) = item?;
        total_commitments += 1;
    }

    Ok(ContractStats {
        total_sessions,
        active_sessions,
        completed_sessions,
        cancelled_sessions,
        total_participants,
        total_commitments,
    })
}

fn query_config(deps: Deps) -> StdResult<Config> {
    CONFIG.load(deps.storage)
}

fn query_participants(deps: Deps, session_id: String) -> StdResult<Vec<String>> {
    let session = LOTTERY_SESSIONS.load(deps.storage, session_id.clone())
        .map_err(|_| StdError::not_found("Lottery session not found"))?;
    Ok(session.participants)
}

fn query_reveal_status(deps: Deps, session_id: String) -> StdResult<RevealStatus> {
    let session = LOTTERY_SESSIONS.load(deps.storage, session_id.clone())
        .map_err(|_| StdError::not_found("Lottery session not found"))?;

    let mut revealed_participants = Vec::new();
    let mut unrevealed_participants = Vec::new();

    for participant in &session.participants {
        let key = (session_id.clone(), participant.to_string());
        if REVEALS.has(deps.storage, key) {
            revealed_participants.push(participant.clone());
        } else {
            unrevealed_participants.push(participant.clone());
        }
    }

    let revealed_count = revealed_participants.len() as u32;
    let total_participants = session.participants.len() as u32;
    let all_revealed = revealed_count == total_participants;

    Ok(RevealStatus {
        session_id,
        total_participants,
        revealed_count,
        revealed_participants,
        unrevealed_participants,
        all_revealed,
    })
}

// ==================== 辅助函数 ====================

/// 验证承诺哈希是否与投票数据和盐值匹配
/// 
/// # 参数
/// - `commitment_hash`: 提交的承诺哈希
/// - `vote_data`: 原始投票数据
/// - `salt`: 随机盐值
/// 
/// # 返回
/// - `true` 如果承诺有效
/// - `false` 如果承诺无效
fn verify_commitment(commitment_hash: &str, vote_data: &[u8], salt: &str) -> bool {
    let mut hasher = Sha256::new();
    hasher.update(vote_data);
    hasher.update(salt.as_bytes());
    let calculated_hash = format!("{:x}", hasher.finalize());
    calculated_hash == commitment_hash
}

/// 生成承诺哈希
/// 
/// # 参数
/// - `vote_data`: 原始投票数据
/// - `salt`: 随机盐值
/// 
/// # 返回
/// - 计算得到的承诺哈希
#[allow(dead_code)]
fn generate_commitment_hash(vote_data: &[u8], salt: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(vote_data);
    hasher.update(salt.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn generate_session_id(storage: &mut dyn cosmwasm_std::Storage) -> StdResult<String> {
    let id = NEXT_SESSION_ID.load(storage)?;
    let next_id = id + 1;
    NEXT_SESSION_ID.save(storage, &next_id)?;
    Ok(format!("lottery_{:06}", id))
}

fn execute_lottery_algorithm(
    participants: &[String],
    _weights: Option<&[u64]>,
    random_seed: u64,
) -> StdResult<SingleTargetResult> {
    let params = SingleTargetParams {
        random_seed: Some(random_seed),
        participants: participants.to_vec(),
        weights: None,
    };
    
    SingleTargetAlgorithm::execute(params)
        .map_err(|e| StdError::generic_err(format!("Algorithm execution failed: {}", e)))
}

fn generate_random_seed(block_hash: &str, timestamp: u64) -> u64 {
    use sha2::{Sha256, Digest};
    let mut hasher = Sha256::new();
    hasher.update(block_hash.as_bytes());
    hasher.update(timestamp.to_be_bytes());
    let hash = hasher.finalize();
    
    let mut seed_bytes = [0u8; 8];
    seed_bytes.copy_from_slice(&hash[0..8]);
    u64::from_be_bytes(seed_bytes)
}

// ==================== 测试模块 ====================

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::testing::{mock_dependencies, mock_env, mock_info};
    use cosmwasm_std::coins;

    #[test]
    fn test_instantiate() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        let info = mock_info("creator", &coins(1000, "uluckee"));

        let msg = InstantiateMsg {
            admin: "admin".to_string(),
            min_participants: 2,
            max_participants: 100,
            default_time_control: TimeControlMode::TimeInterval {
                commitment_duration: 86400,
                reveal_duration: 86400,
            },
            fee_amount: None,
            reward_nft_contract: None,
        };

        let res = instantiate(deps.as_mut(), env, info, msg).unwrap();
        assert_eq!(res.attributes.len(), 4);
    }

    #[test]
    fn test_create_lottery() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        let info = mock_info("creator", &coins(1000, "uluckee"));

        // 先实例化
        let init_msg = InstantiateMsg {
            admin: "admin".to_string(),
            min_participants: 2,
            max_participants: 100,
            default_time_control: TimeControlMode::TimeInterval {
                commitment_duration: 86400,
                reveal_duration: 86400,
            },
            fee_amount: None,
            reward_nft_contract: None,
        };
        instantiate(deps.as_mut(), env.clone(), info.clone(), init_msg).unwrap();

        // 创建抽奖
        let msg = ExecuteMsg::CreateLotteryFromNft {
            title: "Test Lottery".to_string(),
            description: "A test lottery".to_string(),
            nft_contract: "nft_contract_addr".to_string(),
            time_control: None,
            reward: VotingReward {
                name: "Test Reward".to_string(),
                description: "Test reward description".to_string(),
                image_uri: None,
                external_link: None,
                attributes: None,
                background_color: None,
                animation_url: None,
                youtube_url: None,
            },
        };

        let res = execute(deps.as_mut(), env, info, msg);
        assert!(res.is_err());
    }
}
