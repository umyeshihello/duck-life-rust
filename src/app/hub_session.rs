use duck_life_desktop::{
    hub::{FoodKind, HubFeeding},
    save_data::RuntimeData,
};

pub(super) struct FarmHubSession {
    feeding: HubFeeding,
}

impl FarmHubSession {
    pub(super) fn new() -> Self {
        Self {
            feeding: HubFeeding::new(),
        }
    }

    pub(super) fn reset_for_timeline_entry(&mut self) {
        self.feeding = HubFeeding::new();
    }

    pub(super) fn press_at(
        &mut self,
        x: f64,
        y: f64,
        runtime: &mut RuntimeData,
    ) -> Option<FoodKind> {
        self.feeding.press_at(x, y, runtime)
    }

    pub(super) fn release(&mut self) {
        self.feeding.release();
    }

    pub(super) fn random_gate_open(&self, mouse_x: f64) -> bool {
        self.feeding.chick_motion.random_gate_open(
            self.feeding.seed.x,
            self.feeding.skill_seed.x,
            mouse_x,
        )
    }

    pub(super) fn tick_with_random(
        &mut self,
        mouse_x: f64,
        mouse_y: f64,
        runtime: &mut RuntimeData,
        random_value: u8,
    ) {
        self.feeding
            .tick_with_random(mouse_x, mouse_y, runtime, random_value);
    }

    pub(super) fn feeding(&self) -> &HubFeeding {
        &self.feeding
    }
}

#[cfg(test)]
mod tests {
    use super::FarmHubSession;
    use duck_life_desktop::hub::{EatingAnimation, EatingDirection, FoodKind};

    #[test]
    fn entering_root_frame_nine_resets_timeline_owned_feeding_state() {
        let mut session = FarmHubSession::new();
        session.feeding.seed.x = 940.0;
        session.feeding.seed.dragging = true;
        session.feeding.seed.xspeed = 3.0;
        session.feeding.skill_seed.x = 80.0;
        session.feeding.skill_seed.dragging = true;
        session.feeding.eating = Some(EatingAnimation {
            kind: FoodKind::SkillSeed,
            direction: EatingDirection::Left,
            frame: 24,
        });
        session.feeding.chick_motion.x = 300.0;
        session.feeding.chick_motion.wrapper_frame = 2;

        session.reset_for_timeline_entry();

        assert_eq!(session.feeding.seed.x, 660.0);
        assert_eq!(session.feeding.seed.y, 390.0);
        assert!(!session.feeding.seed.dragging);
        assert_eq!(session.feeding.seed.xspeed, 0.0);
        assert_eq!(session.feeding.skill_seed.x, -30.0);
        assert_eq!(session.feeding.skill_seed.y, 404.0);
        assert!(!session.feeding.skill_seed.dragging);
        assert!(session.feeding.eating.is_none());
        assert_eq!(session.feeding.chick_motion.x, 490.0);
        assert_eq!(session.feeding.chick_motion.wrapper_frame, 1);
    }
}
