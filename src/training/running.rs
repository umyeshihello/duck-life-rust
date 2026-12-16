use super::as2_round;

/// Per-frame physics recovered from the AS2 running chick handler in frame 16.
/// Source: reverse-engineering/export/scripts/frame_16/PlaceObject2_288_47/
///         CLIPACTIONRECORD onClipEvent(enterFrame).as
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RunningState {
    pub x: f64,
    pub y: f64,
    pub xspeed: f64,
    pub yspeed: f64,
    pub animation_frame: u16,
    pub dist: f64,
    /// Saved root colour/hat selectors used by Sprite120/Sprite54.
    pub colour: u8,
    pub hat: u8,
    /// Value assigned to `_root.xspeed` before this frame's movement/acceleration.
    pub world_xspeed: f64,
    /// The source's `play()` state for the outer Sprite288 walking timeline.
    pub clip_playing: bool,
    /// Whether the root enterFrame handler requested `play()` on this tick.
    pub play_requested: bool,
}

impl RunningState {
    /// Mirrors the chick's onClipEvent(load): xspeed = 1 + runlvl / 500; yspeed = 0.
    /// Initial x/y are supplied from the SWF's placement transform.
    pub fn new(run_level: f64, x: f64, y: f64) -> Self {
        Self::new_with_appearance(run_level, x, y, 0.0, 0.0)
    }

    /// The saved selectors are resolved by ActionScript's exact equality
    /// handlers; unrecognized values leave the nested clips on frame 1.
    pub fn new_with_appearance(
        run_level: f64,
        x: f64,
        y: f64,
        root_colour: f64,
        root_hat: f64,
    ) -> Self {
        let xspeed = 1.0 + run_level / 500.0;
        let colour = (0..=10)
            .find(|candidate| root_colour == f64::from(*candidate))
            .unwrap_or(0);
        let hat = (0..=5)
            .find(|candidate| root_hat == f64::from(*candidate))
            .unwrap_or(0);
        Self {
            x,
            y,
            xspeed,
            yspeed: 0.0,
            animation_frame: 1,
            dist: 0.0,
            colour,
            hat,
            world_xspeed: xspeed,
            clip_playing: false,
            play_requested: false,
        }
    }

    /// Convert the source MovieClip `_currentframe` (one-based) to an exported
    /// texture vector index (zero-based) for running poses.
    pub fn sprite_frame_index(&self) -> usize {
        usize::from(self.animation_frame.saturating_sub(1))
    }

    /// Advances one original 50 Hz frame. `up` corresponds to Key.isDown(38).
    pub fn tick(&mut self, up: bool) {
        self.world_xspeed = self.xspeed;
        self.dist += as2_round(self.xspeed * 2.0);

        // Sprite288's timeline advances before this clip's enterFrame handler.
        // Its frame-12 action moves the chick 50 px and stops again at frame 1;
        // frame 14 calls prevFrame(), looping the airborne pose at frame 13.
        if self.clip_playing {
            match self.animation_frame {
                1..=11 => self.animation_frame += 1,
                12 => {
                    self.x = flash_twips(self.x + 50.0);
                    self.animation_frame = 1;
                    self.clip_playing = false;
                }
                13 => self.animation_frame = 14,
                14 => self.animation_frame = 13,
                _ => {}
            }
        }

        self.play_requested = false;
        if self.animation_frame < 15 {
            self.y = flash_twips(self.y + self.yspeed);
            self.yspeed += 0.5;

            if self.y > 391.0 {
                self.y = 390.0;
                self.yspeed = 0.0;
                self.animation_frame = 1;
                self.clip_playing = false;
            }
            if self.y > 390.0 {
                self.y = 390.0;
                self.yspeed = 0.0;
            }
            if self.y < 388.0 {
                self.x = flash_twips(self.x + self.xspeed);
                if self.x < 125.0 {
                    self.x = flash_twips(self.x + 1.0);
                }
                if self.yspeed < 0.0 {
                    self.animation_frame = 2;
                    self.clip_playing = false;
                }
                if self.yspeed > 0.0 {
                    self.animation_frame = 13;
                    self.clip_playing = false;
                }
            }

            self.xspeed += 0.001;
            self.x = flash_twips(self.x - self.xspeed);
            if self.xspeed > 4.0 {
                self.xspeed = 4.0;
            }
            if self.x < 100.0 {
                self.play_requested = true;
                self.clip_playing = true;
            }
            if up && self.y > 388.0 && self.animation_frame == 1 {
                self.yspeed = -15.0;
            }
        } else {
            self.y = flash_twips(self.y + self.yspeed);
            self.yspeed += 1.0;
        }
    }
}

