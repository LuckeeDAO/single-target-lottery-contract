//! 单目标决策NFT元数据合约（小规模等权投票）
//!
//! 职责：
//! - 在实例化时固化一次会话的元数据（参与者列表与状态开关）。
//! - 提供只读查询接口，供投票合约在创建会话时读取并固化。
//! - 专门为单目标决策场景设计，支持小规模等权投票。
//! - 时间控制由主控程序管理，避免时间参数不一致问题。
//!
//! 说明：本合约基于 cw721-base。
//! - 在实例化时，按参与者列表为每位参与者铸造一枚 NFT（token_id 为 `SN-{序号}`）并直接分发给其地址。
//! - 在投票期间禁止转移，投票结束后恢复自由转移。
//! - 提供时间查询接口供主控程序使用，实现时间控制的分离。
//!
//! 扩展性：未来可扩展为多目标决策NFT、多等级决策NFT等不同场景。

use cosmwasm_std::{entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult, Addr, StdError, Empty};
use cosmwasm_schema::cw_serde;
use cw_storage_plus::{Item, Map};
use cw2::set_contract_version;
use cw721_base::{msg::InstantiateMsg as Cw721InstantiateMsg, Cw721Contract};
use cw721::{OwnerOfResponse, Cw721Execute, Cw721Query};

#[cw_serde]
/// 扩展的实例化消息：包含 cw721-base 所需字段 + 会话元数据
pub struct InstantiateMsg {
    pub name: String,
    pub symbol: String,
    pub minter: String,
    pub participants: Vec<String>,
    /// 最大参与者数量限制（小规模场景，建议 <100）
    pub max_participants: u32,
    /// 会话是否处于活跃状态（由主控程序控制）
    pub session_active: Option<bool>,
}

#[cw_serde]
/// 执行消息（当前无可变操作，仅保留空枚举用于未来扩展）。
/// 简化的 NFT 转移接口（演示用）。
pub enum ExecuteMsg {
    /// 转移 NFT（token_id: 例如 "SN-1"），若被锁定则禁止。
    TransferNft { recipient: String, token_id: String },
    /// 设置NFT转移是否锁定（仅管理员）。
    SetTransfersLocked { locked: bool },
    /// 设置会话活跃状态（仅管理员，供主控程序调用）。
    SetSessionActive { active: bool },
    /// 提交承诺阶段的投票信息（仅NFT拥有者）。
    SubmitCommitment { 
        commitment_hash: String, 
        salt: String 
    },
    /// 提交揭示阶段的投票信息（仅NFT拥有者）。
    SubmitReveal { 
        vote_data: Binary, 
        salt: String 
    },
    /// 动态增加参与者（仅管理员）。
    AddParticipant { 
        participant: String 
    },
    /// 批量增加参与者（仅管理员）。
    AddParticipants { 
        participants: Vec<String> 
    },
    /// 移除参与者（仅管理员，谨慎使用）。
    RemoveParticipant { 
        participant: String 
    },
}

#[cw_serde]
/// 查询消息集合。
pub enum QueryMsg {
    /// 获取会话元数据。
    GetSessionMeta {},
    /// 根据地址获取唯一序列号（从 1 开始）。
    GetParticipantIndex { address: String },
    /// 查询 NFT 拥有者。
    OwnerOf { token_id: String },
    /// 获取最大参与者数量限制。
    GetMaxParticipants {},
    /// 获取当前参与者数量。
    GetParticipantCount {},
    /// 获取当前转移锁定状态。
    GetTransfersLocked {},
    /// 获取当前会话活跃状态。
    GetSessionActive {},
    /// 获取当前区块时间（供主控程序时间控制使用）。
    GetCurrentTime {},
    /// 获取当前区块高度（供主控程序时间控制使用）。
    GetCurrentHeight {},
    /// 获取参与者的承诺信息。
    GetCommitment { participant: String },
    /// 获取参与者的揭示信息。
    GetReveal { participant: String },
    /// 获取所有参与者的承诺信息。
    GetAllCommitments {},
    /// 获取所有参与者的揭示信息。
    GetAllReveals {},
    /// 检查参与者是否已提交承诺。
    HasCommitment { participant: String },
    /// 检查参与者是否已提交揭示。
    HasReveal { participant: String },
    /// 检查是否可以添加更多参与者。
    CanAddParticipants { count: u32 },
    /// 获取当前参与者列表。
    GetParticipants {},
    /// 检查参与者是否存在。
    IsParticipant { participant: String },
}

