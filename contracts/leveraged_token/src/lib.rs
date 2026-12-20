// xvRWA leveraged token, unliquidable leveraged token, testnet demo.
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
    LevBalance(u32, Address), FundBalance(u32, Address), FundEpoch, FundZeroSince, Epoch, LastNavSet, FloorSince,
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
        s.set(&DataKey::Epoch, &0u32);
        s.set(&DataKey::LastNavSet, &env.ledger().timestamp());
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
    pub fn epoch(env: Env) -> u32 { env.storage().instance().get(&DataKey::Epoch).unwrap_or(0) }
    pub fn lev_balance(env: Env, user: Address) -> i128 {
        let e = Self::epoch(env.clone());
        env.storage().persistent().get(&DataKey::LevBalance(e, user)).unwrap_or(0)
    }
    pub fn lev_claim(env: Env) -> i128 { Self::get(&env, &DataKey::LevTotal) * Self::lev_price(env) / SCALE }
    pub fn fund_claim(env: Env) -> i128 { Self::get(&env, &DataKey::FundTotal) * Self::fund_price(env) / SCALE }
    pub fn fund_epoch(env: Env) -> u32 { env.storage().instance().get(&DataKey::FundEpoch).unwrap_or(0) }
    pub fn fund_balance(env: Env, user: Address) -> i128 {
        let e = Self::fund_epoch(env.clone());
        env.storage().persistent().get(&DataKey::FundBalance(e, user)).unwrap_or(0)
    }
    pub fn balance(env: Env, user: Address) -> i128 { Self::lev_balance(env, user) }
    pub fn decimals(_env: Env) -> u32 { 7 }
    pub fn name(env: Env) -> String {
        if Self::leverage_bps(env.clone()) == 20_000 { String::from_str(&env, "2x vRWA") } else { String::from_str(&env, "3x vRWA") }
    }
    pub fn symbol(env: Env) -> String {
        if Self::leverage_bps(env.clone()) == 20_000 { String::from_str(&env, "2xvRWA") } else { String::from_str(&env, "3xvRWA") }
    }

    /// Admin mock-oracle NAV update: 24h cooldown, max 5% move,
    /// same pattern as reUSD. First set after deploy is free.
    pub fn set_nav_price(env: Env, price_e7: i128) {
        Self::admin(env.clone()).require_auth();
        assert!(price_e7 > 0, "price must be positive");
        let prev = Self::nav_price(env.clone());
        let prev_ts: u64 = env.storage().instance().get(&DataKey::LastNavSet).unwrap_or(0);
        // No free first set: constructor stamps LastNavSet, every
        // update including the first obeys cooldown + 5% band.
        assert!(env.ledger().timestamp() >= prev_ts + 86_400, "NAV cooldown 24h");
        let diff = if price_e7 > prev { price_e7 - prev } else { prev - price_e7 };
        assert!(diff * 10_000 <= prev * 500, "NAV move above 5%");
        Self::set(&env, &DataKey::NavPrice, price_e7);
        env.storage().instance().set(&DataKey::LastNavSet, &env.ledger().timestamp());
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
        // Funding: ONE transfer number. Drag from leveraged claim
        // equals credit to funding claim exactly. No leveraged or
        // no funding holders -> drag is zero, nothing created.
        let now = env.ledger().sequence();
        let last_ledger: u32 = env.storage().instance().get(&DataKey::LastLedger).unwrap_or(now);
        let dt = (now - last_ledger) as i128;
        let lev_total = Self::get(&env, &DataKey::LevTotal);
        let fund_total = Self::get(&env, &DataKey::FundTotal);
        let mut advance_ledger = true;
        if dt > 0 && lev_total > 0 && fund_total > 0 && lev > 0 {
            let lev_claim = lev_total * lev / SCALE;
            let drag_total = lev_claim * Self::funding_bps(env.clone()) * dt / (10_000 * 6_307_200);
            if drag_total == 0 {
                // Do not advance LastLedger: small accrual keeps
                // accumulating instead of truncating to zero forever.
                advance_ledger = false;
            } else {
                lev -= drag_total * SCALE / lev_total;
                let fund = Self::fund_price(env.clone()) + drag_total * SCALE / fund_total;
                Self::set(&env, &DataKey::FundPrice, fund);
            }
        }
        // Residual funding claim (residual split): fund claim is
        // pool minus lev claim. Leveraged gains are paid by the
        // funding side shrinking, losses accrue to it. Total
        // claims always equal pool exactly, solvency by
        // construction, upside actually payable.
        let pool = Self::pool(env.clone());
        if lev_total > 0 && fund_total > 0 {
            let max_lev_claim = pool; // fund claim floors at zero
            let lev_claim = lev_total * lev / SCALE;
            if lev_claim > max_lev_claim {
                lev = max_lev_claim * SCALE / lev_total;
            }
            let lev_claim = lev_total * lev / SCALE;
            let fund_claim = (pool - lev_claim).max(0);
            let fp = fund_claim * SCALE / fund_total;
            Self::set(&env, &DataKey::FundPrice, fp);
            if fp == 0 {
                let zs: u64 = env.storage().instance().get(&DataKey::FundZeroSince).unwrap_or(0);
                if zs == 0 { env.storage().instance().set(&DataKey::FundZeroSince, &env.ledger().timestamp()); }
            } else {
                env.storage().instance().set(&DataKey::FundZeroSince, &0u64);
            }
        }
        // Floor at 1% of par: rebalance stops, epoch can reset
        // after 24h grace so holders can redeem at floor first.
        if lev < SCALE / 100 {
            lev = SCALE / 100;
            let fs: u64 = env.storage().instance().get(&DataKey::FloorSince).unwrap_or(0);
            if fs == 0 {
                env.storage().instance().set(&DataKey::FloorSince, &env.ledger().timestamp());
            }
        } else {
            env.storage().instance().set(&DataKey::FloorSince, &0u64);
        }
        Self::set(&env, &DataKey::LevPrice, lev);
        Self::set(&env, &DataKey::LastNav, nav);
        if advance_ledger {
            env.storage().instance().set(&DataKey::LastLedger, &now);
        }
        lev
    }

    /// Close a floored epoch: old shares stay redeemable only
    /// before reset at floor price; new epoch starts at par.
    pub fn reset_epoch(env: Env) -> u32 {
        assert!(Self::lev_price(env.clone()) <= SCALE / 100, "epoch not floored");
        let fs: u64 = env.storage().instance().get(&DataKey::FloorSince).unwrap_or(0);
        assert!(fs > 0 && env.ledger().timestamp() >= fs + 86_400,
            "reset grace 24h: holders redeem at floor first");
        let e = Self::epoch(env.clone()) + 1;
        env.storage().instance().set(&DataKey::Epoch, &e);
        Self::set(&env, &DataKey::LevPrice, SCALE);
        Self::set(&env, &DataKey::LevTotal, 0);
        Self::set(&env, &DataKey::LastNav, Self::nav_price(env.clone()));
        env.storage().instance().set(&DataKey::FloorSince, &0u64);
        e
    }

    /// Permissionless non-reverting stamp: starts fund-zero grace
    /// clock. Call rebalance() or this before deposit_funding at
    /// fund_price 0, otherwise deposit reverts and stamp rolls back.
    pub fn stamp_fund_zero(env: Env) -> u64 {
        Self::rebalance(env.clone());
        env.storage().instance().get(&DataKey::FundZeroSince).unwrap_or(0)
    }

    pub fn deposit_leveraged(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        assert!(amount > 0, "amount must be positive");
        Self::rebalance(env.clone());
        let price = Self::lev_price(env.clone());
        assert!(price > SCALE / 100, "epoch floored, deposit closed until reset");
        let shares = amount * SCALE / price;
        assert!(shares > 0, "deposit too small");
        // Bank-run guard: leveraged claim capped by funding backing.
        // leveraged <= funding / (leverage - 1). 3x: funding 200
        // supports leveraged 100, no more.
        let lev_bps = Self::leverage_bps(env.clone());
        let max_lev_claim = Self::fund_claim(env.clone()) * 10_000 / (lev_bps - 10_000);
        assert!(Self::lev_claim(env.clone()) + amount <= max_lev_claim,
            "leveraged deposit exceeds funding backing");
        token::Client::new(&env, &Self::asset(env.clone()))
            .transfer(&user, &env.current_contract_address(), &amount);
        Self::set(&env, &DataKey::Pool, Self::pool(env.clone()) + amount);
        Self::set(&env, &DataKey::LevTotal, Self::get(&env, &DataKey::LevTotal) + shares);
        let bal = Self::lev_balance(env.clone(), user.clone());
        env.storage().persistent().set(&DataKey::LevBalance(Self::epoch(env.clone()), user.clone()), &(bal + shares));
        env.storage().persistent().extend_ttl(&DataKey::LevBalance(Self::epoch(env.clone()), user), 100_000, 200_000);
        shares
    }

    pub fn deposit_funding(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        assert!(amount > 0, "amount must be positive");
        Self::rebalance(env.clone());
        let price = Self::fund_price(env.clone());
        // Fund price 0: old fund claim is worth zero, reset old
        // shares via fund epoch so top-up is not diluted to
        // wiped-out funders. Mint at par in the new epoch.
        if price == 0 && Self::get(&env, &DataKey::FundTotal) > 0 {
            // Grace 24h at zero price: old funders keep recovery
            // option if NAV falls back, no 1-stroop epoch grab.
            let zs: u64 = env.storage().instance().get(&DataKey::FundZeroSince).unwrap_or(0);
            assert!(zs > 0 && env.ledger().timestamp() >= zs + 86_400,
                "fund epoch reset grace 24h");
            let e = Self::fund_epoch(env.clone()) + 1;
            env.storage().instance().set(&DataKey::FundEpoch, &e);
            Self::set(&env, &DataKey::FundTotal, 0);
            Self::set(&env, &DataKey::FundPrice, SCALE);
            env.storage().instance().set(&DataKey::FundZeroSince, &0u64);
        }
        let price = Self::fund_price(env.clone());
        let shares = amount * SCALE / price;
        assert!(shares > 0, "deposit too small");
        token::Client::new(&env, &Self::asset(env.clone()))
            .transfer(&user, &env.current_contract_address(), &amount);
        Self::set(&env, &DataKey::Pool, Self::pool(env.clone()) + amount);
        Self::set(&env, &DataKey::FundTotal, Self::get(&env, &DataKey::FundTotal) + shares);
        let bal = Self::fund_balance(env.clone(), user.clone());
        env.storage().persistent().set(&DataKey::FundBalance(Self::fund_epoch(env.clone()), user.clone()), &(bal + shares));
        env.storage().persistent().extend_ttl(&DataKey::FundBalance(Self::fund_epoch(env.clone()), user), 100_000, 200_000);
        shares
    }

    pub fn redeem_leveraged(env: Env, user: Address, shares: i128, min_out: i128) -> i128 {
        user.require_auth();
        assert!(shares > 0, "shares must be positive");
        let bal = Self::lev_balance(env.clone(), user.clone());
        assert!(bal >= shares, "insufficient xvRWA balance");
        Self::rebalance(env.clone());
        let mut amount = shares * Self::lev_price(env.clone()) / SCALE;
        let pool = Self::pool(env.clone());
        if amount > pool { amount = pool; }
        assert!(amount >= min_out, "redeem below min_out");
        env.storage().persistent().set(&DataKey::LevBalance(Self::epoch(env.clone()), user.clone()), &(bal - shares));
        Self::set(&env, &DataKey::LevTotal, Self::get(&env, &DataKey::LevTotal) - shares);
        Self::set(&env, &DataKey::Pool, pool - amount);
        if amount > 0 {
            token::Client::new(&env, &Self::asset(env.clone()))
                .transfer(&env.current_contract_address(), &user, &amount);
        }
        amount
    }

    pub fn redeem_funding(env: Env, user: Address, shares: i128, min_out: i128) -> i128 {
        user.require_auth();
        assert!(shares > 0, "shares must be positive");
        let bal = Self::fund_balance(env.clone(), user.clone());
        assert!(bal >= shares, "insufficient funding balance");
        Self::rebalance(env.clone());
        let mut amount = shares * Self::fund_price(env.clone()) / SCALE;
        let pool = Self::pool(env.clone());
        // Funding locked to backing: only excess above
        // lev_claim * (leverage - 1) may leave.
        let lev_bps = Self::leverage_bps(env.clone());
        let backing = Self::lev_claim(env.clone()) * (lev_bps - 10_000) / 10_000;
        let excess = (Self::fund_claim(env.clone()) - backing).max(0);
        if amount > excess { amount = excess; }
        assert!(amount >= min_out, "redeem below min_out");
        // Burn shares proportional to payout, not all requested:
        // backing left behind keeps an owner, bank run stays shut.
        let price = Self::fund_price(env.clone());
        let burned = if price == 0 { 0 } else { ((amount * SCALE + price - 1) / price).min(shares) };
        env.storage().persistent().set(&DataKey::FundBalance(Self::fund_epoch(env.clone()), user.clone()), &(bal - burned));
        Self::set(&env, &DataKey::FundTotal, Self::get(&env, &DataKey::FundTotal) - burned);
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
        env.storage().persistent().set(&DataKey::LevBalance(Self::epoch(env.clone()), from), &(bal - amount));
        let tb = Self::lev_balance(env.clone(), to.clone());
        env.storage().persistent().set(&DataKey::LevBalance(Self::epoch(env.clone()), to.clone()), &(tb + amount));
        env.storage().persistent().extend_ttl(&DataKey::LevBalance(Self::epoch(env.clone()), to), 100_000, 200_000);
    }
    pub fn extend_ttl(env: Env) { env.storage().instance().extend_ttl(100_000, 200_000); }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::{Address as _, Ledger as _};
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
        // NAV +5% twice with 24h cooldown -> about +10.25%, 3x price about +30%
        env.ledger().set_timestamp(1_000_000);
        c.set_nav_price(&10_500_000);
        env.ledger().set_timestamp(1_000_000 + 86_400);
        c.set_nav_price(&11_000_000);
        let price = c.rebalance();
