//! 单目标抽奖决策智能合约使用示例
//!
//! 展示如何在 Neutron 和其他链上使用合约

use cosmwasm_std::Uint128;
use small_scale_single_target_contract::{
    InstantiateMsg, ExecuteMsg, QueryMsg,
    LotterySession, LotteryResult, Commitment, LotteryStatus, TimeControlMode,
    CommitmentInfo, RevealInfo,
};
use reward_types::{VotingReward, RewardAttribute, RewardMetadata as RewardNftMetadata, RewardAttribute as RewardNftAttribute, RewardStats};

/// 示例：创建抽奖会话
pub fn create_lottery_example() -> ExecuteMsg {
    ExecuteMsg::CreateLotteryFromNft {
        title: "Neutron Lottery Example".to_string(),
        description: "An example lottery on Neutron network".to_string(),
        nft_contract: "neutron1nftcontract...".to_string(),
        time_control: None, // 使用默认时间控制模式
        reward: create_reward_example(),
    }
}

/// 示例：创建投票奖励信息
pub fn create_reward_example() -> VotingReward {
    VotingReward {
        name: "Lucky Winner NFT".to_string(),
        description: "A special NFT for the lottery winner".to_string(),
        image_uri: Some("https://example.com/winner-nft.png".to_string()),
        external_link: Some("https://example.com/winner-info".to_string()),
        attributes: Some(vec![
            RewardAttribute {
                trait_type: "Rarity".to_string(),
                value: "Legendary".to_string(),
                display_type: Some("string".to_string()),
            },
            RewardAttribute {
                trait_type: "Power Level".to_string(),
                value: "100".to_string(),
                display_type: Some("number".to_string()),
            },
        ]),
        background_color: Some("#FFD700".to_string()),
        animation_url: Some("https://example.com/winner-animation.mp4".to_string()),
        youtube_url: Some("https://youtube.com/watch?v=winner".to_string()),
    }
}

/// 示例：提交承诺
pub fn submit_commitment_example(session_id: String) -> ExecuteMsg {
    ExecuteMsg::SubmitCommitment {
        session_id,
        commitment_hash: "0x1234567890abcdef...".to_string(),
        salt: "random_salt_12345".to_string(),
    }
}

/// 示例：揭示投票
pub fn reveal_vote_example(session_id: String) -> ExecuteMsg {
    ExecuteMsg::RevealVote {
        session_id,
        vote_data: cosmwasm_std::Binary::from_base64("YWxpY2Vfdm90ZV9kYXRh").unwrap(),
        salt: "random_salt_12345".to_string(),
    }
}

/// 示例：执行抽奖
pub fn execute_lottery_example(session_id: String) -> ExecuteMsg {
    ExecuteMsg::ExecuteLottery {
        session_id,
        random_seed: Some(12345), // 可选：指定随机种子
    }
}

/// 示例：查询抽奖会话
pub fn query_lottery_session(session_id: String) -> QueryMsg {
    QueryMsg::GetLotterySession { session_id }
}

/// 示例：查询抽奖结果
pub fn query_lottery_result(session_id: String) -> QueryMsg {
    QueryMsg::GetLotteryResult { session_id }
}

/// 示例：查询合约统计
pub fn query_contract_stats() -> QueryMsg {
    QueryMsg::GetContractStats {}
}

/// 示例：从NFT合约查询参与者的承诺信息
pub fn query_nft_commitment(nft_contract: String, participant: String) -> QueryMsg {
    QueryMsg::GetNftCommitment { nft_contract, participant }
}

/// 示例：从NFT合约查询参与者的揭示信息
pub fn query_nft_reveal(nft_contract: String, participant: String) -> QueryMsg {
    QueryMsg::GetNftReveal { nft_contract, participant }
}

/// 示例：从NFT合约查询所有承诺信息
pub fn query_all_nft_commitments(nft_contract: String) -> QueryMsg {
    QueryMsg::GetAllNftCommitments { nft_contract }
}

/// 示例：从NFT合约查询所有揭示信息
pub fn query_all_nft_reveals(nft_contract: String) -> QueryMsg {
    QueryMsg::GetAllNftReveals { nft_contract }
}

/// 示例：检查NFT合约是否可以添加更多参与者
pub fn query_can_add_nft_participants(nft_contract: String, count: u32) -> QueryMsg {
    QueryMsg::CanAddNftParticipants { nft_contract, count }
}

