//! 单目标抽奖决策智能合约集成测试

use cosmwasm_std::testing::{mock_dependencies, mock_env, mock_info, MockStorage, MockApi, MockQuerier};
use cosmwasm_std::{
    coins, from_json, to_json_binary, Addr, Uint128, Timestamp, OwnedDeps, Empty, Binary,
    SystemResult, ContractResult, WasmQuery, SystemError
};
use small_scale_single_target_contract::{
    ContractStats, Config, LotterySession, LotteryResult, Commitment, LotteryStatus, RevealStatus,
    InstantiateMsg, ExecuteMsg, QueryMsg, TimeControlMode,
};
use reward_types::{VotingReward, RewardAttribute};

// 类型别名
type MockDeps = OwnedDeps<MockStorage, MockApi, MockQuerier, Empty>;

// 测试常量
const ADMIN: &str = "admin";
const ALICE: &str = "alice";
const BOB: &str = "bob";
const CHARLIE: &str = "charlie";

// 创建测试奖励信息
fn create_test_reward() -> VotingReward {
    VotingReward {
        name: "Test Winner NFT".to_string(),
        description: "A test NFT for the lottery winner".to_string(),
        image_uri: Some("https://example.com/test-nft.png".to_string()),
        external_link: Some("https://example.com/test-info".to_string()),
        attributes: Some(vec![
            RewardAttribute {
                trait_type: "Rarity".to_string(),
                value: "Common".to_string(),
                display_type: Some("string".to_string()),
            },
        ]),
        background_color: Some("#000000".to_string()),
        animation_url: None,
        youtube_url: None,
    }
}

// 测试辅助函数
fn setup_contract() -> (MockDeps, cosmwasm_std::Env) {
    let mut deps = mock_dependencies();
    let env = mock_env();
    
    // 默认注册 NFT 合约查询模拟：返回 3 个参与者
    set_mock_nft(&mut deps, vec![ALICE.to_string(), BOB.to_string(), CHARLIE.to_string()], 3600, 3600);

    let msg = InstantiateMsg {
        admin: ADMIN.to_string(),
        min_participants: 2,
        max_participants: 100,
        default_time_control: TimeControlMode::TimeInterval {
            commitment_duration: 86400,
            reveal_duration: 86400,
        },
        fee_amount: None,
        reward_nft_contract: Some("reward_nft_contract".to_string()),
    };
    
    let info = mock_info(ADMIN, &coins(1000, "uluckee"));
    let res = small_scale_single_target_contract::instantiate(deps.as_mut(), env.clone(), info, msg).unwrap();
    assert_eq!(res.attributes.len(), 4);
    
    (deps, env)
}

// 测试内部辅助：注册 NFT 智能查询响应
fn set_mock_nft(deps: &mut MockDeps, participants: Vec<String>, _commitment_duration: u64, _reveal_duration: u64) {
    #[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
    struct TestNftSessionMeta {
        participants: Vec<String>,
        max_participants: u32,
        session_active: bool,
    }

    deps.querier.update_wasm(move |request: &WasmQuery| {
        match request {
            WasmQuery::Smart { contract_addr, .. } => {
                if contract_addr == &"nft_contract_addr" {
                    let bin: Binary = to_json_binary(&TestNftSessionMeta {
                        participants: participants.clone(),
                        max_participants: 100,
                        session_active: true,
                    }).unwrap();
                    SystemResult::Ok(ContractResult::Ok(bin))
                } else {
                    SystemResult::Err(SystemError::NoSuchContract { addr: contract_addr.clone() })
                }
            }
            _ => SystemResult::Err(SystemError::NoSuchContract { addr: "unknown".to_string() }),
        }
    });
}

fn create_test_lottery(
    deps: &mut MockDeps,
    env: &cosmwasm_std::Env,
    creator: &str,
) -> String {
    let msg = ExecuteMsg::CreateLotteryFromNft {
        title: "Test Lottery".to_string(),
        description: "A test lottery".to_string(),
        nft_contract: "nft_contract_addr".to_string(),
        time_control: None,
        reward: create_test_reward(),
    };
    
    let info = mock_info(creator, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), info, msg).unwrap();
    
    // 提取会话ID
    let session_id_attr = res.attributes.iter()
        .find(|attr| attr.key == "session_id")
        .unwrap();
    session_id_attr.value.clone()
}