/// An ActionScript clip's axis-aligned bounds in its own local coordinate space.
#[derive(Debug, Clone, Copy)]
struct RunningBounds {
    min_x: f64,
    max_x: f64,
    min_y: f64,
    max_y: f64,
}

impl RunningBounds {
    const fn new(min_x: f64, max_x: f64, min_y: f64, max_y: f64) -> Self {
        Self {
            min_x,
            max_x,
            min_y,
            max_y,
        }
    }

    fn union(self, other: Self) -> Self {
        Self {
            min_x: self.min_x.min(other.min_x),
            max_x: self.max_x.max(other.max_x),
            min_y: self.min_y.min(other.min_y),
            max_y: self.max_y.max(other.max_y),
        }
    }

    fn transformed(self, a: f64, b: f64, c: f64, d: f64, tx: f64, ty: f64) -> Self {
        let corners = [
            (self.min_x, self.min_y),
            (self.min_x, self.max_y),
            (self.max_x, self.min_y),
            (self.max_x, self.max_y),
        ];
        let mut result = Self::new(
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        );
        for (x, y) in corners {
            let transformed_x = a * x + c * y + tx;
            let transformed_y = b * x + d * y + ty;
            result.min_x = result.min_x.min(transformed_x);
            result.max_x = result.max_x.max(transformed_x);
            result.min_y = result.min_y.min(transformed_y);
            result.max_y = result.max_y.max(transformed_y);
        }
        result
    }

    fn intersects(self, other: Self) -> bool {
        self.min_x <= other.max_x
            && other.min_x <= self.max_x
            && self.min_y <= other.max_y
            && other.min_y <= self.max_y
    }
}

/// Bounds of the source running symbols, in MovieClip-local pixels.
fn running_source_shape_bounds(shape: u16) -> Option<RunningBounds> {
    Some(match shape {
        56 => RunningBounds::new(-6.0, 6.0, 21.35, 28.5),
        121 => RunningBounds::new(-21.0, 16.0, -28.5, 23.5),
        122 => RunningBounds::new(-19.5, 24.2, -30.2, 28.7),
        123 => RunningBounds::new(-17.25, 28.3, -31.5, 28.65),
        124 => RunningBounds::new(-14.25, 31.3, -35.25, 24.75),
        125 => RunningBounds::new(-8.85, 35.9, -40.3, 19.75),
        126 => RunningBounds::new(-2.15, 41.3, -42.85, 15.95),
        127 => RunningBounds::new(5.3, 46.25, -44.45, 13.4),
        128 => RunningBounds::new(14.65, 53.4, -41.35, 16.0),
        129 => RunningBounds::new(21.35, 58.7, -32.55, 23.8),
        130 => RunningBounds::new(25.65, 63.75, -30.25, 27.0),
        131 => RunningBounds::new(27.85, 68.2, -30.35, 27.0),
        132 => RunningBounds::new(-18.85, 22.7, -30.0, 28.05),
        133 => RunningBounds::new(1.2, 12.25, -24.55, -13.45),
        134 => RunningBounds::new(-19.35, 24.35, -25.55, 31.0),
        135 => RunningBounds::new(3.3, 14.35, -19.6, -8.55),
        _ => return None,
    })
}

fn transform_running_symbol(
    bounds: RunningBounds,
    matrix: crate::running_composition::Matrix,
) -> RunningBounds {
    bounds.transformed(
        f64::from(matrix.a),
        f64::from(matrix.b),
        f64::from(matrix.c),
        f64::from(matrix.d),
        f64::from(matrix.tx) / 20.0,
        f64::from(matrix.ty) / 20.0,
    )
}

fn running_sprite54_bounds(hat: u8) -> RunningBounds {
    match crate::running_composition::selected_hat_frame(hat, true).unwrap_or(1) {
        1 => RunningBounds::new(-14.05, 11.0, -6.65, 7.15),
        2 => RunningBounds::new(-30.5, 11.0, -21.5, 11.15),
        3 => RunningBounds::new(-31.7, 11.0, -24.0, 7.15),
        // Hat 3 selects Sprite54 frame4; Sprite51 frame1 is used here. Its live
        // child timeline is not yet threaded into running collision state.
        4 => RunningBounds::new(-30.85, 11.0, -17.85, 9.2),
        5 => RunningBounds::new(-35.2, 11.0, -29.15, 9.1),
        _ => RunningBounds::new(-36.15, 11.0, -25.15, 7.15),
    }
}