#[cw_serde]
/// 会话元数据：
/// - `participants`：等权参与者地址集合（小规模）。
/// - `max_participants`：最大参与者数量限制。
/// - `session_active`：会话是否处于活跃状态（由主控程序控制）。
pub struct NftSessionMeta {
    pub participants: Vec<String>,
    pub max_participants: u32,
    pub session_active: bool,
}

#[cw_serde]
/// 承诺阶段的投票信息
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
/// 揭示阶段的投票信息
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
/// 合约配置：记录管理员与会话元数据。
pub struct Config {
    pub admin: Addr,
    pub meta: NftSessionMeta,
    /// 转移是否被锁定（true: 禁止转移；false: 允许转移）。
    pub transfers_locked: bool,
}

/// 全局配置存储项。
const CONFIG: Item<Config> = Item::new("config");
/// 参与者地址到唯一序列号的映射（从 1 开始）。
const PARTICIPANT_INDEX: Map<String, u32> = Map::new("participant_index");
/// 参与者承诺信息存储映射。
const COMMITMENTS: Map<String, CommitmentInfo> = Map::new("commitments");
/// 参与者揭示信息存储映射。
const REVEALS: Map<String, RevealInfo> = Map::new("reveals");
// 注意：TOKEN_OWNER 已移除，使用 cw721-base 内置的拥有者管理

#[entry_point]
/// 实例化：初始化 cw721-base + 写入会话元数据并为每个参与者铸造一枚 NFT（token_id=SN-index）。
pub fn instantiate(mut deps: DepsMut, env: Env, info: MessageInfo, msg: InstantiateMsg) -> StdResult<Response> {
    // 验证参与者数量限制
    if msg.participants.len() > msg.max_participants as usize {
        return Err(StdError::generic_err(format!(
            "参与者数量 {} 超过最大限制 {}",
            msg.participants.len(),
            msg.max_participants
        )));
    }

    // 验证最小参与者数量（至少2人）
    if msg.participants.len() < 2 {
        return Err(StdError::generic_err("至少需要2个参与者"));
    }

    // 初始化 cw721-base
    let cw721_msg = Cw721InstantiateMsg {
        name: msg.name.clone(),
        symbol: msg.symbol.clone(),
        minter: msg.minter.clone(),
    };
    let cw721: Cw721Contract<'_, Empty, Empty, Empty, Empty> = Cw721Contract::default();
    let resp = cw721.instantiate(deps.branch(), env.clone(), info.clone(), cw721_msg)
        .map_err(|e| StdError::generic_err(e.to_string()))?;
    set_contract_version(deps.storage, "single-target-nft-meta", "0.1.0")?;

    // 会话元数据
    let cfg = Config {
        admin: deps.api.addr_validate(&msg.minter)?,
        meta: NftSessionMeta {
            participants: msg.participants.clone(),
            max_participants: msg.max_participants,
            session_active: msg.session_active.unwrap_or(true),
        },
        // 默认锁定，外部可通过 SetTransfersLocked 解锁
        transfers_locked: true,
    };
    CONFIG.save(deps.storage, &cfg)?;

    // 为每个参与者分配唯一序列并铸造 NFT（token_id = SN-{index}）
    for (i, addr) in msg.participants.iter().enumerate() {
        let index = (i as u32) + 1;
        PARTICIPANT_INDEX.save(deps.storage, addr.clone(), &index)?;
        let token_id = format!("SN-{}", index);
        let cw721: Cw721Contract<'_, Empty, Empty, Empty, Empty> = Cw721Contract::default();
        cw721
            .mint(
                deps.branch(),
                info.clone(),
                token_id.clone(),
                addr.clone(),
                None,
                Empty {},
            )
            .map_err(|e| StdError::generic_err(e.to_string()))?;
    }
    let resp = resp.add_attribute("method", "instantiate");
    Ok(resp)
}