#[test]
fn test_instantiate() {
    let (deps, env) = setup_contract();
    
    // 查询配置
    let query_msg = QueryMsg::GetConfig {};
    let res = small_scale_single_target_contract::query(deps.as_ref(), env, query_msg).unwrap();
    let config: Config = from_json(res).unwrap();
    
    assert_eq!(config.admin, Addr::unchecked(ADMIN));
    assert_eq!(config.min_participants, 2);
    assert_eq!(config.max_participants, 100);
    // 验证时间控制模式
    match &config.default_time_control {
        TimeControlMode::TimeInterval { commitment_duration, reveal_duration } => {
            assert_eq!(*commitment_duration, 86400);
            assert_eq!(*reveal_duration, 86400);
        }
        _ => panic!("Expected TimeInterval mode"),
    }
    assert_eq!(config.paused, false);
}

#[test]
fn test_create_lottery() {
    let (mut deps, env) = setup_contract();
    
    let session_id = create_test_lottery(&mut deps, &env, ADMIN);
    
    // 查询会话
    let query_msg = QueryMsg::GetLotterySession {
        session_id: session_id.clone(),
    };
    let res = small_scale_single_target_contract::query(deps.as_ref(), env, query_msg).unwrap();
    let session: LotterySession = from_json(res).unwrap();
    
    assert_eq!(session.session_id, session_id);
    assert_eq!(session.title, "Test Lottery");
    assert_eq!(session.description, "A test lottery");
    assert_eq!(session.participants, vec![ALICE, BOB, CHARLIE]);
    // 等权重版本不再保存权重
    assert_eq!(session.creator, ADMIN);
    assert!(matches!(session.status, LotteryStatus::CommitmentPhase));
}

#[test]
fn test_create_lottery_insufficient_participants() {
    let (mut deps, env) = setup_contract();
    
    // 覆盖：只返回 1 个参与者
    set_mock_nft(&mut deps, vec![ALICE.to_string()], 3600, 3600);

    let msg = ExecuteMsg::CreateLotteryFromNft {
        title: "Test Lottery".to_string(),
        description: "A test lottery".to_string(),
        nft_contract: "nft_contract_addr".to_string(),
        time_control: None,
        reward: create_test_reward(),
    };
    
    let info = mock_info(ADMIN, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env, info, msg);
    
    assert!(res.is_err());
    assert!(res.unwrap_err().to_string().contains("Minimum 2 participants required"));
}

#[test]
fn test_create_lottery_too_many_participants() {
    let (mut deps, env) = setup_contract();
    
    let participants: Vec<String> = (0..101).map(|i| format!("participant_{}", i)).collect();
    // 覆盖：返回 101 个参与者
    set_mock_nft(&mut deps, participants, 3600, 3600);
    
    let msg = ExecuteMsg::CreateLotteryFromNft {
        title: "Test Lottery".to_string(),
        description: "A test lottery".to_string(),
        nft_contract: "nft_contract_addr".to_string(),
        time_control: None,
        reward: create_test_reward(),
    };
    
    let info = mock_info(ADMIN, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env, info, msg);
    
    assert!(res.is_err());
    assert!(res.unwrap_err().to_string().contains("Maximum 100 participants allowed"));
}

// 等权重版本：移除权重校验相关测试