/// Sprite288 AABB from the current source display list, calibrated against the
/// normal-route Ruffle dimensions. Hat/color are selected per save; frame15
/// remains an approximate Sprite287 fall fallback.
fn running_chick_bounds(frame_number: u16, colour: u8, hat: u8) -> RunningBounds {
    if frame_number == 15 {
        return RunningBounds::new(-19.35, 24.35, -25.55, 31.0);
    }
    let composition = crate::running_composition::frame(usize::from(frame_number.clamp(1, 14)));
    let body = if colour == 0 {
        RunningBounds::new(-16.5, 18.15, -24.0, 24.0)
    } else {
        RunningBounds::new(-16.5, 16.5, -24.0, 24.0)
    };
    let mut bounds = transform_running_symbol(body, composition.colour);
    if let Some(shape) = composition.pose_shape {
        if let Some(shape_bounds) = running_source_shape_bounds(shape) {
            bounds = bounds.union(transform_running_symbol(shape_bounds, composition.pose));
        }
    }
    if let Some(hat_matrix) = composition.hat {
        bounds = bounds.union(transform_running_symbol(
            running_sprite54_bounds(hat),
            hat_matrix,
        ));
    }
    let identity = crate::running_composition::Matrix {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        tx: 0.0,
        ty: 0.0,
    };
    if let Some(shape) = composition.extra_shape {
        if let Some(shape_bounds) = running_source_shape_bounds(shape) {
            bounds = bounds.union(transform_running_symbol(shape_bounds, identity));
        }
    }
    if let Some(shape) = composition.helper_shape {
        if let Some(shape_bounds) = running_source_shape_bounds(shape) {
            bounds = bounds.union(transform_running_symbol(shape_bounds, composition.helper));
        }
    }
    bounds
}

/// Source-local Sprite288 bounds for another native scene that uses the same
/// nested running clip. Returned order is xmin, xmax, ymin, ymax in pixels.
pub(crate) fn running_chick_local_bounds(
    frame_number: u16,
    colour: u8,
    hat: u8,
) -> (f64, f64, f64, f64) {
    let bounds = running_chick_bounds(frame_number, colour, hat);
    (bounds.min_x, bounds.max_x, bounds.min_y, bounds.max_y)
}

#[cfg(test)]
mod running_bounds_tests {
    use super::{RunningScene, running_chick_bounds};

    #[test]
    fn source_running_bounds_match_normal_route_ruffle_default_dimensions() {
        let samples = [
            (1, 42.0, 57.0),
            (2, 44.95, 58.95),
            (3, 49.2, 62.15),
            (4, 49.15, 62.0),
            (5, 47.2, 61.2),
            (6, 44.4, 58.85),
            (7, 41.15, 57.85),
            (8, 42.3, 57.7),
            (9, 46.95, 58.4),
            (10, 42.5, 57.8),
            (11, 41.4, 57.35),
            (12, 38.15, 50.35),
        ];
        for (frame, expected_width, expected_height) in samples {
            let bounds = running_chick_bounds(frame, 0, 0);
            let width = bounds.max_x - bounds.min_x;
            let height = bounds.max_y - bounds.min_y;
            // Ruffle's `_width/_height` exposes its own transformed bounds; the
            // source RECT-union model should stay within 0.5px of the measured
            // normal-route fixtures, not the previous all-hats overestimate.
            assert!(
                (width - expected_width).abs() <= 0.5,
                "frame {frame} width {width}, expected {expected_width} ±0.5"
            );
            assert!(
                (height - expected_height).abs() <= 0.5,
                "frame {frame} height {height}, expected {expected_height} ±0.5"
            );
        }
    }

    #[test]
    fn source_running_bounds_follow_the_selected_sprite54_hat_frame() {
        let samples = [
            (0, 45.0306, 59.1365),
            (1, 45.4816, 68.1924),
            (2, 45.9187, 70.6752),
            (3, 45.2617, 64.5675),
            (4, 50.1952, 75.7898),
            (5, 45.0306, 59.1365),
        ];
        for (hat, expected_width, expected_height) in samples {
            let bounds = running_chick_bounds(2, 0, hat);
            let width = bounds.max_x - bounds.min_x;
            let height = bounds.max_y - bounds.min_y;
            assert!(
                (width - expected_width).abs() <= 0.001,
                "hat {hat} width {width}"
            );
            assert!(
                (height - expected_height).abs() <= 0.001,
                "hat {hat} height {height}"
            );
        }
    }

