// Soroban margin account: health factor, self-repayment toggle, and real
// Blend cross-contract borrow. open_blend pulls collateral into this
// contract, then calls Blend pool submit (supply_collateral + borrow) with
// this contract as from/spender/to, so the Blend position belongs to the
// margin contract, not the user wallet. `apply_pnl` is an admin oracle mark
// for the demo and must be replaced by real oracle pricing before mainnet.
#![no_std]
use soroban_sdk::{auth::{ContractContext, InvokerContractAuthEntry, SubContractInvocation}, contract, contractclient, contractimpl, contracttype, symbol_short, token, vec, Address, Env, IntoVal, Map, Vec};

// Blend pool submit interface (request_type: 2 supply_collateral,
// 3 withdraw_collateral, 4 borrow, 5 repay).
#[contracttype] #[derive(Clone)]
pub struct BlendRequest { pub request_type: u32, pub address: Address, pub amount: i128 }
#[contracttype] #[derive(Clone)]
pub struct BlendPositions { pub collateral: Map<u32, i128>, pub liabilities: Map<u32, i128>, pub supply: Map<u32, i128> }
#[contractclient(name = "BlendPoolClient")]
pub trait BlendPoolTrait {
    fn submit(env: Env, from: Address, spender: Address, to: Address, requests: Vec<BlendRequest>) -> BlendPositions;
}

/// Health factor is scaled by this factor (1.0 = 10_000_000 = liquidation line).
pub const HF_SCALE: i128 = 10_000_000;
/// Liquidation factor for stable/RWA collateral: 90% of position value
/// counts toward covering debt. Low-volatility T-bill/stable-LP collateral
/// justifies a higher factor than volatile LP; revisit with real oracle data.
pub const LIQUIDATION_FACTOR_BPS: i128 = 9_000;
/// Leverage cap: 4x (Edge vault ceiling; allocator caps match).
pub const MAX_LEVERAGE_BPS: u32 = 40_000;

#[contracttype]
#[derive(Clone)]
pub struct Position {
    /// Equity the user put in.
    pub collateral: i128,
    /// Borrowed amount (Blend USDC in the full build).
    pub debt: i128,
    /// Current marked value of everything the position holds
    /// (collateral + borrowed, re-deployed into PT/LP).
    pub value: i128,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    BlendPool,
    CollateralAsset,
    BorrowAsset,
    Position(Address),
    SelfRepay(Address),
    Factor(Address),
    Price(Address),
    Proceeds(Address),
    PriceTs(Address),
    TotalProceeds,
}

#[contract]
pub struct Margin;

