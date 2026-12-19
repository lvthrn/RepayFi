// Soroban vault: mock-RWA deposit accounting, share NAV, points, and a
// SEP-41 interface over the share balance so shares are liquid: they can be
// transferred, approved, and pulled by the margin contract as collateral.
// Testnet demo only. The underlying asset leg (mock RWA in/out) is still
// accounting-only; wiring a real SEP-41 asset transfer into deposit/withdraw
// is the next step. `accrue_yield` is a mock oracle hook for the demo and
// must be removed or admin-gated before any mainnet use.
#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, token, Address, Env, String};

/// NAV per share is scaled by this factor (1.0 share = 10_000_000).
pub const NAV_SCALE: i128 = 10_000_000;

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Asset,
    TotalAssets,
    TotalShares,
    Balance(Address),
    Points(Address),
    // SEP-41 allowance: (amount, expiration_ledger) per (owner, spender).
    Allowance(Address, Address),
}

#[contract]
pub struct Vault;

#[contractimpl]
impl Vault {
    /// Set underlying SEP-41 RWA asset once. After this, deposit pulls
    /// asset user->vault and withdraw sends asset vault->user for real.
    pub fn initialize(env: Env, asset: Address) {
        assert!(!env.storage().instance().has(&DataKey::Asset), "already initialized");
        env.storage().instance().set(&DataKey::Asset, &asset);
    }
    pub fn asset(env: Env) -> Option<Address> { env.storage().instance().get(&DataKey::Asset) }

    /// Deposit `amount` of mock RWA, mint shares at current NAV.
    /// First deposit mints 1:1. Returns shares minted.
    pub fn deposit(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        assert!(amount > 0, "amount must be positive");
        let total_assets = Self::total_assets(env.clone());
        let total_shares = Self::total_shares(env.clone());
        let shares = if total_shares == 0 || total_assets == 0 {
            amount
        } else {
            amount * total_shares / total_assets
        };
        assert!(shares > 0, "deposit too small for current NAV");
        if let Some(asset) = Self::asset(env.clone()) {
            token::Client::new(&env, &asset).transfer(&user, &env.current_contract_address(), &amount);
        }
        env.storage()
            .instance()
            .set(&DataKey::TotalAssets, &(total_assets + amount));
        env.storage()
            .instance()
            .set(&DataKey::TotalShares, &(total_shares + shares));
        let bal = Self::balance(env.clone(), user.clone());
        env.storage()
            .persistent()
            .set(&DataKey::Balance(user.clone()), &(bal + shares));
        // Points: 1 per unit deposited. Leaderboard tracking only,
        // no token promise (see README).
        let pts = Self::points(env.clone(), user.clone());
        env.storage()
            .persistent()
            .set(&DataKey::Points(user), &(pts + amount));
        shares
    }

    /// Burn `shares`, return mock RWA at current NAV. Returns amount out.
    pub fn withdraw(env: Env, user: Address, shares: i128) -> i128 {
        user.require_auth();
        assert!(shares > 0, "shares must be positive");
        let bal = Self::balance(env.clone(), user.clone());
        assert!(bal >= shares, "insufficient share balance");
        let total_assets = Self::total_assets(env.clone());
        let total_shares = Self::total_shares(env.clone());
        assert!(total_shares > 0, "vault is empty");
        let amount = shares * total_assets / total_shares;
        if let Some(asset) = Self::asset(env.clone()) {
            token::Client::new(&env, &asset).transfer(&env.current_contract_address(), &user, &amount);
        }
        env.storage()
            .instance()
            .set(&DataKey::TotalAssets, &(total_assets - amount));
        env.storage()
            .instance()
            .set(&DataKey::TotalShares, &(total_shares - shares));
        env.storage()
            .persistent()
            .set(&DataKey::Balance(user), &(bal - shares));
        amount
    }

    /// Mock yield accrual for the testnet demo: raises NAV for all holders.
    /// NOT for mainnet as-is.
    pub fn accrue_yield(env: Env, amount: i128) -> i128 {
        assert!(amount > 0, "amount must be positive");
        let total_assets = Self::total_assets(env.clone()) + amount;
        env.storage()
            .instance()
            .set(&DataKey::TotalAssets, &total_assets);
        total_assets
    }

    /// NAV per share, scaled by NAV_SCALE. Empty vault reports par (1.0).
    pub fn nav(env: Env) -> i128 {
        let total_shares = Self::total_shares(env.clone());
        if total_shares == 0 {
            return NAV_SCALE;
        }
        Self::total_assets(env) * NAV_SCALE / total_shares
    }

