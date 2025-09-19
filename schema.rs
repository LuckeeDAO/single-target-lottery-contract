use std::env::current_dir;
use std::fs::create_dir_all;

use cosmwasm_schema::{export_schema, remove_schemas, schema_for};

use small_scale_single_target_contract::{
    ContractStats, Config, LotterySession, LotteryResult, Commitment, LotteryStatus,
    InstantiateMsg, ExecuteMsg, QueryMsg,
};

fn main() {
    let mut out_dir = current_dir().unwrap();
    out_dir.push("schema");
    create_dir_all(&out_dir).unwrap();
    remove_schemas(&out_dir).unwrap();

    export_schema(&schema_for!(InstantiateMsg), &out_dir);
    export_schema(&schema_for!(ExecuteMsg), &out_dir);
    export_schema(&schema_for!(QueryMsg), &out_dir);
    export_schema(&schema_for!(Config), &out_dir);
    export_schema(&schema_for!(LotterySession), &out_dir);
    export_schema(&schema_for!(LotteryResult), &out_dir);
    export_schema(&schema_for!(Commitment), &out_dir);
    export_schema(&schema_for!(LotteryStatus), &out_dir);
    export_schema(&schema_for!(ContractStats), &out_dir);
}