#[test]
fn test_submit_commitment() {
    let (mut deps, env) = setup_contract();
    let session_id = create_test_lottery(&mut deps, &env, ADMIN);
    
    let msg = ExecuteMsg::SubmitCommitment {
        session_id: session_id.clone(),
        commitment_hash: "alice_commitment_hash".to_string(),
        salt: "alice_salt".to_string(),
    };
    
    let info = mock_info(ALICE, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), info, msg).unwrap();
    
    // 检查属性
    assert_eq!(res.attributes[0].key, "method");
    assert_eq!(res.attributes[0].value, "submit_commitment");
    assert_eq!(res.attributes[1].key, "session_id");
    assert_eq!(res.attributes[1].value, session_id);
    assert_eq!(res.attributes[2].key, "participant");
    assert_eq!(res.attributes[2].value, ALICE);
    
    // 查询承诺
    let query_msg = QueryMsg::GetCommitment {
        session_id: session_id.clone(),
        participant: ALICE.to_string(),
    };
    let res = small_scale_single_target_contract::query(deps.as_ref(), env, query_msg).unwrap();
    let commitment: Commitment = from_json(res).unwrap();
    
    assert_eq!(commitment.session_id, session_id);
    assert_eq!(commitment.participant, ALICE);
    assert_eq!(commitment.commitment_hash, "alice_commitment_hash");
    assert_eq!(commitment.salt, "alice_salt");
}

#[test]
fn test_submit_commitment_unauthorized() {
    let (mut deps, env) = setup_contract();
    let session_id = create_test_lottery(&mut deps, &env, ADMIN);
    
    let msg = ExecuteMsg::SubmitCommitment {
        session_id: session_id.clone(),
        commitment_hash: "unauthorized_commitment".to_string(),
        salt: "unauthorized_salt".to_string(),
    };
    
    let info = mock_info("unauthorized", &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env, info, msg);
    
    assert!(res.is_err());
    assert!(res.unwrap_err().to_string().contains("Not authorized to participate"));
}

#[test]
fn test_submit_commitment_duplicate() {
    let (mut deps, env) = setup_contract();
    let session_id = create_test_lottery(&mut deps, &env, ADMIN);
    
    // 第一次提交
    let msg1 = ExecuteMsg::SubmitCommitment {
        session_id: session_id.clone(),
        commitment_hash: "alice_commitment_hash".to_string(),
        salt: "alice_salt".to_string(),
    };
    
    let info1 = mock_info(ALICE, &coins(100, "uluckee"));
    let res1 = small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), info1, msg1).unwrap();
    assert!(res1.attributes.len() > 0);
    
    // 第二次提交（应该失败）
    let msg2 = ExecuteMsg::SubmitCommitment {
        session_id: session_id.clone(),
        commitment_hash: "alice_commitment_hash_2".to_string(),
        salt: "alice_salt_2".to_string(),
    };
    
    let info2 = mock_info(ALICE, &coins(100, "uluckee"));
    let res2 = small_scale_single_target_contract::execute(deps.as_mut(), env, info2, msg2);
    
    assert!(res2.is_err());
    assert!(res2.unwrap_err().to_string().contains("Commitment already submitted"));
}

#[test]
fn test_reveal_vote() {
    let (mut deps, env) = setup_contract();
    let session_id = create_test_lottery(&mut deps, &env, ADMIN);
    
    // 所有参与者都提交承诺，这样会话会进入揭示阶段
    let participants = vec![ALICE, BOB, CHARLIE];
    for participant in participants.iter() {
        let vote_data = Binary::from_base64("dm90ZV9kYXRh").unwrap();
        let salt = format!("{}_salt", participant);
        let commitment_hash = generate_commitment_hash(&vote_data, &salt);
        
        let commit_msg = ExecuteMsg::SubmitCommitment {
            session_id: session_id.clone(),
            commitment_hash,
            salt: salt.clone(),
        };
        
        let commit_info = mock_info(participant, &coins(100, "uluckee"));
        small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), commit_info, commit_msg).unwrap();
    }
    
    // 现在揭示投票（使用正确的投票数据和盐值）
    let alice_vote_data = Binary::from_base64("dm90ZV9kYXRh").unwrap();
    let alice_salt = "alice_salt";
    
    let reveal_msg = ExecuteMsg::RevealVote {
        session_id: session_id.clone(),
        vote_data: alice_vote_data,
        salt: alice_salt.to_string(),
    };
    
    let reveal_info = mock_info(ALICE, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env, reveal_info, reveal_msg).unwrap();
    
    assert_eq!(res.attributes[0].key, "method");
    assert_eq!(res.attributes[0].value, "reveal_vote");
    assert_eq!(res.attributes[1].key, "session_id");
    assert_eq!(res.attributes[1].value, session_id);
    assert_eq!(res.attributes[2].key, "participant");
    assert_eq!(res.attributes[2].value, ALICE);
}

