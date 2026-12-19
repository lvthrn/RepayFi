// Auto-earning allocator: one deposit split across separated sleeves,
// vault rebalances to target weights per risk mode. Safe / Edge / Degen
// only change weights and leverage caps, never the guard rules.
#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contracttype] #[derive(Clone, Copy, PartialEq)]
pub enum Mode { Safe, Moderate, Edge, Degen }

#[contracttype] #[derive(Clone)]
pub struct Weights {
    pub core_rwa_bps: u32,   // T-bill hold, anchor
    pub pt_loop_bps: u32,    // Spectra PT + Blend borrow loop
    pub stable_lp_bps: u32,  // Aquarius stable LP + AQUA/ICE
    pub eurc_carry_bps: u32, // borrow EURC cheap vs USD yield
    pub blend_supply_bps: u32,
    pub buffer_bps: u32,     // instant redeem liquidity
    pub max_leverage_bps: u32,
}

#[contracttype] #[derive(Clone)]
enum DataKey { Mode(Address) }

#[contract] pub struct Allocator;
#[contractimpl]
impl Allocator {
    pub fn set_mode(env: Env, user: Address, mode: Mode) {
        user.require_auth();
        env.storage().persistent().set(&DataKey::Mode(user), &mode);
    }
    pub fn mode(env: Env, user: Address) -> Mode {
        env.storage().persistent().get(&DataKey::Mode(user)).unwrap_or(Mode::Safe)
    }
    pub fn weights(_env: Env, mode: Mode) -> Weights {
        match mode {
            Mode::Safe => Weights { core_rwa_bps: 3500, pt_loop_bps: 2500, stable_lp_bps: 1500, eurc_carry_bps: 1000, blend_supply_bps: 1000, buffer_bps: 500, max_leverage_bps: 30_000 },
            // Moderate-risk second vault: cap 3x, core-heavy, target 8-11%.
            Mode::Moderate => Weights { core_rwa_bps: 3000, pt_loop_bps: 3000, stable_lp_bps: 2000, eurc_carry_bps: 1000, blend_supply_bps: 500, buffer_bps: 500, max_leverage_bps: 30_000 },
            Mode::Edge => Weights { core_rwa_bps: 2000, pt_loop_bps: 4000, stable_lp_bps: 2000, eurc_carry_bps: 1000, blend_supply_bps: 500, buffer_bps: 500, max_leverage_bps: 40_000 },
            Mode::Degen => Weights { core_rwa_bps: 1000, pt_loop_bps: 6000, stable_lp_bps: 2000, eurc_carry_bps: 500, blend_supply_bps: 0, buffer_bps: 500, max_leverage_bps: 40_000 },
        }
    }
    /// Blended APR bps from sleeve APRs bps. Points excluded by design.
    pub fn blended_apr_bps(env: Env, mode: Mode, core: i128, pt: i128, lp: i128, eurc: i128, blend: i128, buffer: i128) -> i128 {
        for v in [core, pt, lp, eurc, blend, buffer] { assert!((-10_000..=100_000).contains(&v), "apr out of range"); }
        let w = Self::weights(env, mode);
        (core * w.core_rwa_bps as i128 + pt * w.pt_loop_bps as i128 + lp * w.stable_lp_bps as i128
            + eurc * w.eurc_carry_bps as i128 + blend * w.blend_supply_bps as i128
            + buffer * w.buffer_bps as i128) / 10_000
    }
    /// Rebalance needed when any sleeve drifts >5% (500 bps) from target.
    pub fn needs_rebalance(_env: Env, target_bps: u32, current_bps: u32) -> bool {
        target_bps.abs_diff(current_bps) > 500
    }
    /// Guard: unwind levered sleeves when spread <0.8% or HF <1.25.
    /// HF scaled 10_000_000 = 1.0. Applies in every mode, degen included.
    pub fn guard_unwind(_env: Env, spread_bps: i128, health_factor: i128) -> bool {
        spread_bps < 80 || health_factor < 12_500_000
    }
}
#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    #[test]
    fn weights_sum_to_100_percent_all_modes() {
        let env = Env::default();
        let id = env.register(Allocator, ()); let c = AllocatorClient::new(&env, &id);
        for m in [Mode::Safe, Mode::Moderate, Mode::Edge, Mode::Degen] {
            let w = c.weights(&m);
            assert_eq!(w.core_rwa_bps + w.pt_loop_bps + w.stable_lp_bps + w.eurc_carry_bps + w.blend_supply_bps + w.buffer_bps, 10_000);
        }
        assert_eq!(c.weights(&Mode::Safe).max_leverage_bps, 30_000);
        assert_eq!(c.weights(&Mode::Degen).max_leverage_bps, 40_000);
    }
    #[test]
    fn blended_apr_safe_vs_edge_vs_degen() {
        let env = Env::default();
        let id = env.register(Allocator, ()); let c = AllocatorClient::new(&env, &id);
        // Sleeve APR bps: core 335, PT loop 1395, LP 850, EURC carry 600, Blend 400, buffer 112.
        let safe = c.blended_apr_bps(&Mode::Safe, &335, &1395, &850, &600, &400, &112);
        let edge = c.blended_apr_bps(&Mode::Edge, &335, &1395, &850, &600, &400, &112);
        let degen = c.blended_apr_bps(&Mode::Degen, &335, &2500, &850, &600, &400, &112);
        assert!(safe > 650 && safe < 900, "safe blended ~7-9%");
        assert!(edge > safe, "edge beats safe");
        assert!(degen > edge, "degen highest, riskiest");
    }
    #[test]
    fn guard_and_rebalance_rules() {
        let env = Env::default();
        let id = env.register(Allocator, ()); let c = AllocatorClient::new(&env, &id);
        assert!(c.guard_unwind(&50, &13_500_000));   // spread 0.5% too thin
        assert!(c.guard_unwind(&200, &11_000_000));  // HF 1.10 too low
        assert!(!c.guard_unwind(&200, &13_500_000)); // healthy
        assert!(c.needs_rebalance(&3500, &2900));
        assert!(!c.needs_rebalance(&3500, &3200));
        let alice = Address::generate(&env); env.mock_all_auths();
        c.set_mode(&alice, &Mode::Edge);
        assert!(c.mode(&alice) == Mode::Edge);
    }
}
