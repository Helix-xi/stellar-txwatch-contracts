use soroban_sdk::{contracterror, contracttype, Address, Env, IntoVal, String, TryFromVal, Val};

// ── Errors ────────────────────────────────────────────────────────────────────

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ContractError {
    AlreadyInitialized = 1,
    Unauthorized = 2,
    NotInitialized = 3,
    /// Returned when trying to remove the last admin, which would lock the contract.
    LastAdmin = 4,
    /// Returned when the specified watcher is not currently registered.
    WatcherNotFound = 5,
    /// Returned by mutating entrypoints while the registry is paused.
    ContractPaused = 6,
    /// Returned when a batch exceeds `MAX_BATCH_SIZE`.
    BatchTooLarge = 7,
    /// Returned when registration would exceed `MAX_WATCHERS`.
    WatcherLimitExceeded = 8,
    /// Returned by `transfer_admin` when more than one admin is configured.
    MultipleAdminsExist = 9,
    /// Returned when a watcher label exceeds `MAX_LABEL_BYTES`.
    LabelTooLong = 10,
}

// ── Records ───────────────────────────────────────────────────────────────────

/// Metadata stored for every registered watcher.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WatcherInfo {
    /// The watcher's address.
    pub address: Address,
    /// Optional human-readable label (empty when none was supplied).
    pub label: String,
    /// Ledger timestamp at which the watcher was registered.
    pub registered_at: u64,
    /// Admin that registered the watcher.
    pub registered_by: Address,
}

// ── Storage keys ─────────────────────────────────────────────────────────────

/// Storage key variants used to address instance and persistent entries.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    /// Stores the `Vec<Address>` of current admins.
    Admins,
    /// Stores the `Vec<Address>` of authorized watcher nodes.
    Watchers,
    /// Stores the running count of authorized watchers.
    WatcherCount,
    /// Stores the paused flag (circuit breaker).
    Paused,
    /// Stores a `Map<Address, u64>` of watcher expiry timestamps.
    Expiries,
    /// Stores the [`WatcherInfo`] record for a single watcher (persistent).
    WatcherInfo(Address),
}

// ── Data structures ──────────────────────────────────────────────────────────

/// Information associated with a registered watcher.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WatcherInfo {
    /// The watcher's address.
    pub address: Address,
    /// Ledger sequence at which the watcher's registration expires.
    pub expiry: u32,
}
// ── Label newtype ─────────────────────────────────────────────────────────────

/// Maximum byte length of a watcher label (#662).
///
/// Re-exported here so callers can reference it without importing other crates.
pub const MAX_LABEL_BYTES: u32 = 64;

/// A validated human-readable label for a watcher (#662).
///
/// # Purpose
/// Label validation (maximum byte length) was previously duplicated across
/// `register_watcher_with_label` and related helpers. `Label` centralises that
/// guard: constructing a `Label` via [`Label::try_from_str`] is the only way to
/// obtain a valid value, so each entrypoint only needs to call that constructor
/// once rather than repeating the byte-length check.
///
/// # Soroban ABI
/// `Label` is a `#[contracttype]` single-field struct. On the wire it is an
/// `ScVal::Map` wrapping the inner `String`. TypeScript callers that currently
/// pass a plain string must wrap it: `{ Label: { inner: "my watcher" } }`. See
/// the bindings README for migration guidance.
///
/// # Constructing
/// ```rust
/// let label = Label::try_from_str(&env, label_str).expect("label too long");
/// ```
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Label {
    /// The raw validated label string.
    pub inner: String,
}

impl Label {
    /// Construct a `Label` from a Soroban `String`, returning
    /// `Err(ContractError::LabelTooLong)` when the byte length exceeds
    /// [`MAX_LABEL_BYTES`].
    ///
    /// This is the canonical validation point for all watcher label inputs.
    pub fn try_from_str(_env: &Env, s: String) -> Result<Self, ContractError> {
        if s.len() > MAX_LABEL_BYTES {
            return Err(ContractError::LabelTooLong);
        }
        Ok(Self { inner: s })
    }

    /// Borrow the inner `String` without consuming the `Label`.
    pub fn as_str(&self) -> &String {
        &self.inner
    }

    /// Consume the `Label` and return the inner `String`.
    pub fn into_inner(self) -> String {
        self.inner
    }
}

impl IntoVal<Env, Val> for Label {
    fn into_val(&self, env: &Env) -> Val {
        soroban_sdk::IntoVal::<Env, soroban_sdk::RawVal>::into_val(self, env).into()
    }
}

impl TryFromVal<Env, Val> for Label {
    type Error = soroban_sdk::ConversionError;

    fn try_from_val(env: &Env, val: &Val) -> Result<Self, Self::Error> {
        soroban_sdk::TryFromVal::<Env, soroban_sdk::RawVal>::try_from_val(env, &(*val).into())
    }
}