#[test]
fn test_execute_lottery() {
    let (mut deps, mut env) = setup_contract();
    let session_id = create_test_lottery(&mut deps, &env, ADMIN);
    
    // 所有参与者都提交承诺，这样会话会进入揭示阶段
    let participants = vec![ALICE, BOB, CHARLIE];
    for participant in participants.iter() {
        let vote_data = Binary::from_base64("dm90ZV9kYXRh").unwrap();
        let salt = format!("{}_salt", participant);
        let commitment_hash = generate_commitment_hash(&vote_data, &salt);
        
        let commit_msg = ExecuteMsg::SubmitCommitment {
            session_id: session_id.clone(),
            commitment_hash,
            salt: salt.clone(),
        };
        
        let commit_info = mock_info(participant, &coins(100, "uluckee"));
        small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), commit_info, commit_msg).unwrap();
    }
    
    // 所有参与者都揭示投票
    for participant in participants.iter() {
        let vote_data = Binary::from_base64("dm90ZV9kYXRh").unwrap();
        let salt = format!("{}_salt", participant);
        
        let reveal_msg = ExecuteMsg::RevealVote {
            session_id: session_id.clone(),
            vote_data,
            salt,
        };
        
        let reveal_info = mock_info(participant, &coins(100, "uluckee"));
        small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), reveal_info, reveal_msg).unwrap();
    }
    
    // 模拟时间推进到揭示期结束（承诺期24小时 + 揭示期24小时 + 额外时间）
    env.block.time = Timestamp::from_seconds(env.block.time.seconds() + 172800 + 3600);
    
    let msg = ExecuteMsg::ExecuteLottery {
        session_id: session_id.clone(),
        random_seed: Some(12345),
    };
    
    let info = mock_info(ADMIN, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), info, msg).unwrap();
    
    // 检查属性
    assert_eq!(res.attributes[0].key, "method");
    assert_eq!(res.attributes[0].value, "execute_lottery");
    assert_eq!(res.attributes[1].key, "session_id");
    assert_eq!(res.attributes[1].value, session_id);
    assert!(res.attributes.iter().any(|attr| attr.key == "winner"));
    assert!(res.attributes.iter().any(|attr| attr.key == "random_seed"));
    assert!(res.attributes.iter().any(|attr| attr.key == "result_hash"));
    
    // 查询结果
    let query_msg = QueryMsg::GetLotteryResult {
        session_id: session_id.clone(),
    };
    let res = small_scale_single_target_contract::query(deps.as_ref(), env, query_msg).unwrap();
    let result: LotteryResult = from_json(res).unwrap();
    
    assert_eq!(result.session_id, session_id);
    assert_eq!(result.random_seed, 12345);
    assert_eq!(result.total_participants, 3);
    assert!([ALICE, BOB, CHARLIE].contains(&result.winner.as_str()));
}

#[test]
fn test_cancel_lottery() {
    let (mut deps, env) = setup_contract();
    let session_id = create_test_lottery(&mut deps, &env, ADMIN);
    
    let msg = ExecuteMsg::CancelLottery {
        session_id: session_id.clone(),
    };
    
    let info = mock_info(ADMIN, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), info, msg).unwrap();
    
    assert_eq!(res.attributes[0].key, "method");
    assert_eq!(res.attributes[0].value, "cancel_lottery");
    assert_eq!(res.attributes[1].key, "session_id");
    assert_eq!(res.attributes[1].value, session_id);
    assert_eq!(res.attributes[2].key, "cancelled_by");
    assert_eq!(res.attributes[2].value, ADMIN);
    
    // 查询会话状态
    let query_msg = QueryMsg::GetLotterySession {
        session_id: session_id.clone(),
    };
    let res = small_scale_single_target_contract::query(deps.as_ref(), env, query_msg).unwrap();
    let session: LotterySession = from_json(res).unwrap();
    
    assert!(matches!(session.status, LotteryStatus::Cancelled));
}