assert!(price > 12_900_000 && price <= 13_100_000);
        let out = c.redeem_leveraged(&user, &shares, &1_290_000_000);
        assert!(out > 1_290_000_000 && out <= 1_310_000_000);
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
        c.deposit_funding(&user, &1_000_000_000);
        let shares = c.deposit_leveraged(&user, &1_000_000_000);
        env.ledger().set_timestamp(1_000_000);
        c.set_nav_price(&9_500_000); // NAV -5% -> 2x price -10%
        assert_eq!(c.rebalance(), 9_000_000);
        assert_eq!(c.redeem_leveraged(&user, &shares, &900_000_000), 900_000_000);
    }
    #[test]
    #[should_panic(expected = "leveraged deposit exceeds funding backing")]
    fn bank_run_ratio_cap() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        let asset_id = env.register(mock_rwa::MockRwa, (admin.clone(),));
        let asset = mock_rwa::MockRwaClient::new(&env, &asset_id);
        asset.faucet_mint(&user, &10_000_000_000);
        let id = env.register(LeveragedToken, (admin.clone(), asset_id.clone(), 30_000i128, 82i128));
        let c = LeveragedTokenClient::new(&env, &id);
        c.deposit_funding(&user, &2_000_000_000);
        c.deposit_leveraged(&user, &1_000_000_000);
        c.deposit_leveraged(&user, &1); // over ratio: rejected
    }
    #[test]
    #[should_panic(expected = "NAV cooldown 24h")]
    fn nav_cooldown() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let asset_id = env.register(mock_rwa::MockRwa, (admin.clone(),));
        let id = env.register(LeveragedToken, (admin.clone(), asset_id.clone(), 20_000i128, 82i128));
        let c = LeveragedTokenClient::new(&env, &id);
        env.ledger().set_timestamp(1_000_000);
        c.set_nav_price(&10_500_000);
        c.set_nav_price(&11_000_000); // same ledger: rejected
    }
    #[test]
    fn funding_excess_zero_at_inception() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        let asset_id = env.register(mock_rwa::MockRwa, (admin.clone(),));
        let asset = mock_rwa::MockRwaClient::new(&env, &asset_id);
        asset.faucet_mint(&user, &10_000_000_000);
        let id = env.register(LeveragedToken, (admin.clone(), asset_id.clone(), 30_000i128, 82i128));
        let c = LeveragedTokenClient::new(&env, &id);
        let fshares = c.deposit_funding(&user, &2_000_000_000);
        c.deposit_leveraged(&user, &1_000_000_000);
        // inception excess must be 0: funding cannot pull backing
        assert_eq!(c.redeem_funding(&user, &fshares, &0), 0);
    }
    #[test]
    fn solvency_cap_claims_never_exceed_pool() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        let asset_id = env.register(mock_rwa::MockRwa, (admin.clone(),));
        let asset = mock_rwa::MockRwaClient::new(&env, &asset_id);
        asset.faucet_mint(&user, &10_000_000_000);
        let id = env.register(LeveragedToken, (admin.clone(), asset_id.clone(), 30_000i128, 82i128));
        let c = LeveragedTokenClient::new(&env, &id);
        c.deposit_funding(&user, &2_000_000_000);
        c.deposit_leveraged(&user, &1_000_000_000);
        env.ledger().set_timestamp(1_000_000);
        c.set_nav_price(&10_500_000); // NAV +5%, uncapped claim 315 over pool 300
        c.rebalance();
        assert!(c.lev_claim() + c.fund_claim() <= c.pool());
    }
}