/// 示例：从NFT合约获取当前参与者列表
pub fn query_nft_participants(nft_contract: String) -> QueryMsg {
    QueryMsg::GetNftParticipants { nft_contract }
}

/// 示例：检查参与者是否在NFT合约中
pub fn query_is_nft_participant(nft_contract: String, participant: String) -> QueryMsg {
    QueryMsg::IsNftParticipant { nft_contract, participant }
}

/// 示例：列出所有会话
pub fn query_list_sessions() -> QueryMsg {
    QueryMsg::ListSessions {
        start_after: None,
        limit: Some(10),
        status: None,
    }
}

/// 示例：列出活跃会话
pub fn query_active_sessions() -> QueryMsg {
    QueryMsg::ListSessions {
        start_after: None,
        limit: Some(10),
        status: Some(LotteryStatus::CommitmentPhase),
    }
}

/// 示例：Neutron 网络配置
pub fn neutron_instantiate_example() -> InstantiateMsg {
    InstantiateMsg {
        admin: "neutron1admin...".to_string(),
        min_participants: 2,
        max_participants: 1000,
        default_time_control: TimeControlMode::TimeInterval {
            commitment_duration: 86400, // 24小时
            reveal_duration: 86400,     // 24小时
        },
        fee_amount: Some(Uint128::new(1000)), // 1000 untrn 手续费（示例）
        reward_nft_contract: Some("neutron1rewardnft...".to_string()),
    }
}

/// 示例：Luckee DAO 网络配置
pub fn luckee_dao_instantiate_example() -> InstantiateMsg {
    InstantiateMsg {
        admin: "luckee1admin...".to_string(),
        min_participants: 2,
        max_participants: 1000,
        default_time_control: TimeControlMode::TimeInterval {
            commitment_duration: 86400, // 24小时
            reveal_duration: 86400,     // 24小时
        },
        fee_amount: None, // 无手续费
        reward_nft_contract: Some("luckee1rewardnft...".to_string()),
    }
}

/// 示例：处理抽奖结果
pub fn handle_lottery_result(result: &LotteryResult) {
    println!("抽奖结果:");
    println!("  会话ID: {}", result.session_id);
    println!("  获胜者: {}", result.winner);
    println!("  随机种子: {}", result.random_seed);
    println!("  随机数: {}", result.random_number);
    println!("  结果哈希: {}", result.result_hash);
    println!("  参与者总数: {}", result.total_participants);
    println!("  执行时间: {}", result.executed_at);
    println!("  算法类型: {}", result.algorithm_type);
}

/// 示例：处理抽奖会话
pub fn handle_lottery_session(session: &LotterySession) {
    println!("抽奖会话:");
    println!("  会话ID: {}", session.session_id);
    println!("  标题: {}", session.title);
    println!("  描述: {}", session.description);
    println!("  创建者: {}", session.creator);
    println!("  参与者数量: {}", session.participants.len());
    println!("  状态: {:?}", session.status);
    println!("  创建时间: {}", session.created_at);
    // 根据时间控制模式显示截止时间
    match &session.time_control {
        TimeControlMode::TimeInterval { .. } => {
            if let Some(deadline) = session.commitment_deadline {
                println!("  承诺截止时间: {}", deadline);
            }
            if let Some(deadline) = session.reveal_deadline {
                println!("  揭示截止时间: {}", deadline);
            }
        }
        TimeControlMode::BlockHeight { .. } => {
            if let Some(height) = session.commitment_deadline_height {
                println!("  承诺截止高度: {}", height);
            }
            if let Some(height) = session.reveal_deadline_height {
                println!("  揭示截止高度: {}", height);
            }
        }
    }
    
    // 等权重版本无需打印权重
    
    if let Some(result) = &session.result {
        println!("  结果: 已生成");
        handle_lottery_result(result);
    } else {
        println!("  结果: 未生成");
    }
}

/// 示例：处理承诺
pub fn handle_commitment(commitment: &Commitment) {
    println!("承诺信息:");
    println!("  会话ID: {}", commitment.session_id);
    println!("  参与者: {}", commitment.participant);
    println!("  承诺哈希: {}", commitment.commitment_hash);
    println!("  盐值: {}", commitment.salt);
    println!("  提交时间: {}", commitment.submitted_at);
}

