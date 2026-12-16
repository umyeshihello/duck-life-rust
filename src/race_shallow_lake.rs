use crate::{
    game_flow::RaceCourse,
    race::{
        RaceCamera, RaceFinishOrder, RaceRacer, RaceRacerId, RaceResultText, RaceTerrainMask,
        RacerMode, RacerPalette, race_result_text,
    },
    save_data::{RuntimeData, SavedData},
};

pub const SHALLOW_LAKE_EVENT_FRAME: u8 = 27;
pub const SHALLOW_LAKE_RESULT_FRAME: u8 = 28;
pub const LAKE_GO_FRAME: u16 = 150;
pub const SHALLOW_LAKE_TICK_HZ: u16 = 50;
pub const SHALLOW_LAKE_STAGE_SIZE: (u16, u16) = (640, 480);

const LAKE_ENEMY_LEVEL: f64 = 75.0;
const RACER_START_X: f64 = -24.0;
const RACER_START_Y: [f64; 4] = [179.75, 242.3, 304.85, 367.4];
const RACER_SCALES: [f32; 4] = [1.0, 0.890_914_9, 1.109_085_1, 1.0];
const RACER_SCREEN_ORIGINS: [(f32, f32); 4] = [
    (-58.35, 127.1),
    (-54.602_928, 195.393_33),
    (-62.097_073, 246.456_67),
    (-58.35, 314.75),
];
const RACER_BOUNDS: (f64, f64) = (151.0, 105.0);
const RACER_BOUNDS_ORIGIN: (f64, f64) = (-34.35, -52.65);

pub const SOURCE_JUMP_SENSOR: LakeWorldRect = LakeWorldRect {
    x: -794.0,
    y: 69.75,
    width: 57.788_284_301_757_81,
    height: 46.0,
};
pub const SOURCE_AUTO_FLIGHT_SENSOR: LakeWorldRect = LakeWorldRect {
    x: -745.0,
    y: 175.95,
    width: 40.0,
    height: 410.0,
};
pub const SOURCE_FINISH_LINE: LakeWorldRect = LakeWorldRect {
    x: 1210.35,
    y: 331.25,
    width: 55.619_308_471_679_69,
    height: 423.354_736_328_125,
};

