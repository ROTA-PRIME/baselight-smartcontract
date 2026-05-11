use soroban_sdk::{contracttype, Address, Symbol};

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub enum PoolStatus {
    Open,
    GoalMet,
    Expired,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct Pool {
    pub project_id: Symbol,
    pub maintainer: Address,
    pub goal_xlm: i128,
    pub raised_xlm: i128,
    pub deadline_ledger: u32,
    pub status: PoolStatus,
}

#[contracttype]
pub enum DataKey {
    Pool(Symbol),
    FunderDeposit(Symbol, Address),
}
