#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Bytes, Env, Symbol};

fn setup() -> (Env, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let maintainer = Address::generate(&env);
    (env, admin, maintainer)
}

#[test]
fn test_init_and_register() {
    let (env, admin, maintainer) = setup();
    let contract_id = env.register_contract(None, ProjectRegistryContract);
    let client = ProjectRegistryContractClient::new(&env, &contract_id);

    client.init(&admin);

    let name = Symbol::new(&env, "myproject");
    let repo = Bytes::from_slice(&env, b"https://github.com/org/repo");

    let project_id = client.register_project(&maintainer, &name, &repo);
    let project = client.get_project(&project_id);

    assert_eq!(project.name, name);
    assert_eq!(project.maintainer, maintainer);
    assert!(!project.verified);
}

#[test]
fn test_verify_project() {
    let (env, admin, maintainer) = setup();
    let contract_id = env.register_contract(None, ProjectRegistryContract);
    let client = ProjectRegistryContractClient::new(&env, &contract_id);

    client.init(&admin);

    let name = Symbol::new(&env, "myproject");
    let repo = Bytes::from_slice(&env, b"https://github.com/org/repo");
    let project_id = client.register_project(&maintainer, &name, &repo);

    client.verify_project(&admin, &project_id);

    let project = client.get_project(&project_id);
    assert!(project.verified);
}

#[test]
fn test_list_projects() {
    let (env, admin, maintainer) = setup();
    let contract_id = env.register_contract(None, ProjectRegistryContract);
    let client = ProjectRegistryContractClient::new(&env, &contract_id);

    client.init(&admin);

    let repo = Bytes::from_slice(&env, b"https://github.com/org/repo");
    client.register_project(&maintainer, &Symbol::new(&env, "proj1"), &repo);
    client.register_project(&maintainer, &Symbol::new(&env, "proj2"), &repo);

    let projects = client.list_projects();
    assert_eq!(projects.len(), 2);
}

#[test]
#[should_panic(expected = "caller is not the admin")]
fn test_verify_non_admin_fails() {
    let (env, admin, maintainer) = setup();
    let contract_id = env.register_contract(None, ProjectRegistryContract);
    let client = ProjectRegistryContractClient::new(&env, &contract_id);

    client.init(&admin);

    let repo = Bytes::from_slice(&env, b"https://github.com/org/repo");
    let project_id =
        client.register_project(&maintainer, &Symbol::new(&env, "proj1"), &repo);

    // maintainer is not the admin — should panic
    client.verify_project(&maintainer, &project_id);
}
