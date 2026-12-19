// xvRWA leveraged token, Mooncake-style, testnet demo.
// No lending, no liquidation: pool value splits into a leveraged
// position (xvRWA holders) and a funding position (stable claim
// earning funding fees). Admin sets underlying NAV price (mock
// oracle for testnet, disclosed); rebalance() applies leveraged
// NAV return minus funding accrual to the xvRWA price. Redeem
// burns shares for underlying at current price, capped by pool.
#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env, String};

pub const SCALE: i128 = 10_000_000;

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin, Asset, LeverageBps, FundingBps,
    NavPrice, LastNav, LastLedger,
    LevPrice, FundPrice, Pool,
    LevBalance(Address), FundBalance(Address),
    LevTotal, FundTotal,
}

#[contract]
pub struct LeveragedToken;

#[contractimpl]
impl LeveragedToken {
    pub fn __constructor(env: Env, admin: Address, asset: Address, leverage_bps: i128, funding_bps: i128) {
        assert!(leverage_bps == 20_000 || leverage_bps == 30_000, "leverage must be 2x or 3x");
        let s = env.storage().instance();
        s.set(&DataKey::Admin, &admin);
        s.set(&DataKey::Asset, &asset);
        s.set(&DataKey::LeverageBps, &leverage_bps);
        s.set(&DataKey::FundingBps, &funding_bps);
        s.set(&DataKey::NavPrice, &SCALE);
        s.set(&DataKey::LastNav, &SCALE);
        s.set(&DataKey::LevPrice, &SCALE);
        s.set(&DataKey::FundPrice, &SCALE);
        s.set(&DataKey::LastLedger, &env.ledger().sequence());
    }
    fn get(env: &Env, k: &DataKey) -> i128 { env.storage().instance().get(k).unwrap_or(0) }
    fn set(env: &Env, k: &DataKey, v: i128) { env.storage().instance().set(k, &v); }
    pub fn admin(env: Env) -> Address { env.storage().instance().get(&DataKey::Admin).expect("not initialized") }
    pub fn asset(env: Env) -> Address { env.storage().instance().get(&DataKey::Asset).expect("not initialized") }
    pub fn leverage_bps(env: Env) -> i128 { Self::get(&env, &DataKey::LeverageBps) }
    pub fn funding_bps(env: Env) -> i128 { Self::get(&env, &DataKey::FundingBps) }
    pub fn nav_price(env: Env) -> i128 { Self::get(&env, &DataKey::NavPrice) }
    pub fn lev_price(env: Env) -> i128 { Self::get(&env, &DataKey::LevPrice) }
    pub fn fund_price(env: Env) -> i128 { Self::get(&env, &DataKey::FundPrice) }
    pub fn pool(env: Env) -> i128 { Self::get(&env, &DataKey::Pool) }
    pub fn lev_balance(env: Env, user: Address) -> i128 {
        env.storage().persistent().get(&DataKey::LevBalance(user)).unwrap_or(0)
    }
    pub fn fund_balance(env: Env, user: Address) -> i128 {
        env.storage().persistent().get(&DataKey::FundBalance(user)).unwrap_or(0)
    }
    pub fn balance(env: Env, user: Address) -> i128 { Self::lev_balance(env, user) }
    pub fn decimals(_env: Env) -> u32 { 7 }
    pub fn name(env: Env) -> String {
        if Self::leverage_bps(env.clone()) == 20_000 { String::from_str(&env, "2x vRWA") } else { String::from_str(&env, "3x vRWA") }
    }
    pub fn symbol(env: Env) -> String {
        if Self::leverage_bps(env.clone()) == 20_000 { String::from_str(&env, "2xvRWA") } else { String::from_str(&env, "3xvRWA") }
    }

    /// Admin mock-oracle NAV update, band 0.5x-2x of previous, disclosed testnet.
    pub fn set_nav_price(env: Env, price_e7: i128) {
        Self::admin(env.clone()).require_auth();
        assert!(price_e7 > 0, "price must be positive");
        let prev = Self::nav_price(env.clone());
        assert!(price_e7 >= prev / 2 && price_e7 <= prev * 2, "nav move outside band");
        Self::set(&env, &DataKey::NavPrice, price_e7);
    }

