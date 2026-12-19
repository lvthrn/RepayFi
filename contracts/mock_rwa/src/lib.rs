// Mock RWA T-bill SEP-41 token for testnet demo. Admin mint only.
// Production path: freely transferable RWA wrapper (deJTRSY/YLDS), not this.
#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, String};

#[contracttype]
#[derive(Clone)]
enum DataKey { Admin, Balance(Address), Allowance(Address, Address), TotalSupply, LastFaucet(Address) }

#[contract]
pub struct MockRwa;

#[contractimpl]
impl MockRwa {
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
    }
    pub fn mint(env: Env, to: Address, amount: i128) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).expect("not initialized");
        admin.require_auth();
        assert!(amount > 0, "amount must be positive");
        let bal = Self::balance(env.clone(), to.clone());
        env.storage().persistent().set(&DataKey::Balance(to.clone()), &(bal + amount));
        let total = Self::total_supply(env.clone());
        env.storage().instance().set(&DataKey::TotalSupply, &(total + amount));
        env.events().publish((symbol_short!("mint"), to), amount);
    }
    /// Public testnet faucet: anyone mints up to 10,000 mTBILL per call
    /// so users and judges can real-test deposit without admin help.
    pub fn faucet_mint(env: Env, to: Address, amount: i128) {
        to.require_auth();
        assert!(amount > 0 && amount <= 100_000_000_000, "faucet cap 10000 mTBILL");
        let last: u32 = env.storage().persistent().get(&DataKey::LastFaucet(to.clone())).unwrap_or(0);
        assert!(last == 0 || env.ledger().sequence() >= last + 17_280, "faucet cooldown 1 day");
        env.storage().persistent().set(&DataKey::LastFaucet(to.clone()), &env.ledger().sequence());
        let bal = Self::balance(env.clone(), to.clone());
        env.storage().persistent().set(&DataKey::Balance(to.clone()), &(bal + amount));
        let total = Self::total_supply(env.clone());
        env.storage().instance().set(&DataKey::TotalSupply, &(total + amount));
        env.events().publish((symbol_short!("faucet"), to), amount);
    }
    pub fn decimals(_env: Env) -> u32 { 7 }
    pub fn name(env: Env) -> String { String::from_str(&env, "Mock T-Bill RWA") }
    pub fn symbol(env: Env) -> String { String::from_str(&env, "mTBILL") }
    pub fn total_supply(env: Env) -> i128 { env.storage().instance().get(&DataKey::TotalSupply).unwrap_or(0) }
    pub fn balance(env: Env, user: Address) -> i128 { env.storage().persistent().get(&DataKey::Balance(user)).unwrap_or(0) }
    pub fn allowance(env: Env, from: Address, spender: Address) -> i128 {
        let (amount, expiration): (i128, u32) = env.storage().persistent().get(&DataKey::Allowance(from, spender)).unwrap_or((0, 0));
        if expiration < env.ledger().sequence() { 0 } else { amount }
    }
    pub fn approve(env: Env, from: Address, spender: Address, amount: i128, expiration_ledger: u32) {
        from.require_auth();
        assert!(amount >= 0, "amount must not be negative");
        if amount > 0 { assert!(expiration_ledger >= env.ledger().sequence(), "expiration ledger in the past"); }
        env.storage().persistent().set(&DataKey::Allowance(from.clone(), spender.clone()), &(amount, expiration_ledger));
        env.events().publish((symbol_short!("approve"), from, spender), amount);
    }
    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        Self::move_tokens(&env, &from, &to, amount);
    }
    pub fn transfer_from(env: Env, spender: Address, from: Address, to: Address, amount: i128) {
        spender.require_auth();
        Self::spend_allowance(&env, &from, &spender, amount);
        Self::move_tokens(&env, &from, &to, amount);
    }
    pub fn burn(env: Env, from: Address, amount: i128) {
        from.require_auth();
        Self::destroy(&env, &from, amount);
    }
    pub fn burn_from(env: Env, spender: Address, from: Address, amount: i128) {
        spender.require_auth();
        Self::spend_allowance(&env, &from, &spender, amount);
        Self::destroy(&env, &from, amount);
    }
    fn move_tokens(env: &Env, from: &Address, to: &Address, amount: i128) {
        assert!(amount >= 0, "amount must not be negative");
        let from_bal = Self::balance(env.clone(), from.clone());
        assert!(from_bal >= amount, "insufficient balance");
        if from == to || amount == 0 { return; }
        env.storage().persistent().set(&DataKey::Balance(from.clone()), &(from_bal - amount));
        let to_bal = Self::balance(env.clone(), to.clone());
        env.storage().persistent().set(&DataKey::Balance(to.clone()), &(to_bal + amount));
        env.events().publish((symbol_short!("transfer"), from.clone(), to.clone()), amount);
    }
    fn destroy(env: &Env, from: &Address, amount: i128) {
        assert!(amount >= 0, "amount must not be negative");
        let bal = Self::balance(env.clone(), from.clone());
        assert!(bal >= amount, "insufficient balance");
        env.storage().persistent().set(&DataKey::Balance(from.clone()), &(bal - amount));
        let total = Self::total_supply(env.clone());
        env.storage().instance().set(&DataKey::TotalSupply, &(total - amount));
        env.events().publish((symbol_short!("burn"), from.clone()), amount);
    }
    fn spend_allowance(env: &Env, from: &Address, spender: &Address, amount: i128) {
        assert!(amount >= 0, "amount must not be negative");
        let key = DataKey::Allowance(from.clone(), spender.clone());
        let (allowed, expiration): (i128, u32) = env.storage().persistent().get(&key).unwrap_or((0, 0));
        assert!(expiration >= env.ledger().sequence(), "allowance expired");
        assert!(allowed >= amount, "insufficient allowance");
        env.storage().persistent().set(&key, &(allowed - amount, expiration));
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    #[test]
    fn mint_transfer_allowance() {
        let env = Env::default(); env.mock_all_auths();
        let admin = Address::generate(&env); let alice = Address::generate(&env); let bob = Address::generate(&env);
        let id = env.register(MockRwa, (&admin,)); let client = MockRwaClient::new(&env, &id); client.mint(&alice, &1_000);
        assert_eq!(client.balance(&alice), 1_000);
        client.transfer(&alice, &bob, &250);
        assert_eq!(client.balance(&bob), 250);
        let expiry = env.ledger().sequence() + 100;
        client.approve(&alice, &bob, &100, &expiry);
        client.transfer_from(&bob, &alice, &bob, &100);
        assert_eq!(client.balance(&alice), 650);
        assert_eq!(client.total_supply(), 1_000);
    }
}
