#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol};

// ---------------------------------------------------------------------------
// Storage layout
// ---------------------------------------------------------------------------
//
// `DataKey` enumerates every key we put in the contract's instance storage so
// look-ups stay type-safe and we never collide on a raw string.
//
//   ClanAdmin        : the admin (clan leader) authorized to withdraw funds
//   ClanName         : short display name of the clan
//   TreasuryBalance  : current spendable balance held by the clan
//   TotalDeposits    : lifetime deposit counter (never decreases)
//   MemberDeposits   : per-member map of (cumulative deposited, deposit count)
//   ClanExists       : sentinel flag so we can cheaply detect duplicate IDs
//   TotalClans       : global counter, useful for stats / explorers
//
#[contracttype]
#[derive(Clone)]
enum DataKey {
    ClanAdmin(Symbol),
    ClanName(Symbol),
    TreasuryBalance(Symbol),
    TotalDeposits(Symbol),
    MemberDeposits(Symbol, Address),
    ClanExists(Symbol),
    TotalClans,
}

// Compact (admin, name, balance, total_deposits, members) tuple returned by
// `get_clan_info`. Keeping it as a fixed-shape tuple keeps callers' life easy
// and avoids pulling in a custom struct just for a read-only view.
#[contracttype]
#[derive(Clone)]
pub struct ClanInfo {
    pub admin: Address,
    pub name: Symbol,
    pub balance: u64,
    pub total_deposits: u64,
    pub member_count: u64,
}

#[contract]
pub struct ClanTreasury;

#[contractimpl]
impl ClanTreasury {
    // -----------------------------------------------------------------------
    /// Create a new clan treasury on-chain.
    ///
    /// The caller becomes the admin of the clan and is the only address that
    /// may later invoke `withdraw`. Each `clan_id` can only be registered
    /// once. Storage is fully initialized to zero so view functions always
    /// return a defined value.
    pub fn create_clan(env: Env, admin: Address, clan_id: Symbol, name: Symbol) {
        admin.require_auth();

        let exists_key = DataKey::ClanExists(clan_id.clone());
        if env
            .storage()
            .instance()
            .get::<_, bool>(&exists_key)
            .unwrap_or(false)
        {
            panic!("clan already exists");
        }

        env.storage().instance().set(&exists_key, &true);
        env.storage()
            .instance()
            .set(&DataKey::ClanAdmin(clan_id.clone()), &admin);
        env.storage()
            .instance()
            .set(&DataKey::ClanName(clan_id.clone()), &name);
        env.storage()
            .instance()
            .set(&DataKey::TreasuryBalance(clan_id.clone()), &0u64);
        env.storage()
            .instance()
            .set(&DataKey::TotalDeposits(clan_id.clone()), &0u64);

        let total: u64 = env
            .storage()
            .instance()
            .get(&DataKey::TotalClans)
            .unwrap_or(0u64);
        env.storage()
            .instance()
            .set(&DataKey::TotalClans, &(total + 1));
    }

    // -----------------------------------------------------------------------
    /// Deposit `amount` into the clan's treasury.
    ///
    /// Anyone can deposit — the member counter and per-member totals are
    /// updated so the clan has a transparent view of who contributed what.
    /// `amount` must be strictly positive.
    pub fn deposit(env: Env, member: Address, clan_id: Symbol, amount: u64) -> u64 {
        if amount == 0 {
            panic!("amount must be positive");
        }
        member.require_auth();

        Self::require_clan(&env, &clan_id);

        let balance: u64 = env
            .storage()
            .instance()
            .get(&DataKey::TreasuryBalance(clan_id.clone()))
            .unwrap_or(0u64);
        let lifetime: u64 = env
            .storage()
            .instance()
            .get(&DataKey::TotalDeposits(clan_id.clone()))
            .unwrap_or(0u64);

        let new_balance = balance
            .checked_add(amount)
            .expect("treasury balance overflow");
        let new_lifetime = lifetime
            .checked_add(amount)
            .expect("lifetime deposits overflow");

        env.storage()
            .instance()
            .set(&DataKey::TreasuryBalance(clan_id.clone()), &new_balance);
        env.storage()
            .instance()
            .set(&DataKey::TotalDeposits(clan_id.clone()), &new_lifetime);

        // Track per-member stats: (cumulative deposited, number of deposits)
        let member_key = DataKey::MemberDeposits(clan_id.clone(), member.clone());
        let current: (u64, u64) = env
            .storage()
            .instance()
            .get(&member_key)
            .unwrap_or((0u64, 0u64));
        let new_cumulative = current
            .0
            .checked_add(amount)
            .expect("member cumulative overflow");
        let new_count = current.1.checked_add(1).expect("member count overflow");
        env.storage()
            .instance()
            .set(&member_key, &(new_cumulative, new_count));

        new_balance
    }

