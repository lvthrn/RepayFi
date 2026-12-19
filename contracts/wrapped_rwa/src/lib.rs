// wrRWA: wrapped vRWA, wstETH-style. rRWA already accrues via NAV (balance
// fixed, redemption value rises), so wrapping is 1:1 custody: lock vRWA,
// mint transferable wrRWA for LP pools / other protocols that want a clean
// SEP-41 with no vault logic attached. Unwrap returns vRWA 1:1.
#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, token, Address, Env, String};
#[contracttype] #[derive(Clone)]
enum DataKey { VaultShare, Balance(Address), Allowance(Address, Address), TotalSupply }
#[contract] pub struct WrappedRwa;
#[contractimpl]
impl WrappedRwa {
    pub fn initialize(env: Env, vault_share: Address) {
        assert!(!env.storage().instance().has(&DataKey::VaultShare), "already initialized");
        env.storage().instance().set(&DataKey::VaultShare, &vault_share);
    }
    pub fn vault_share(env: Env) -> Address { env.storage().instance().get(&DataKey::VaultShare).expect("not initialized") }
    pub fn wrap(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth(); assert!(amount > 0, "amount must be positive");
        token::Client::new(&env, &Self::vault_share(env.clone())).transfer(&user, &env.current_contract_address(), &amount);
        let bal = Self::balance(env.clone(), user.clone());
        env.storage().persistent().set(&DataKey::Balance(user.clone()), &(bal + amount));
        let total = Self::total_supply(env.clone());
        env.storage().instance().set(&DataKey::TotalSupply, &(total + amount));
        env.events().publish((symbol_short!("wrap"), user), amount); amount
    }
    pub fn unwrap(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth(); assert!(amount > 0, "amount must be positive");
        let bal = Self::balance(env.clone(), user.clone());
        assert!(bal >= amount, "insufficient wrRWA balance");
        env.storage().persistent().set(&DataKey::Balance(user.clone()), &(bal - amount));
        let total = Self::total_supply(env.clone());
        env.storage().instance().set(&DataKey::TotalSupply, &(total - amount));
        token::Client::new(&env, &Self::vault_share(env.clone())).transfer(&env.current_contract_address(), &user, &amount);
        env.events().publish((symbol_short!("unwrap"), user), amount); amount
    }
    pub fn decimals(_env: Env) -> u32 { 7 }
    pub fn name(env: Env) -> String { String::from_str(&env, "Wrapped RWA Vault Share") }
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
    fn wrap_unwrap_roundtrip_and_transfer_for_lp() {
        let env=Env::default(); env.mock_all_auths();
        let alice=Address::generate(&env); let lp=Address::generate(&env);
        let vault_id=env.register(vault::Vault,()); let v=vault::VaultClient::new(&env,&vault_id);
        v.deposit(&alice,&1_000);
        let wrap_id=env.register(WrappedRwa,()); let w=WrappedRwaClient::new(&env,&wrap_id);
        w.initialize(&vault_id);
        assert_eq!(w.wrap(&alice,&600),600);
        assert_eq!(v.balance(&alice),400); assert_eq!(w.balance(&alice),600);
        // wrRWA goes into an LP pool address like any SEP-41.
        w.transfer(&alice,&lp,&600); assert_eq!(w.balance(&lp),600);
        w.transfer(&lp,&alice,&600);
        assert_eq!(w.unwrap(&alice,&600),600);
        assert_eq!(v.balance(&alice),1_000); assert_eq!(w.total_supply(),0);
    }
}