    #[test]
    fn source_running_bounds_follow_the_selected_sprite120_colour_frame() {
        let colour0 = running_chick_bounds(2, 0, 0);
        let colour1 = running_chick_bounds(2, 1, 0);
        let colour0_height = colour0.max_y - colour0.min_y;
        let colour1_height = colour1.max_y - colour1.min_y;
        assert!((colour0_height - 59.1365).abs() <= 0.001);
        assert!((colour1_height - 58.9575).abs() <= 0.001);
    }

    #[test]
    fn running_scene_carries_saved_appearance_into_chick_state() {
        let scene = RunningScene::new_with_appearance(0.0, 3.0, 4.0);
        assert_eq!(scene.chick.colour, 3);
        assert_eq!(scene.chick.hat, 4);
    }
}

fn flash_twips(value: f64) -> f64 {
    (value * 20.0).floor() / 20.0
}

/// Rotating running-training hazard from frame 16's symbol-513 clip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RunningObstacle {
    pub x: f64,
    pub y: f64,
    pub rotation: f64,
    pub variant: u8,
}

impl RunningObstacle {
    pub fn new(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            rotation: 0.0,
            variant: 1,
        }
    }

    /// Restore the cropped symbol's source registration point and scale for drawing.
    /// Shape 511's SWF bounds begin at (-33.5,-35.25) px; the root scales by 2/3.
    pub fn render_pose(&self) -> (f32, f32, f32, f32, usize) {
        let scale = 2.0_f32 / 3.0;
        let frame = usize::from(self.variant.clamp(1, 3) - 1);
        (
            self.x as f32 - 33.5 * scale,
            self.y as f32 - 35.25 * scale,
            scale,
            (self.rotation as f32).to_radians(),
            frame,
        )
    }

    fn world_bounds(&self) -> RunningBounds {
        // Root frame 16 places Sprite513 at (660,398) with a decoded 2/3 matrix.
        // Frames 1/2 use Shape511; frame 3 uses the slightly smaller Shape512.
        let local = if self.variant.clamp(1, 3) < 3 {
            RunningBounds::new(-33.5, 33.25, -35.25, 33.8)
        } else {
            RunningBounds::new(-31.4, 31.1, -31.5, 31.45)
        };
        let scale = 0.6666717529296875;
        let radians = self.rotation.to_radians();
        let (sin, cos) = radians.sin_cos();
        local.transformed(
            cos * scale,
            sin * scale,
            -sin * scale,
            cos * scale,
            self.x,
            self.y,
        )
    }

    /// Move one 50 Hz source tick. `respawn` injects Math.random-derived values
    /// only when the hazard wraps; hitTest compares transformed MovieClip AABBs.
    pub fn tick_with<F>(
        &mut self,
        world_xspeed: f64,
        chick: &mut RunningState,
        mut respawn: F,
    ) -> bool
    where
        F: FnMut() -> (f64, u8),
    {
        self.x = flash_twips(self.x - world_xspeed * 4.0);
        self.rotation -= world_xspeed * 8.0;
        if self.x < -30.0 {
            let (random_offset, variant) = respawn();
            self.x = flash_twips(self.x + 640.0 + random_offset);
            self.variant = variant.clamp(1, 3);
        }
        let chick_bounds = running_chick_bounds(chick.animation_frame, chick.colour, chick.hat)
            .transformed(1.0, 0.0, 0.0, 1.0, chick.x, chick.y);
        if self.world_bounds().intersects(chick_bounds) {
            if chick.animation_frame < 13 {
                chick.x = flash_twips(chick.x + f64::from(chick.animation_frame) * 5.0);
            }
            chick.animation_frame = 15;
            chick.clip_playing = false;
            chick.play_requested = false;
            true
        } else {
            false
        }
    }
}

/// Moving running-training coin from the frame-16 symbol-474 clip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RunningCoin {
    pub x: f64,
    pub y: f64,
}

