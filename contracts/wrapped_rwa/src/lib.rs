// reUSD: pure RWA T-bill wrapper stablecoin. Deposit RWA 1:1, mint reUSD
// pegged $1. Yield from backing RWA distributed as rebasing balance growth:
// internal shares fixed, index rises when keeper distributes real RWA yield,
// holder balances grow while price stays $1. No CDP, no collateral ratio, no
// liquidation, no synthetic backing. Redeem burns reUSD, returns RWA 1:1
// minus 0.1% fee to reserve. Testnet backing mock mTBILL; mainnet candidate
// live Stellar T-bill RWA (USDY). Yield keeper/admin driven testnet, disclosed.
#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, token, Address, Env, String};
const SCALE: i128 = 10_000_000;
const REDEEM_FEE_BPS: i128 = 10;
#[contracttype]
#[derive(Clone)]
enum DataKey { Admin, Collateral, Index, TotalShares, ReserveFees, Paused, Shares(Address), Allowance(Address, Address) }
#[contract]
pub struct WrappedRwa;
#[contractimpl]
impl WrappedRwa {
    pub fn __constructor(env: Env, admin: Address, collateral: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Collateral, &collateral);
        env.storage().instance().set(&DataKey::Index, &SCALE);
        env.storage().instance().set(&DataKey::TotalShares, &0i128);
        env.storage().instance().set(&DataKey::ReserveFees, &0i128);
    }
    pub fn admin(env: Env) -> Address { env.storage().instance().get(&DataKey::Admin).expect("not initialized") }
    pub fn collateral(env: Env) -> Address { env.storage().instance().get(&DataKey::Collateral).expect("not initialized") }
    pub fn index(env: Env) -> i128 { env.storage().instance().get(&DataKey::Index).unwrap_or(SCALE) }
    pub fn reserve_fees(env: Env) -> i128 { env.storage().instance().get(&DataKey::ReserveFees).unwrap_or(0) }
    pub fn redeem_fee_bps(_env: Env) -> i128 { REDEEM_FEE_BPS }
    pub fn paused(env: Env) -> bool { env.storage().instance().get(&DataKey::Paused).unwrap_or(false) }
    pub fn set_paused(env: Env, paused: bool) { Self::admin(env.clone()).require_auth(); env.storage().instance().set(&DataKey::Paused, &paused); }
    pub fn rotate_admin(env: Env, new_admin: Address) { Self::admin(env.clone()).require_auth(); env.storage().instance().set(&DataKey::Admin, &new_admin); }
    pub fn extend_ttl(env: Env) { env.storage().instance().extend_ttl(100_000, 200_000); }
    fn shares_of(env: &Env, user: &Address) -> i128 { env.storage().persistent().get(&DataKey::Shares(user.clone())).unwrap_or(0) }
    fn set_shares(env: &Env, user: &Address, shares: i128) {
        env.storage().persistent().set(&DataKey::Shares(user.clone()), &shares);
        env.storage().persistent().extend_ttl(&DataKey::Shares(user.clone()), 100_000, 200_000);
    }
    fn to_balance(env: &Env, shares: i128) -> i128 { shares * Self::index(env.clone()) / SCALE }
    fn to_shares(env: &Env, amount: i128) -> i128 { let i = Self::index(env.clone()); (amount * SCALE + i - 1) / i }
    // Mint MUST floor: ceil shares at index >= 2 lets 1 stroop mint 1 share
    // worth >= 2 balance, printing money as cumulative yield lifts index.
    fn to_shares_floor(env: &Env, amount: i128) -> i128 { amount * SCALE / Self::index(env.clone()) }
    fn total_shares(env: &Env) -> i128 { env.storage().instance().get(&DataKey::TotalShares).unwrap_or(0) }
    pub fn mint(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        assert!(!Self::paused(env.clone()), "mint paused");
        assert!(amount > 0, "amount must be positive");
        let shares = Self::to_shares_floor(&env, amount);
        assert!(shares > 0, "amount too small");
        let collateral = Self::collateral(env.clone());
        token::Client::new(&env, &collateral).transfer(&user, &env.current_contract_address(), &amount);
        Self::set_shares(&env, &user, Self::shares_of(&env, &user) + shares);
        env.storage().instance().set(&DataKey::TotalShares, &(Self::total_shares(&env) + shares));
        env.events().publish((symbol_short!("mint"), user), amount);
        amount
    }
    pub fn redeem(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        assert!(amount > 0, "amount must be positive");
        let shares = Self::to_shares(&env, amount);
        assert!(shares > 0, "amount too small");
        let bal_shares = Self::shares_of(&env, &user);
        assert!(bal_shares >= shares, "insufficient reUSD balance");
        Self::set_shares(&env, &user, bal_shares - shares);
        env.storage().instance().set(&DataKey::TotalShares, &(Self::total_shares(&env) - shares));
        let fee = amount * REDEEM_FEE_BPS / 10_000;
        let payout = amount - fee;
        env.storage().instance().set(&DataKey::ReserveFees, &(Self::reserve_fees(env.clone()) + fee));
        let collateral = Self::collateral(env.clone());
        token::Client::new(&env, &collateral).transfer(&env.current_contract_address(), &user, &payout);
        env.events().publish((symbol_short!("redeem"), user), payout);
        payout
    }
    pub fn distribute_yield(env: Env, amount: i128) -> i128 {
        let admin = Self::admin(env.clone());
        admin.require_auth();
        assert!(amount > 0, "amount must be positive");
        let total = Self::total_shares(&env);
        assert!(total > 0, "no holders to distribute to");
        let collateral = Self::collateral(env.clone());
        token::Client::new(&env, &collateral).transfer(&admin, &env.current_contract_address(), &amount);
        let old_index = Self::index(env.clone());
        let new_index = old_index + amount * SCALE / total;
        assert!(new_index > old_index, "yield too small to move index");
        env.storage().instance().set(&DataKey::Index, &new_index);
        env.events().publish((symbol_short!("yield"),), amount);
        new_index
    }
    pub fn withdraw_reserve(env: Env, amount: i128) -> i128 {
        let admin = Self::admin(env.clone());
        admin.require_auth();
        assert!(amount > 0 && amount <= Self::reserve_fees(env.clone()), "exceeds reserve fees");
        env.storage().instance().set(&DataKey::ReserveFees, &(Self::reserve_fees(env.clone()) - amount));
        let collateral = Self::collateral(env.clone());
        token::Client::new(&env, &collateral).transfer(&env.current_contract_address(), &admin, &amount);
        amount
    }
    pub fn decimals(_env: Env) -> u32 { 7 }
    pub fn name(env: Env) -> String { String::from_str(&env, "Repay Rebasing USD") }
    pub fn symbol(env: Env) -> String { String::from_str(&env, "reUSD") }
    pub fn total_supply(env: Env) -> i128 { Self::to_balance(&env, Self::total_shares(&env)) }
    pub fn balance(env: Env, user: Address) -> i128 { Self::to_balance(&env, Self::shares_of(&env, &user)) }
    pub fn allowance(env: Env, from: Address, spender: Address) -> i128 {
        let (a, e): (i128, u32) = env.storage().persistent().get(&DataKey::Allowance(from, spender)).unwrap_or((0, 0));
        if e < env.ledger().sequence() { 0 } else { a }
    }
    pub fn approve(env: Env, from: Address, spender: Address, amount: i128, expiration_ledger: u32) {
        from.require_auth(); assert!(amount >= 0, "amount must not be negative");
        if amount > 0 { assert!(expiration_ledger >= env.ledger().sequence(), "expiration ledger in the past"); }
        env.storage().persistent().set(&DataKey::Allowance(from.clone(), spender.clone()), &(amount, expiration_ledger));
        env.events().publish((symbol_short!("approve"), from, spender), amount);
    }
    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) { from.require_auth(); Self::move_tokens(&env, &from, &to, amount); }
    pub fn transfer_from(env: Env, spender: Address, from: Address, to: Address, amount: i128) {
        spender.require_auth(); Self::spend_allowance(&env, &from, &spender, amount); Self::move_tokens(&env, &from, &to, amount);
    }
    pub fn burn(env: Env, from: Address, amount: i128) { from.require_auth(); Self::destroy(&env, &from, amount); }
    pub fn burn_from(env: Env, spender: Address, from: Address, amount: i128) {
        spender.require_auth(); Self::spend_allowance(&env, &from, &spender, amount); Self::destroy(&env, &from, amount);
    }
    fn move_tokens(env: &Env, from: &Address, to: &Address, amount: i128) {
        assert!(amount >= 0, "amount must not be negative");
        if from == to || amount == 0 { return }
        let shares = Self::to_shares(env, amount);
        let fb = Self::shares_of(env, from);
        assert!(fb >= shares && shares > 0, "insufficient reUSD balance");
        Self::set_shares(env, from, fb - shares);
        Self::set_shares(env, to, Self::shares_of(env, to) + shares);
        env.events().publish((symbol_short!("transfer"), from.clone(), to.clone()), amount);
    }
    fn destroy(env: &Env, from: &Address, amount: i128) {
        assert!(amount >= 0, "amount must not be negative");
        if amount == 0 { return }
        let shares = Self::to_shares(env, amount);
        let bal = Self::shares_of(env, from);
        assert!(bal >= shares && shares > 0, "insufficient reUSD balance");
        Self::set_shares(env, from, bal - shares);
        env.storage().instance().set(&DataKey::TotalShares, &(Self::total_shares(env) - shares));
        env.events().publish((symbol_short!("burn"), from.clone()), amount);
    }
    fn spend_allowance(env: &Env, from: &Address, spender: &Address, amount: i128) {
        assert!(amount >= 0, "amount must not be negative");
        let key = DataKey::Allowance(from.clone(), spender.clone());
        let (allowed, exp): (i128, u32) = env.storage().persistent().get(&key).unwrap_or((0, 0));
        assert!(exp >= env.ledger().sequence(), "allowance expired");
        assert!(allowed >= amount, "insufficient allowance");
        env.storage().persistent().set(&key, &(allowed - amount, exp));
    }
}
#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    fn setup() -> (Env, Address, Address, Address, Address) {
        let env = Env::default(); env.mock_all_auths();
        let alice = Address::generate(&env); let bob = Address::generate(&env); let admin = Address::generate(&env);
        let rwa_id = env.register(mock_rwa::MockRwa, (&admin,));
        let id = env.register(WrappedRwa, (&admin, &rwa_id));
        (env, alice, bob, admin, id)
    }
    #[test]
    fn mint_one_to_one_redeem_fee() {
        let (env, alice, _bob, admin, id) = setup();
        let w = WrappedRwaClient::new(&env, &id);
        let r = mock_rwa::MockRwaClient::new(&env, &w.collateral());
        r.mint(&alice, &1_000);
        assert_eq!(w.mint(&alice, &1_000), 1_000);
        assert_eq!(w.balance(&alice), 1_000);
        assert_eq!(w.redeem(&alice, &1_000), 999);
        assert_eq!(r.balance(&alice), 999);
        assert_eq!(w.reserve_fees(), 1);
        assert_eq!(w.withdraw_reserve(&1), 1);
        assert_eq!(r.balance(&admin), 1);
    }
    #[test]
    fn rebasing_yield_grows_balance() {
        let (env, alice, bob, admin, id) = setup();
        let w = WrappedRwaClient::new(&env, &id);
        let r = mock_rwa::MockRwaClient::new(&env, &w.collateral());
        r.mint(&alice, &1_000); r.mint(&bob, &1_000); r.mint(&admin, &100);
        w.mint(&alice, &1_000); w.mint(&bob, &1_000);
        w.distribute_yield(&40);
        assert_eq!(w.balance(&alice), 1_020);
        assert_eq!(w.balance(&bob), 1_020);
        assert_eq!(w.total_supply(), 2_040);
        assert_eq!(w.redeem(&alice, &1_020), 1_019);
        assert_eq!(r.balance(&alice), 1_019);
    }
    #[test]
    fn transfer_after_rebase_keeps_value() {
        let (env, alice, bob, admin, id) = setup();
        let w = WrappedRwaClient::new(&env, &id);
        let r = mock_rwa::MockRwaClient::new(&env, &w.collateral());
        r.mint(&alice, &1_000); r.mint(&admin, &100);
        w.mint(&alice, &1_000);
        w.distribute_yield(&100);
        assert_eq!(w.balance(&alice), 1_100);
        w.transfer(&alice, &bob, &550);
        assert_eq!(w.balance(&alice), 550);
        assert_eq!(w.balance(&bob), 550);
        assert_eq!(w.redeem(&bob, &550), 550 - 550 * 10 / 10_000);
    }
    #[test]
    #[should_panic(expected = "insufficient reUSD balance")]
    fn redeem_over_balance_rejected() {
        let (env, alice, _bob, _admin, id) = setup();
        let w = WrappedRwaClient::new(&env, &id);
        let r = mock_rwa::MockRwaClient::new(&env, &w.collateral());
        r.mint(&alice, &100);
        w.mint(&alice, &100);
        w.redeem(&alice, &101);
    }
    #[test]
    fn mint_after_rebase_one_to_one_balance() {
        let (env, alice, bob, admin, id) = setup();
        let w = WrappedRwaClient::new(&env, &id);
        let r = mock_rwa::MockRwaClient::new(&env, &w.collateral());
        r.mint(&alice, &1_000_000); r.mint(&bob, &1_000_000); r.mint(&admin, &100_000);
        w.mint(&alice, &1_000_000);
        w.distribute_yield(&100_000);
        assert_eq!(w.mint(&bob, &1_000_000), 1_000_000);
        // Floor mint: balance credited never exceeds amount deposited.
        assert!(w.balance(&bob) <= 1_000_000 && w.balance(&bob) >= 999_999);
        assert_eq!(w.balance(&alice), 1_100_000);
    }
    #[test]
    fn mint_floor_no_print_at_index_two() {
        // Regression: ceil mint at index >= 2 printed money (1 stroop -> 1
        // share -> balance 2). Floor mint must reject dust and never credit
        // balance above amount deposited.
        let (env, alice, bob, admin, id) = setup();
        let w = WrappedRwaClient::new(&env, &id);
        let r = mock_rwa::MockRwaClient::new(&env, &w.collateral());
        r.mint(&alice, &1_000); r.mint(&bob, &1_000); r.mint(&admin, &1_000);
        w.mint(&alice, &1_000);
        w.distribute_yield(&1_000); // index 1.0 -> 2.0
        assert_eq!(w.index(), 2 * SCALE);
        assert_eq!(w.balance(&alice), 2_000);
        // Dust mint below 1 share must revert, not print.
        assert!(w.try_mint(&bob, &1).is_err());
        assert_eq!(w.balance(&bob), 0);
        // Normal mint credits at most the amount deposited.
        w.mint(&bob, &999);
        assert!(w.balance(&bob) <= 999);
        assert_eq!(w.balance(&bob), 998);
    }
    #[test]
    fn pause_blocks_mint_not_redeem() {
        let (env, alice, _bob, _admin, id) = setup();
        let w = WrappedRwaClient::new(&env, &id);
        let r = mock_rwa::MockRwaClient::new(&env, &w.collateral());
        r.mint(&alice, &200);
        w.mint(&alice, &100);
        w.set_paused(&true);
        assert_eq!(w.redeem(&alice, &100), 100 - 100 * 10 / 10_000);
    }
}
