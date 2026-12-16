//! Native event model for Beginner Natural World (root frames 29 → 30).
//!
//! Source evidence: `reverse-engineering/export/scripts/frame_29/` and the
//! frame-30 settlement script. The model is wired through `RaceSimulation` and
//! the main race renderer; full native frame-30 Xvfb completion is unverified.

use crate::game_flow::RaceCourse;
use crate::race::{RaceFinishOrder, RaceRacerId, RacerMode, RacerPalette};
use crate::save_data::{RuntimeData, SavedData};

pub const NATURAL_WORLD_EVENT_FRAME: u16 = 29;
pub const NATURAL_WORLD_RESULTS_FRAME: u16 = 30;
pub const NATURAL_WORLD_GO_FRAME: u16 = 150;
pub const NATURAL_WORLD_TERRAIN_INSTANCE_ORIGIN_WORLD: (f64, f64) = (-741.25, 294.6);
/// Sprite 626 is placed at this source transform on frame 29.
pub const NATURAL_WORLD_WATER_INSTANCE_ORIGIN_WORLD: (f64, f64) = (536.6, 446.95);
/// Sprite 626's cropped alpha raster starts at instance origin + local bounds
/// (-484.6, -35), not at the movie clip's transform translation.
pub const NATURAL_WORLD_WATER_RASTER_ORIGIN_WORLD: (f64, f64) = (52.0, 411.95);
/// Sprite 624 is rendered from its crop at local bounds (-1240, -185.35).
pub const NATURAL_WORLD_TERRAIN_ORIGIN_WORLD: (f64, f64) = (-1981.25, 109.25);

const ENEMY_LEVEL_BASE: f64 = 75.0;
const START_X: f64 = -1894.0;
const START_Y: [f64; 4] = [39.75, 72.3, 104.85, 137.4];
const START_SCALE: [f32; 4] = [1.0, 0.890_914_9, 1.109_085_1, 1.0];
const CAMERA_START_X: f64 = -1660.0;
const CAMERA_MIN_X: f64 = -1660.0;
const CAMERA_MAX_X: f64 = 950.0;
const CAMERA_Y: f64 = 240.0;
const CAMERA_SCALE_X: f64 = 0.888_885_498_046_875;
const CAMERA_SCALE_Y: f64 = 0.999_938_964_843_75;
const RACER_BOUNDS_ORIGIN: (f64, f64) = (-34.35, -52.65);
const RACER_BOUNDS_SIZE: (f64, f64) = (151.0, 105.0);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NaturalWorldCamera {
    x: f64,
    y: f64,
}

impl NaturalWorldCamera {
    pub const fn new() -> Self {
        Self {
            x: CAMERA_START_X,
            y: CAMERA_Y,
        }
    }

    pub const fn x(&self) -> f64 {
        self.x
    }

    pub const fn y(&self) -> f64 {
        self.y
    }

    pub const fn scale(&self) -> (f64, f64) {
        (CAMERA_SCALE_X, CAMERA_SCALE_Y)
    }

    pub fn tick(&mut self, player_world_x: f64) {
        self.x += (player_world_x - self.x) / 8.0;
        self.x = self.x.clamp(CAMERA_MIN_X, CAMERA_MAX_X);
    }

    pub fn world_to_stage(&self, world_x: f64, world_y: f64) -> (f32, f32) {
        (
            (320.0 + (world_x - self.x) * CAMERA_SCALE_X) as f32,
            (240.0 + (world_y - self.y) * CAMERA_SCALE_Y) as f32,
        )
    }
}

impl Default for NaturalWorldCamera {
    fn default() -> Self {
        Self::new()
    }
}

/// Axis-aligned world bounds for the source collision clips. Sprite 624 terrain
/// can be supplied as an alpha mask; the other trigger boxes are approximate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NaturalWorldRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl NaturalWorldRect {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn contains_point(&self, x: f64, y: f64) -> bool {
        x >= self.x && x <= self.x + self.width && y >= self.y && y <= self.y + self.height
    }

    fn overlaps(&self, (left, top, right, bottom): (f64, f64, f64, f64)) -> bool {
        left < self.x + self.width
            && right > self.x
            && top < self.y + self.height
            && bottom > self.y
    }
}

