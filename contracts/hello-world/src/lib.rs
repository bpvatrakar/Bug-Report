#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Env, Map, String};

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    // Report bug
    pub fn report_bug(env: Env, bug_id: String, description: String) {
        let key = symbol_short!("bugs");
        let mut bugs_map: Map<String, String> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        bugs_map.set(bug_id.clone(), description);
        env.storage().instance().set(&key, &bugs_map);
    }

    // Get bug report
    pub fn get_bug(env: Env, bug_id: String) -> String {
        let key = symbol_short!("bugs");
        let bugs_map: Map<String, String> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Map::new(&env));
        
        bugs_map.get(bug_id).unwrap_or(String::from_str(&env, ""))
    }
}