    /// Apply leveraged NAV return since last rebalance, minus funding
    /// accrual (funding_bps annual, ~5s ledgers). Anyone may call.
    /// Price floors at 0: no liquidation, value can approach zero.
    pub fn rebalance(env: Env) -> i128 {
        let nav = Self::nav_price(env.clone());
        let last = Self::get(&env, &DataKey::LastNav);
        let lev_bps = Self::leverage_bps(env.clone());
        let ret_bps = (nav - last) * 10_000 / last;
        let mut lev = Self::lev_price(env.clone());
        lev = lev + lev * lev_bps * ret_bps / 100_000_000;
        let now = env.ledger().sequence();
        let last_ledger: u32 = env.storage().instance().get(&DataKey::LastLedger).unwrap_or(now);
        let dt = (now - last_ledger) as i128;
        // funding drag on leveraged price, credit to funding price
        let fund_bps = Self::funding_bps(env.clone());
        let drag = lev * fund_bps * dt / (10_000 * 6_307_200); // ledgers/year ~5s
        lev -= drag;
        if lev < 0 { lev = 0; }
        let mut fund = Self::fund_price(env.clone());
        fund += fund * fund_bps * dt / (10_000 * 6_307_200);
        Self::set(&env, &DataKey::LevPrice, lev);
        Self::set(&env, &DataKey::FundPrice, fund);
        Self::set(&env, &DataKey::LastNav, nav);
        env.storage().instance().set(&DataKey::LastLedger, &now);
        lev
    }

    pub fn deposit_leveraged(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        assert!(amount > 0, "amount must be positive");
        Self::rebalance(env.clone());
        let price = Self::lev_price(env.clone());
        assert!(price > 0, "leveraged price is zero");
        let shares = amount * SCALE / price;
        assert!(shares > 0, "deposit too small");
        token::Client::new(&env, &Self::asset(env.clone()))
            .transfer(&user, &env.current_contract_address(), &amount);
        Self::set(&env, &DataKey::Pool, Self::pool(env.clone()) + amount);
        Self::set(&env, &DataKey::LevTotal, Self::get(&env, &DataKey::LevTotal) + shares);
        let bal = Self::lev_balance(env.clone(), user.clone());
        env.storage().persistent().set(&DataKey::LevBalance(user.clone()), &(bal + shares));
        env.storage().persistent().extend_ttl(&DataKey::LevBalance(user), 100_000, 200_000);
        shares
    }

    pub fn deposit_funding(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        assert!(amount > 0, "amount must be positive");
        Self::rebalance(env.clone());
        let price = Self::fund_price(env.clone());
        let shares = amount * SCALE / price;
        assert!(shares > 0, "deposit too small");
        token::Client::new(&env, &Self::asset(env.clone()))
            .transfer(&user, &env.current_contract_address(), &amount);
        Self::set(&env, &DataKey::Pool, Self::pool(env.clone()) + amount);
        Self::set(&env, &DataKey::FundTotal, Self::get(&env, &DataKey::FundTotal) + shares);
        let bal = Self::fund_balance(env.clone(), user.clone());
        env.storage().persistent().set(&DataKey::FundBalance(user.clone()), &(bal + shares));
        env.storage().persistent().extend_ttl(&DataKey::FundBalance(user), 100_000, 200_000);
        shares
    }