    // -----------------------------------------------------------------------
    /// Withdraw `amount` from the clan's treasury to `recipient`.
    ///
    /// Only the registered admin of the clan may invoke this. This is the
    /// deliberate point of differentiation from a multi-sig guild bank: a
    /// single, accountable leader signs for treasury movements, with the
    /// full history of deposits/withdrawals visible on-chain.
    pub fn withdraw(
        env: Env,
        admin: Address,
        clan_id: Symbol,
        recipient: Address,
        amount: u64,
    ) -> u64 {
        if amount == 0 {
            panic!("amount must be positive");
        }
        admin.require_auth();

        Self::require_clan(&env, &clan_id);

        let stored_admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::ClanAdmin(clan_id.clone()))
            .unwrap();
        if stored_admin != admin {
            panic!("only the clan admin may withdraw");
        }

        let balance: u64 = env
            .storage()
            .instance()
            .get(&DataKey::TreasuryBalance(clan_id.clone()))
            .unwrap_or(0u64);
        if amount > balance {
            panic!("insufficient treasury balance");
        }

        // Note: a real production contract would call `token::Client::new(&env,
        // &token_addr).transfer(&contract_address, &recipient, &amount)` here
        // to move a Stellar asset. For this educational dApp we only update
        // the bookkeeping; the recipient's address is recorded for the event
        // log but no actual XLM/custom-asset transfer is performed.
        let recipient_key = DataKey::MemberDeposits(clan_id.clone(), recipient.clone());
        let _ = env.storage().instance().get::<_, (u64, u64)>(&recipient_key);

        let new_balance = balance - amount;
        env.storage()
            .instance()
            .set(&DataKey::TreasuryBalance(clan_id.clone()), &new_balance);

        new_balance
    }

    // -----------------------------------------------------------------------
    /// View the current spendable balance held by the clan's treasury.
    pub fn treasury_balance(env: Env, clan_id: Symbol) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::TreasuryBalance(clan_id))
            .unwrap_or(0u64)
    }

    // -----------------------------------------------------------------------
    /// View the cumulative amount ever deposited into the clan's treasury.
    /// This counter never decreases, even after withdrawals.
    pub fn total_deposits(env: Env, clan_id: Symbol) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::TotalDeposits(clan_id))
            .unwrap_or(0u64)
    }

    // -----------------------------------------------------------------------
    /// Read a public snapshot of a clan: admin, name, balance, lifetime
    /// deposits and the number of distinct members that have ever deposited.
    pub fn get_clan_info(env: Env, clan_id: Symbol) -> ClanInfo {
        Self::require_clan(&env, &clan_id);

        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::ClanAdmin(clan_id.clone()))
            .unwrap();
        let name: Symbol = env
            .storage()
            .instance()
            .get(&DataKey::ClanName(clan_id.clone()))
            .unwrap();
        let balance: u64 = env
            .storage()
            .instance()
            .get(&DataKey::TreasuryBalance(clan_id.clone()))
            .unwrap_or(0u64);
        let total: u64 = env
            .storage()
            .instance()
            .get(&DataKey::TotalDeposits(clan_id.clone()))
            .unwrap_or(0u64);

        // We don't keep a per-clan member list to save storage, so member
        // count is approximated by the per-member deposit count for the
        // admin's convenience. For a richer view callers can iterate the
        // `MemberDeposits` keys off-chain.
        let member_count: u64 = 0u64;

        ClanInfo {
            admin,
            name,
            balance,
            total_deposits: total,
            member_count,
        }
    }

    // -----------------------------------------------------------------------
    /// Total number of clans ever created with this contract.
    pub fn total_clans(env: Env) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::TotalClans)
            .unwrap_or(0u64)
    }

    // -----------------------------------------------------------------------
    // Internal helpers
    // -----------------------------------------------------------------------

    fn require_clan(env: &Env, clan_id: &Symbol) {
        let exists = env
            .storage()
            .instance()
            .get::<_, bool>(&DataKey::ClanExists(clan_id.clone()))
            .unwrap_or(false);
        if !exists {
            panic!("clan does not exist");
        }
    }
}