pub const SHALLOW_LAKE_TERRAIN_ORIGIN: (f64, f64) = (-741.25, 294.6);
pub const SHALLOW_LAKE_WATER_ORIGIN: (f64, f64) = (536.6, 446.95);
const COUNTDOWN_ROOT_ORIGIN: (f64, f64) = (210.05, 240.0);
const COUNTDOWN_TEXTURE_BOUNDS_ORIGIN: (f64, f64) = (-80.0, -80.0);
const FINISH_LINE_SCALE: f64 = 0.539_993_286_132_812_5;
const ENERGY_MARKER_START_X: f64 = 210.0;
const ENERGY_MARKER_MIN_X: f64 = 210.0;
const ENERGY_MARKER_MAX_X: f64 = 950.0;
const SOURCE_VIEWPORT_X: f64 = 320.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LakeSpritePlacement {
    pub sprite_id: u16,
    pub position: (f64, f64),
    pub scale: (f64, f64),
    pub visible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LakeRacerRender {
    pub id: RaceRacerId,
    pub sprite_frame: u8,
    pub palette: RacerPalette,
    pub mode: RacerMode,
    pub texture_top_left: (f64, f64),
    pub scale: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShallowLakeRenderState {
    pub timeline_frame: u8,
    pub countdown_frame: Option<u16>,
    pub countdown_sprite_id: Option<u16>,
    pub countdown_top_left: Option<(f64, f64)>,
    pub racers: [LakeRacerRender; 4],
    pub terrain: LakeSpritePlacement,
    pub water: LakeSpritePlacement,
    pub finish_line: LakeSpritePlacement,
    pub manual_jump_sensor: LakeSpritePlacement,
    pub auto_flight_sensor: LakeSpritePlacement,
    pub camera_scroll: (f64, f64),
    pub energy_marker_x: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LakeWorldRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl LakeWorldRect {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

/// Isolated simulation for the Beginner Shallow Lake root frames 27→28.
#[derive(Debug, Clone, PartialEq)]
pub struct ShallowLakeRace {
    racers: [RaceRacer; 4],
    camera: RaceCamera,
    countdown_frame: u16,
    go: bool,
    jump_triggered: [bool; 4],
    finish_order: RaceFinishOrder,
    result: Option<RaceResultText>,
    energy_marker_x: f64,
}

impl ShallowLakeRace {
    /// `random_units` are the three independent source `Math.random()` samples.
    pub fn new(player_levels: [f64; 3], random_units: [f64; 3]) -> Self {
        let enemy_levels = random_units.map(|unit| LAKE_ENEMY_LEVEL - 50.0 + unit * 100.0);
        let racer = |index: usize,
                     id: RaceRacerId,
                     palette: RacerPalette,
                     levels: [f64; 3],
                     ai_level: Option<f64>| {
            RaceRacer {
                id,
                world_x: RACER_START_X,
                start_world_x: RACER_START_X,
                world_y: RACER_START_Y[index],
                ground_y: RACER_START_Y[index],
                run_level: levels[0],
                fly_level: levels[1],
                swim_level: levels[2],
                ai_level,
                delay: (1750.0 - ai_level.unwrap_or(levels[0])) / 100.0,
                mode: RacerMode::Running,
                animation_frame: 1,
                yspeed: 0.0,
                palette,
                screen_origin: RACER_SCREEN_ORIGINS[index],
                source_scale: RACER_SCALES[index],
            }
        };
        let rival =
            |index: usize, id, palette, level| racer(index, id, palette, [level; 3], Some(level));
        Self {
            racers: [
                rival(
                    0,
                    RaceRacerId::RivalOne,
                    RacerPalette::Green,
                    enemy_levels[0],
                ),
                rival(
                    1,
                    RaceRacerId::RivalTwo,
                    RacerPalette::Pink,
                    enemy_levels[1],
                ),
                rival(
                    2,
                    RaceRacerId::RivalThree,
                    RacerPalette::Orange,
                    enemy_levels[2],
                ),
                racer(
                    3,
                    RaceRacerId::Player,
                    RacerPalette::Yellow,
                    player_levels,
                    None,
                ),
            ],
            camera: RaceCamera::with_bounds(
                SOURCE_VIEWPORT_X,
                SOURCE_VIEWPORT_X,
                SOURCE_VIEWPORT_X,
            ),
            countdown_frame: 1,
            go: false,
            jump_triggered: [false; 4],
            finish_order: RaceFinishOrder::new(),
            result: None,
            energy_marker_x: ENERGY_MARKER_START_X,
        }
    }

    pub const fn course(&self) -> RaceCourse {
        RaceCourse::ShallowLake
    }

    pub const fn camera(&self) -> &RaceCamera {
        &self.camera
    }

    pub const fn racers(&self) -> &[RaceRacer; 4] {
        &self.racers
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

    pub const fn jump_triggered(&self, racer: RaceRacerId) -> bool {
        self.jump_triggered[racer_index(racer)]
    }

    pub const fn finish_order(&self) -> &RaceFinishOrder {
        &self.finish_order
    }

    pub const fn finished(&self) -> bool {
        self.finish_order.complete()
    }

    pub const fn timeline_frame(&self) -> u8 {
        if self.finished() {
            SHALLOW_LAKE_RESULT_FRAME
        } else {
            SHALLOW_LAKE_EVENT_FRAME
        }
    }

    pub const fn result_text(&self) -> Option<&RaceResultText> {
        self.result.as_ref()
    }

    pub const fn energy_marker_x(&self) -> f64 {
        self.energy_marker_x
    }

    /// Source-derived draw plan for frame 27 (or frame 28 after all finish).
    /// The stage projection is fixed; frame 27's `cam` clip only moves the
    /// Energy marker, not the race world.
    pub fn render_state(&self) -> ShallowLakeRenderState {
        let racers = std::array::from_fn(|index| {
            let racer = self.racers[index];
            let scale = f64::from(racer.source_scale);
            LakeRacerRender {
                id: racer.id,
                sprite_frame: racer.animation_frame,
                palette: racer.palette,
                mode: racer.mode,
                texture_top_left: (
                    racer.world_x + RACER_BOUNDS_ORIGIN.0 * scale,
                    racer.world_y + RACER_BOUNDS_ORIGIN.1 * scale,
                ),
                scale,
            }
        });
        let countdown_frame = self.countdown_asset_frame();
        ShallowLakeRenderState {
            timeline_frame: self.timeline_frame(),
            countdown_frame,
            countdown_sprite_id: countdown_frame.map(|_| 632),
            countdown_top_left: countdown_frame.map(|_| {
                (
                    COUNTDOWN_ROOT_ORIGIN.0 + COUNTDOWN_TEXTURE_BOUNDS_ORIGIN.0,
                    COUNTDOWN_ROOT_ORIGIN.1 + COUNTDOWN_TEXTURE_BOUNDS_ORIGIN.1,
                )
            }),
            racers,
            terrain: LakeSpritePlacement {
                sprite_id: 624,
                position: SHALLOW_LAKE_TERRAIN_ORIGIN,
                scale: (1.0, 1.0),
                visible: true,
            },
            water: LakeSpritePlacement {
                sprite_id: 626,
                position: SHALLOW_LAKE_WATER_ORIGIN,
                scale: (1.0, 1.0),
                visible: true,
            },
            finish_line: LakeSpritePlacement {
                sprite_id: 628,
                position: (SOURCE_FINISH_LINE.x, SOURCE_FINISH_LINE.y),
                scale: (FINISH_LINE_SCALE, FINISH_LINE_SCALE),
                visible: true,
            },
            manual_jump_sensor: LakeSpritePlacement {
                sprite_id: 602,
                position: (SOURCE_JUMP_SENSOR.x, SOURCE_JUMP_SENSOR.y),
                scale: (1.229_537_963_867_187_5, 1.0),
                visible: false,
            },
            auto_flight_sensor: LakeSpritePlacement {
                sprite_id: 634,
                position: (SOURCE_AUTO_FLIGHT_SENSOR.x, SOURCE_AUTO_FLIGHT_SENSOR.y),
                scale: (1.0, 1.0),
                visible: false,
            },
            camera_scroll: (0.0, 0.0),
            energy_marker_x: self.energy_marker_x,
        }
    }

    /// Applies frame-28 text and the one-time `colour4` prize side effect.
    pub fn settle_results(
        &mut self,
        runtime: &mut RuntimeData,
        saved: &mut SavedData,
    ) -> Option<&RaceResultText> {
        if !self.finished() {
            return None;
        }
        if self.result.is_none() {
            let place = self.finish_order.player_place()?;
            let prize_already_won = runtime.colour_unlocks[2] == 1.0;
            if place == 1 && !prize_already_won {
                saved.award_race_colour(runtime, 4);
            }
            self.result = race_result_text(place, prize_already_won, "Deep Purple");
        }
        self.result.as_ref()
    }

    /// Advances one source timeline tick at 50 Hz.
    pub fn tick(&mut self) {
        self.tick_inner(None, Some((SOURCE_JUMP_SENSOR, SOURCE_AUTO_FLIGHT_SENSOR)));
    }

    /// Advances a tick with the exported terrain and water alpha masks.
    pub fn tick_with_course(&mut self, terrain: &RaceTerrainMask, water: &RaceTerrainMask) {
        self.tick_inner(
            Some((terrain, water)),
            Some((SOURCE_JUMP_SENSOR, SOURCE_AUTO_FLIGHT_SENSOR)),
        );
    }

    pub fn tick_with_course_and_sensors(
        &mut self,
        terrain: &RaceTerrainMask,
        water: &RaceTerrainMask,
        jump_sensor: LakeWorldRect,
        auto_flight_sensor: LakeWorldRect,
    ) {
        self.tick_inner(
            Some((terrain, water)),
            Some((jump_sensor, auto_flight_sensor)),
        );
    }

    fn tick_inner(
        &mut self,
        course: Option<(&RaceTerrainMask, &RaceTerrainMask)>,
        sensors: Option<(LakeWorldRect, LakeWorldRect)>,
    ) {
        if self.finished() {
            return;
        }
        let started_with_go = self.go;
        self.energy_marker_x += (self.racers[3].world_x - self.energy_marker_x) / 8.0;
        self.energy_marker_x = self
            .energy_marker_x
            .clamp(ENERGY_MARKER_MIN_X, ENERGY_MARKER_MAX_X);
        if !self.go {
            if self.countdown_frame < LAKE_GO_FRAME {
                self.countdown_frame += 1;
                if self.countdown_frame == LAKE_GO_FRAME {
                    self.go = true;
                }
            }
        } else {
            for racer in &mut self.racers[..2] {
                tick_active_racer(racer);
            }
        }
        register_finish_crossings(&mut self.finish_order, &self.racers);
        if self.finished() {
            return;
        }
        if started_with_go {
            for racer in &mut self.racers[2..] {
                tick_active_racer(racer);
            }
        }
        if let Some((terrain, water)) = course {
            for racer in &mut self.racers {
                resolve_lake_terrain(racer, terrain);
            }
            if let Some((jump_sensor, auto_flight_sensor)) = sensors {
                self.apply_jump_sensors(jump_sensor, auto_flight_sensor);
            }
            for racer in &mut self.racers {
                resolve_water_contact(racer, water);
            }
        } else if let Some((jump_sensor, auto_flight_sensor)) = sensors {
            self.apply_jump_sensors(jump_sensor, auto_flight_sensor);
        }
    }

    fn apply_jump_sensors(
        &mut self,
        jump_sensor: LakeWorldRect,
        auto_flight_sensor: LakeWorldRect,
    ) {
        for index in 0..self.racers.len() {
            let racer = &mut self.racers[index];
            if !self.jump_triggered[index]
                && (2..5).contains(&racer.animation_frame)
                && racer_overlaps_rect(racer, jump_sensor)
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
                && racer_overlaps_rect(racer, auto_flight_sensor)
            {
                racer.animation_frame = 13;
                racer.mode = RacerMode::Jumping;
            }
        }
    }
}

const fn racer_index(racer: RaceRacerId) -> usize {
    match racer {
        RaceRacerId::RivalOne => 0,
        RaceRacerId::RivalTwo => 1,
        RaceRacerId::RivalThree => 2,
        RaceRacerId::Player => 3,
    }
}

fn racer_overlaps_rect(racer: &RaceRacer, rect: LakeWorldRect) -> bool {
    let scale = f64::from(racer.source_scale);
    let left = racer.world_x + RACER_BOUNDS_ORIGIN.0 * scale;
    let top = racer.world_y + RACER_BOUNDS_ORIGIN.1 * scale;
    let right = left + RACER_BOUNDS.0 * scale;
    let bottom = top + RACER_BOUNDS.1 * scale;
    left < rect.x + rect.width && right > rect.x && top < rect.y + rect.height && bottom > rect.y
}

fn register_finish_crossings(finish_order: &mut RaceFinishOrder, racers: &[RaceRacer; 4]) -> bool {
    for id in [
        RaceRacerId::Player,
        RaceRacerId::RivalOne,
        RaceRacerId::RivalTwo,
        RaceRacerId::RivalThree,
    ] {
        if finish_order.observe(
            id,
            racer_overlaps_rect(&racers[racer_index(id)], SOURCE_FINISH_LINE),
        ) {
            return true;
        }
    }
    false
}

fn tick_active_racer(racer: &mut RaceRacer) {
    match racer.mode {
        RacerMode::Running => tick_running_racer(racer),
        RacerMode::Jumping => {
            if racer.animation_frame < 23 {
                racer.animation_frame += 1;
            }
            if racer.animation_frame == 23 {
                racer.world_x += 70.0;
                racer.mode = RacerMode::Flying;
            }
        }
        RacerMode::Landing => {
            if racer.animation_frame < 30 {
                racer.animation_frame += 1;
            }
            if racer.animation_frame == 30 {
                racer.mode = RacerMode::Running;
            }
        }
        RacerMode::Flying => {
            let skill = racer.ai_level.unwrap_or(racer.fly_level);
            racer.world_y += 1.0;
            racer.world_x += (20.0 + skill) / 100.0;
        }
        RacerMode::FlightIntro => {
            let skill = racer.ai_level.unwrap_or(racer.fly_level);
            racer.world_y += 1.0;
            racer.world_x += (20.0 + skill) / 100.0;
            if racer.animation_frame < 23 {
                racer.animation_frame += 1;
                if racer.animation_frame == 23 {
                    racer.world_x += 70.0;
                    racer.mode = RacerMode::Flying;
                }
            }
        }
        RacerMode::Swimming => {
            let skill = racer.ai_level.unwrap_or(racer.swim_level);
            racer.animation_frame = 31;
            racer.world_x += 1.0 + skill / 200.0;
        }
    }
}

fn tick_running_racer(racer: &mut RaceRacer) {
    let skill = racer.ai_level.unwrap_or(racer.run_level);
    racer.world_y += racer.yspeed;
    racer.yspeed += 1.0;
    if racer.animation_frame > 12 {
        racer.animation_frame = 1;
    }
    if racer.animation_frame == 1 {
        racer.delay -= 1.0;
        if racer.delay <= 0.0 {
            racer.delay = (1750.0 - skill) / 100.0;
            racer.animation_frame = 2;
        }
    } else {
        racer.world_x += skill / 100.0;
        racer.animation_frame += 1;
    }
}

fn resolve_lake_terrain(racer: &mut RaceRacer, terrain: &RaceTerrainMask) {
    let probe_y = match racer.id {
        RaceRacerId::RivalOne | RaceRacerId::RivalTwo => 25.0,
        RaceRacerId::RivalThree => 23.0,
        RaceRacerId::Player => 30.0,
    };
    match racer.mode {
        RacerMode::Running => {
            while terrain.hit_test(racer.world_x, racer.world_y + probe_y) {
                racer.world_y -= 1.0;
                racer.yspeed = 0.0;
            }
        }
        RacerMode::Swimming => {
            while terrain.hit_test(racer.world_x, racer.world_y + probe_y) {
                racer.world_y -= 1.0;
                racer.yspeed = 0.0;
                racer.mode = RacerMode::Running;
                racer.animation_frame = 1;
            }
        }
        RacerMode::Flying | RacerMode::FlightIntro => {
            if terrain.hit_test(racer.world_x, racer.world_y + probe_y) {
                racer.mode = RacerMode::Landing;
                racer.yspeed = 0.0;
            }
        }
        _ => {}
    }
}

fn resolve_water_contact(racer: &mut RaceRacer, water: &RaceTerrainMask) {
    while water.hit_test(racer.world_x, racer.world_y) {
        racer.world_y -= 1.0;
        racer.yspeed = 0.0;
        racer.mode = RacerMode::Swimming;
    }
}