/// Alpha raster for collision clips when the source PNG mask is available.
/// Coordinates are in world pixels; put the transformed source sprite origin
/// in `world_x/world_y` before passing a mask to the course.
#[derive(Debug, Clone, PartialEq)]
pub struct NaturalWorldAlphaMask {
    width: usize,
    height: usize,
    alpha: Vec<u8>,
    world_x: f64,
    world_y: f64,
}

impl NaturalWorldAlphaMask {
    pub fn new(width: usize, height: usize, alpha: Vec<u8>, world_x: f64, world_y: f64) -> Self {
        assert_eq!(alpha.len(), width.saturating_mul(height));
        Self {
            width,
            height,
            alpha,
            world_x,
            world_y,
        }
    }

    pub fn hit_test(&self, world_x: f64, world_y: f64) -> bool {
        let x = (world_x - self.world_x).floor();
        let y = (world_y - self.world_y).floor();
        if x < 0.0 || y < 0.0 || x >= self.width as f64 || y >= self.height as f64 {
            return false;
        }
        self.alpha[y as usize * self.width + x as usize] > 0
    }

    pub fn overlaps_rect(&self, (left, top, right, bottom): (f64, f64, f64, f64)) -> bool {
        if self.width == 0 || self.height == 0 || left >= right || top >= bottom {
            return false;
        }
        let min_x = ((left - self.world_x).floor() as isize).max(0);
        let min_y = ((top - self.world_y).floor() as isize).max(0);
        let max_x = ((right - self.world_x).ceil() as isize - 1).min(self.width as isize - 1);
        let max_y = ((bottom - self.world_y).ceil() as isize - 1).min(self.height as isize - 1);
        if min_x > max_x || min_y > max_y {
            return false;
        }
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let pixel_left = self.world_x + x as f64;
                let pixel_top = self.world_y + y as f64;
                if self.alpha[y as usize * self.width + x as usize] > 0
                    && pixel_left < right
                    && pixel_left + 1.0 > left
                    && pixel_top < bottom
                    && pixel_top + 1.0 > top
                {
                    return true;
                }
            }
        }
        false
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NaturalWorldCollisionMap {
    pub terrain: Option<crate::race::RaceTerrainMask>,
    pub jump_sensor: NaturalWorldRect,
    pub launch_sensor: NaturalWorldRect,
    pub water_sensor: NaturalWorldRect,
    pub finish_sensor: NaturalWorldRect,
    pub jump_alpha_mask: Option<NaturalWorldAlphaMask>,
    pub launch_alpha_mask: Option<NaturalWorldAlphaMask>,
    pub water_alpha_mask: Option<crate::race::RaceTerrainMask>,
    pub finish_alpha_mask: Option<NaturalWorldAlphaMask>,
}

impl NaturalWorldCollisionMap {
    pub fn with_terrain(mut self, terrain: crate::race::RaceTerrainMask) -> Self {
        self.terrain = Some(terrain);
        self
    }

    /// Builds the terrain mask from the exported sprite 624 alpha pixels.
    pub fn with_source_terrain_alpha(mut self, alpha: Vec<u8>) -> Self {
        self.terrain = Some(crate::race::RaceTerrainMask::new(
            3277,
            371,
            alpha,
            NATURAL_WORLD_TERRAIN_ORIGIN_WORLD.0,
            NATURAL_WORLD_TERRAIN_ORIGIN_WORLD.1,
        ));
        self
    }

    /// Builds Sprite 626's point-hit alpha mask from its exported cropped PNG.
    /// The PNG raster origin differs from the frame-29 instance transform.
    pub fn with_source_water_alpha(mut self, width: usize, height: usize, alpha: Vec<u8>) -> Self {
        self.water_alpha_mask = Some(crate::race::RaceTerrainMask::new(
            width,
            height,
            alpha,
            NATURAL_WORLD_WATER_RASTER_ORIGIN_WORLD.0,
            NATURAL_WORLD_WATER_RASTER_ORIGIN_WORLD.1,
        ));
        self
    }

