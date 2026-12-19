//! Storage helpers for the watcher registry.
//!
//! All reads and writes to instance and persistent storage go through these
//! functions so that key layout and TTL policy live in one place (#555).

use soroban_sdk::{Address, Env, Map, Vec};

use crate::{DataKey, WatcherInfo};

/// Default TTL (in ledgers) used when extending instance storage.
/// ~30 days at 5s/ledger.
///
/// Deliberately longer than the `alert-registry` default (`120_960`, ~7 days):
/// the watcher set changes infrequently, while alert data is written often.
/// See `docs/ttl.md`.
pub const DEFAULT_TTL: u32 = 518_400;

/// Extend the instance storage TTL so a dormant registry is not archived.
pub fn extend_instance_ttl(env: &Env) {
    env.storage().instance().extend_ttl(DEFAULT_TTL, DEFAULT_TTL);
}

/// Load the admin set, or an empty vec when uninitialized.
pub fn load_admins(env: &Env) -> Vec<Address> {
    env.storage()
        .instance()
        .get(&DataKey::Admins)
        .unwrap_or_else(|| Vec::new(env))
}

/// Load the authorized watcher list, or an empty vec.
pub fn load_watchers(env: &Env) -> Vec<Address> {
    env.storage()
        .instance()
        .get(&DataKey::Watchers)
        .unwrap_or_else(|| Vec::new(env))
}

/// Load the current watcher count.
pub fn load_watcher_count(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&DataKey::WatcherCount)
        .unwrap_or(0u32)
}

/// Increment the watcher count by one.
pub fn increment_watcher_count(env: &Env) {
    let count = load_watcher_count(env);
    env.storage()
        .instance()
        .set(&DataKey::WatcherCount, &(count + 1));
}

/// Decrement the watcher count by one, saturating at zero.
pub fn decrement_watcher_count(env: &Env) {
    let count = load_watcher_count(env);
    env.storage()
        .instance()
        .set(&DataKey::WatcherCount, &count.saturating_sub(1));
}

/// Reset the watcher count to zero (used by `clear_all_watchers`).
pub fn reset_watcher_count(env: &Env) {
    env.storage().instance().set(&DataKey::WatcherCount, &0u32);
}

/// Load the watcher expiry map (`watcher -> expires_at`).
pub fn load_expiries(env: &Env) -> Map<Address, u64> {
    env.storage()
        .instance()
        .get(&DataKey::Expiries)
        .unwrap_or_else(|| Map::new(env))
}

/// Set (`Some`) or clear (`None`) a watcher's expiry timestamp.
pub fn set_expiry(env: &Env, watcher: &Address, expires_at: Option<u64>) {
    let mut m = load_expiries(env);
    match expires_at {
        Some(exp) => m.set(watcher.clone(), exp),
        None => {
            m.remove(watcher.clone());
        }
    }
    env.storage().instance().set(&DataKey::Expiries, &m);
}

/// Read a single watcher's expiry timestamp, if one is set.
pub fn get_expiry(env: &Env, watcher: &Address) -> Option<u64> {
    load_expiries(env).get(watcher.clone())
}

/// Drop every expiry entry (used by `clear_all_watchers`).
pub fn clear_expiries(env: &Env) {
    let empty: Map<Address, u64> = Map::new(env);
    env.storage().instance().set(&DataKey::Expiries, &empty);
}

/// Persist a [`WatcherInfo`] record and extend its TTL.
pub fn save_info(env: &Env, info: &WatcherInfo) {
    let key = DataKey::WatcherInfo(info.address.clone());
    env.storage().persistent().set(&key, info);
    env.storage()
        .persistent()
        .extend_ttl(&key, DEFAULT_TTL, DEFAULT_TTL);
}

/// Load the [`WatcherInfo`] record for `watcher`, if present.
pub fn load_info(env: &Env, watcher: &Address) -> Option<WatcherInfo> {
    env.storage()
        .persistent()
        .get(&DataKey::WatcherInfo(watcher.clone()))
}

/// Remove the [`WatcherInfo`] record for `watcher`, if present.
pub fn remove_info(env: &Env, watcher: &Address) {
    env.storage()
        .persistent()
        .remove(&DataKey::WatcherInfo(watcher.clone()));
}
