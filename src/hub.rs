use crate::save_data::RuntimeData;
use crate::training::running_chick_local_bounds;

const DUCK_X: f64 = 490.0;
const DUCK_Y: f64 = 402.5;

/// Zero-based frame in DefineSprite_54 for the farm-hub chick.
/// The SWF clip handles hat values 0 through 4; value 5 has no branch and
/// therefore leaves the clip on its default, hatless first frame.
pub fn hub_hat_preview_frame(hat: f64) -> usize {
    match hat.round() as i32 {
        1..=4 => hat.round() as usize,
        _ => 0,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoodKind {
    Seed,
    SkillSeed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EatingDirection {
    Right,
    Left,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HubChickMotion {
    /// The root Sprite301 instance position used as the stage pivot.
    pub x: f64,
    /// Sprite301 facing frame: 1 (right) or 2 (left) while Sprite288 is present.
    pub wrapper_frame: u8,
    sprite288_frame: u8,
    sprite288_playing: bool,
}

impl HubChickMotion {
    pub fn new() -> Self {
        Self {
            x: DUCK_X,
            wrapper_frame: 1,
            sprite288_frame: 1,
            sprite288_playing: false,
        }
    }

    fn wrapper_frame_after_inputs(
        mut wrapper_frame: u8,
        x: f64,
        corn_x: f64,
        corn2_x: f64,
        mouse_x: f64,
    ) -> u8 {
        if corn_x < 640.0 {
            if wrapper_frame == 1 && corn_x < x {
                wrapper_frame = 2;
            } else if wrapper_frame == 2 && corn_x > x {
                wrapper_frame = 1;
            }
        } else if corn2_x > 0.0 {
            if wrapper_frame == 1 && corn2_x < x {
                wrapper_frame = 2;
            } else if wrapper_frame == 2 && corn2_x > x {
                wrapper_frame = 1;
            }
        } else if wrapper_frame == 1 && mouse_x < x {
            wrapper_frame = 2;
        } else if wrapper_frame == 2 && mouse_x > x {
            wrapper_frame = 1;
        }
        wrapper_frame
    }

    pub fn random_gate_open(&self, corn_x: f64, corn2_x: f64, mouse_x: f64) -> bool {
        let wrapper_frame =
            Self::wrapper_frame_after_inputs(self.wrapper_frame, self.x, corn_x, corn2_x, mouse_x);
        (self.x < 480.0 || wrapper_frame == 2) && (self.x > 160.0 || wrapper_frame == 1)
    }

    /// Advance the hub's Sprite301/Sprite288 callbacks for one root frame.
    /// The Sprite57 corn trigger starts Sprite288 playback; frame12's ActionScript
    /// shifts Sprite301 by +/-50 on root frame9, then stops Sprite288 on frame1.
    pub fn tick(&mut self, corn_x: f64, corn2_x: f64, mouse_x: f64, root_frame: u8) {
        self.tick_with_random(corn_x, corn2_x, mouse_x, root_frame, 0);
    }

    pub fn tick_with_random(
        &mut self,
        corn_x: f64,
        corn2_x: f64,
        mouse_x: f64,
        root_frame: u8,
        random_value: u8,
    ) {
        // A MovieClip.play() in Sprite57's enterFrame advances its child timeline
        // on the following root tick, so advance before evaluating new triggers.
        if self.sprite288_playing {
            self.sprite288_frame = self.sprite288_frame.saturating_add(1);
            if self.sprite288_frame == 12 {
                if root_frame == 9 {
                    match self.wrapper_frame {
                        1 => self.x += 50.0,
                        2 => self.x -= 50.0,
                        _ => {}
                    }
                }
                self.sprite288_frame = 1;
                self.sprite288_playing = false;
            }
        }

        // Sprite301/288 facing selection runs before Sprite57's enterFrame.
        self.wrapper_frame =
            Self::wrapper_frame_after_inputs(self.wrapper_frame, self.x, corn_x, corn2_x, mouse_x);

        // Sprite57 rounds Math.random()*40 and starts playback on exactly 5.
        let source_gate = (self.x < 480.0 || self.wrapper_frame == 2)
            && (self.x > 160.0 || self.wrapper_frame == 1);
        if source_gate && (random_value == 5 || corn_x < 640.0 || corn2_x > 0.0) {
            self.sprite288_playing = true;
        }
    }

    pub fn begin_eating(&mut self, direction: EatingDirection) {
        self.wrapper_frame = match direction {
            EatingDirection::Right => 3,
            EatingDirection::Left => 4,
        };
        self.sprite288_frame = 1;
        self.sprite288_playing = false;
    }

    /// Sprite300 frame60 chooses Sprite301's idle facing from the mouse position.
    pub fn finish_eating(&mut self, mouse_x: f64) {
        if mouse_x > self.x {
            self.wrapper_frame = 1;
        } else if mouse_x < self.x {
            self.wrapper_frame = 2;
        }
        self.sprite288_frame = 1;
        self.sprite288_playing = false;
    }

    /// Wrapper frames 3/4 show Sprite300's eating composite; Sprite288 child
    /// frames above 2 lack live hub hitTest samples. Keep the legacy fallback
    /// for those unmeasured states rather than extrapolating running hitboxes.
    fn collision_bounds(&self, colour: f64, hat: f64) -> (f64, f64, f64, f64) {
        if self.wrapper_frame > 2 || self.sprite288_frame > 2 {
            return (self.x - 32.0, self.x + 32.0, DUCK_Y - 28.0, DUCK_Y + 28.0);
        }
        let selector = |value: f64, max: u8| {
            (0..=max)
                .find(|candidate| value == f64::from(*candidate))
                .unwrap_or(0)
        };
        let (min_x, max_x, min_y, max_y) = running_chick_local_bounds(
            u16::from(self.sprite288_frame),
            selector(colour, 10),
            selector(hat, 5),
        );
        let (scale_x, tx, ty) = if self.wrapper_frame == 1 {
            (1.0, 3.0, -0.5)
        } else {
            (-1.0, -2.0, -0.75)
        };
        let transformed_x1 = scale_x * min_x + tx;
        let transformed_x2 = scale_x * max_x + tx;
        (
            self.x + transformed_x1.min(transformed_x2),
            self.x + transformed_x1.max(transformed_x2),
            DUCK_Y + ty + min_y,
            DUCK_Y + ty + max_y,
        )
    }
}

#[derive(Debug, Clone, Copy)]
struct FoodHit {
    direction: Option<EatingDirection>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoodProjectile {
    pub x: f64,
    pub y: f64,
    pub xspeed: f64,
    pub yspeed: f64,
    pub dragging: bool,
}

impl FoodProjectile {
    fn new(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            xspeed: 0.0,
            yspeed: 0.0,
            dragging: false,
        }
    }

    fn tick(
        &mut self,
        kind: FoodKind,
        mouse_x: f64,
        mouse_y: f64,
        chick_x: f64,
        chick_bounds: (f64, f64, f64, f64),
    ) -> Option<FoodHit> {
        match kind {
            FoodKind::Seed => {
                if self.x > 1600.0 {
                    self.x = 700.0;
                }
                if self.x == 660.0 && !self.dragging {
                    self.xspeed = 0.0;
                }
                if self.x > 650.0 {
                    self.y = 400.0;
                }
            }
            FoodKind::SkillSeed => {
                if self.x < -960.0 {
                    self.x = -60.0;
                }
                if self.x == -20.0 && !self.dragging {
                    self.xspeed = 0.0;
                }
                if self.x < -10.0 {
                    self.y = 400.0;
                }
            }
        }

        // Source hitTest(_root.chick) compares the live MovieClip bounds.
        // Shape307's corn bounds are ±15.5×12.1px; the chick bounds come from
        // the current Sprite288 display list under Sprite301's facing matrix.
        let corn_bounds = (self.x - 15.5, self.x + 15.5, self.y - 12.1, self.y + 12.1);
        let hit_duck = corn_bounds.0 <= chick_bounds.1
            && chick_bounds.0 <= corn_bounds.1
            && corn_bounds.2 <= chick_bounds.3
            && chick_bounds.2 <= corn_bounds.3;
        let direction = if hit_duck {
            if self.x > chick_x {
                Some(EatingDirection::Right)
            } else if self.x < chick_x {
                Some(EatingDirection::Left)
            } else {
                None
            }
        } else {
            None
        };
        if hit_duck {
            match kind {
                FoodKind::Seed => {
                    self.x = 1500.0;
                    self.dragging = false;
                    self.xspeed = -10.0;
                }
                FoodKind::SkillSeed => {
                    self.x = -860.0;
                    self.dragging = false;
                    self.xspeed = 10.0;
                }
            }
        }

        self.x += self.xspeed;
        self.y += self.yspeed;
        if self.dragging {
            self.xspeed = (mouse_x - self.x) / 2.0;
            self.yspeed = (mouse_y - self.y) / 2.0;
        } else {
            self.yspeed += 1.0;
            if self.y > 420.0 {
                self.y = 420.0;
                self.yspeed = -self.yspeed / 2.0;
            }
            match kind {
                FoodKind::Seed if self.x < 10.0 => {
                    self.x = 10.0;
                    self.xspeed = -self.xspeed / 2.0;
                }
                FoodKind::SkillSeed if self.x > 630.0 => {
                    self.x = 630.0;
                    self.xspeed = -self.xspeed / 2.0;
                }
                _ => {}
            }
        }
        hit_duck.then_some(FoodHit { direction })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EatingAnimation {
    pub kind: FoodKind,
    pub direction: EatingDirection,
    pub frame: u8,
}

impl EatingAnimation {
    fn tick(&mut self, runtime: &mut RuntimeData) -> bool {
        self.frame = self.frame.saturating_add(1);
        if matches!(self.frame, 10 | 29 | 49) {
            runtime.levels[0] += 2.0;
            if self.kind == FoodKind::SkillSeed {
                runtime.levels[1] += 2.0;
                runtime.levels[2] += 2.0;
                runtime.levels[3] += 2.0;
            }
        }
        self.frame >= 60
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HubFeeding {
    pub seed: FoodProjectile,
    pub skill_seed: FoodProjectile,
    pub eating: Option<EatingAnimation>,
    pub chick_motion: HubChickMotion,
}

impl HubFeeding {
    pub fn new() -> Self {
        Self {
            seed: FoodProjectile::new(660.0, 390.0),
            skill_seed: FoodProjectile::new(-30.0, 404.0),
            eating: None,
            chick_motion: HubChickMotion::new(),
        }
    }

    /// Models the frame-9 pile buttons: consume count on press and start a drag.
    pub fn press_at(&mut self, x: f64, y: f64, runtime: &mut RuntimeData) -> Option<FoodKind> {
        if (550.0..=640.0).contains(&x)
            && (305.0..=430.0).contains(&y)
            && self.seed.x > 640.0
            && self.seed.x < 1000.0
        {
            self.seed.dragging = true;
            runtime.seed -= 1.0;
            Some(FoodKind::Seed)
        } else if (0.0..=90.0).contains(&x)
            && (305.0..=430.0).contains(&y)
            && self.skill_seed.x > -360.0
            && self.skill_seed.x < 0.0
        {
            self.skill_seed.dragging = true;
            runtime.skill -= 1.0;
            Some(FoodKind::SkillSeed)
        } else {
            None
        }
    }

    pub fn release(&mut self) {
        self.seed.dragging = false;
        self.skill_seed.dragging = false;
    }

    pub fn tick(&mut self, mouse_x: f64, mouse_y: f64, runtime: &mut RuntimeData) {
        self.tick_with_random(mouse_x, mouse_y, runtime, 0);
    }

    pub fn tick_with_random(
        &mut self,
        mouse_x: f64,
        mouse_y: f64,
        runtime: &mut RuntimeData,
        random_value: u8,
    ) {
        let was_eating = self.eating.is_some();
        if !was_eating {
            self.chick_motion.tick_with_random(
                self.seed.x,
                self.skill_seed.x,
                mouse_x,
                9,
                random_value,
            );
        }

        if let Some(mut eating) = self.eating {
            if eating.tick(runtime) {
                self.eating = None;
                self.seed.x = 700.0;
                self.chick_motion.finish_eating(mouse_x);
            } else {
                self.eating = Some(eating);
            }
        }

        if let Some(hit) = self.seed.tick(
            FoodKind::Seed,
            mouse_x,
            mouse_y,
            self.chick_motion.x,
            self.chick_motion
                .collision_bounds(runtime.colour, runtime.hat),
        ) {
            if let Some(direction) = hit.direction {
                self.eating = Some(EatingAnimation {
                    kind: FoodKind::Seed,
                    direction,
                    frame: 1,
                });
                self.chick_motion.begin_eating(direction);
            }
        }
        if let Some(hit) = self.skill_seed.tick(
            FoodKind::SkillSeed,
            mouse_x,
            mouse_y,
            self.chick_motion.x,
            self.chick_motion
                .collision_bounds(runtime.colour, runtime.hat),
        ) {
            if let Some(direction) = hit.direction {
                self.eating = Some(EatingAnimation {
                    kind: FoodKind::SkillSeed,
                    direction,
                    frame: 1,
                });
                self.chick_motion.begin_eating(direction);
            }
        }
    }
}

impl Default for HubFeeding {
    fn default() -> Self {
        Self::new()
    }
}
