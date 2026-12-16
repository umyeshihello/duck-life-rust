use std::cell::RefCell;

use crate::platform::audio::NativeAudio;
use duck_life_desktop::{
    game_flow::TrainingKind,
    save_data::RuntimeData,
    training::{FlyingCoins, FlyingStartTransition, FlyingState, RunningScene, SwimmingScene},
};
use macroquad::prelude::{KeyCode, get_time, is_key_down};

#[derive(Debug, Clone, Copy)]
pub(crate) struct FlyingOutcome {
    pub(crate) distance: u64,
    pub(crate) experience: u32,
    pub(crate) collected_coins: u32,
    pub(crate) total_coins: u64,
    pub(crate) fly_level: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct RunningOutcome {
    pub(crate) distance: u64,
    pub(crate) experience: u32,
    pub(crate) collected_coins: u32,
    pub(crate) total_coins: u64,
    pub(crate) run_level: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct SwimmingOutcome {
    pub(crate) distance: u64,
    pub(crate) experience: u32,
    pub(crate) collected_coins: u32,
    pub(crate) total_coins: u64,
    pub(crate) swim_level: f64,
}

#[derive(Debug)]
pub(crate) enum TrainingPhysics {
    Flying(FlyingState),
    Running(RunningScene),
    Swimming(SwimmingScene),
}

pub(crate) fn training_sprite_frame_index(physics: &TrainingPhysics) -> usize {
    match physics {
        TrainingPhysics::Flying(state) => state.sprite_frame_index(),
        TrainingPhysics::Running(scene) => scene.chick.sprite_frame_index(),
        TrainingPhysics::Swimming(_) => 0,
    }
}

pub(crate) fn source_selection(value: f64, max: u8) -> Option<u8> {
    (value.is_finite() && value.fract() == 0.0 && (0.0..=f64::from(max)).contains(&value))
        .then_some(value as u8)
}

pub(crate) fn running_cosmetic_frame_indices(colour: f64, hat: f64) -> (usize, Option<usize>) {
    (
        source_selection(colour, 10).unwrap_or(0) as usize,
        source_selection(hat, 5).map(usize::from),
    )
}

pub(crate) struct ActiveTraining {
    pub(crate) kind: TrainingKind,
    pub(crate) physics: TrainingPhysics,
    pub(crate) ticks: u64,
    pub(crate) flying_coins: Option<FlyingCoins>,
    random_state: u64,
}

fn next_respawn_height(state: &mut u64) -> f64 {
    let mut value = *state;
    value ^= value << 13;
    value ^= value >> 7;
    value ^= value << 17;
    *state = value;
    let fraction = (value >> 11) as f64 / ((1_u64 << 53) as f64);
    10.0 + fraction * 420.0
}

impl ActiveTraining {
    pub(crate) fn new(kind: TrainingKind, save: &RuntimeData) -> Self {
        let physics =
            match kind {
                TrainingKind::Flying => {
                    TrainingPhysics::Flying(FlyingState::new(save.levels[2], 220.0))
                }
                TrainingKind::Running => TrainingPhysics::Running(
                    RunningScene::new_with_appearance(save.levels[1], save.colour, save.hat),
                ),
                TrainingKind::Swimming => {
                    TrainingPhysics::Swimming(SwimmingScene::new_with_hat(save.levels[3], save.hat))
                }
            };
        let flying_coins = if matches!(kind, TrainingKind::Flying) {
            Some(FlyingCoins::original_start())
        } else {
            None
        };
        Self {
            kind,
            physics,
            ticks: 0,
            flying_coins,
            random_state: get_time().to_bits() | 1,
        }
    }

    pub(crate) fn tick(&mut self, audio: &NativeAudio, runtime: &RuntimeData) -> bool {
        self.ticks += 1;
        let (physics, flying_coins, random_state) = (
            &mut self.physics,
            &mut self.flying_coins,
            &mut self.random_state,
        );
        match physics {
            TrainingPhysics::Flying(state) => {
                let (finished, collected) = if let Some(coins) = flying_coins {
                    state.tick_with_coins(
                        coins,
                        is_key_down(KeyCode::Left),
                        is_key_down(KeyCode::Right),
                        source_selection(runtime.colour, 10),
                        source_selection(runtime.hat, 5),
                        self.ticks,
                        || next_respawn_height(random_state),
                    )
                } else {
                    (
                        state.tick(is_key_down(KeyCode::Left), is_key_down(KeyCode::Right)),
                        0,
                    )
                };
                for _ in 0..collected {
                    audio.play_coin();
                }
                finished
            }
            TrainingPhysics::Running(scene) => {
                let respawn_rng = RefCell::new(*random_state);
                scene.tick_with_coin_respawn(
                    is_key_down(KeyCode::Up),
                    || {
                        let mut state = respawn_rng.borrow_mut();
                        let offset_random = next_respawn_height(&mut *state);
                        let variant_random = next_respawn_height(&mut *state);
                        let offset = (offset_random - 10.0) / 420.0 * 640.0;
                        let variant = (((variant_random - 10.0) / 420.0) * 3.0).ceil() as u8;
                        (offset, variant)
                    },
                    || {
                        let mut state = respawn_rng.borrow_mut();
                        let random_y = next_respawn_height(&mut *state);
                        150.0 + (random_y - 10.0) / 420.0 * 230.0
                    },
                );
                *random_state = respawn_rng.into_inner();
                scene.is_finished()
            }
            TrainingPhysics::Swimming(scene) => {
                let collected_before = scene.collected_coins;
                let finished = scene.tick_with(
                    is_key_down(KeyCode::Left),
                    is_key_down(KeyCode::Right),
                    is_key_down(KeyCode::Up),
                    is_key_down(KeyCode::Down),
                    || (next_respawn_height(random_state) - 10.0) / 420.0,
                );
                for _ in collected_before..scene.collected_coins {
                    audio.play_coin();
                }
                finished
            }
        }
    }

    pub(crate) fn collected_coins(&self) -> u32 {
        match &self.physics {
            TrainingPhysics::Running(scene) => scene.collected_coins,
            TrainingPhysics::Swimming(scene) => scene.collected_coins,
            _ => self
                .flying_coins
                .as_ref()
                .map_or(0, |coins| coins.collected),
        }
    }

    pub(crate) fn score(&self) -> f64 {
        match &self.physics {
            TrainingPhysics::Flying(state) => state.dist,
            TrainingPhysics::Running(scene) => scene.chick.dist,
            TrainingPhysics::Swimming(scene) => scene.distance,
        }
    }

    pub(crate) fn sprite_pose(&self) -> Option<(f32, f32, f32, f32)> {
        match &self.physics {
            TrainingPhysics::Flying(state) => Some((
                50.0,
                state.y as f32,
                1.0,
                (state.rotation as f32).to_radians(),
            )),
            TrainingPhysics::Running(scene) => {
                Some((scene.chick.x as f32, scene.chick.y as f32 - 19.0, 1.0, 0.0))
            }
            TrainingPhysics::Swimming(scene) => Some((
                scene.chick.x as f32,
                scene.chick.y as f32 - 7.0,
                1.0,
                (scene.chick.rotation as f32).to_radians(),
            )),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum TrainingResult {
    Flying(FlyingOutcome),
    Running(RunningOutcome),
    Swimming(SwimmingOutcome),
}

pub(crate) enum TrainingSession {
    StartingFlying(FlyingStartTransition),
    Active(ActiveTraining),
    Results(TrainingResult),
}

impl TrainingSession {
    pub(crate) fn starting_flying() -> Self {
        Self::StartingFlying(FlyingStartTransition::new())
    }

    pub(crate) fn tick_start_transition(&mut self) -> bool {
        match self {
            Self::StartingFlying(transition) => transition.tick(),
            Self::Active(_) | Self::Results(_) => false,
        }
    }

    pub(crate) fn flying_start_frame(&self) -> Option<u8> {
        match self {
            Self::StartingFlying(transition) => Some(transition.frame()),
            Self::Active(_) | Self::Results(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TrainingSession;

    #[test]
    fn flying_start_session_finishes_on_source_frame_forty() {
        let mut session = TrainingSession::starting_flying();
        assert_eq!(session.flying_start_frame(), Some(1));

        for _ in 0..38 {
            assert!(!session.tick_start_transition());
        }
        assert_eq!(session.flying_start_frame(), Some(39));

        assert!(session.tick_start_transition());
        assert_eq!(session.flying_start_frame(), Some(40));
    }
}