#[contractimpl]
impl Margin {
    pub fn __constructor(env: Env, admin: Address, blend_pool: Address, collateral_asset: Address, borrow_asset: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::BlendPool, &blend_pool);
        env.storage().instance().set(&DataKey::CollateralAsset, &collateral_asset);
        env.storage().instance().set(&DataKey::BorrowAsset, &borrow_asset);
    }
    pub fn blend_pool(env: Env) -> Address { env.storage().instance().get(&DataKey::BlendPool).expect("not initialized") }
    pub fn collateral_asset(env: Env) -> Address { env.storage().instance().get(&DataKey::CollateralAsset).expect("not initialized") }
    pub fn borrow_asset(env: Env) -> Address { env.storage().instance().get(&DataKey::BorrowAsset).expect("not initialized") }

    // Authorize Blend to pull `amount` of `asset` from this contract.
    fn authorize_pool_pull(env: &Env, asset: Address, amount: i128) {
        let me = env.current_contract_address();
        env.authorize_as_current_contract(vec![env,
            InvokerContractAuthEntry::Contract(SubContractInvocation {
                context: ContractContext {
                    contract: asset,
                    fn_name: symbol_short!("transfer"),
                    args: vec![env, me.clone().into_val(env), Self::blend_pool(env.clone()).into_val(env), amount.into_val(env)],
                },
                sub_invocations: vec![env],
            }),
        ]);
    }
    // Real Blend borrow: pull collateral user->margin, supply it to Blend and
    // borrow against it in one submit, position owned by this contract.
    // Borrowed asset lands in this contract for strategy deployment.
    pub fn open_blend(env: Env, user: Address, collateral: i128, leverage_bps: u32) -> i128 {
        user.require_auth();
        assert!(collateral > 0, "collateral must be positive");
        assert!((10_000..=MAX_LEVERAGE_BPS).contains(&leverage_bps), "leverage out of range 1x-4x");
        assert!(Self::position(env.clone(), user.clone()).is_none(), "position already open");
        let debt = collateral * Self::price_of(env.clone(), Self::collateral_asset(env.clone())) / Self::price_of(env.clone(), Self::borrow_asset(env.clone())) * (leverage_bps as i128 - 10_000) / 10_000;
        token::Client::new(&env, &Self::collateral_asset(env.clone()))
            .transfer(&user, &env.current_contract_address(), &collateral);
        if debt > 0 {
            let pc = Self::price_of(env.clone(), Self::collateral_asset(env.clone()));
            let pb = Self::price_of(env.clone(), Self::borrow_asset(env.clone()));
            let coll_usd = collateral * pc / 10_000_000;
            let debt_usd = debt * pb / 10_000_000;
            assert!((coll_usd + debt_usd) * Self::position_factor(&env) / 10_000 * HF_SCALE / debt_usd.max(1) >= 12_500_000, "opening health factor below 1.25");
        }
        let me = env.current_contract_address();
        let requests = vec![&env,
            BlendRequest { request_type: 2, address: Self::collateral_asset(env.clone()), amount: collateral },
            BlendRequest { request_type: 4, address: Self::borrow_asset(env.clone()), amount: debt },
        ];
        Self::authorize_pool_pull(&env, Self::collateral_asset(env.clone()), collateral);
        BlendPoolClient::new(&env, &Self::blend_pool(env.clone()))
            .submit(&me, &me, &me, &requests);
        let pos = Position { collateral, debt, value: collateral + debt };
        env.storage().persistent().set(&DataKey::Position(user.clone()), &pos);
        Self::add_proceeds(&env, &user, debt);
        debt
    }

    // Re-borrow against margin freed by self-repayment, up to leverage cap.
    pub fn reborrow_blend(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        assert!(amount > 0, "amount must be positive");
        let mut pos = Self::position(env.clone(), user.clone()).expect("no position");
        let max_debt = pos.collateral * Self::price_of(env.clone(), Self::collateral_asset(env.clone())) / Self::price_of(env.clone(), Self::borrow_asset(env.clone())) * (MAX_LEVERAGE_BPS as i128 - 10_000) / 10_000;
        assert!(pos.debt + amount <= max_debt, "exceeds leverage cap");
        {
            let pc = Self::price_of(env.clone(), Self::collateral_asset(env.clone()));
            let pb = Self::price_of(env.clone(), Self::borrow_asset(env.clone()));
            let coll_usd = pos.collateral * pc / 10_000_000;
            let debt_usd = (pos.debt + amount) * pb / 10_000_000;
            let pnl = pos.value - pos.collateral - pos.debt;
            let value_usd = (coll_usd + debt_usd + pnl * pb / 10_000_000).max(0);
            assert!(value_usd * Self::position_factor(&env) / 10_000 * HF_SCALE / debt_usd.max(1) >= 12_500_000, "health factor below 1.25");
        }
        let me = env.current_contract_address();
        let requests = vec![&env,
            BlendRequest { request_type: 4, address: Self::borrow_asset(env.clone()), amount },
        ];
        BlendPoolClient::new(&env, &Self::blend_pool(env.clone()))
            .submit(&me, &me, &me, &requests);
        pos.debt += amount;
        pos.value += amount;
        env.storage().persistent().set(&DataKey::Position(user.clone()), &pos);
        Self::add_proceeds(&env, &user, amount);
        pos.debt
    }
    // Repay Blend debt only. Collateral stays in Blend so freed margin
    // accumulates for re-borrow; withdraw_collateral_blend is separate.
    pub fn repay_blend(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        assert!(amount > 0, "amount must be positive");
        let mut pos = Self::position(env.clone(), user.clone()).expect("no position");
        let repaid = amount.min(pos.debt);
        assert!(repaid > 0, "no debt to repay");
        let bal = token::Client::new(&env, &Self::borrow_asset(env.clone())).balance(&user);
        assert!(bal >= repaid,
            "insufficient BlendUSDC balance or missing trustline: add BlendUSDC trustline and fund wallet before repay");
        token::Client::new(&env, &Self::borrow_asset(env.clone()))
            .transfer(&user, &env.current_contract_address(), &repaid);
        let me = env.current_contract_address();
        let requests = vec![&env,
            BlendRequest { request_type: 5, address: Self::borrow_asset(env.clone()), amount: repaid },
        ];
        Self::authorize_pool_pull(&env, Self::borrow_asset(env.clone()), repaid);
        BlendPoolClient::new(&env, &Self::blend_pool(env.clone()))
            .submit(&me, &me, &me, &requests);
        pos.debt -= repaid;
        pos.value = (pos.value - repaid).max(0);
        env.storage().persistent().set(&DataKey::Position(user), &pos);
        repaid
    }
    // Withdraw collateral explicitly, keeping health factor >= 1.25.
    pub fn withdraw_collateral_blend(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        assert!(amount > 0, "amount must be positive");
        let mut pos = Self::position(env.clone(), user.clone()).expect("no position");
        assert!(amount <= pos.collateral, "exceeds collateral");
        if pos.debt > 0 {
            let pc = Self::price_of(env.clone(), Self::collateral_asset(env.clone()));
            let pb = Self::price_of(env.clone(), Self::borrow_asset(env.clone()));
            let coll_usd = (pos.collateral - amount) * pc / 10_000_000;
            let debt_usd = pos.debt * pb / 10_000_000;
            let pnl = pos.value - pos.collateral - pos.debt;
            let value_usd = (coll_usd + debt_usd + pnl * pb / 10_000_000).max(0);
            let hf_after = value_usd * Self::position_factor(&env) / 10_000 * HF_SCALE / debt_usd.max(1);
            assert!(hf_after >= 12_500_000, "health factor below 1.25");
        }
        let me = env.current_contract_address();
        let requests = vec![&env,
            BlendRequest { request_type: 3, address: Self::collateral_asset(env.clone()), amount },
        ];
        BlendPoolClient::new(&env, &Self::blend_pool(env.clone()))
            .submit(&me, &me, &me, &requests);
        token::Client::new(&env, &Self::collateral_asset(env.clone()))
            .transfer(&me, &user, &amount);
        pos.collateral -= amount;
        pos.value = (pos.value - amount).max(0);
        if pos.collateral == 0 && pos.debt == 0 {
            env.storage().persistent().remove(&DataKey::Position(user));
        } else {
            env.storage().persistent().set(&DataKey::Position(user), &pos);
        }
        amount
    }

    // Margin views: collateral value, liquidation value,
    // used margin, free margin, max additional re-borrow.
    pub fn margin_views(env: Env, user: Address) -> (i128, i128, i128, i128, i128) {
        let pos = Self::position(env.clone(), user).expect("no position");
        let collateral_value = pos.collateral * Self::price_of(env.clone(), Self::collateral_asset(env.clone())) / 10_000_000 * Self::position_factor(&env) / 10_000;
        let liquidation_value = collateral_value + pos.debt * Self::price_of(env.clone(), Self::borrow_asset(env.clone())) / 10_000_000 * Self::position_factor(&env) / 10_000;
        let used_margin = pos.debt * Self::price_of(env.clone(), Self::borrow_asset(env.clone())) / 10_000_000;
        let free_margin = collateral_value - used_margin;
        let max_debt = pos.collateral * Self::price_of(env.clone(), Self::collateral_asset(env.clone())) / Self::price_of(env.clone(), Self::borrow_asset(env.clone())) * (MAX_LEVERAGE_BPS as i128 - 10_000) / 10_000;
        let max_reborrow = (max_debt - pos.debt).max(0);
        (collateral_value, liquidation_value, used_margin, free_margin, max_reborrow)
    }
    // Flash action: open Blend position and set self-repayment in one tx.
    pub fn open_position(env: Env, user: Address, collateral: i128, leverage_bps: u32, self_repay_on: bool) -> i128 {
        let debt = Self::open_blend(env.clone(), user.clone(), collateral, leverage_bps);
        env.storage().persistent().set(&DataKey::SelfRepay(user), &self_repay_on);
        debt
    }

    // Per-asset liquidation factor: T-bill RWA 95%, XLM 75%, default 90%.
    pub fn set_factor(env: Env, asset: Address, factor_bps: i128) {
        Self::admin(env.clone()).require_auth();
        assert!((1_000..=9_800).contains(&factor_bps), "factor out of range");
        env.storage().persistent().set(&DataKey::Factor(asset), &factor_bps);
    }
    pub fn factor_of(env: Env, asset: Address) -> i128 {
        env.storage().persistent().get(&DataKey::Factor(asset)).unwrap_or(LIQUIDATION_FACTOR_BPS)
    }
    fn position_factor(env: &Env) -> i128 {
        Self::factor_of(env.clone(), Self::collateral_asset(env.clone()))
    }

    // One-click deposit flow: open if new, else top up collateral and
    // borrow more in the same Blend submit.
    pub fn open_or_topup(env: Env, user: Address, collateral: i128, leverage_bps: u32, self_repay_on: bool) -> i128 {
        assert!(collateral > 0, "collateral must be positive");
        assert!((10_000..=MAX_LEVERAGE_BPS).contains(&leverage_bps), "leverage out of range 1x-4x");
        env.storage().persistent().set(&DataKey::SelfRepay(user.clone()), &self_repay_on);
        if Self::position(env.clone(), user.clone()).is_none() {
            return Self::open_blend(env, user, collateral, leverage_bps);
        }
        user.require_auth();
        let debt = collateral * Self::price_of(env.clone(), Self::collateral_asset(env.clone())) / Self::price_of(env.clone(), Self::borrow_asset(env.clone())) * (leverage_bps as i128 - 10_000) / 10_000;
        // Topup HF guard: same 1.25 check as opening, on the
        // combined position after topup, before any transfer.
        {
            let pos = Self::position(env.clone(), user.clone()).unwrap();
            let pc = Self::price_of(env.clone(), Self::collateral_asset(env.clone()));
            let pb = Self::price_of(env.clone(), Self::borrow_asset(env.clone()));
            let coll_usd = (pos.collateral + collateral) * pc / 10_000_000;
            let debt_usd = (pos.debt + debt) * pb / 10_000_000;
            if debt_usd > 0 {
                let pnl = pos.value - pos.collateral - pos.debt;
                let value_usd = (coll_usd + debt_usd + pnl * pb / 10_000_000).max(0);
                assert!(value_usd * Self::position_factor(&env) / 10_000 * HF_SCALE / debt_usd.max(1) >= 12_500_000,
                    "topup health factor below 1.25");
            }
        }
        token::Client::new(&env, &Self::collateral_asset(env.clone()))
            .transfer(&user, &env.current_contract_address(), &collateral);
        let me = env.current_contract_address();
        let requests = vec![&env,
            BlendRequest { request_type: 2, address: Self::collateral_asset(env.clone()), amount: collateral },
            BlendRequest { request_type: 4, address: Self::borrow_asset(env.clone()), amount: debt },
        ];
        Self::authorize_pool_pull(&env, Self::collateral_asset(env.clone()), collateral);
        BlendPoolClient::new(&env, &Self::blend_pool(env.clone()))
            .submit(&me, &me, &me, &requests);
        let mut pos = Self::position(env.clone(), user.clone()).unwrap();
        pos.collateral += collateral;
        pos.debt += debt;
        pos.value += collateral + debt;
        env.storage().persistent().set(&DataKey::Position(user.clone()), &pos);
        Self::add_proceeds(&env, &user, debt);
        pos.debt
    }

    // Sleeve execution: deploy borrowed asset into Blend supply sleeve.
    pub fn deploy_sleeve(env: Env, amount: i128) -> i128 {
        Self::admin(env.clone()).require_auth();
        assert!(amount > 0, "amount must be positive");
        let me = env.current_contract_address();
        let bal = token::Client::new(&env, &Self::borrow_asset(env.clone())).balance(&me);
        let reserved: i128 = env.storage().instance().get(&DataKey::TotalProceeds).unwrap_or(0);
        assert!(amount <= bal - reserved, "sleeve cannot sweep unclaimed proceeds");
        let requests = vec![&env,
            BlendRequest { request_type: 0, address: Self::borrow_asset(env.clone()), amount },
        ];
        Self::authorize_pool_pull(&env, Self::borrow_asset(env.clone()), amount);
        BlendPoolClient::new(&env, &Self::blend_pool(env.clone()))
            .submit(&me, &me, &me, &requests);
        amount
    }
    // Partial liquidation: HF below 1, liquidator repays part of debt and
    // receives collateral worth repay + 5% discount from Blend.
    pub fn liquidate_blend(env: Env, liquidator: Address, user: Address, repay_amount: i128) -> i128 {
        liquidator.require_auth();
        assert!(repay_amount > 0, "amount must be positive");
        assert!(liquidator != user, "self-liquidation banned");
        assert!(Self::health_factor(env.clone(), user.clone()) < HF_SCALE, "position healthy");
        let mut pos = Self::position(env.clone(), user.clone()).expect("no position");
        let repaid = repay_amount.min(pos.debt / 2).max(1).min(pos.debt);
        let seized = (repaid * Self::price_of(env.clone(), Self::borrow_asset(env.clone())) * 10_500 / 10_000 / Self::price_of(env.clone(), Self::collateral_asset(env.clone()))).min(pos.collateral);
        token::Client::new(&env, &Self::borrow_asset(env.clone()))
            .transfer(&liquidator, &env.current_contract_address(), &repaid);
        let me = env.current_contract_address();
        let requests = vec![&env,
            BlendRequest { request_type: 5, address: Self::borrow_asset(env.clone()), amount: repaid },
            BlendRequest { request_type: 3, address: Self::collateral_asset(env.clone()), amount: seized },
        ];
        Self::authorize_pool_pull(&env, Self::borrow_asset(env.clone()), repaid);
        BlendPoolClient::new(&env, &Self::blend_pool(env.clone()))
            .submit(&me, &me, &me, &requests);
        token::Client::new(&env, &Self::collateral_asset(env.clone()))
            .transfer(&me, &liquidator, &seized);
        pos.debt -= repaid;
        pos.collateral -= seized;
        pos.value = (pos.value - repaid - seized).max(0);
        env.storage().persistent().set(&DataKey::Position(user), &pos);
        seized
    }

    pub fn set_price(env: Env, asset: Address, price_e7: i128) {
        Self::admin(env.clone()).require_auth();
        assert!(price_e7 >= 100_000 && price_e7 <= 1_000_000_000, "price out of absolute band 0.01-100");
        let prev: i128 = env.storage().persistent().get(&DataKey::Price(asset.clone())).unwrap_or(0);
        let prev_ts: u64 = env.storage().persistent().get(&DataKey::PriceTs(asset.clone())).unwrap_or(0);
        if prev > 0 {
            assert!(env.ledger().timestamp() >= prev_ts + 86_400, "price cooldown 24h");
            let diff = if price_e7 > prev { price_e7 - prev } else { prev - price_e7 };
            assert!(diff * 10_000 <= prev * 500, "price move above 5%");
        }
        env.storage().persistent().set(&DataKey::Price(asset.clone()), &price_e7);
        env.storage().persistent().set(&DataKey::PriceTs(asset), &env.ledger().timestamp());
    }
    pub fn price_of(env: Env, asset: Address) -> i128 {
        let ts: u64 = env.storage().persistent().get(&DataKey::PriceTs(asset.clone())).unwrap_or(0);
        assert!(ts == 0 || env.ledger().timestamp() <= ts + 7 * 86_400, "price stale");
        env.storage().persistent().get(&DataKey::Price(asset)).unwrap_or(10_000_000)
    }
    pub fn extend_ttl(env: Env) { env.storage().instance().extend_ttl(100_000, 200_000); }
    pub fn proceeds_of(env: Env, user: Address) -> i128 {
        env.storage().persistent().get(&DataKey::Proceeds(user)).unwrap_or(0)
    }
    pub fn claim_proceeds(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        let avail = Self::proceeds_of(env.clone(), user.clone());
        let amt = amount.min(avail);
        assert!(amt > 0, "no proceeds");
        if let Some(pos) = Self::position(env.clone(), user.clone()) {
            if pos.debt > 0 {
                let pc = Self::price_of(env.clone(), Self::collateral_asset(env.clone()));
                let pb = Self::price_of(env.clone(), Self::borrow_asset(env.clone()));
                let coll_usd = pos.collateral * pc / 10_000_000;
                let debt_usd = pos.debt * pb / 10_000_000;
                let pnl = pos.value - amt - pos.collateral - pos.debt;
                let value_usd = (coll_usd + debt_usd + pnl * pb / 10_000_000).max(0);
                assert!(value_usd * Self::position_factor(&env) / 10_000 * HF_SCALE / debt_usd.max(1) >= 12_500_000, "claim would breach health factor 1.25");
            }
        }
        env.storage().persistent().set(&DataKey::Proceeds(user.clone()), &(avail - amt));
        let tot: i128 = env.storage().instance().get(&DataKey::TotalProceeds).unwrap_or(0);
        env.storage().instance().set(&DataKey::TotalProceeds, &(tot - amt).max(0));
        token::Client::new(&env, &Self::borrow_asset(env.clone()))
            .transfer(&env.current_contract_address(), &user, &amt);
        if let Some(mut pos) = Self::position(env.clone(), user.clone()) {
            pos.value = (pos.value - amt).max(0);
            env.storage().persistent().set(&DataKey::Position(user), &pos);
        }
        amt
    }
    fn add_proceeds(env: &Env, user: &Address, amount: i128) {
        let cur = Self::proceeds_of(env.clone(), user.clone());
        env.storage().persistent().set(&DataKey::Proceeds(user.clone()), &(cur + amount));
        let tot: i128 = env.storage().instance().get(&DataKey::TotalProceeds).unwrap_or(0);
        env.storage().instance().set(&DataKey::TotalProceeds, &(tot + amount));
    }
    pub fn admin(env: Env) -> Address { env.storage().instance().get(&DataKey::Admin).expect("not initialized") }
    /// Health factor, scaled by HF_SCALE. No position or no debt reports
    /// a large sentinel (effectively infinite).
    pub fn health_factor(env: Env, user: Address) -> i128 {
        match Self::position(env.clone(), user) {
            None => i128::MAX / 2,
            Some(pos) if pos.debt == 0 => i128::MAX / 2,
            Some(pos) => {
                {
                    let pc = Self::price_of(env.clone(), Self::collateral_asset(env.clone()));
                    let pb = Self::price_of(env.clone(), Self::borrow_asset(env.clone()));
                    let coll_usd = pos.collateral * pc / 10_000_000;
                    let debt_usd = pos.debt * pb / 10_000_000;
                    let pnl = pos.value - pos.collateral - pos.debt;
                    let value_usd = (coll_usd + debt_usd + pnl * pb / 10_000_000).max(0);
                    value_usd * Self::position_factor(&env) / 10_000 * HF_SCALE / debt_usd.max(1)
                }
            }
        }
    }

    /// Self-repay toggle: ON routes yield into debt repayment,
    /// OFF lets yield accumulate while borrow fee runs.
    pub fn set_self_repay(env: Env, user: Address, on: bool) {
        user.require_auth();
        env.storage()
            .persistent()
            .set(&DataKey::SelfRepay(user), &on);
    }

    pub fn self_repay(env: Env, user: Address) -> bool {
        env.storage()
            .persistent()
            .get(&DataKey::SelfRepay(user))
            .unwrap_or(false)
    }

    /// Route `amount` of yield into debt repayment when the toggle is ON.
    /// Returns amount actually repaid (0 when OFF or no position).
    pub fn repay_from_yield(env: Env, user: Address, amount: i128) -> i128 {
        Self::admin(env.clone()).require_auth(); // keeper routes real yield only
        assert!(amount > 0, "amount must be positive");
        if !Self::self_repay(env.clone(), user.clone()) {
            return 0;
        }
        match Self::position(env.clone(), user.clone()) {
            None => 0,
            Some(mut pos) => {
                let repaid = amount.min(pos.debt);
                if repaid > 0 {
                    let admin = Self::admin(env.clone());
                    token::Client::new(&env, &Self::borrow_asset(env.clone()))
                        .transfer(&admin, &env.current_contract_address(), &repaid);
                    let me = env.current_contract_address();
                    let requests = vec![&env,
                        BlendRequest { request_type: 5, address: Self::borrow_asset(env.clone()), amount: repaid },
                    ];
                    Self::authorize_pool_pull(&env, Self::borrow_asset(env.clone()), repaid);
                    BlendPoolClient::new(&env, &Self::blend_pool(env.clone()))
                        .submit(&me, &me, &me, &requests);
                }
                pos.debt -= repaid;
                pos.value = (pos.value - repaid).max(0);
                env.storage()
                    .persistent()
                    .set(&DataKey::Position(user), &pos);
                repaid
            }
        }
    }

    /// Mock oracle hook for the demo: mark position value by `delta`
    /// (negative = price drop). Returns new position value.
    pub fn apply_pnl(env: Env, user: Address, delta: i128) -> i128 {
        Self::admin(env.clone()).require_auth(); // oracle/keeper mark only
        match Self::position(env.clone(), user.clone()) {
            None => 0,
            Some(mut pos) => {
                pos.value = (pos.value + delta).max(0);
                let value = pos.value;
                env.storage()
                    .persistent()
                    .set(&DataKey::Position(user), &pos);
                value
            }
        }
    }

    pub fn position(env: Env, user: Address) -> Option<Position> {
        env.storage().persistent().get(&DataKey::Position(user))
    }
}