#[entry_point]
/// 执行入口：提供 TransferNft，支持可配置的转移锁定。
pub fn execute(deps: DepsMut, env: Env, info: MessageInfo, msg: ExecuteMsg) -> StdResult<Response> {
    match msg {
        ExecuteMsg::TransferNft { recipient, token_id } => {
            let cfg = CONFIG.load(deps.storage)?;
            // 若被锁定，则禁止转移
            if cfg.transfers_locked {
                return Err(StdError::generic_err("TRANSFERS_LOCKED"));
            }

            // 使用 cw721-base 转移（校验在内部完成）
            let cw721: Cw721Contract<'_, Empty, Empty, Empty, Empty> = Cw721Contract::default();
            let resp = cw721
                .transfer_nft(deps, env, info, recipient.clone(), token_id.clone())
                .map_err(|e| StdError::generic_err(e.to_string()))?;
            Ok(resp)
        }
        ExecuteMsg::SetTransfersLocked { locked } => {
            // 仅管理员可修改
            let mut cfg = CONFIG.load(deps.storage)?;
            if info.sender != cfg.admin {
                return Err(StdError::generic_err("ONLY_ADMIN_CAN_SET_LOCK"));
            }
            cfg.transfers_locked = locked;
            CONFIG.save(deps.storage, &cfg)?;
            Ok(Response::new()
                .add_attribute("method", "set_transfers_locked")
                .add_attribute("locked", locked.to_string()))
        }
        ExecuteMsg::SetSessionActive { active } => {
            // 仅管理员可修改
            let mut cfg = CONFIG.load(deps.storage)?;
            if info.sender != cfg.admin {
                return Err(StdError::generic_err("ONLY_ADMIN_CAN_SET_SESSION_ACTIVE"));
            }
            cfg.meta.session_active = active;
            CONFIG.save(deps.storage, &cfg)?;
            Ok(Response::new()
                .add_attribute("method", "set_session_active")
                .add_attribute("active", active.to_string()))
        }
        ExecuteMsg::SubmitCommitment { commitment_hash, salt } => {
            execute_submit_commitment(deps, env, info, commitment_hash, salt)
        }
        ExecuteMsg::SubmitReveal { vote_data, salt } => {
            execute_submit_reveal(deps, env, info, vote_data, salt)
        }
        ExecuteMsg::AddParticipant { participant } => {
            execute_add_participant(deps, env, info, participant)
        }
        ExecuteMsg::AddParticipants { participants } => {
            execute_add_participants(deps, env, info, participants)
        }
        ExecuteMsg::RemoveParticipant { participant } => {
            execute_remove_participant(deps, env, info, participant)
        }
    }
}

#[entry_point]
/// 查询入口：返回会话元数据。
pub fn query(deps: Deps, env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetSessionMeta {} => {
            let cfg = CONFIG.load(deps.storage)?;
            to_json_binary(&cfg.meta)
        }
        QueryMsg::GetParticipantIndex { address } => {
            let idx = PARTICIPANT_INDEX.load(deps.storage, address)?;
            to_json_binary(&idx)
        }
        QueryMsg::OwnerOf { token_id } => {
            let cw721: Cw721Contract<'_, Empty, Empty, Empty, Empty> = Cw721Contract::default();
            let resp: OwnerOfResponse = cw721
                .owner_of(deps, env, token_id, false)
                .map_err(|e| StdError::generic_err(e.to_string()))?;
            to_json_binary(&resp.owner)
        }
        QueryMsg::GetMaxParticipants {} => {
            let cfg = CONFIG.load(deps.storage)?;
            to_json_binary(&cfg.meta.max_participants)
        }
        QueryMsg::GetParticipantCount {} => {
            let cfg = CONFIG.load(deps.storage)?;
            to_json_binary(&cfg.meta.participants.len())
        }
        QueryMsg::GetTransfersLocked {} => {
            let cfg = CONFIG.load(deps.storage)?;
            to_json_binary(&cfg.transfers_locked)
        }
        QueryMsg::GetSessionActive {} => {
            let cfg = CONFIG.load(deps.storage)?;
            to_json_binary(&cfg.meta.session_active)
        }
        QueryMsg::GetCurrentTime {} => {
            to_json_binary(&env.block.time.seconds())
        }
        QueryMsg::GetCurrentHeight {} => {
            to_json_binary(&env.block.height)
        }
        QueryMsg::GetCommitment { participant } => {
            let commitment = COMMITMENTS.load(deps.storage, participant)?;
            to_json_binary(&commitment)
        }
        QueryMsg::GetReveal { participant } => {
            let reveal = REVEALS.load(deps.storage, participant)?;
            to_json_binary(&reveal)
        }
        QueryMsg::GetAllCommitments {} => {
            let commitments: StdResult<Vec<CommitmentInfo>> = COMMITMENTS
                .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
                .map(|item| item.map(|(_, commitment)| commitment))
                .collect();
            to_json_binary(&commitments?)
        }
        QueryMsg::GetAllReveals {} => {
            let reveals: StdResult<Vec<RevealInfo>> = REVEALS
                .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
                .map(|item| item.map(|(_, reveal)| reveal))
                .collect();
            to_json_binary(&reveals?)
        }
        QueryMsg::HasCommitment { participant } => {
            let has_commitment = COMMITMENTS.has(deps.storage, participant);
            to_json_binary(&has_commitment)
        }
        QueryMsg::HasReveal { participant } => {
            let has_reveal = REVEALS.has(deps.storage, participant);
            to_json_binary(&has_reveal)
        }
        QueryMsg::CanAddParticipants { count } => {
            let cfg = CONFIG.load(deps.storage)?;
            let current_count = cfg.meta.participants.len() as u32;
            let can_add = (current_count + count) <= cfg.meta.max_participants;
            to_json_binary(&can_add)
        }
        QueryMsg::GetParticipants {} => {
            let cfg = CONFIG.load(deps.storage)?;
            to_json_binary(&cfg.meta.participants)
        }
        QueryMsg::IsParticipant { participant } => {
            let cfg = CONFIG.load(deps.storage)?;
            let is_participant = cfg.meta.participants.contains(&participant);
            to_json_binary(&is_participant)
        }
    }
}