    pub fn redeem_leveraged(env: Env, user: Address, shares: i128) -> i128 {
        user.require_auth();
        assert!(shares > 0, "shares must be positive");
        let bal = Self::lev_balance(env.clone(), user.clone());
        assert!(bal >= shares, "insufficient xvRWA balance");
        Self::rebalance(env.clone());
        let mut amount = shares * Self::lev_price(env.clone()) / SCALE;
        let pool = Self::pool(env.clone());
        if amount > pool { amount = pool; }
        env.storage().persistent().set(&DataKey::LevBalance(user.clone()), &(bal - shares));
        Self::set(&env, &DataKey::LevTotal, Self::get(&env, &DataKey::LevTotal) - shares);
        Self::set(&env, &DataKey::Pool, pool - amount);
        if amount > 0 {
            token::Client::new(&env, &Self::asset(env.clone()))
                .transfer(&env.current_contract_address(), &user, &amount);
        }
        amount
    }

    pub fn redeem_funding(env: Env, user: Address, shares: i128) -> i128 {
        user.require_auth();
        assert!(shares > 0, "shares must be positive");
        let bal = Self::fund_balance(env.clone(), user.clone());
        assert!(bal >= shares, "insufficient funding balance");
        Self::rebalance(env.clone());
        let mut amount = shares * Self::fund_price(env.clone()) / SCALE;
        let pool = Self::pool(env.clone());
        if amount > pool { amount = pool; }
        env.storage().persistent().set(&DataKey::FundBalance(user.clone()), &(bal - shares));
        Self::set(&env, &DataKey::FundTotal, Self::get(&env, &DataKey::FundTotal) - shares);
        Self::set(&env, &DataKey::Pool, pool - amount);
        if amount > 0 {
            token::Client::new(&env, &Self::asset(env.clone()))
                .transfer(&env.current_contract_address(), &user, &amount);
        }
        amount
    }

    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        assert!(amount > 0, "amount must be positive");
        let bal = Self::lev_balance(env.clone(), from.clone());
        assert!(bal >= amount, "insufficient xvRWA balance");
        env.storage().persistent().set(&DataKey::LevBalance(from), &(bal - amount));
        let tb = Self::lev_balance(env.clone(), to.clone());
        env.storage().persistent().set(&DataKey::LevBalance(to.clone()), &(tb + amount));
        env.storage().persistent().extend_ttl(&DataKey::LevBalance(to), 100_000, 200_000);
    }
    pub fn extend_ttl(env: Env) { env.storage().instance().extend_ttl(100_000, 200_000); }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    #[test]
    fn leveraged_nav_up_and_redeem() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        let asset_id = env.register(mock_rwa::MockRwa, (admin.clone(),));
        let asset = mock_rwa::MockRwaClient::new(&env, &asset_id);
        asset.faucet_mint(&user, &10_000_000_000);
        asset.faucet_mint(&admin, &10_000_000_000);
        let id = env.register(LeveragedToken, (admin.clone(), asset_id.clone(), 30_000i128, 82i128));
        let c = LeveragedTokenClient::new(&env, &id);
        // funding side seeds pool so leveraged gains are backed
        c.deposit_funding(&admin, &2_000_000_000);
        let shares = c.deposit_leveraged(&user, &1_000_000_000);
        assert_eq!(shares, 1_000_000_000);
        // NAV +10% -> 3x price +30%
        c.set_nav_price(&11_000_000);
        let price = c.rebalance();
        assert_eq!(price, 13_000_000);
        let out = c.redeem_leveraged(&user, &shares);
        assert_eq!(out, 1_300_000_000);
    }
    #[test]
    fn leveraged_nav_down_no_liquidation() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        let asset_id = env.register(mock_rwa::MockRwa, (admin.clone(),));
        let asset = mock_rwa::MockRwaClient::new(&env, &asset_id);
        asset.faucet_mint(&user, &10_000_000_000);
        let id = env.register(LeveragedToken, (admin.clone(), asset_id.clone(), 20_000i128, 82i128));
        let c = LeveragedTokenClient::new(&env, &id);
        let shares = c.deposit_leveraged(&user, &1_000_000_000);
        c.set_nav_price(&9_000_000); // NAV -10% -> 2x price -20%
        assert_eq!(c.rebalance(), 8_000_000);
        assert_eq!(c.redeem_leveraged(&user, &shares), 800_000_000);
    }
}