    pub fn balance(env: Env, user: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Balance(user))
            .unwrap_or(0)
    }

    pub fn points(env: Env, user: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Points(user))
            .unwrap_or(0)
    }

    pub fn total_assets(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::TotalAssets)
            .unwrap_or(0)
    }

    pub fn total_shares(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::TotalShares)
            .unwrap_or(0)
    }

    // ---- SEP-41 share token interface ----
    // Shares are the liquid claim on the vault: transferable between users
    // and pullable by the margin contract via allowance, which is what makes
    // "deposit RWA, stay liquid, borrow against it" real instead of a ledger
    // entry only this contract can see.

    pub fn decimals(_env: Env) -> u32 {
        7
    }

    pub fn name(env: Env) -> String {
        String::from_str(&env, "Vault RWA Share")
    }

    pub fn symbol(env: Env) -> String {
        String::from_str(&env, "vRWA")
    }

    pub fn allowance(env: Env, from: Address, spender: Address) -> i128 {
        let (amount, expiration): (i128, u32) = env
            .storage()
            .persistent()
            .get(&DataKey::Allowance(from, spender))
            .unwrap_or((0, 0));
        if expiration < env.ledger().sequence() {
            0
        } else {
            amount
        }
    }

    pub fn approve(env: Env, from: Address, spender: Address, amount: i128, expiration_ledger: u32) {
        from.require_auth();
        assert!(amount >= 0, "amount must not be negative");
        if amount > 0 {
            assert!(
                expiration_ledger >= env.ledger().sequence(),
                "expiration ledger in the past"
            );
        }
        env.storage().persistent().set(
            &DataKey::Allowance(from.clone(), spender.clone()),
            &(amount, expiration_ledger),
        );
        env.events()
            .publish((symbol_short!("approve"), from, spender), amount);
    }

    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        Self::move_shares(&env, &from, &to, amount);
    }

    pub fn transfer_from(env: Env, spender: Address, from: Address, to: Address, amount: i128) {
        spender.require_auth();
        Self::spend_allowance(&env, &from, &spender, amount);
        Self::move_shares(&env, &from, &to, amount);
    }

    /// SEP-41 burn: destroys shares without redeeming assets, so the value
    /// accrues to remaining holders (NAV rises). Redeeming for assets is
    /// `withdraw`, not `burn`.
    pub fn burn(env: Env, from: Address, amount: i128) {
        from.require_auth();
        Self::destroy_shares(&env, &from, amount);
    }

    pub fn burn_from(env: Env, spender: Address, from: Address, amount: i128) {
        spender.require_auth();
        Self::spend_allowance(&env, &from, &spender, amount);
        Self::destroy_shares(&env, &from, amount);
    }

    fn move_shares(env: &Env, from: &Address, to: &Address, amount: i128) {
        assert!(amount >= 0, "amount must not be negative");
        let from_bal = Self::balance(env.clone(), from.clone());
        assert!(from_bal >= amount, "insufficient share balance");
        if from == to || amount == 0 {
            return;
        }
        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &(from_bal - amount));
        let to_bal = Self::balance(env.clone(), to.clone());
        env.storage()
            .persistent()
            .set(&DataKey::Balance(to.clone()), &(to_bal + amount));
        env.events()
            .publish((symbol_short!("transfer"), from.clone(), to.clone()), amount);
    }

    fn destroy_shares(env: &Env, from: &Address, amount: i128) {
        assert!(amount >= 0, "amount must not be negative");
        let bal = Self::balance(env.clone(), from.clone());
        assert!(bal >= amount, "insufficient share balance");
        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &(bal - amount));
        let total = Self::total_shares(env.clone());
        env.storage()
            .instance()
            .set(&DataKey::TotalShares, &(total - amount));
        env.events()
            .publish((symbol_short!("burn"), from.clone()), amount);
    }

    fn spend_allowance(env: &Env, from: &Address, spender: &Address, amount: i128) {
        assert!(amount >= 0, "amount must not be negative");
        let key = DataKey::Allowance(from.clone(), spender.clone());
        let (allowed, expiration): (i128, u32) = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or((0, 0));
        assert!(
            expiration >= env.ledger().sequence(),
            "allowance expired"
        );
        assert!(allowed >= amount, "insufficient allowance");
        env.storage()
            .persistent()
            .set(&key, &(allowed - amount, expiration));
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    fn setup() -> (Env, VaultClient<'static>, Address, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register(Vault, ());
        let client = VaultClient::new(&env, &id);
        let alice = Address::generate(&env);
        let bob = Address::generate(&env);
        (env, client, alice, bob)
    }

    #[test]
    fn first_deposit_mints_one_to_one_and_points() {
        let (_env, client, alice, _bob) = setup();
        assert_eq!(client.deposit(&alice, &1_000), 1_000);
        assert_eq!(client.balance(&alice), 1_000);
        assert_eq!(client.points(&alice), 1_000);
        assert_eq!(client.nav(), NAV_SCALE);
    }

    #[test]
    fn yield_raises_nav_and_late_deposit_gets_fewer_shares() {
        let (_env, client, alice, bob) = setup();
        client.deposit(&alice, &1_000);
        client.accrue_yield(&100); // +10% NAV
        assert_eq!(client.nav(), NAV_SCALE * 11 / 10);
        // Bob deposits the same 1_000 at the higher NAV: fewer shares.
        assert_eq!(client.deposit(&bob, &1_000), 909);
        // Alice exits whole position: 1_000 shares of 1_909 total,
        // assets 2_100 -> 1_100 (her principal + all the yield).
        assert_eq!(client.withdraw(&alice, &1_000), 1_100);
        assert_eq!(client.balance(&alice), 0);
    }

    #[test]
    #[should_panic(expected = "insufficient share balance")]
    fn withdraw_more_than_balance_panics() {
        let (_env, client, alice, _bob) = setup();
        client.deposit(&alice, &100);
        client.withdraw(&alice, &101);
    }

    #[test]
    fn sep41_metadata_and_transfer_moves_shares() {
        let (_env, client, alice, bob) = setup();
        assert_eq!(client.decimals(), 7);
        assert_eq!(client.symbol(), String::from_str(&_env, "vRWA"));
        client.deposit(&alice, &1_000);
        client.transfer(&alice, &bob, &400);
        assert_eq!(client.balance(&alice), 600);
        assert_eq!(client.balance(&bob), 400);
        // Transferred shares redeem at NAV like deposited ones: Bob never
        // deposited, but his 400 shares are a real claim on the vault.
        assert_eq!(client.withdraw(&bob, &400), 400);
        assert_eq!(client.total_shares(), 600);
    }

    #[test]
    fn approve_then_transfer_from_spends_allowance() {
        let (env, client, alice, bob) = setup();
        let margin = Address::generate(&env);
        client.deposit(&alice, &1_000);
        let expiry = env.ledger().sequence() + 100;
        client.approve(&alice, &margin, &700, &expiry);
        assert_eq!(client.allowance(&alice, &margin), 700);
        // Margin contract pulls 500 of Alice's shares as collateral.
        client.transfer_from(&margin, &alice, &bob, &500);
        assert_eq!(client.allowance(&alice, &margin), 200);
        assert_eq!(client.balance(&alice), 500);
        assert_eq!(client.balance(&bob), 500);
    }

    #[test]
    #[should_panic(expected = "insufficient allowance")]
    fn transfer_from_beyond_allowance_panics() {
        let (env, client, alice, bob) = setup();
        let margin = Address::generate(&env);
        client.deposit(&alice, &1_000);
        let expiry = env.ledger().sequence() + 100;
        client.approve(&alice, &margin, &100, &expiry);
        client.transfer_from(&margin, &alice, &bob, &101);
    }

    #[test]
    fn burn_raises_nav_for_remaining_holders() {
        let (_env, client, alice, bob) = setup();
        client.deposit(&alice, &1_000);
        client.deposit(&bob, &1_000);
        client.burn(&alice, &500);
        assert_eq!(client.total_shares(), 1_500);
        assert_eq!(client.total_assets(), 2_000);
        // Bob's 1_000 shares now claim 2/3 of 2_000 assets.
        assert_eq!(client.withdraw(&bob, &1_000), 1_333);
    }

    #[test]
    fn deposit_pulls_real_sep41_asset_and_withdraw_returns_it() {
        let (env, client, alice, _bob) = setup();
        let admin = Address::generate(&env);
        let asset_id = env.register(mock_rwa::MockRwa, ());
        let asset = mock_rwa::MockRwaClient::new(&env, &asset_id);
        asset.initialize(&admin);
        asset.mint(&alice, &1_000);
        client.initialize(&asset_id);
        assert_eq!(client.deposit(&alice, &600), 600);
        assert_eq!(asset.balance(&alice), 400);
        assert_eq!(asset.balance(&client.address), 600);
        assert_eq!(client.withdraw(&alice, &600), 600);
        assert_eq!(asset.balance(&alice), 1_000);
        assert_eq!(asset.balance(&client.address), 0);
    }
}
