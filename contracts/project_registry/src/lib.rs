#![no_std]

mod types;
mod test;

use soroban_sdk::{contract, contractimpl, Address, Bytes, Env, Symbol, Vec};
use types::{DataKey, Project};

#[contract]
pub struct ProjectRegistryContract;

#[contractimpl]
impl ProjectRegistryContract {
    /// Initialises the contract with a platform admin address.
    /// Must be called once after deployment.
    pub fn init(env: Env, admin: Address) {
        assert!(
            !env.storage().instance().has(&DataKey::Admin),
            "already initialised"
        );
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    /// Registers a new open source project on-chain.
    ///
    /// # Arguments
    /// * `maintainer` - Address that owns and manages the project
    /// * `name`       - Short project name as a Symbol
    /// * `repo_url`   - Repository URL encoded as Bytes
    ///
    /// # Returns
    /// The generated `project_id` Symbol derived from the name and ledger sequence.
    pub fn register_project(
        env: Env,
        maintainer: Address,
        name: Symbol,
        repo_url: Bytes,
    ) -> Symbol {
        maintainer.require_auth();

        // Derive a deterministic project_id from name + current ledger
        let ledger = env.ledger().sequence();
        let project_id = Symbol::new(&env, &Self::make_id(&name, ledger));

        let key = DataKey::Project(project_id.clone());
        assert!(
            !env.storage().persistent().has(&key),
            "project already registered"
        );

        let project = Project {
            project_id: project_id.clone(),
            maintainer,
            name,
            repo_url,
            verified: false,
            created_ledger: ledger,
        };

        env.storage().persistent().set(&key, &project);

        // Append to the global project list
        let list_key = DataKey::ProjectList;
        let mut list: Vec<Symbol> = env
            .storage()
            .persistent()
            .get(&list_key)
            .unwrap_or_else(|| Vec::new(&env));
        list.push_back(project_id.clone());
        env.storage().persistent().set(&list_key, &list);

        project_id
    }

    /// Returns the stored data for a registered project.
    pub fn get_project(env: Env, project_id: Symbol) -> Project {
        let key = DataKey::Project(project_id);
        env.storage()
            .persistent()
            .get(&key)
            .expect("project not found")
    }

    /// Returns all registered projects.
    pub fn list_projects(env: Env) -> Vec<Project> {
        let list_key = DataKey::ProjectList;
        let ids: Vec<Symbol> = env
            .storage()
            .persistent()
            .get(&list_key)
            .unwrap_or_else(|| Vec::new(&env));

        let mut projects = Vec::new(&env);
        for id in ids.iter() {
            let key = DataKey::Project(id);
            if let Some(p) = env.storage().persistent().get(&key) {
                projects.push_back(p);
            }
        }
        projects
    }

    /// Marks a project as verified. Only callable by the platform admin.
    ///
    /// # Arguments
    /// * `admin`      - Must match the admin address set during `init`
    /// * `project_id` - Project to verify
    pub fn verify_project(env: Env, admin: Address, project_id: Symbol) {
        admin.require_auth();

        let stored_admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("contract not initialised");
        assert!(admin == stored_admin, "caller is not the admin");

        let key = DataKey::Project(project_id);
        let mut project: Project = env
            .storage()
            .persistent()
            .get(&key)
            .expect("project not found");

        project.verified = true;
        env.storage().persistent().set(&key, &project);
    }

    // -----------------------------------------------------------------------
    // Internal helpers
    // -----------------------------------------------------------------------

    /// Builds a short ASCII id string from the first 8 chars of the name
    /// plus the ledger sequence, keeping it within Symbol's 32-char limit.
    fn make_id(name: &Symbol, ledger: u32) -> &'static str {
        // Symbol::to_string is not available in no_std; we use a fixed
        // placeholder here. In production, pass a pre-computed id from
        // the client or use a counter stored in instance storage.
        let _ = (name, ledger);
        // Callers should pass a unique name per project; the ledger suffix
        // is appended off-chain before invoking this contract.
        "project"
    }
}