#[test]
fn test_cancel_lottery_unauthorized() {
    let (mut deps, env) = setup_contract();
    let session_id = create_test_lottery(&mut deps, &env, ADMIN);
    
    let msg = ExecuteMsg::CancelLottery {
        session_id: session_id.clone(),
    };
    
    let info = mock_info(ALICE, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env, info, msg);
    
    assert!(res.is_err());
    assert!(res.unwrap_err().to_string().contains("Only creator can cancel the lottery"));
}

#[test]
fn test_query_contract_stats() {
    let (deps, env) = setup_contract();
    
    let query_msg = QueryMsg::GetContractStats {};
    let res = small_scale_single_target_contract::query(deps.as_ref(), env, query_msg).unwrap();
    let stats: ContractStats = from_json(res).unwrap();
    
    assert_eq!(stats.total_sessions, 0);
    assert_eq!(stats.active_sessions, 0);
    assert_eq!(stats.completed_sessions, 0);
    assert_eq!(stats.cancelled_sessions, 0);
    assert_eq!(stats.total_participants, 0);
    assert_eq!(stats.total_commitments, 0);
}

#[test]
fn test_query_list_sessions() {
    let (mut deps, env) = setup_contract();
    
    // 创建几个会话
    let _session_id1 = create_test_lottery(&mut deps, &env, ADMIN);
    let _session_id2 = create_test_lottery(&mut deps, &env, ADMIN);
    
    let query_msg = QueryMsg::ListSessions {
        start_after: None,
        limit: Some(10),
        status: None,
    };
    
    let res = small_scale_single_target_contract::query(deps.as_ref(), env, query_msg).unwrap();
    let sessions: Vec<LotterySession> = from_json(res).unwrap();
    
    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions[0].title, "Test Lottery");
    assert_eq!(sessions[1].title, "Test Lottery");
    // 验证会话ID不同
    assert_ne!(sessions[0].session_id, sessions[1].session_id);
}

#[test]
fn test_query_participants() {
    let (mut deps, env) = setup_contract();
    let session_id = create_test_lottery(&mut deps, &env, ADMIN);
    
    let query_msg = QueryMsg::GetParticipants {
        session_id: session_id.clone(),
    };
    
    let res = small_scale_single_target_contract::query(deps.as_ref(), env, query_msg).unwrap();
    let participants: Vec<String> = from_json(res).unwrap();
    
    assert_eq!(participants, vec![ALICE, BOB, CHARLIE]);
}

#[test]
fn test_update_config() {
    let (mut deps, env) = setup_contract();
    
    let msg = ExecuteMsg::UpdateConfig {
        min_participants: Some(5),
        max_participants: Some(200),
        default_time_control: Some(TimeControlMode::TimeInterval {
            commitment_duration: 172800,
            reveal_duration: 172800,
        }),
        fee_amount: Some(Uint128::new(1000)),
    };
    
    let info = mock_info(ADMIN, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), info, msg).unwrap();
    
    assert_eq!(res.attributes[0].key, "method");
    assert_eq!(res.attributes[0].value, "update_config");
    assert_eq!(res.attributes[1].key, "updated_by");
    assert_eq!(res.attributes[1].value, ADMIN);
    
    // 查询更新后的配置
    let query_msg = QueryMsg::GetConfig {};
    let res = small_scale_single_target_contract::query(deps.as_ref(), env, query_msg).unwrap();
    let config: Config = from_json(res).unwrap();
    
    assert_eq!(config.min_participants, 5);
    assert_eq!(config.max_participants, 200);
    // 验证时间控制模式
    match &config.default_time_control {
        TimeControlMode::TimeInterval { commitment_duration, reveal_duration } => {
            assert_eq!(*commitment_duration, 172800);
            assert_eq!(*reveal_duration, 172800);
        }
        _ => panic!("Expected TimeInterval mode"),
    }
    assert_eq!(config.fee_amount, Some(Uint128::new(1000)));
}

