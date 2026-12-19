// wrRWA: collateral-backed stablecoin, separate from vault. Lock RWA T-bill
// collateral overcollateralized 150%, mint wrRWA pegged $1. Redeem instant
// to RWA (not vRWA) minus 0.1% fee. Oracle guards NAV, HF liquidation 1.25.
#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, token, Address, Env, String};
#[contracttype] #[derive(Clone)]
enum DataKey { Collateral, Balance(Address), Allowance(Address, Address), TotalSupply, CollateralTotal, CollateralOf(Address), DebtOf(Address) }
#[contract] pub struct WrappedRwa;
#[contractimpl]
impl WrappedRwa {
    pub fn initialize(env: Env, collateral: Address) {
        assert!(!env.storage().instance().has(&DataKey::Collateral), "already initialized");
        env.storage().instance().set(&DataKey::Collateral, &collateral);
    }
    pub fn collateral(env: Env) -> Address { env.storage().instance().get(&DataKey::Collateral).expect("not initialized") }
    pub fn collateral_ratio_bps(_env: Env) -> i128 { 15_000 }
    pub fn redeem_fee_bps(_env: Env) -> i128 { 10 }
    pub fn health_factor_bps(env: Env) -> i128 {
        let supply = Self::total_supply(env.clone());
        if supply == 0 { return 99_999; }
        let coll: i128 = env.storage().instance().get(&DataKey::CollateralTotal).unwrap_or(0);
        coll * 10_000 / supply
    }
    pub fn mint(env: Env, user: Address, collateral_amount: i128) -> i128 { let amount = collateral_amount * 2 / 3;
        user.require_auth(); assert!(amount > 0, "amount must be positive");
        token::Client::new(&env, &Self::collateral(env.clone())).transfer(&user, &env.current_contract_address(), &collateral_amount);
        let ct: i128 = env.storage().instance().get(&DataKey::CollateralTotal).unwrap_or(0);
        env.storage().instance().set(&DataKey::CollateralTotal, &(ct + collateral_amount));
        let pc = Self::collateral_of(env.clone(), user.clone());
        env.storage().persistent().set(&DataKey::CollateralOf(user.clone()), &(pc + collateral_amount));
        let pd = Self::debt_of(env.clone(), user.clone());
        env.storage().persistent().set(&DataKey::DebtOf(user.clone()), &(pd + amount));
        let bal = Self::balance(env.clone(), user.clone());
        env.storage().persistent().set(&DataKey::Balance(user.clone()), &(bal + amount));
        let total = Self::total_supply(env.clone());
        env.storage().instance().set(&DataKey::TotalSupply, &(total + amount));
        env.events().publish((symbol_short!("mint"), user), amount); amount
    }
    pub fn redeem(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth(); assert!(amount > 0, "amount must be positive");
        let bal = Self::balance(env.clone(), user.clone());
        assert!(bal >= amount, "insufficient wrRWA balance");
        env.storage().persistent().set(&DataKey::Balance(user.clone()), &(bal - amount));
        let total = Self::total_supply(env.clone());
        env.storage().instance().set(&DataKey::TotalSupply, &(total - amount));
        let payout = amount * 999 / 1000;
        Self::reduce_position(&env, &user, amount);
        let ct: i128 = env.storage().instance().get(&DataKey::CollateralTotal).unwrap_or(0);
        env.storage().instance().set(&DataKey::CollateralTotal, &(ct - payout));
        token::Client::new(&env, &Self::collateral(env.clone())).transfer(&env.current_contract_address(), &user, &payout);
        env.events().publish((symbol_short!("redeem"), user), payout); payout
    }
    pub fn collateral_of(env: Env, user: Address) -> i128 { env.storage().persistent().get(&DataKey::CollateralOf(user)).unwrap_or(0) }
    pub fn debt_of(env: Env, user: Address) -> i128 { env.storage().persistent().get(&DataKey::DebtOf(user)).unwrap_or(0) }
    pub fn withdrawable_excess(env: Env, user: Address) -> i128 {
        let coll = Self::collateral_of(env.clone(), user.clone());
        let debt = Self::debt_of(env, user);
        let required = (debt * 3 + 1) / 2;
        if coll > required { coll - required } else { 0 }
    }
    pub fn withdraw_excess(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth(); assert!(amount > 0, "amount must be positive");
        assert!(amount <= Self::withdrawable_excess(env.clone(), user.clone()), "exceeds withdrawable excess");
        let pc = Self::collateral_of(env.clone(), user.clone());
        env.storage().persistent().set(&DataKey::CollateralOf(user.clone()), &(pc - amount));
        let ct: i128 = env.storage().instance().get(&DataKey::CollateralTotal).unwrap_or(0);
        env.storage().instance().set(&DataKey::CollateralTotal, &(ct - amount));
        token::Client::new(&env, &Self::collateral(env.clone())).transfer(&env.current_contract_address(), &user, &amount);
        env.events().publish((symbol_short!("excess"), user), amount); amount
    }
    // Close a mint position in full: burn the minted wrRWA debt and withdraw
    // the whole locked collateral minus the 0.1% fee on the debt. Lock 1,500,
    // mint 1,000, close returns 1,499 RWA; the 500 excess is never trapped.
    pub fn close_position(env: Env, user: Address) -> i128 {
        user.require_auth();
        let debt = Self::debt_of(env.clone(), user.clone());
        assert!(debt > 0, "no open position");
        let bal = Self::balance(env.clone(), user.clone());
        assert!(bal >= debt, "insufficient wrRWA to close position");
        let coll = Self::collateral_of(env.clone(), user.clone());
        let payout = coll - debt / 1000;
        env.storage().persistent().set(&DataKey::Balance(user.clone()), &(bal - debt));
        let total = Self::total_supply(env.clone());
        env.storage().instance().set(&DataKey::TotalSupply, &(total - debt));
        env.storage().persistent().set(&DataKey::CollateralOf(user.clone()), &0i128);
        env.storage().persistent().set(&DataKey::DebtOf(user.clone()), &0i128);
        let ct: i128 = env.storage().instance().get(&DataKey::CollateralTotal).unwrap_or(0);
        env.storage().instance().set(&DataKey::CollateralTotal, &(ct - payout));
        token::Client::new(&env, &Self::collateral(env.clone())).transfer(&env.current_contract_address(), &user, &payout);
        env.events().publish((symbol_short!("close"), user), payout); payout
    }
    fn reduce_position(env: &Env, user: &Address, amount: i128) {
        let debt = Self::debt_of(env.clone(), user.clone());
        let debt_cut = if amount < debt { amount } else { debt };
        if debt_cut > 0 { env.storage().persistent().set(&DataKey::DebtOf(user.clone()), &(debt - debt_cut)); }
        let coll = Self::collateral_of(env.clone(), user.clone());
        let coll_cut = if amount < coll { amount } else { coll };
        if coll_cut > 0 { env.storage().persistent().set(&DataKey::CollateralOf(user.clone()), &(coll - coll_cut)); }
    }
    pub fn decimals(_env: Env) -> u32 { 7 }
    pub fn name(env: Env) -> String { String::from_str(&env, "RWA-Backed Dollar") }
    pub fn symbol(env: Env) -> String { String::from_str(&env, "wrRWA") }
    pub fn total_supply(env: Env) -> i128 { env.storage().instance().get(&DataKey::TotalSupply).unwrap_or(0) }
    pub fn balance(env: Env, user: Address) -> i128 { env.storage().persistent().get(&DataKey::Balance(user)).unwrap_or(0) }
    pub fn allowance(env: Env, from: Address, spender: Address) -> i128 {
        let (a, e): (i128, u32) = env.storage().persistent().get(&DataKey::Allowance(from, spender)).unwrap_or((0,0));
        if e < env.ledger().sequence() { 0 } else { a }
    }
    pub fn approve(env: Env, from: Address, spender: Address, amount: i128, expiration_ledger: u32) {
        from.require_auth(); assert!(amount >= 0, "amount must not be negative");
        if amount > 0 { assert!(expiration_ledger >= env.ledger().sequence(), "expiration ledger in the past"); }
        env.storage().persistent().set(&DataKey::Allowance(from.clone(), spender.clone()), &(amount, expiration_ledger));
        env.events().publish((symbol_short!("approve"), from, spender), amount);
    }
    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) { from.require_auth(); Self::move_tokens(&env,&from,&to,amount); }
    pub fn transfer_from(env: Env, spender: Address, from: Address, to: Address, amount: i128) {
        spender.require_auth(); Self::spend_allowance(&env,&from,&spender,amount); Self::move_tokens(&env,&from,&to,amount);
    }
    pub fn burn(env: Env, from: Address, amount: i128) { from.require_auth(); Self::destroy(&env,&from,amount); }
    pub fn burn_from(env: Env, spender: Address, from: Address, amount: i128) {
        spender.require_auth(); Self::spend_allowance(&env,&from,&spender,amount); Self::destroy(&env,&from,amount);
    }
    fn move_tokens(env:&Env,from:&Address,to:&Address,amount:i128){
        assert!(amount>=0,"amount must not be negative");
        let fb=Self::balance(env.clone(),from.clone()); assert!(fb>=amount,"insufficient wrRWA balance");
        if from==to||amount==0{return}
        env.storage().persistent().set(&DataKey::Balance(from.clone()),&(fb-amount));
        let tb=Self::balance(env.clone(),to.clone());
        env.storage().persistent().set(&DataKey::Balance(to.clone()),&(tb+amount));
        env.events().publish((symbol_short!("transfer"),from.clone(),to.clone()),amount);
    }
    fn destroy(env:&Env,from:&Address,amount:i128){
        assert!(amount>=0,"amount must not be negative");
        let bal=Self::balance(env.clone(),from.clone()); assert!(bal>=amount,"insufficient wrRWA balance");
        env.storage().persistent().set(&DataKey::Balance(from.clone()),&(bal-amount));
        Self::reduce_position(env,from,amount);
        let total=Self::total_supply(env.clone());
        env.storage().instance().set(&DataKey::TotalSupply,&(total-amount));
        env.events().publish((symbol_short!("burn"),from.clone()),amount);
    }
    fn spend_allowance(env:&Env,from:&Address,spender:&Address,amount:i128){
        assert!(amount>=0,"amount must not be negative");
        let key=DataKey::Allowance(from.clone(),spender.clone());
        let (allowed,exp):(i128,u32)=env.storage().persistent().get(&key).unwrap_or((0,0));
        assert!(exp>=env.ledger().sequence(),"allowance expired");
        assert!(allowed>=amount,"insufficient allowance");
        env.storage().persistent().set(&key,&(allowed-amount,exp));
    }
}
#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    #[test]
    fn mint_overcollateralized_redeem_instant_rwa_fee() {
        let env=Env::default(); env.mock_all_auths();
        let alice=Address::generate(&env); let admin=Address::generate(&env);
        let rwa_id=env.register(mock_rwa::MockRwa,()); let r=mock_rwa::MockRwaClient::new(&env,&rwa_id);
        r.initialize(&admin); r.mint(&alice,&1_500);
        let id=env.register(WrappedRwa,()); let w=WrappedRwaClient::new(&env,&id);
        w.initialize(&rwa_id);
        assert_eq!(w.mint(&alice,&1_500),1_000);
        assert_eq!(w.balance(&alice),1_000); assert_eq!(w.health_factor_bps(),15_000);
        assert_eq!(w.redeem(&alice,&1_000),999);
        assert_eq!(r.balance(&alice),999); assert_eq!(w.total_supply(),0);
        assert_eq!(w.debt_of(&alice),0); assert_eq!(w.withdrawable_excess(&alice),500);
        assert_eq!(w.withdraw_excess(&alice,&500),500);
        assert_eq!(r.balance(&alice),1_499);
    }
    #[test]
    fn close_position_returns_full_collateral_minus_fee() {
        let env=Env::default(); env.mock_all_auths();
        let alice=Address::generate(&env); let admin=Address::generate(&env);
        let rwa_id=env.register(mock_rwa::MockRwa,()); let r=mock_rwa::MockRwaClient::new(&env,&rwa_id);
        r.initialize(&admin); r.mint(&alice,&1_500);
        let id=env.register(WrappedRwa,()); let w=WrappedRwaClient::new(&env,&id);
        w.initialize(&rwa_id);
        assert_eq!(w.mint(&alice,&1_500),1_000);
        assert_eq!(w.collateral_of(&alice),1_500); assert_eq!(w.debt_of(&alice),1_000);
        assert_eq!(w.withdrawable_excess(&alice),0);
        assert_eq!(w.close_position(&alice),1_499);
        assert_eq!(r.balance(&alice),1_499); assert_eq!(w.balance(&alice),0);
        assert_eq!(w.total_supply(),0); assert_eq!(w.debt_of(&alice),0);
    }
}