impl RunningCoin {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Source tick: scroll, wrap below -150, then call the MovieClip-to-MovieClip
    /// hitTest. The source compares transformed clip AABBs, not shape pixels.
    pub fn tick_with<F>(
        &mut self,
        world_xspeed: f64,
        chick: &RunningState,
        mut respawn_y: F,
    ) -> bool
    where
        F: FnMut() -> f64,
    {
        self.x -= world_xspeed;
        if self.x < -150.0 {
            self.x += 940.0;
            self.y = respawn_y();
        }
        let coin_bounds = RunningBounds::new(-11.0, 11.0, -11.0, 11.0)
            .transformed(1.0, 0.0, 0.0, 1.0, self.x, self.y);
        let chick_bounds = running_chick_bounds(chick.animation_frame, chick.colour, chick.hat)
            .transformed(1.0, 0.0, 0.0, 1.0, chick.x, chick.y);
        let overlaps = coin_bounds.intersects(chick_bounds);
        if overlaps {
            self.x += 940.0;
            self.y = respawn_y();
            true
        } else {
            false
        }
    }
}

/// End-to-end running minigame slice: frame-16 chick, coins, and looping
/// obstacle clip. Obstacle collision uses the source clips' transformed AABBs.
#[derive(Debug, Clone, PartialEq)]
pub struct RunningScene {
    pub chick: RunningState,
    pub obstacles: Vec<RunningObstacle>,
    pub coins: Vec<RunningCoin>,
    pub collected_coins: u32,
    nested_sprite287_frame: Option<u8>,
    root_transitioned: bool,
}

impl RunningScene {
    /// Frame-16 matrices place Sprite288 at (70,391) and Sprite513 at (660,398).
    pub fn new(run_level: f64) -> Self {
        Self::new_with_appearance(run_level, 0.0, 0.0)
    }

    /// Root frame16 constructor with the saved Sprite120/Sprite54 selectors.
    pub fn new_with_appearance(run_level: f64, root_colour: f64, root_hat: f64) -> Self {
        Self {
            chick: RunningState::new_with_appearance(run_level, 70.0, 391.0, root_colour, root_hat),
            obstacles: vec![RunningObstacle::new(660.0, 398.0)],
            coins: vec![
                RunningCoin::new(1_348.55, 290.0),
                RunningCoin::new(988.55, 150.0),
            ],
            collected_coins: 0,
            nested_sprite287_frame: None,
            root_transitioned: false,
        }
    }

    /// Existing deterministic obstacle-only test interface; runtime code uses
    /// `tick_with_coin_respawn` to inject both random streams.
    pub fn tick_with<F>(&mut self, up: bool, mut respawn: F) -> bool
    where
        F: FnMut() -> (f64, u8),
    {
        self.tick_with_coin_respawn(up, &mut respawn, || 265.0)
    }

    /// Follow frame-16 display-list enterFrame order: depth-41/43 coins, then
    /// depth-45 Sprite513, then depth-47 chick. Random sources are injectable.
    pub fn tick_with_coin_respawn<F, G>(
        &mut self,
        up: bool,
        mut respawn: F,
        mut coin_respawn_y: G,
    ) -> bool
    where
        F: FnMut() -> (f64, u8),
        G: FnMut() -> f64,
    {
        let world_xspeed = self.chick.world_xspeed;
        for coin in &mut self.coins {
            if coin.tick_with(world_xspeed, &self.chick, &mut coin_respawn_y) {
                self.collected_coins += 1;
            }
        }

        let nested_was_active = self.nested_sprite287_frame.is_some();
        let mut hit = false;
        for obstacle in &mut self.obstacles {
            hit |= obstacle.tick_with(world_xspeed, &mut self.chick, || respawn());
        }
        if hit && !nested_was_active {
            // Sprite287 is a 68-frame child placed on Sprite288 frame 15. Ruffle
            // logs its frame-68 action at tick 183, 65 ticks after this hit at
            // tick 118; accounting for insertion-pass clip advancement gives
            // the child post-dispatch frame 3, then one frame per scene tick.
            self.nested_sprite287_frame = Some(3);
        }

        self.chick.tick(up);
        if nested_was_active {
            self.advance_nested_sprite287();
        }
        hit
    }

    fn advance_nested_sprite287(&mut self) {
        let Some(frame) = self.nested_sprite287_frame else {
            return;
        };
        // Source frames 19..67 move the parent chick left; frame 68 calls
        // `_root.nextFrame()`. The first two timeline steps occur on insertion.
        if (19..=67).contains(&frame) {
            self.chick.x = flash_twips(self.chick.x - self.chick.xspeed);
        }
        if frame == 67 {
            self.nested_sprite287_frame = Some(68);
            self.root_transitioned = true;
        } else {
            self.nested_sprite287_frame = Some(frame + 1);
        }
    }

    /// Frame 68 of nested Sprite287 executes `_root.nextFrame()` after its fall.
    pub fn is_finished(&self) -> bool {
        self.root_transitioned
    }
}