    pub fn with_water_mask(mut self, water: crate::race::RaceTerrainMask) -> Self {
        self.water_alpha_mask = Some(water);
        self
    }
}

impl Default for NaturalWorldCollisionMap {
    fn default() -> Self {
        Self {
            terrain: None,
            jump_sensor: NaturalWorldRect::new(-780.0, 69.75, 57.788_284_301_757_81, 46.0),
            launch_sensor: NaturalWorldRect::new(-740.0, 185.0, 40.0, 410.0),
            water_sensor: NaturalWorldRect::new(536.6, 446.95, 952.0, 69.0),
            finish_sensor: NaturalWorldRect::new(
                1210.35,
                331.25,
                55.619_308_471_679_69,
                423.354_736_328_125,
            ),
            jump_alpha_mask: None,
            launch_alpha_mask: None,
            water_alpha_mask: None,
            finish_alpha_mask: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NaturalWorldResult {
    pub place: u8,
    pub position: &'static str,
    pub details: String,
    pub prize_awarded: bool,
    /// The source calls `SharedObject.flush()` when the Bowler Hat unlock is new.
    pub flush_save_now: bool,
    pub rank_sprite_frame: u8,
    pub menu_target_frame: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NaturalWorldRacer {
    pub id: RaceRacerId,
    pub world_x: f64,
    pub start_world_x: f64,
    pub world_y: f64,
    pub ground_y: f64,
    pub run_level: f64,
    pub fly_level: f64,
    pub swim_level: f64,
    pub ai_level: Option<f64>,
    pub delay: f64,
    pub mode: RacerMode,
    pub animation_frame: u8,
    pub yspeed: f64,
    pub palette: RacerPalette,
    pub source_scale: f32,
}

impl NaturalWorldRacer {
    pub fn screen_position(&self, camera: &NaturalWorldCamera) -> (f32, f32) {
        let (anchor_x, anchor_y) = camera.world_to_stage(self.world_x, self.world_y);
        (
            anchor_x
                + (RACER_BOUNDS_ORIGIN.0 * f64::from(self.source_scale) * CAMERA_SCALE_X) as f32,
            anchor_y
                + (RACER_BOUNDS_ORIGIN.1 * f64::from(self.source_scale) * CAMERA_SCALE_Y) as f32,
        )
    }

    fn tick_active(&mut self) {
        let skill = self.ai_level.unwrap_or(match self.mode {
            RacerMode::Running | RacerMode::Jumping | RacerMode::Landing => self.run_level,
            RacerMode::Flying | RacerMode::FlightIntro => self.fly_level,
            RacerMode::Swimming => self.swim_level,
        });
        match self.mode {
            RacerMode::Running => {
                self.world_y += self.yspeed;
                self.yspeed += 1.0;
                if self.animation_frame > 12 {
                    self.animation_frame = 1;
                }
                if self.animation_frame == 1 {
                    self.delay -= 1.0;
                    if self.delay <= 0.0 {
                        self.delay = (1750.0 - skill) / 100.0;
                        self.animation_frame = 2;
                    }
                } else {
                    self.world_x += skill / 100.0;
                    if self.animation_frame == 12 {
                        self.animation_frame = 1;
                    } else {
                        self.animation_frame += 1;
                    }
                }
            }
            RacerMode::Flying | RacerMode::FlightIntro => {
                self.world_y += 1.0;
                self.world_x += (20.0 + skill) / 200.0;
                if self.animation_frame < 23 {
                    self.animation_frame += 1;
                    if self.animation_frame == 23 {
                        self.world_x += 70.0;
                        if self.mode == RacerMode::FlightIntro {
                            self.mode = RacerMode::Flying;
                        }
                    }
                }
            }
            RacerMode::Swimming => {
                self.animation_frame = 31;
                self.world_x += 1.0 + skill / 200.0;
            }
            RacerMode::Jumping => {
                if self.animation_frame < 23 {
                    self.animation_frame += 1;
                }
                if self.animation_frame == 23 {
                    self.world_x += 70.0;
                    self.mode = RacerMode::Flying;
                }
            }
            RacerMode::Landing => {
                if self.animation_frame < 30 {
                    self.animation_frame += 1;
                }
                if self.animation_frame == 30 {
                    self.mode = RacerMode::Running;
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NaturalWorldRace {
    racers: [NaturalWorldRacer; 4],
    camera: NaturalWorldCamera,
    countdown_frame: u16,
    go: bool,
    jump_triggered: [bool; 4],
    finish_order: RaceFinishOrder,
    result: Option<NaturalWorldResult>,
}

impl NaturalWorldRace {
    /// Creates the source frame-29 roster. `random_units` correspond to the
    /// three independent `Math.random()` samples used for rival levels.
    pub fn new(run_levels: [f64; 3], random_units: [f64; 3]) -> Self {
        let rival_levels = random_units.map(|unit| ENEMY_LEVEL_BASE - 50.0 + unit * 100.0);
        let make_racer = |index: usize,
                          id: RaceRacerId,
                          levels: [f64; 3],
                          ai_level: Option<f64>,
                          palette: RacerPalette| {
            NaturalWorldRacer {
                id,
                world_x: START_X,
                start_world_x: START_X,
                world_y: START_Y[index],
                ground_y: START_Y[index],
                run_level: levels[0],
                fly_level: levels[1],
                swim_level: levels[2],
                ai_level,
                delay: (1750.0 - ai_level.unwrap_or(levels[0])) / 100.0,
                mode: RacerMode::Running,
                animation_frame: 1,
                yspeed: 0.0,
                palette,
                source_scale: START_SCALE[index],
            }
        };
        let rival = |index: usize, id, level, palette| {
            make_racer(index, id, [level; 3], Some(level), palette)
        };
        Self {
            racers: [
                rival(
                    0,
                    RaceRacerId::RivalOne,
                    rival_levels[0],
                    RacerPalette::Green,
                ),
                rival(
                    1,
                    RaceRacerId::RivalTwo,
                    rival_levels[1],
                    RacerPalette::Orange,
                ),
                rival(
                    2,
                    RaceRacerId::RivalThree,
                    rival_levels[2],
                    RacerPalette::Pink,
                ),
                make_racer(
                    3,
                    RaceRacerId::Player,
                    run_levels,
                    None,
                    RacerPalette::Yellow,
                ),
            ],
            camera: NaturalWorldCamera::new(),
            countdown_frame: 1,
            go: false,
            jump_triggered: [false; 4],
            finish_order: RaceFinishOrder::new(),
            result: None,
        }
    }

    pub fn tick(&mut self) {
        self.tick_with_collisions(&NaturalWorldCollisionMap::default());
    }

    pub fn tick_with_collisions(&mut self, collisions: &NaturalWorldCollisionMap) {
        if !self.go {
            if self.countdown_frame < NATURAL_WORLD_GO_FRAME {
                self.countdown_frame += 1;
                if self.countdown_frame == NATURAL_WORLD_GO_FRAME {
                    self.go = true;
                }
            }
            return;
        }

        // Ruffle's forced-frame trace measured water -> racers -> camera ->
        // terrain -> finish -> jump-sensor callbacks. Keep each phase explicit:
        // moving racers can cross the finish in this same tick, and a jump sensor
        // starts after the chick's enterFrame handler has already advanced it.
        for id in [
            RaceRacerId::Player,
            RaceRacerId::RivalOne,
            RaceRacerId::RivalTwo,
            RaceRacerId::RivalThree,
        ] {
            resolve_racer_water(&mut self.racers[racer_index(id)], collisions);
        }
        if self.finish_order.complete() {
            return;
        }

        for racer in &mut self.racers {
            racer.tick_active();
        }
        self.camera.tick(self.racers[3].world_x);

        if let Some(terrain) = collisions.terrain.as_ref() {
            for racer in &mut self.racers {
                resolve_racer_terrain(racer, terrain);
            }
        }
        if register_finish_crossings(&mut self.finish_order, &self.racers, collisions) {
            return;
        }
        for id in [
            RaceRacerId::Player,
            RaceRacerId::RivalOne,
            RaceRacerId::RivalTwo,
            RaceRacerId::RivalThree,
        ] {
            let index = racer_index(id);
            let racer = &mut self.racers[index];
            if !self.jump_triggered[index]
                && racer.mode == RacerMode::Running
                && (2..5).contains(&racer.animation_frame)
                && collisions.jump_alpha_mask.as_ref().map_or_else(
                    || collisions.jump_sensor.overlaps(racer_bounds(racer)),
                    |mask| mask.overlaps_rect(racer_bounds(racer)),
                )
            {
                racer.world_y -= 2.0;
                racer.animation_frame = 13;
                racer.mode = RacerMode::Jumping;
                self.jump_triggered[index] = true;
            }
        }

        for racer in &mut self.racers {
            if racer.mode != RacerMode::Flying
                && racer.animation_frame < 13
                && collisions.launch_alpha_mask.as_ref().map_or_else(
                    || collisions.launch_sensor.overlaps(racer_bounds(racer)),
                    |mask| mask.overlaps_rect(racer_bounds(racer)),
                )
            {
                racer.mode = RacerMode::Flying;
                racer.animation_frame = 13;
            }
        }
    }

    pub const fn jump_triggered(&self, id: RaceRacerId) -> bool {
        self.jump_triggered[racer_index(id)]
    }

    pub fn for_course(
        course: RaceCourse,
        run_levels: [f64; 3],
        random_units: [f64; 3],
    ) -> Option<Self> {
        (course == RaceCourse::NaturalWorld).then(|| Self::new(run_levels, random_units))
    }

    pub const fn racers(&self) -> &[NaturalWorldRacer; 4] {
        &self.racers
    }

    pub fn racer_mut(&mut self, id: RaceRacerId) -> &mut NaturalWorldRacer {
        &mut self.racers[racer_index(id)]
    }

    pub const fn camera(&self) -> &NaturalWorldCamera {
        &self.camera
    }

    pub const fn countdown_frame(&self) -> u16 {
        self.countdown_frame
    }

    pub const fn countdown_asset_frame(&self) -> Option<u16> {
        if self.go {
            None
        } else {
            Some(self.countdown_frame)
        }
    }

    pub const fn go(&self) -> bool {
        self.go
    }

    pub const fn finish_order(&self) -> &RaceFinishOrder {
        &self.finish_order
    }

    pub const fn finished(&self) -> bool {
        self.finish_order.complete()
    }

    pub const fn results_frame(&self) -> Option<u16> {
        if self.finish_order.complete() {
            Some(NATURAL_WORLD_RESULTS_FRAME)
        } else {
            None
        }
    }

    pub const fn result(&self) -> Option<&NaturalWorldResult> {
        self.result.as_ref()
    }

    /// Settles the frame-30 award and stores the immediate `hat2` SharedObject
    /// unlock. Money is updated in the live runtime; the source autosaves it.
    pub fn settle_result(
        &mut self,
        runtime: &mut RuntimeData,
        saved: &mut SavedData,
    ) -> Option<NaturalWorldResult> {
        if let Some(result) = &self.result {
            return Some(result.clone());
        }
        if !self.finished() {
            return None;
        }
        let place = self.finish_order.player_place()?;
        let prize_already_won = runtime.hat_unlocks[0] == 1.0;
        let prize_awarded = place == 1 && !prize_already_won;
        if prize_awarded {
            runtime.hat_unlocks[0] = 1.0;
            runtime.money += 50.0;
            saved.set("hat2", 1.0);
        }
        let (position, details) = natural_world_result_copy(place, prize_already_won)?;
        let result = NaturalWorldResult {
            place,
            position,
            details,
            prize_awarded,
            flush_save_now: prize_awarded,
            rank_sprite_frame: place,
            menu_target_frame: 9,
        };
        self.result = Some(result.clone());
        Some(result)
    }
}

const fn racer_index(id: RaceRacerId) -> usize {
    match id {
        RaceRacerId::RivalOne => 0,
        RaceRacerId::RivalTwo => 1,
        RaceRacerId::RivalThree => 2,
        RaceRacerId::Player => 3,
    }
}

fn register_finish_crossings(
    finish_order: &mut RaceFinishOrder,
    racers: &[NaturalWorldRacer; 4],
    collisions: &NaturalWorldCollisionMap,
) -> bool {
    for id in [
        RaceRacerId::Player,
        RaceRacerId::RivalOne,
        RaceRacerId::RivalTwo,
        RaceRacerId::RivalThree,
    ] {
        let bounds = racer_bounds(&racers[racer_index(id)]);
        let overlaps = collisions.finish_alpha_mask.as_ref().map_or_else(
            || collisions.finish_sensor.overlaps(bounds),
            |mask| mask.overlaps_rect(bounds),
        );
        if finish_order.observe(id, overlaps) {
            return true;
        }
    }
    false
}

fn racer_bounds(racer: &NaturalWorldRacer) -> (f64, f64, f64, f64) {
    let scale = f64::from(racer.source_scale);
    let left = racer.world_x + RACER_BOUNDS_ORIGIN.0 * scale;
    let top = racer.world_y + RACER_BOUNDS_ORIGIN.1 * scale;
    (
        left,
        top,
        left + RACER_BOUNDS_SIZE.0 * scale,
        top + RACER_BOUNDS_SIZE.1 * scale,
    )
}

fn terrain_probe_y_offset(id: RaceRacerId) -> f64 {
    match id {
        RaceRacerId::RivalOne | RaceRacerId::Player => 25.0,
        RaceRacerId::RivalTwo => 23.0,
        RaceRacerId::RivalThree => 30.0,
    }
}

fn resolve_racer_terrain(
    racer: &mut NaturalWorldRacer,
    terrain: &crate::race::RaceTerrainMask,
) -> bool {
    let probe_y = terrain_probe_y_offset(racer.id);
    match racer.mode {
        RacerMode::Running => {
            while terrain.hit_test(racer.world_x, racer.world_y + probe_y) {
                racer.world_y -= 1.0;
                racer.yspeed = 0.0;
            }
            false
        }
        RacerMode::Flying | RacerMode::FlightIntro => {
            if terrain.hit_test(racer.world_x, racer.world_y + probe_y) {
                racer.mode = RacerMode::Landing;
                racer.yspeed = 0.0;
                true
            } else {
                false
            }
        }
        RacerMode::Swimming => {
            while terrain.hit_test(racer.world_x, racer.world_y + probe_y) {
                racer.world_y -= 1.0;
                racer.yspeed = 0.0;
                racer.mode = RacerMode::Running;
                racer.animation_frame = 1;
            }
            false
        }
        RacerMode::Jumping | RacerMode::Landing => false,
    }
}

fn resolve_racer_water(racer: &mut NaturalWorldRacer, collisions: &NaturalWorldCollisionMap) {
    loop {
        let inside = collisions.water_alpha_mask.as_ref().map_or_else(
            || {
                collisions
                    .water_sensor
                    .contains_point(racer.world_x, racer.world_y)
            },
            |mask| mask.hit_test(racer.world_x, racer.world_y),
        );
        if !inside {
            break;
        }
        racer.world_y -= 1.0;
        racer.yspeed = 0.0;
        racer.mode = RacerMode::Swimming;
    }
}

fn natural_world_result_copy(place: u8, prize_already_won: bool) -> Option<(&'static str, String)> {
    let copy = match place {
        1 if prize_already_won => (
            "You came first!",
            "You have already won the prizes for this race".to_owned(),
        ),
        1 => (
            "You came first!",
            "You win 50 coins and have unlocked the bowler hat (you can purchase this in the shop for 100 coins)".to_owned(),
        ),
        2 => (
            "You came second!",
            "So close yet so far. Train up your duck then come back and try again".to_owned(),
        ),
        3 => (
            "You came third",
            "At least you wern't last. Train up your duck then come back and try again".to_owned(),
        ),
        4 => (
            "You came last",
            "Oh no! Train up your duck then come back and try again".to_owned(),
        ),
        _ => return None,
    };
    Some(copy)
}