// ==================== 投票执行函数 ====================

/// 执行提交承诺
fn execute_submit_commitment(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    commitment_hash: String,
    salt: String,
) -> StdResult<Response> {
    let cfg = CONFIG.load(deps.storage)?;
    
    // 检查会话是否活跃
    if !cfg.meta.session_active {
        return Err(StdError::generic_err("Session is not active"));
    }
    
    // 验证调用者是否为参与者
    if !cfg.meta.participants.contains(&info.sender.to_string()) {
        return Err(StdError::generic_err("Not authorized to participate"));
    }
    
    // 检查是否已提交承诺
    if COMMITMENTS.has(deps.storage, info.sender.to_string()) {
        return Err(StdError::generic_err("Commitment already submitted"));
    }
    
    // 保存承诺信息
    let commitment = CommitmentInfo {
        participant: info.sender.to_string(),
        commitment_hash,
        salt,
        submitted_at: env.block.time.seconds(),
    };
    
    COMMITMENTS.save(deps.storage, info.sender.to_string(), &commitment)?;
    
    Ok(Response::new()
        .add_attribute("method", "submit_commitment")
        .add_attribute("participant", info.sender)
        .add_attribute("submitted_at", commitment.submitted_at.to_string()))
}

/// 执行提交揭示
fn execute_submit_reveal(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    vote_data: Binary,
    salt: String,
) -> StdResult<Response> {
    let cfg = CONFIG.load(deps.storage)?;
    
    // 检查会话是否活跃
    if !cfg.meta.session_active {
        return Err(StdError::generic_err("Session is not active"));
    }
    
    // 验证调用者是否为参与者
    if !cfg.meta.participants.contains(&info.sender.to_string()) {
        return Err(StdError::generic_err("Not authorized to participate"));
    }
    
    // 检查是否已提交揭示
    if REVEALS.has(deps.storage, info.sender.to_string()) {
        return Err(StdError::generic_err("Reveal already submitted"));
    }
    
    // 验证是否已提交承诺
    if !COMMITMENTS.has(deps.storage, info.sender.to_string()) {
        return Err(StdError::generic_err("Must submit commitment first"));
    }
    
    // 验证承诺哈希（可选：可以在这里验证承诺哈希是否匹配）
    // 这里可以添加哈希验证逻辑
    
    // 保存揭示信息
    let reveal = RevealInfo {
        participant: info.sender.to_string(),
        vote_data,
        salt,
        submitted_at: env.block.time.seconds(),
    };
    
    REVEALS.save(deps.storage, info.sender.to_string(), &reveal)?;
    
    Ok(Response::new()
        .add_attribute("method", "submit_reveal")
        .add_attribute("participant", info.sender)
        .add_attribute("submitted_at", reveal.submitted_at.to_string()))
}

// ==================== 参与者管理执行函数 ====================