/// 示例：处理NFT承诺信息
pub fn handle_nft_commitment(commitment: &CommitmentInfo) {
    println!("NFT承诺信息:");
    println!("  参与者: {}", commitment.participant);
    println!("  承诺哈希: {}", commitment.commitment_hash);
    println!("  盐值: {}", commitment.salt);
    println!("  提交时间: {}", commitment.submitted_at);
}

/// 示例：处理NFT揭示信息
pub fn handle_nft_reveal(reveal: &RevealInfo) {
    println!("NFT揭示信息:");
    println!("  参与者: {}", reveal.participant);
    println!("  投票数据: {}", reveal.vote_data.to_base64());
    println!("  盐值: {}", reveal.salt);
    println!("  提交时间: {}", reveal.submitted_at);
}

/// 示例：处理参与者管理
pub fn handle_participant_management_example() {
    println!("=== 参与者管理示例 ===");
    
    let nft_contract = "neutron1nftcontract...".to_string();
    
    // 1. 检查是否可以添加参与者
    println!("1. 检查是否可以添加参与者");
    let can_add_query = query_can_add_nft_participants(nft_contract.clone(), 5);
    println!("  查询: {:?}", can_add_query);
    
    // 2. 获取当前参与者列表
    println!("2. 获取当前参与者列表");
    let participants_query = query_nft_participants(nft_contract.clone());
    println!("  查询: {:?}", participants_query);
    
    // 3. 检查特定参与者是否存在
    println!("3. 检查特定参与者是否存在");
    let is_participant_query = query_is_nft_participant(nft_contract.clone(), "alice".to_string());
    println!("  查询: {:?}", is_participant_query);
    
    println!("=== 参与者管理示例完成 ===");
}

/// 示例：处理投票奖励信息
pub fn handle_reward_example() {
    println!("=== 投票奖励示例 ===");
    
    // 1. 创建奖励信息
    let reward = create_reward_example();
    println!("1. 奖励信息:");
    println!("  名称: {}", reward.name);
    println!("  描述: {}", reward.description);
    if let Some(image) = &reward.image_uri {
        println!("  图片: {}", image);
    }
    if let Some(attributes) = &reward.attributes {
        println!("  属性:");
        for attr in attributes {
            println!("    {}: {} ({})", attr.trait_type, attr.value, 
                attr.display_type.as_deref().unwrap_or("string"));
        }
    }
    
    // 2. 创建带奖励的抽奖会话
    let lottery_msg = create_lottery_example();
    println!("2. 抽奖会话消息: {:?}", lottery_msg);
    
    // 3. 手动铸造奖品NFT（管理员操作）
    let mint_reward_msg = ExecuteMsg::MintRewardNft {
        session_id: "session-123".to_string(),
        winner: "winner_address".to_string(),
    };
    println!("3. 手动铸造奖品NFT: {:?}", mint_reward_msg);
    
    println!("=== 投票奖励示例完成 ===");
}

/// 示例：奖品NFT合约查询
pub fn handle_reward_nft_queries() {
    println!("=== 奖品NFT合约查询示例 ===");
    
    let reward_contract = "neutron1rewardnft...".to_string();
    
    // 1. 获取奖品元数据
    println!("1. 获取奖品元数据");
    let metadata_query = QueryMsg::GetRewardMetadata {
        reward_contract: reward_contract.clone(),
        token_id: "REWARD-session-123-winner".to_string(),
    };
    println!("  查询: {:?}", metadata_query);
    
    // 2. 获取获奖者的所有奖品
    println!("2. 获取获奖者的所有奖品");
    let winner_rewards_query = QueryMsg::GetWinnerRewards {
        reward_contract: reward_contract.clone(),
        winner: "winner_address".to_string(),
    };
    println!("  查询: {:?}", winner_rewards_query);
    
    // 3. 获取会话的所有奖品
    println!("3. 获取会话的所有奖品");
    let session_rewards_query = QueryMsg::GetSessionRewards {
        reward_contract: reward_contract.clone(),
        session_id: "session-123".to_string(),
    };
    println!("  查询: {:?}", session_rewards_query);
    
    // 4. 获取奖品统计信息
    println!("4. 获取奖品统计信息");
    let stats_query = QueryMsg::GetRewardStats {
        reward_contract: reward_contract.clone(),
    };
    println!("  查询: {:?}", stats_query);
    
    println!("=== 奖品NFT合约查询示例完成 ===");
}

