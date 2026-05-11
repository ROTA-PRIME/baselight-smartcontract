use soroban_sdk::{contracttype, Address, Bytes, Symbol};

#[contracttype]
#[derive(Clone, Debug)]
pub struct Project {
    pub project_id: Symbol,
    pub maintainer: Address,
    pub name: Symbol,
    pub repo_url: Bytes,
    pub verified: bool,
    pub created_ledger: u32,
}

#[contracttype]
pub enum DataKey {
    Project(Symbol),
    ProjectList,
    Admin,
}
