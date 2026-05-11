#![no_std]

mod types;
mod test;

use soroban_sdk::{contract, contractimpl, token, Address, Env, Symbol};
use types::{DataKey, Pool, PoolStatus};

fn xlm_to_stroops(xlm: i128) -> i128 {
    xlm * 10_000_000
}

#[contract]
pub struct FundingPoolContract;

#[contractimpl]
impl FundingPoolContract {
    /// Creates a new escrow pool for a registered project.
    ///
    /// # Arguments
    /// * `project_id`       - Unique identifier for the project (must match registry)
    /// * `maintainer`       - Address authorised to withdraw funds on goal completion
    /// * `goal_xlm`         - Funding target expressed in whole XLM
    /// * `deadline_ledger`  - Ledger sequence number after which the pool expires
    pub fn create_pool(
        env: Env,
        project_id: Symbol,
        maintainer: Address,
        goal_xlm: i128,
        deadline_ledger: u32,
    ) {
        maintainer.require_auth();

        assert!(goal_xlm > 0, "goal must be positive");
        assert!(
            deadline_ledger > env.ledger().sequence(),
            "deadline must be in the future"
        );

        let key = DataKey::Pool(project_id.clone());
        assert!(
            !env.storage().persistent().has(&key),
            "pool already exists for this project"
        );

        let pool = Pool {
            project_id,
            maintainer,
            goal_xlm,
            raised_xlm: 0,
            deadline_ledger,
            status: PoolStatus::Open,
        };

        env.storage().persistent().set(&key, &pool);
    }

    /// Deposits XLM into a project's escrow pool.
    ///
    /// # Arguments
    /// * `funder`     - Address making the deposit (must authorise the call)
    /// * `project_id` - Target project pool
    /// * `amount_xlm` - Amount to deposit in whole XLM
    pub fn fund(env: Env, funder: Address, project_id: Symbol, amount_xlm: i128) {
        funder.require_auth();

        assert!(amount_xlm > 0, "amount must be positive");

        let key = DataKey::Pool(project_id.clone());
        let mut pool: Pool = env
            .storage()
            .persistent()
            .get(&key)
            .expect("pool not found");

        assert!(pool.status == PoolStatus::Open, "pool is not open");
        assert!(
            env.ledger().sequence() <= pool.deadline_ledger,
            "pool deadline has passed"
        );

        let stroops = xlm_to_stroops(amount_xlm);
        let xlm_token = token::Client::new(&env, &env.current_contract_address());
        xlm_token.transfer(&funder, &env.current_contract_address(), &stroops);

        pool.raised_xlm += amount_xlm;
        if pool.raised_xlm >= pool.goal_xlm {
            pool.status = PoolStatus::GoalMet;
        }

        env.storage().persistent().set(&key, &pool);

        let deposit_key = DataKey::FunderDeposit(project_id, funder);
        let existing: i128 = env
            .storage()
            .persistent()
            .get(&deposit_key)
            .unwrap_or(0);
        env.storage()
            .persistent()
            .set(&deposit_key, &(existing + amount_xlm));
    }

    /// Withdraws all escrowed funds to the maintainer once the goal is met.
    ///
    /// # Arguments
    /// * `maintainer` - Must match the address stored in the pool
    /// * `project_id` - Target project pool
    pub fn withdraw(env: Env, maintainer: Address, project_id: Symbol) {
        maintainer.require_auth();

        let key = DataKey::Pool(project_id.clone());
        let mut pool: Pool = env
            .storage()
            .persistent()
            .get(&key)
            .expect("pool not found");

        assert!(
            pool.maintainer == maintainer,
            "caller is not the pool maintainer"
        );
        assert!(
            pool.status == PoolStatus::GoalMet,
            "goal has not been met"
        );

        let stroops = xlm_to_stroops(pool.raised_xlm);
        let xlm_token = token::Client::new(&env, &env.current_contract_address());
        xlm_token.transfer(&env.current_contract_address(), &maintainer, &stroops);

        pool.raised_xlm = 0;
        env.storage().persistent().set(&key, &pool);
    }

    /// Returns a funder's deposit if the pool expired without reaching its goal.
    ///
    /// # Arguments
    /// * `funder`     - Address claiming the refund (must authorise the call)
    /// * `project_id` - Target project pool
    pub fn refund(env: Env, funder: Address, project_id: Symbol) {
        funder.require_auth();

        let key = DataKey::Pool(project_id.clone());
        let mut pool: Pool = env
            .storage()
            .persistent()
            .get(&key)
            .expect("pool not found");

        // Mark expired if deadline has passed and goal was not met
        if env.ledger().sequence() > pool.deadline_ledger
            && pool.status == PoolStatus::Open
        {
            pool.status = PoolStatus::Expired;
            env.storage().persistent().set(&key, &pool);
        }

        assert!(pool.status == PoolStatus::Expired, "pool has not expired");

        let deposit_key = DataKey::FunderDeposit(project_id, funder.clone());
        let deposit: i128 = env
            .storage()
            .persistent()
            .get(&deposit_key)
            .expect("no deposit found for funder");

        assert!(deposit > 0, "nothing to refund");

        let stroops = xlm_to_stroops(deposit);
        let xlm_token = token::Client::new(&env, &env.current_contract_address());
        xlm_token.transfer(&env.current_contract_address(), &funder, &stroops);

        env.storage().persistent().set(&deposit_key, &0i128);
    }

    /// Returns the current state of a funding pool.
    pub fn get_pool(env: Env, project_id: Symbol) -> Pool {
        let key = DataKey::Pool(project_id);
        env.storage()
            .persistent()
            .get(&key)
            .expect("pool not found")
    }
}