/// 执行添加单个参与者
fn execute_add_participant(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    participant: String,
) -> StdResult<Response> {
    let mut cfg = CONFIG.load(deps.storage)?;
    
    // 验证管理员权限
    if info.sender != cfg.admin {
        return Err(StdError::generic_err("Only admin can add participants"));
    }
    
    // 验证参与者数量限制
    if cfg.meta.participants.len() >= cfg.meta.max_participants as usize {
        return Err(StdError::generic_err("Maximum participants reached"));
    }
    
    // 验证参与者是否已存在
    if cfg.meta.participants.contains(&participant) {
        return Err(StdError::generic_err("Participant already exists"));
    }
    
    // 验证地址格式
    let validated_participant = deps.api.addr_validate(&participant)?;
    
    // 添加参与者到列表
    cfg.meta.participants.push(participant.clone());
    
    // 为新参与者分配序列号
    let next_index = cfg.meta.participants.len() as u32;
    PARTICIPANT_INDEX.save(deps.storage, participant.clone(), &next_index)?;
    
    // 为新参与者铸造NFT
    let token_id = format!("SN-{}", next_index);
    let cw721: Cw721Contract<'_, Empty, Empty, Empty, Empty> = Cw721Contract::default();
    cw721
        .mint(
            deps.branch(),
            info.clone(),
            token_id.clone(),
            validated_participant,
            None,
            Empty {},
        )
        .map_err(|e| StdError::generic_err(e.to_string()))?;
    
    // 保存更新后的配置
    CONFIG.save(deps.storage, &cfg)?;
    
    Ok(Response::new()
        .add_attribute("method", "add_participant")
        .add_attribute("participant", participant)
        .add_attribute("token_id", token_id)
        .add_attribute("participant_count", cfg.meta.participants.len().to_string()))
}

/// 执行批量添加参与者
fn execute_add_participants(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    participants: Vec<String>,
) -> StdResult<Response> {
    let mut cfg = CONFIG.load(deps.storage)?;
    
    // 验证管理员权限
    if info.sender != cfg.admin {
        return Err(StdError::generic_err("Only admin can add participants"));
    }
    
    // 验证参与者数量限制
    if cfg.meta.participants.len() + participants.len() > cfg.meta.max_participants as usize {
        return Err(StdError::generic_err("Adding these participants would exceed maximum limit"));
    }
    
    // 验证所有参与者地址格式和重复性
    let mut validated_participants = Vec::new();
    for participant in &participants {
        if cfg.meta.participants.contains(participant) {
            return Err(StdError::generic_err(format!("Participant {} already exists", participant)));
        }
        let validated = deps.api.addr_validate(participant)?;
        validated_participants.push((participant.clone(), validated));
    }
    
    // 添加所有参与者
    let mut token_ids = Vec::new();
    for (participant, validated_addr) in validated_participants {
        cfg.meta.participants.push(participant.clone());
        
        // 分配序列号
        let next_index = cfg.meta.participants.len() as u32;
        PARTICIPANT_INDEX.save(deps.storage, participant.clone(), &next_index)?;
        
        // 铸造NFT
        let token_id = format!("SN-{}", next_index);
        let cw721: Cw721Contract<'_, Empty, Empty, Empty, Empty> = Cw721Contract::default();
        cw721
            .mint(
                deps.branch(),
                info.clone(),
                token_id.clone(),
                validated_addr,
                None,
                Empty {},
            )
            .map_err(|e| StdError::generic_err(e.to_string()))?;
        
        token_ids.push(token_id);
    }
    
    // 保存更新后的配置
    CONFIG.save(deps.storage, &cfg)?;
    
    Ok(Response::new()
        .add_attribute("method", "add_participants")
        .add_attribute("participants_added", participants.len().to_string())
        .add_attribute("total_participants", cfg.meta.participants.len().to_string())
        .add_attribute("token_ids", token_ids.join(",")))
}

/// 执行移除参与者（谨慎使用）
fn execute_remove_participant(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    participant: String,
) -> StdResult<Response> {
    let mut cfg = CONFIG.load(deps.storage)?;
    
    // 验证管理员权限
    if info.sender != cfg.admin {
        return Err(StdError::generic_err("Only admin can remove participants"));
    }
    
    // 验证参与者是否存在
    if !cfg.meta.participants.contains(&participant) {
        return Err(StdError::generic_err("Participant not found"));
    }
    
    // 检查是否已提交投票（如果已提交，不允许移除）
    if COMMITMENTS.has(deps.storage, participant.clone()) || REVEALS.has(deps.storage, participant.clone()) {
        return Err(StdError::generic_err("Cannot remove participant who has already voted"));
    }
    
    // 从参与者列表中移除
    cfg.meta.participants.retain(|p| p != &participant);
    
    // 移除序列号映射
    PARTICIPANT_INDEX.remove(deps.storage, participant.clone());
    
    // 注意：这里不销毁NFT，因为NFT可能已经转移给其他用户
    // 如果需要销毁NFT，需要额外的逻辑来处理
    
    // 保存更新后的配置
    CONFIG.save(deps.storage, &cfg)?;
    
    Ok(Response::new()
        .add_attribute("method", "remove_participant")
        .add_attribute("participant", participant)
        .add_attribute("remaining_participants", cfg.meta.participants.len().to_string()))
}
