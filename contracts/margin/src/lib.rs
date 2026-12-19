// Soroban margin account: health factor +
// self-repayment toggle. Testnet demo only. Blend borrow, Reflector/RedStone
// oracle pricing and PT/LP strategy calls land in the D4-7 step; this layer
// proves the position math those integrations will settle against.
// `apply_pnl` is a mock oracle hook for the demo (marks position value up or
// down) and must be replaced by real oracle pricing before any mainnet use.
#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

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
    Position(Address),
    SelfRepay(Address),
}

#[contract]
pub struct Margin;

#[contractimpl]
impl Margin {
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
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
        match Self::position(env, user) {
            None => i128::MAX / 2,
            Some(pos) if pos.debt == 0 => i128::MAX / 2,
            Some(pos) => {
                pos.value * LIQUIDATION_FACTOR_BPS / 10_000 * HF_SCALE / pos.debt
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
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    fn setup() -> (Env, MarginClient<'static>, Address, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let id = env.register(Margin, (&admin,));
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
}