#[cfg(test)]
#[contract] pub struct MockBlendPool;
#[cfg(test)]
#[contractimpl] impl MockBlendPool {
    pub fn submit(env: Env, from: Address, _spender: Address, to: Address, requests: Vec<BlendRequest>) -> BlendPositions {
        for r in requests.iter() {
            match r.request_type {
                2 | 5 => token::Client::new(&env, &r.address).transfer(&from, &env.current_contract_address(), &r.amount),
                3 | 4 => token::Client::new(&env, &r.address).transfer(&env.current_contract_address(), &to, &r.amount),
                _ => panic!("bad request type"),
            }
        }
        BlendPositions { collateral: Map::new(&env), liabilities: Map::new(&env), supply: Map::new(&env) }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    fn setup() -> (Env, MarginClient<'static>, Address, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let pool = Address::generate(&env); let ca = Address::generate(&env); let ba = Address::generate(&env);
        let id = env.register(Margin, (&admin, &pool, &ca, &ba));
        let client = MarginClient::new(&env, &id);
        let alice = Address::generate(&env);
        let bob = Address::generate(&env);
        (env, client, alice, bob)
    }





    #[test]
    fn open_blend_borrows_cross_contract_and_repay_closes() {
        let env = Env::default(); env.mock_all_auths();
        let admin = Address::generate(&env); let alice = Address::generate(&env);
        let coll_id = env.register(mock_rwa::MockRwa, (&admin,));
        let coll = mock_rwa::MockRwaClient::new(&env, &coll_id);
        coll.mint(&alice, &1_000);
        let borrow_id = env.register(mock_rwa::MockRwa, (&admin,));
        let borrow = mock_rwa::MockRwaClient::new(&env, &borrow_id);
        let pool_id = env.register(MockBlendPool, ());
        borrow.mint(&pool_id, &10_000);
        let id = env.register(Margin, (&admin, &pool_id, &coll_id, &borrow_id));
        let client = MarginClient::new(&env, &id);
        assert_eq!(client.open_blend(&alice, &1_000, &30_000), 2_000);
        assert_eq!(coll.balance(&alice), 0);
        assert_eq!(coll.balance(&pool_id), 1_000);
        assert_eq!(borrow.balance(&id), 2_000);
        assert_eq!(client.position(&alice).unwrap().debt, 2_000);
        borrow.mint(&alice, &2_000);
        assert_eq!(client.repay_blend(&alice, &2_000), 2_000);
        assert_eq!(coll.balance(&alice), 0);
        assert_eq!(client.position(&alice).unwrap().collateral, 1_000);
        assert_eq!(client.withdraw_collateral_blend(&alice, &1_000), 1_000);
        assert_eq!(coll.balance(&alice), 1_000);
        assert!(client.position(&alice).is_none());
    }
}
