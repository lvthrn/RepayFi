// wrRWA: collateral-backed stablecoin (CDP), separate from vault. Lock RWA
// T-bill collateral overcollateralized 150% at oracle NAV, mint wrRWA pegged
// $1. Position owner redeems instant to RWA (not vRWA) minus 0.1% fee, or
// closes in full. SEP-40 oracle (Reflector) when a feed exists, otherwise an
// admin NAV price with timestamp; both stale-guarded. HF below 1.25 is
// liquidatable at a 5% bonus. Pause blocks mint only, exits stay open.
#![no_std]
use soroban_sdk::{contract, contractclient, contractimpl, contracttype, symbol_short, token, Address, Env, String, Symbol};

// SEP-40 oracle consumer interface (Reflector implements this).
#[contracttype] #[derive(Clone)]
pub struct PriceData { pub price: i128, pub timestamp: u64 }
#[contracttype] #[derive(Clone)]
pub enum Asset { Stellar(Address), Other(Symbol) }
#[contractclient(name = "OracleClient")]
pub trait OracleTrait {
    fn decimals(env: Env) -> u32;
    fn lastprice(env: Env, asset: Asset) -> Option<PriceData>;
}
const PRICE_SCALE: i128 = 10_000_000; // USD price scaled 1e7
const MAX_ORACLE_AGE: u64 = 3_600; // SEP-40 feed stale after 1h
const MAX_NAV_AGE: u64 = 86_400; // admin NAV stale after 24h
const LIQ_HF_BPS: i128 = 12_500; // liquidate below HF 1.25
const LIQ_BONUS_BPS: i128 = 500; // liquidator receives +5% collateral value
#[contracttype] #[derive(Clone)]
enum DataKey { Admin, Collateral, Oracle, OracleAsset, NavPrice, NavTimestamp, Paused, ReserveFees, Balance(Address), Allowance(Address, Address), TotalSupply, CollateralTotal, CollateralOf(Address), DebtOf(Address) }
#[contract] pub struct WrappedRwa;
#[contractimpl]
impl WrappedRwa {
    pub fn __constructor(env: Env, admin: Address, collateral: Address, oracle: Option<Address>, oracle_asset: Symbol) {
        assert!(token::Client::new(&env, &collateral).decimals() == 7, "collateral decimals must be 7");
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Collateral, &collateral);
        if let Some(o) = oracle { env.storage().instance().set(&DataKey::Oracle, &o); }
        env.storage().instance().set(&DataKey::OracleAsset, &oracle_asset);
    }
    pub fn admin(env: Env) -> Address { env.storage().instance().get(&DataKey::Admin).expect("not initialized") }
    pub fn collateral(env: Env) -> Address { env.storage().instance().get(&DataKey::Collateral).expect("not initialized") }
    pub fn collateral_ratio_bps(_env: Env) -> i128 { 15_000 }
    pub fn redeem_fee_bps(_env: Env) -> i128 { 10 }
    pub fn reserve_fees(env: Env) -> i128 { env.storage().instance().get(&DataKey::ReserveFees).unwrap_or(0) }
    pub fn paused(env: Env) -> bool { env.storage().instance().get(&DataKey::Paused).unwrap_or(false) }
    pub fn set_paused(env: Env, paused: bool) {
        Self::admin(env.clone()).require_auth();
        env.storage().instance().set(&DataKey::Paused, &paused);
    }
    // Admin NAV fallback until an issuer/Reflector feed lists the RWA.
    // Bounded to $0.50-$1.50 and max 5% move per update, timestamped, stale
    // after 24h: a dead feed fails loudly instead of pricing on old data.
    pub fn set_nav_price(env: Env, price_e7: i128) {
        Self::admin(env.clone()).require_auth();
        assert!(price_e7 >= PRICE_SCALE / 2 && price_e7 <= PRICE_SCALE * 3 / 2, "NAV out of bounds");
        let prev: i128 = env.storage().instance().get(&DataKey::NavPrice).unwrap_or(0);
        let prev_ts: u64 = env.storage().instance().get(&DataKey::NavTimestamp).unwrap_or(0);
        assert!(prev == 0 || env.ledger().timestamp() >= prev_ts + 86_400, "NAV cooldown 24h");
        if prev > 0 {
            let diff = if price_e7 > prev { price_e7 - prev } else { prev - price_e7 };
            assert!(diff * 10_000 <= prev * 500, "NAV move above 5%");
        }
        env.storage().instance().set(&DataKey::NavPrice, &price_e7);
        env.storage().instance().set(&DataKey::NavTimestamp, &env.ledger().timestamp());
    }
    // Collateral USD price scaled 1e7, stale-guarded on both paths.
    pub fn collateral_price_e7(env: Env) -> i128 {
        let now = env.ledger().timestamp();
        if let Some(oracle) = env.storage().instance().get::<_, Address>(&DataKey::Oracle) {
            let asset: Symbol = env.storage().instance().get(&DataKey::OracleAsset).expect("no oracle asset");
            let client = OracleClient::new(&env, &oracle);
            let data = client.lastprice(&Asset::Other(asset)).expect("oracle has no price");
            assert!(data.price > 0, "oracle price not positive");
            assert!(data.timestamp <= now + 300, "oracle price from future");
            assert!(now <= data.timestamp + MAX_ORACLE_AGE, "oracle price stale");
            let dec = client.decimals();
            let mut price = data.price;
            if dec > 7 { for _ in 0..(dec - 7) { price /= 10; } }
            if dec < 7 { for _ in 0..(7 - dec) { price *= 10; } }
            assert!(price >= PRICE_SCALE / 2 && price <= PRICE_SCALE * 3 / 2, "oracle price out of sanity band");
            price
        } else {
            let price: i128 = env.storage().instance().get(&DataKey::NavPrice).unwrap_or(0);
            assert!(price > 0, "NAV price not set");
            let ts: u64 = env.storage().instance().get(&DataKey::NavTimestamp).unwrap_or(0);
            assert!(now <= ts + MAX_NAV_AGE, "NAV price stale");
            price
        }
    }
    fn value_usd(collateral_units: i128, price_e7: i128) -> i128 { collateral_units * price_e7 / PRICE_SCALE }
    fn units_for_usd(usd: i128, price_e7: i128) -> i128 { usd * PRICE_SCALE / price_e7 }
    pub fn position_hf_bps(env: Env, user: Address) -> i128 {
        let debt = Self::debt_of(env.clone(), user.clone());
        if debt == 0 { return 99_999; }
        let price = Self::collateral_price_e7(env.clone());
        Self::value_usd(Self::collateral_of(env, user), price) * 10_000 / debt
    }
    pub fn health_factor_bps(env: Env) -> i128 {
        let supply = Self::total_supply(env.clone());
        if supply == 0 { return 99_999; }
        let coll: i128 = env.storage().instance().get(&DataKey::CollateralTotal).unwrap_or(0);
        let price = Self::collateral_price_e7(env);
        Self::value_usd(coll, price) * 10_000 / supply
    }
    pub fn mint(env: Env, user: Address, collateral_amount: i128) -> i128 {
        user.require_auth();
        assert!(!Self::paused(env.clone()), "mint paused");
        assert!(collateral_amount > 0, "amount must be positive");
        let price = Self::collateral_price_e7(env.clone());
        let amount = Self::value_usd(collateral_amount, price) * 10_000 / 15_000;
        assert!(amount > 0, "collateral too small");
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
    // Instant redeem to RWA for the position owner: burn wrRWA debt, receive
    // collateral worth $1 per wrRWA at oracle NAV minus 0.1% fee to reserve.
    // A holder without a position exits via market/LP; this keeps debt and
    // collateral claims matched per position (no double-claim on reserve).
    pub fn redeem(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth(); assert!(amount > 0, "amount must be positive");
        let bal = Self::balance(env.clone(), user.clone());
        assert!(bal >= amount, "insufficient wrRWA balance");
        let debt = Self::debt_of(env.clone(), user.clone());
        assert!(debt >= amount, "redeem exceeds position debt");
        let price = Self::collateral_price_e7(env.clone());
        let gross_units = Self::units_for_usd(amount, price);
        let fee_units = gross_units * 10 / 10_000;
        let payout = gross_units - fee_units;
        let coll = Self::collateral_of(env.clone(), user.clone());
        assert!(coll >= gross_units, "insufficient position collateral");
        env.storage().persistent().set(&DataKey::Balance(user.clone()), &(bal - amount));
        let total = Self::total_supply(env.clone());
        env.storage().instance().set(&DataKey::TotalSupply, &(total - amount));
        env.storage().persistent().set(&DataKey::DebtOf(user.clone()), &(debt - amount));
        env.storage().persistent().set(&DataKey::CollateralOf(user.clone()), &(coll - gross_units));
        let ct: i128 = env.storage().instance().get(&DataKey::CollateralTotal).unwrap_or(0);
        env.storage().instance().set(&DataKey::CollateralTotal, &(ct - payout));
        let fees = Self::reserve_fees(env.clone());
        env.storage().instance().set(&DataKey::ReserveFees, &(fees + fee_units));
        token::Client::new(&env, &Self::collateral(env.clone())).transfer(&env.current_contract_address(), &user, &payout);
        env.events().publish((symbol_short!("redeem"), user), payout); payout
    }
    pub fn top_up(env: Env, user: Address, collateral_amount: i128) -> i128 {
        user.require_auth(); assert!(collateral_amount > 0, "amount must be positive");
        token::Client::new(&env, &Self::collateral(env.clone())).transfer(&user, &env.current_contract_address(), &collateral_amount);
        let pc = Self::collateral_of(env.clone(), user.clone());
        env.storage().persistent().set(&DataKey::CollateralOf(user.clone()), &(pc + collateral_amount));
        let ct: i128 = env.storage().instance().get(&DataKey::CollateralTotal).unwrap_or(0);
        env.storage().instance().set(&DataKey::CollateralTotal, &(ct + collateral_amount));
        env.events().publish((symbol_short!("topup"), user), collateral_amount); pc + collateral_amount
    }
    // Liquidate a position below HF 1.25: liquidator burns wrRWA debt and
    // receives collateral worth 105% of the repaid amount at oracle NAV.
    pub fn liquidate(env: Env, liquidator: Address, user: Address, repay_amount: i128) -> i128 {
        liquidator.require_auth(); assert!(liquidator != user, "self-liquidation banned"); assert!(repay_amount > 0, "amount must be positive");
        assert!(Self::position_hf_bps(env.clone(), user.clone()) < LIQ_HF_BPS, "position healthy");
        let debt = Self::debt_of(env.clone(), user.clone());
        assert!(debt >= repay_amount, "repay exceeds debt");
        let bal = Self::balance(env.clone(), liquidator.clone());
        assert!(bal >= repay_amount, "insufficient wrRWA balance");
        let price = Self::collateral_price_e7(env.clone());
        let mut payout = Self::units_for_usd(repay_amount * (10_000 + LIQ_BONUS_BPS) / 10_000, price);
        let coll = Self::collateral_of(env.clone(), user.clone());
        if payout > coll { payout = coll; }
        env.storage().persistent().set(&DataKey::Balance(liquidator.clone()), &(bal - repay_amount));
        let total = Self::total_supply(env.clone());
        env.storage().instance().set(&DataKey::TotalSupply, &(total - repay_amount));
        env.storage().persistent().set(&DataKey::DebtOf(user.clone()), &(debt - repay_amount));
        env.storage().persistent().set(&DataKey::CollateralOf(user.clone()), &(coll - payout));
        let ct: i128 = env.storage().instance().get(&DataKey::CollateralTotal).unwrap_or(0);
        env.storage().instance().set(&DataKey::CollateralTotal, &(ct - payout));
        token::Client::new(&env, &Self::collateral(env.clone())).transfer(&env.current_contract_address(), &liquidator, &payout);
        env.events().publish((symbol_short!("liquidate"), user), payout); payout
    }
    pub fn collateral_of(env: Env, user: Address) -> i128 { env.storage().persistent().get(&DataKey::CollateralOf(user)).unwrap_or(0) }
    pub fn debt_of(env: Env, user: Address) -> i128 { env.storage().persistent().get(&DataKey::DebtOf(user)).unwrap_or(0) }
    pub fn withdrawable_excess(env: Env, user: Address) -> i128 {
        let coll = Self::collateral_of(env.clone(), user.clone());
        let debt = Self::debt_of(env.clone(), user);
        if debt == 0 { return coll; }
        let price = Self::collateral_price_e7(env);
        let required = Self::units_for_usd(debt * 15_000 / 10_000, price) + 1;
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
        let price = Self::collateral_price_e7(env.clone());
        let fee_units = Self::units_for_usd(debt, price) * 10 / 10_000;
        let payout = coll - fee_units;
        let fees = Self::reserve_fees(env.clone());
        env.storage().instance().set(&DataKey::ReserveFees, &(fees + fee_units));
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


    pub fn withdraw_reserve(env: Env, amount: i128) -> i128 {
        let admin = Self::admin(env.clone()); admin.require_auth();
        let fees = Self::reserve_fees(env.clone());
        let amt = amount.min(fees); assert!(amt > 0, "no reserve");
        env.storage().instance().set(&DataKey::ReserveFees, &(fees - amt));
        let ct: i128 = env.storage().instance().get(&DataKey::CollateralTotal).unwrap_or(0);
        env.storage().instance().set(&DataKey::CollateralTotal, &(ct - amt));
        token::Client::new(&env, &Self::collateral(env.clone())).transfer(&env.current_contract_address(), &admin, &amt);
        amt
    }
    pub fn redeem_burn(env: Env, holder: Address, amount: i128) -> i128 {
        holder.require_auth(); assert!(amount > 0, "amount positive");
        let bal = Self::balance(env.clone(), holder.clone()); assert!(bal >= amount, "insufficient");
        let price = Self::collateral_price_e7(env.clone());
        let gross = Self::units_for_usd(amount, price);
        let payout = gross - gross * 10 / 10_000;
        env.storage().persistent().set(&DataKey::Balance(holder.clone()), &(bal - amount));
        let total = Self::total_supply(env.clone());
        env.storage().instance().set(&DataKey::TotalSupply, &(total - amount));
        let ct: i128 = env.storage().instance().get(&DataKey::CollateralTotal).unwrap_or(0);
        let supply = Self::total_supply(env.clone());
        let required = Self::units_for_usd(supply * 15_000 / 10_000, price);
        assert!(payout <= (ct - required).max(0) + Self::reserve_fees(env.clone()), "redeem_burn exceeds excess collateral");
        env.storage().instance().set(&DataKey::CollateralTotal, &(ct - payout));
        token::Client::new(&env, &Self::collateral(env.clone())).transfer(&env.current_contract_address(), &holder, &payout);
        payout
    }
    pub fn rotate_admin(env: Env, new_admin: Address) {
        Self::admin(env.clone()).require_auth();
        env.storage().instance().set(&DataKey::Admin, &new_admin);
    }
    pub fn extend_ttl(env: Env) { env.storage().instance().extend_ttl(100_000, 200_000); }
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
        // Burning wrRWA does not erase position debt (CDP model).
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
#[contract] pub struct MockOracle;
#[cfg(test)]
#[contractimpl] impl MockOracle {
    pub fn set_price(env: Env, price: i128, timestamp: u64) {
        env.storage().instance().set(&symbol_short!("price"), &price);
        env.storage().instance().set(&symbol_short!("ts"), &timestamp);
    }

    pub fn decimals(_env: Env) -> u32 { 14 }
    pub fn lastprice(env: Env, _asset: Asset) -> Option<PriceData> {
        let price: i128 = env.storage().instance().get(&symbol_short!("price")).unwrap_or(0);
        let timestamp: u64 = env.storage().instance().get(&symbol_short!("ts")).unwrap_or(0);
        if price == 0 { None } else { Some(PriceData { price, timestamp }) }
    }
}
#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::{Address as _, Ledger as _};
    use soroban_sdk::{symbol_short, Symbol};
    #[test]
    fn mint_overcollateralized_redeem_instant_rwa_fee() {
        let env=Env::default(); env.mock_all_auths();
        let alice=Address::generate(&env); let admin=Address::generate(&env);
        let rwa_id=env.register(mock_rwa::MockRwa,(&admin,)); let r=mock_rwa::MockRwaClient::new(&env,&rwa_id); r.mint(&alice,&1_500);
        let id=env.register(WrappedRwa,(&admin,&rwa_id,&None::<Address>,&Symbol::new(&env,"TBILL"))); let w=WrappedRwaClient::new(&env,&id);
        w.set_nav_price(&10_000_000);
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
        let rwa_id=env.register(mock_rwa::MockRwa,(&admin,)); let r=mock_rwa::MockRwaClient::new(&env,&rwa_id); r.mint(&alice,&1_500);
        let id=env.register(WrappedRwa,(&admin,&rwa_id,&None::<Address>,&Symbol::new(&env,"TBILL"))); let w=WrappedRwaClient::new(&env,&id);
        w.set_nav_price(&10_000_000);
        assert_eq!(w.mint(&alice,&1_500),1_000);
        assert_eq!(w.collateral_of(&alice),1_500); assert_eq!(w.debt_of(&alice),1_000);
        assert_eq!(w.withdrawable_excess(&alice),0);
        assert_eq!(w.close_position(&alice),1_499);
        assert_eq!(r.balance(&alice),1_499); assert_eq!(w.balance(&alice),0);
        assert_eq!(w.total_supply(),0); assert_eq!(w.debt_of(&alice),0);
    }
    #[test]
    fn sep40_oracle_price_drives_mint() {
        let env=Env::default(); env.mock_all_auths();
        env.ledger().set_timestamp(1_000_000);
        let alice=Address::generate(&env); let admin=Address::generate(&env);
        let rwa_id=env.register(mock_rwa::MockRwa,(&admin,)); let r=mock_rwa::MockRwaClient::new(&env,&rwa_id); r.mint(&alice,&1_500);
        let oracle_id=env.register(MockOracle,()); let o=MockOracleClient::new(&env,&oracle_id);
        o.set_price(&102_000_000_000_000,&1_000_000); // $1.02 at 14 decimals
        let id=env.register(WrappedRwa,(&admin,&rwa_id,&Some(oracle_id),&Symbol::new(&env,"TBILL"))); let w=WrappedRwaClient::new(&env,&id);
        assert_eq!(w.collateral_price_e7(),10_200_000);
        assert_eq!(w.mint(&alice,&1_500),1_020);
        assert_eq!(w.position_hf_bps(&alice),15_000);
    }
    #[test]
    #[should_panic(expected = "oracle price stale")]
    fn stale_oracle_blocks_mint() {
        let env=Env::default(); env.mock_all_auths();
        env.ledger().set_timestamp(1_000_000);
        let alice=Address::generate(&env); let admin=Address::generate(&env);
        let rwa_id=env.register(mock_rwa::MockRwa,(&admin,)); let r=mock_rwa::MockRwaClient::new(&env,&rwa_id); r.mint(&alice,&1_500);
        let oracle_id=env.register(MockOracle,()); let o=MockOracleClient::new(&env,&oracle_id);
        o.set_price(&100_000_000_000_000,&900_000);
        let id=env.register(WrappedRwa,(&admin,&rwa_id,&Some(oracle_id),&Symbol::new(&env,"TBILL"))); let w=WrappedRwaClient::new(&env,&id);
        w.mint(&alice,&1_500);
    }
    #[test]
    fn nav_drop_liquidation_and_top_up() {
        let env=Env::default(); env.mock_all_auths();
        let alice=Address::generate(&env); let bob=Address::generate(&env); let admin=Address::generate(&env);
        let rwa_id=env.register(mock_rwa::MockRwa,(&admin,)); let r=mock_rwa::MockRwaClient::new(&env,&rwa_id); r.mint(&alice,&2_000); r.mint(&bob,&3_000);
        let id=env.register(WrappedRwa,(&admin,&rwa_id,&None::<Address>,&Symbol::new(&env,"TBILL"))); let w=WrappedRwaClient::new(&env,&id);
        w.set_nav_price(&10_000_000);
        assert_eq!(w.mint(&alice,&1_500),1_000);
        assert_eq!(w.mint(&bob,&3_000),2_000);
        for p in [9_500_000, 9_025_000, 8_573_750, 8_145_063] { env.ledger().set_timestamp(env.ledger().timestamp() + 86_400); w.set_nav_price(&p); }
        assert!(w.position_hf_bps(&alice) < 12_500);
        let payout = w.liquidate(&bob,&alice,&500);
        assert!(payout > 525); assert_eq!(w.debt_of(&alice),500);
        assert_eq!(w.top_up(&alice,&500), w.collateral_of(&alice));
        assert!(w.position_hf_bps(&alice) > 12_500);
    }
    #[test]
    #[should_panic(expected = "redeem exceeds position debt")]
    fn third_party_redeem_blocked() {
        let env=Env::default(); env.mock_all_auths();
        let alice=Address::generate(&env); let bob=Address::generate(&env); let admin=Address::generate(&env);
        let rwa_id=env.register(mock_rwa::MockRwa,(&admin,)); let r=mock_rwa::MockRwaClient::new(&env,&rwa_id); r.mint(&alice,&1_500);
        let id=env.register(WrappedRwa,(&admin,&rwa_id,&None::<Address>,&Symbol::new(&env,"TBILL"))); let w=WrappedRwaClient::new(&env,&id);
        w.set_nav_price(&10_000_000);
        w.mint(&alice,&1_500);
        w.transfer(&alice,&bob,&1_000);
        w.redeem(&bob,&1_000);
    }
}