/// 示例：完整的抽奖流程
pub fn complete_lottery_flow_example() {
    println!("=== 完整抽奖流程示例 ===");
    
    // 1. 创建抽奖会话
    println!("1. 创建抽奖会话");
    let create_msg = create_lottery_example();
    println!("  消息: {:?}", create_msg);
    
    // 2. 提交承诺
    println!("2. 提交承诺");
    let session_id = "lottery_000001".to_string();
    let commit_msg = submit_commitment_example(session_id.clone());
    println!("  消息: {:?}", commit_msg);
    
    // 3. 揭示投票
    println!("3. 揭示投票");
    let reveal_msg = reveal_vote_example(session_id.clone());
    println!("  消息: {:?}", reveal_msg);
    
    // 4. 执行抽奖
    println!("4. 执行抽奖");
    let execute_msg = execute_lottery_example(session_id.clone());
    println!("  消息: {:?}", execute_msg);
    
    // 5. 查询结果
    println!("5. 查询结果");
    let query_msg = query_lottery_result(session_id.clone());
    println!("  消息: {:?}", query_msg);
    
    // 6. 查询NFT中的投票信息
    println!("6. 查询NFT投票信息");
    let nft_contract = "neutron1nftcontract...".to_string();
    let nft_commitment_query = query_nft_commitment(nft_contract.clone(), "alice".to_string());
    let nft_reveal_query = query_nft_reveal(nft_contract.clone(), "alice".to_string());
    let all_commitments_query = query_all_nft_commitments(nft_contract.clone());
    let all_reveals_query = query_all_nft_reveals(nft_contract);
    
    println!("  NFT承诺查询: {:?}", nft_commitment_query);
    println!("  NFT揭示查询: {:?}", nft_reveal_query);
    println!("  所有承诺查询: {:?}", all_commitments_query);
    println!("  所有揭示查询: {:?}", all_reveals_query);
    
    println!("=== 流程完成 ===");
}

/// 示例：多链部署配置
pub fn multi_chain_deployment_example() {
    println!("=== 多链部署配置示例 ===");
    
    // Neutron 配置
    println!("Neutron 配置:");
    let neutron_config = neutron_instantiate_example();
    println!("  {:?}", neutron_config);
    
    // Luckee DAO 配置
    println!("Luckee DAO 配置:");
    let luckee_config = luckee_dao_instantiate_example();
    println!("  {:?}", luckee_config);
    
    println!("=== 配置完成 ===");
}

fn main() {
    // 运行示例
    complete_lottery_flow_example();
    multi_chain_deployment_example();
    handle_participant_management_example();
    handle_reward_example();
    handle_reward_nft_queries();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_lottery_example() {
        let msg = create_lottery_example();
        match msg {
            ExecuteMsg::CreateLotteryFromNft { title, description, nft_contract, time_control, reward } => {
                assert_eq!(title, "Neutron Lottery Example");
                assert_eq!(description, "An example lottery on Neutron network");
                assert_eq!(nft_contract, "neutron1nftcontract...");
                assert_eq!(time_control, None);
                assert_eq!(reward.name, "Lucky Winner NFT");
            }
            _ => panic!("Expected CreateLotteryFromNft message"),
        }
    }

    #[test]
    fn test_neutron_instantiate_example() {
        let msg = neutron_instantiate_example();
        assert_eq!(msg.admin, "neutron1admin...");
        assert_eq!(msg.min_participants, 2);
        assert_eq!(msg.max_participants, 1000);
        assert_eq!(msg.fee_amount, Some(Uint128::new(1000)));
        assert_eq!(msg.reward_nft_contract, Some("neutron1rewardnft...".to_string()));
    }

    #[test]
    fn test_luckee_dao_instantiate_example() {
        let msg = luckee_dao_instantiate_example();
        assert_eq!(msg.admin, "luckee1admin...");
        assert_eq!(msg.min_participants, 2);
        assert_eq!(msg.max_participants, 1000);
        assert_eq!(msg.fee_amount, None);
        assert_eq!(msg.reward_nft_contract, Some("luckee1rewardnft...".to_string()));
    }
}