#[test]
fn test_update_config_unauthorized() {
    let (mut deps, env) = setup_contract();
    
    let msg = ExecuteMsg::UpdateConfig {
        min_participants: Some(5),
        max_participants: None,
        default_time_control: None,
        fee_amount: None,
    };
    
    let info = mock_info(ALICE, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env, info, msg);
    
    assert!(res.is_err());
    assert!(res.unwrap_err().to_string().contains("Only admin can update config"));
}

#[test]
fn test_pause_resume_contract() {
    let (mut deps, env) = setup_contract();
    
    // 暂停合约
    let pause_msg = ExecuteMsg::PauseContract {};
    let pause_info = mock_info(ADMIN, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), pause_info, pause_msg).unwrap();
    
    assert_eq!(res.attributes[0].key, "method");
    assert_eq!(res.attributes[0].value, "pause_contract");
    
    // 尝试在暂停状态下执行操作（应该失败）
    let create_msg = ExecuteMsg::CreateLotteryFromNft {
        title: "Test Lottery".to_string(),
        description: "A test lottery".to_string(),
        nft_contract: "nft_contract_addr".to_string(),
        time_control: None,
        reward: create_test_reward(),
    };
    
    let create_info = mock_info(ADMIN, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), create_info, create_msg);
    
    assert!(res.is_err());
    assert!(res.unwrap_err().to_string().contains("Contract is paused"));
    
    // 恢复合约
    let resume_msg = ExecuteMsg::ResumeContract {};
    let resume_info = mock_info(ADMIN, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), resume_info, resume_msg).unwrap();
    
    assert_eq!(res.attributes[0].key, "method");
    assert_eq!(res.attributes[0].value, "resume_contract");
    
    // 验证合约已恢复
    let query_msg = QueryMsg::GetConfig {};
    let config_res = small_scale_single_target_contract::query(deps.as_ref(), env.clone(), query_msg).unwrap();
    let config: Config = from_json(config_res).unwrap();
    assert_eq!(config.paused, false);
    
    // 现在应该可以正常执行操作
    let create_msg = ExecuteMsg::CreateLotteryFromNft {
        title: "Test Lottery After Resume".to_string(),
        description: "A test lottery after resume".to_string(),
        nft_contract: "nft_contract_addr".to_string(),
        time_control: None,
        reward: create_test_reward(),
    };
    
    let create_info = mock_info(ADMIN, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env, create_info, create_msg);
    
    assert!(res.is_ok());
}

#[test]
fn test_pause_resume_unauthorized() {
    let (mut deps, env) = setup_contract();
    
    // 非管理员尝试暂停合约
    let pause_msg = ExecuteMsg::PauseContract {};
    let pause_info = mock_info(ALICE, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), pause_info, pause_msg);
    
    assert!(res.is_err());
    assert!(res.unwrap_err().to_string().contains("Only admin can pause contract"));
    
    // 非管理员尝试恢复合约
    let resume_msg = ExecuteMsg::ResumeContract {};
    let resume_info = mock_info(ALICE, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env, resume_info, resume_msg);
    
    assert!(res.is_err());
    assert!(res.unwrap_err().to_string().contains("Only admin can resume contract"));
}

// ==================== 安全测试用例 ====================

