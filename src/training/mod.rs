//! Source-derived, fixed-step training simulations.
mod flying;
mod running;
mod swimming;

pub use flying::{FlyingCoin, FlyingCoins, FlyingStartTransition, FlyingState};
pub(crate) use running::running_chick_local_bounds;
pub use running::{RunningCoin, RunningObstacle, RunningScene, RunningState};
pub use swimming::{SwimmingCoin, SwimmingObstacle, SwimmingScene, SwimmingState};

/// ActionScript 2 Math.round behavior (ties toward positive infinity), not Rust's
/// ties-away-from-zero behavior for negative values.
fn as2_round(value: f64) -> f64 {
    if value.is_finite() {
        (value + 0.5).floor()
    } else {
        value
    }
}

/// Flight result XP from root frame 14: `Math.round(dist / 1000)`.
pub fn flying_xp(distance: f64) -> u32 {
    as2_round(distance / 1000.0).max(0.0) as u32
}

/// Running result XP from root frame 17: `Math.round(dist / 100)`.
pub fn running_xp(distance: f64) -> u32 {
    as2_round(distance / 100.0).max(0.0) as u32
}

/// Swimming result XP from root frame 20: `Math.round(dist / 100)`.
pub fn swimming_xp(distance: f64) -> u32 {
    as2_round(distance / 100.0).max(0.0) as u32
}
