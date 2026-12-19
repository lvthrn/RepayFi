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
        let debt = collateral * (leverage_bps as i128 - 10_000) / 10_000;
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
        let pos = Position { collateral, debt, value: collateral + debt };
        env.storage().persistent().set(&DataKey::Position(user), &pos);
        debt
    }

    // Re-borrow against margin freed by self-repayment, up to leverage cap.
    pub fn reborrow_blend(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        assert!(amount > 0, "amount must be positive");
        let mut pos = Self::position(env.clone(), user.clone()).expect("no position");
        let max_debt = pos.collateral * (MAX_LEVERAGE_BPS as i128 - 10_000) / 10_000;
        assert!(pos.debt + amount <= max_debt, "exceeds leverage cap");
        let me = env.current_contract_address();
        let requests = vec![&env,
            BlendRequest { request_type: 4, address: Self::borrow_asset(env.clone()), amount },
        ];
        BlendPoolClient::new(&env, &Self::blend_pool(env.clone()))
            .submit(&me, &me, &me, &requests);
        pos.debt += amount;
        pos.value = pos.collateral + pos.debt;
        env.storage().persistent().set(&DataKey::Position(user), &pos);
        pos.debt
    }
    // Repay Blend debt only. Collateral stays in Blend so freed margin
    // accumulates for re-borrow; withdraw_collateral_blend is separate.
    pub fn repay_blend(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        assert!(amount > 0, "amount must be positive");
        let mut pos = Self::position(env.clone(), user.clone()).expect("no position");
        let repaid = amount.min(pos.debt);
        assert!(repaid > 0, "no debt");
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
        pos.value = pos.collateral + pos.debt;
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
            let hf_after = (pos.collateral - amount + pos.debt) * Self::position_factor(&env) / 10_000 * HF_SCALE / pos.debt;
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
        pos.value = pos.collateral + pos.debt;
        if pos.collateral == 0 && pos.debt == 0 {
            env.storage().persistent().remove(&DataKey::Position(user));
        } else {
            env.storage().persistent().set(&DataKey::Position(user), &pos);
        }
        amount
    }

    // Arcadia-style margin views: collateral value, liquidation value,
    // used margin, free margin, max additional re-borrow.
    pub fn margin_views(env: Env, user: Address) -> (i128, i128, i128, i128, i128) {
        let pos = Self::position(env.clone(), user).expect("no position");
        let collateral_value = pos.collateral * Self::position_factor(&env) / 10_000;
        let liquidation_value = pos.value * Self::position_factor(&env) / 10_000;
        let used_margin = pos.debt;
        let free_margin = collateral_value - used_margin;
        let max_debt = pos.collateral * (MAX_LEVERAGE_BPS as i128 - 10_000) / 10_000;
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
        let debt = collateral * (leverage_bps as i128 - 10_000) / 10_000;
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
        pos.value = pos.collateral + pos.debt;
        env.storage().persistent().set(&DataKey::Position(user), &pos);
        pos.debt
    }

    // Sleeve execution: deploy borrowed asset into Blend supply sleeve.
    pub fn deploy_sleeve(env: Env, amount: i128) -> i128 {
        Self::admin(env.clone()).require_auth();
        assert!(amount > 0, "amount must be positive");
        let me = env.current_contract_address();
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
        assert!(Self::health_factor(env.clone(), user.clone()) < HF_SCALE, "position healthy");
        let mut pos = Self::position(env.clone(), user.clone()).expect("no position");
        let repaid = repay_amount.min(pos.debt);
        let seized = (repaid * 10_500 / 10_000).min(pos.collateral);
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
        pos.value = pos.collateral + pos.debt;
        env.storage().persistent().set(&DataKey::Position(user), &pos);
        seized
    }
    pub fn admin(env: Env) -> Address { env.storage().instance().get(&DataKey::Admin).expect("not initialized") }
    /// Open a leveraged position. `leverage_bps` 30_000 = 3x: debt is
    /// collateral * (leverage - 1), position value starts at
    /// collateral + debt. Returns the debt taken on.
    pub fn open(env: Env, user: Address, collateral: i128, leverage_bps: u32) -> i128 {
        user.require_auth();
        assert!(collateral > 0, "collateral must be positive");
        assert!(
            (10_000..=MAX_LEVERAGE_BPS).contains(&leverage_bps),
            "leverage out of range 1x-4x"
        );
        assert!(
            Self::position(env.clone(), user.clone()).is_none(),
            "position already open"
        );
        let debt = collateral * (leverage_bps as i128 - 10_000) / 10_000;
        let pos = Position {
            collateral,
            debt,
            value: collateral + debt,
        };
        env.storage()
            .persistent()
            .set(&DataKey::Position(user), &pos);
        debt
    }

    /// Health factor, scaled by HF_SCALE. No position or no debt reports
    /// a large sentinel (effectively infinite).
    pub fn health_factor(env: Env, user: Address) -> i128 {
        match Self::position(env.clone(), user) {
            None => i128::MAX / 2,
            Some(pos) if pos.debt == 0 => i128::MAX / 2,
            Some(pos) => {
                pos.value * Self::position_factor(&env) / 10_000 * HF_SCALE / pos.debt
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
                pos.debt -= repaid;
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

    /// Liquidate an unhealthy position (HF < 1.0). Clears it and returns
    /// the seized position value. Healthy positions panic.
    pub fn liquidate(env: Env, liquidator: Address, user: Address) -> i128 {
        liquidator.require_auth();
        assert!(
            Self::health_factor(env.clone(), user.clone()) < HF_SCALE,
            "position is healthy"
        );
        let pos = Self::position(env.clone(), user.clone())
            .expect("no position to liquidate");
        env.storage()
            .persistent()
            .remove(&DataKey::Position(user));
        pos.value
    }

    /// Close voluntarily: repay debt from position value, return equity.
    pub fn unwind(env: Env, user: Address) -> i128 {
        user.require_auth();
        let pos = Self::position(env.clone(), user.clone())
            .expect("no position to unwind");
        env.storage()
            .persistent()
            .remove(&DataKey::Position(user));
        (pos.value - pos.debt).max(0)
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
    fn three_x_open_debt_and_health_factor() {
        let (_env, client, alice, bob) = setup();
        // 3x on 1_000 collateral -> 2_000 debt, 3_000 position value.
        assert_eq!(client.open(&alice, &1_000, &30_000), 2_000);
        // HF = 3_000 * 90% / 2_000 = 1.35
        assert_eq!(client.health_factor(&alice), HF_SCALE * 135 / 100);
    }

    #[test]
    fn self_repay_toggle_gates_yield_repayment() {
        let (_env, client, alice, _bob) = setup();
        client.open(&alice, &1_000, &30_000);
        // Toggle OFF by default: yield does not repay.
        assert_eq!(client.repay_from_yield(&alice, &100), 0);
        client.set_self_repay(&alice, &true);
        assert_eq!(client.repay_from_yield(&alice, &100), 100);
        // Debt 1_900 now: HF = 2_700 / 1_900 = 1.421...
        assert!(client.health_factor(&alice) > HF_SCALE * 142 / 100);
        // Overpaying caps at remaining debt.
        assert_eq!(client.repay_from_yield(&alice, &99_999), 1_900);
        assert_eq!(client.position(&alice).unwrap().debt, 0);
    }

    #[test]
    fn price_drop_makes_position_liquidatable() {
        let (_env, client, alice, bob) = setup();
        client.open(&alice, &1_000, &30_000);
        // Value 3_000 -> 2_100: HF = 1_890 / 2_000 = 0.945 < 1.0
        client.apply_pnl(&alice, &-900);
        assert!(client.health_factor(&alice) < HF_SCALE);
        assert_eq!(client.liquidate(&bob, &alice), 2_100);
        assert!(client.position(&alice).is_none());
    }

    #[test]
    #[should_panic(expected = "position is healthy")]
    fn healthy_position_cannot_be_liquidated() {
        let (_env, client, alice, bob) = setup();
        client.open(&alice, &1_000, &30_000);
        client.liquidate(&bob, &alice);
    }

    #[test]
    fn unwind_returns_equity() {
        let (_env, client, alice, bob) = setup();
        client.open(&alice, &1_000, &30_000);
        client.apply_pnl(&alice, &150); // yield marked into value
        assert_eq!(client.unwind(&alice), 1_150);
        assert!(client.position(&alice).is_none());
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