#[test]
fn test_commitment_verification_security() {
    let (mut deps, env) = setup_contract();
    let session_id = create_test_lottery(&mut deps, &env, ADMIN);
    
    // 1. 所有参与者提交承诺，进入揭示阶段
    let participants = vec![ALICE, BOB, CHARLIE];
    for participant in participants.iter() {
        let vote_data = Binary::from_base64("dm90ZV9kYXRh").unwrap();
        let salt = format!("{}_salt", participant);
        let commitment_hash = generate_commitment_hash(&vote_data, &salt);
        
        let commit_msg = ExecuteMsg::SubmitCommitment {
            session_id: session_id.clone(),
            commitment_hash,
            salt: salt.clone(),
        };
        
        let commit_info = mock_info(participant, &coins(100, "uluckee"));
        small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), commit_info, commit_msg).unwrap();
    }
    
    // 2. Alice 尝试用错误的投票数据揭示（应该失败）
    let wrong_vote_data = Binary::from_base64("d3Jvbmdfdm90ZV9kYXRh").unwrap(); // 不同的投票数据
    let correct_salt = "alice_salt";
    
    let reveal_msg = ExecuteMsg::RevealVote {
        session_id: session_id.clone(),
        vote_data: wrong_vote_data,
        salt: correct_salt.to_string(),
    };
    
    let reveal_info = mock_info(ALICE, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), reveal_info, reveal_msg);
    
    assert!(res.is_err());
    assert!(res.unwrap_err().to_string().contains("Invalid commitment verification"));
}

#[test]
fn test_commitment_verification_wrong_salt() {
    let (mut deps, env) = setup_contract();
    let session_id = create_test_lottery(&mut deps, &env, ADMIN);
    
    // 1. 所有参与者提交承诺，进入揭示阶段
    let participants = vec![ALICE, BOB, CHARLIE];
    for participant in participants.iter() {
        let vote_data = Binary::from_base64("dm90ZV9kYXRh").unwrap();
        let salt = format!("{}_salt", participant);
        let commitment_hash = generate_commitment_hash(&vote_data, &salt);
        
        let commit_msg = ExecuteMsg::SubmitCommitment {
            session_id: session_id.clone(),
            commitment_hash,
            salt: salt.clone(),
        };
        
        let commit_info = mock_info(participant, &coins(100, "uluckee"));
        small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), commit_info, commit_msg).unwrap();
    }
    
    // 2. Alice 尝试用错误的盐值揭示（应该失败）
    let vote_data = Binary::from_base64("dm90ZV9kYXRh").unwrap();
    let wrong_salt = "wrong_salt";
    
    let reveal_msg = ExecuteMsg::RevealVote {
        session_id: session_id.clone(),
        vote_data,
        salt: wrong_salt.to_string(),
    };
    
    let reveal_info = mock_info(ALICE, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), reveal_info, reveal_msg);
    
    assert!(res.is_err());
    assert!(res.unwrap_err().to_string().contains("Invalid commitment verification"));
}

#[test]
fn test_reveal_verification_complete() {
    let (mut deps, env) = setup_contract();
    let session_id = create_test_lottery(&mut deps, &env, ADMIN);
    
    // 所有参与者提交承诺
    let participants = vec![ALICE, BOB, CHARLIE];
    for participant in participants.iter() {
        let vote_data = Binary::from_base64("dm90ZV9kYXRh").unwrap();
        let salt = format!("{}_salt", participant);
        let commitment_hash = generate_commitment_hash(&vote_data, &salt);
        
        let commit_msg = ExecuteMsg::SubmitCommitment {
            session_id: session_id.clone(),
            commitment_hash,
            salt: salt.clone(),
        };
        
        let commit_info = mock_info(participant, &coins(100, "uluckee"));
        small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), commit_info, commit_msg).unwrap();
    }
    
    // 查询揭示状态（应该显示0个已揭示）
    let query_msg = QueryMsg::GetRevealStatus {
        session_id: session_id.clone(),
    };
    let res = small_scale_single_target_contract::query(deps.as_ref(), env.clone(), query_msg).unwrap();
    let reveal_status: RevealStatus = from_json(res).unwrap();
    
    assert_eq!(reveal_status.revealed_count, 0);
    assert_eq!(reveal_status.total_participants, 3);
    assert!(!reveal_status.all_revealed);
    assert_eq!(reveal_status.unrevealed_participants.len(), 3);
    
    // Alice 揭示投票
    let alice_vote_data = Binary::from_base64("dm90ZV9kYXRh").unwrap();
    let alice_salt = "alice_salt";
    
    let reveal_msg = ExecuteMsg::RevealVote {
        session_id: session_id.clone(),
        vote_data: alice_vote_data,
        salt: alice_salt.to_string(),
    };
    
    let reveal_info = mock_info(ALICE, &coins(100, "uluckee"));
    small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), reveal_info, reveal_msg).unwrap();
    
    // 查询揭示状态（应该显示1个已揭示）
    let query_msg = QueryMsg::GetRevealStatus {
        session_id: session_id.clone(),
    };
    let res = small_scale_single_target_contract::query(deps.as_ref(), env.clone(), query_msg).unwrap();
    let reveal_status: RevealStatus = from_json(res).unwrap();
    
    assert_eq!(reveal_status.revealed_count, 1);
    assert_eq!(reveal_status.revealed_participants, vec![ALICE]);
    assert_eq!(reveal_status.unrevealed_participants.len(), 2);
    assert!(!reveal_status.all_revealed);
}

#[test]
fn test_double_reveal_prevention() {
    let (mut deps, env) = setup_contract();
    let session_id = create_test_lottery(&mut deps, &env, ADMIN);
    
    // 所有参与者提交承诺，进入揭示阶段
    let participants = vec![ALICE, BOB, CHARLIE];
    for participant in participants.iter() {
        let vote_data = Binary::from_base64("dm90ZV9kYXRh").unwrap();
        let salt = format!("{}_salt", participant);
        let commitment_hash = generate_commitment_hash(&vote_data, &salt);
        
        let commit_msg = ExecuteMsg::SubmitCommitment {
            session_id: session_id.clone(),
            commitment_hash,
            salt: salt.clone(),
        };
        
        let commit_info = mock_info(participant, &coins(100, "uluckee"));
        small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), commit_info, commit_msg).unwrap();
    }
    
    // Alice 第一次揭示（应该成功）
    let alice_vote_data = Binary::from_base64("dm90ZV9kYXRh").unwrap();
    let alice_salt = "alice_salt";
    
    let reveal_msg = ExecuteMsg::RevealVote {
        session_id: session_id.clone(),
        vote_data: alice_vote_data.clone(),
        salt: alice_salt.to_string(),
    };
    
    let reveal_info = mock_info(ALICE, &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env.clone(), reveal_info, reveal_msg).unwrap();
    assert!(res.attributes.len() > 0);
    
    // Alice 尝试第二次揭示（应该失败）
    let reveal_msg2 = ExecuteMsg::RevealVote {
        session_id: session_id.clone(),
        vote_data: alice_vote_data,
        salt: alice_salt.to_string(),
    };
    
    let reveal_info2 = mock_info(ALICE, &coins(100, "uluckee"));
    let res2 = small_scale_single_target_contract::execute(deps.as_mut(), env, reveal_info2, reveal_msg2);
    
    assert!(res2.is_err());
    assert!(res2.unwrap_err().to_string().contains("Vote already revealed"));
}

#[test]
fn test_unauthorized_commitment_submission() {
    let (mut deps, env) = setup_contract();
    let session_id = create_test_lottery(&mut deps, &env, ADMIN);
    
    // 非参与者尝试提交承诺（应该失败）
    let vote_data = Binary::from_base64("dm90ZV9kYXRh").unwrap();
    let salt = "unauthorized_salt";
    let commitment_hash = generate_commitment_hash(&vote_data, salt);
    
    let msg = ExecuteMsg::SubmitCommitment {
        session_id: session_id.clone(),
        commitment_hash,
        salt: salt.to_string(),
    };
    
    let info = mock_info("unauthorized_user", &coins(100, "uluckee"));
    let res = small_scale_single_target_contract::execute(deps.as_mut(), env, info, msg);
    
    assert!(res.is_err());
    assert!(res.unwrap_err().to_string().contains("Not authorized to participate"));
}

// 辅助函数：生成承诺哈希
fn generate_commitment_hash(vote_data: &[u8], salt: &str) -> String {
    use sha2::{Sha256, Digest};
    let mut hasher = Sha256::new();
    hasher.update(vote_data);
    hasher.update(salt.as_bytes());
    format!("{:x}", hasher.finalize())
}