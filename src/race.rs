use crate::game_flow::RaceCourse;
use crate::race_natural_world::{NaturalWorldCollisionMap, NaturalWorldRace};

pub const RACE_GO_FRAME: u16 = 150;
pub const RACE_TERRAIN_ORIGIN_WORLD: (f64, f64) = (-1981.25, 109.25);
pub const ROCKY_WATER_INSTANCE_ORIGIN_WORLD: (f64, f64) = (536.6, 446.95);
/// Sprite 626 exports a cropped bitmap whose local shape bounds begin at
/// (-484.6, -35.0); this is the raster origin used for collision and drawing.
pub const ROCKY_WATER_ORIGIN_WORLD: (f64, f64) = (52.0, 411.95);

const GREEN_VALLEY_ENEMY_LEVEL: f64 = 70.0;
const RACE_START_X: f64 = -1917.65;
const RACE_START_WORLD_Y: [f64; 4] = [34.65, 70.75, 106.85, 142.95];
const RACE_START_SCREEN_ORIGINS: [(f32, f32); 4] =
    [(28.0, -18.0), (28.0, 16.0), (28.0, 57.0), (28.0, 91.0)];
const GREEN_VALLEY_SCALES: [f32; 4] = [1.0, 1.109_085_1, 0.890_914_9, 1.0];
const GREEN_VALLEY_FINISH_RECT: (f64, f64, f64, f64) = (
    -1077.809_654_235_839_8,
    -312.845_166_015_625,
    55.619_308_471_679_69,
    423.165_738_677_978_5,
);
const CAMERA_START_X: f64 = -1660.0;
const CAMERA_Y: f64 = 240.0;
const CAMERA_MIN_X: f64 = -1660.0;
const CAMERA_MAX_X: f64 = -1330.0;
const STAGE_CENTER_X: f64 = 320.0;
const STAGE_CENTER_Y: f64 = 240.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RaceCamera {
    x: f64,
    start_x: f64,
    min_x: f64,
    max_x: f64,
    y: f64,
}

impl RaceCamera {
    pub const fn new() -> Self {
        Self::with_bounds(CAMERA_START_X, CAMERA_MIN_X, CAMERA_MAX_X)
    }

    pub const fn with_bounds(start_x: f64, min_x: f64, max_x: f64) -> Self {
        Self {
            x: start_x,
            start_x,
            min_x,
            max_x,
            y: CAMERA_Y,
        }
    }

    pub const fn x(&self) -> f64 {
        self.x
    }

    pub fn tick(&mut self, player_world_x: f64) {
        self.x += (player_world_x - self.x) / 8.0;
        self.x = self.x.clamp(self.min_x, self.max_x);
    }

    pub fn world_to_stage(&self, world_x: f64, world_y: f64) -> (f32, f32) {
        (
            (STAGE_CENTER_X + world_x - self.x) as f32,
            (STAGE_CENTER_Y + world_y - self.y) as f32,
        )
    }

    pub fn world_to_stage_at_start(&self, world_x: f64, world_y: f64) -> (f32, f32) {
        (
            (STAGE_CENTER_X + world_x - self.start_x) as f32,
            (STAGE_CENTER_Y + world_y - self.y) as f32,
        )
    }
}

impl Default for RaceCamera {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaceRacerId {
    RivalOne,
    RivalTwo,
    RivalThree,
    Player,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RacerMode {
    Running,
    Jumping,
    FlightIntro,
    Landing,
    Flying,
    Swimming,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RacerPalette {
    Green,
    Pink,
    Orange,
    Yellow,
}

impl RacerPalette {
    pub const fn rgb(self) -> [u8; 3] {
        match self {
            Self::Green => [161, 255, 12],
            Self::Pink => [255, 173, 255],
            Self::Orange => [255, 209, 56],
            Self::Yellow => [255, 255, 0],
        }
    }

    /// Applies the source PlaceObject3 ColorMatrixFilter to a raster RGBA pixel.
    pub fn transform_rgba(self, pixel: [u8; 4]) -> [u8; 4] {
        let matrix: [[f32; 5]; 4] = match self {
            Self::Green => [
                [0.8542116284, -0.2225337625, 0.3683221340, 0.0, 0.0],
                [0.0728070140, 1.0320463181, -0.1048532575, 0.0, 0.0],
                [-0.2905729413, 0.3362117410, 0.9543611407, 0.0, 0.0],
                [0.0, 0.0, 0.0, 1.0, 0.0],
            ],
            Self::Pink => [
                [-0.1928793043, 1.7261626720, -0.5332833529, 0.0, 0.0],
                [0.2624974549, 0.4144795835, 0.3230229020, 0.0, 0.0],
                [0.9201067686, 0.7149999738, -0.6351066828, 0.0, 0.0],
                [0.0, 0.0, 0.0, 1.0, 0.0],
            ],
            Self::Orange => [
                [0.9748946428, 0.5568193197, -0.5317139626, 0.0, 0.0],
                [-0.0433739051, 0.8632798791, 0.1800940186, 0.0, 0.0],
                [0.5032664537, -0.2837136090, 0.7804471850, 0.0, 0.0],
                [0.0, 0.0, 0.0, 1.0, 0.0],
            ],
            Self::Yellow => [
                [1.0, 0.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 1.0, 0.0],
            ],
        };
        std::array::from_fn(|row| {
            let value = (0..4)
                .map(|column| matrix[row][column] * f32::from(pixel[column]))
                .sum::<f32>()
                + matrix[row][4];
            value.round().clamp(0.0, 255.0) as u8
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RaceTerrainMask {
    width: usize,
    height: usize,
    alpha: Vec<u8>,
    world_x: f64,
    world_y: f64,
}

impl RaceTerrainMask {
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
        let local_x = (world_x - self.world_x).floor();
        let local_y = (world_y - self.world_y).floor();
        if local_x < 0.0
            || local_y < 0.0
            || local_x >= self.width as f64
            || local_y >= self.height as f64
        {
            return false;
        }
        self.alpha[local_y as usize * self.width + local_x as usize] > 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RaceRacer {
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
    pub screen_origin: (f32, f32),
    pub source_scale: f32,
}

impl RaceRacer {
    pub fn screen_position(&self, camera: &RaceCamera) -> (f32, f32) {
        let (initial_x, initial_y) =
            camera.world_to_stage_at_start(self.start_world_x, self.ground_y);
        let (current_x, current_y) = camera.world_to_stage(self.world_x, self.world_y);
        (
            self.screen_origin.0 + current_x - initial_x,
            self.screen_origin.1 + current_y - initial_y,
        )
    }

    pub fn begin_cliff_jump(&mut self) {
        self.world_y -= 2.0;
        self.animation_frame = 13;
        self.mode = RacerMode::Jumping;
    }

    pub fn begin_landing(&mut self) {
        self.yspeed = 0.0;
        self.mode = RacerMode::Landing;
    }

    pub const fn sprite_frame_index(&self) -> usize {
        self.animation_frame.saturating_sub(1) as usize
    }

    pub fn tick_active(&mut self) {
        let skill = self.ai_level.unwrap_or(match self.mode {
            RacerMode::Running | RacerMode::Jumping | RacerMode::Landing => self.run_level,
            RacerMode::FlightIntro | RacerMode::Flying => self.fly_level,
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
                    if self.animation_frame <= 11 {
                        self.world_x -= skill / 150.0;
                        self.animation_frame += 1;
                    } else {
                        self.world_x += 50.0;
                        self.animation_frame = 1;
                    }
                }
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
            RacerMode::FlightIntro => {
                self.world_y += 1.0;
                self.world_x += (20.0 + skill) / 200.0;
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
            RacerMode::Flying => {
                self.world_y += 1.0;
                self.world_x += (20.0 + skill) / 200.0;
            }
            RacerMode::Swimming => {
                self.animation_frame = 31;
                self.world_x += 1.0 + skill / 100.0;
            }
        }
    }
}

fn terrain_probe_y_offset(racer: RaceRacerId) -> f64 {
    match racer {
        RaceRacerId::RivalOne | RaceRacerId::RivalTwo => 25.0,
        RaceRacerId::RivalThree => 23.0,
        RaceRacerId::Player => 30.0,
    }
}

fn resolve_racer_terrain(racer: &mut RaceRacer, terrain: &RaceTerrainMask) {
    let probe_y = terrain_probe_y_offset(racer.id);
    match racer.mode {
        RacerMode::Running => {
            while terrain.hit_test(racer.world_x, racer.world_y + probe_y) {
                racer.world_y -= 1.0;
                racer.yspeed = 0.0;
            }
        }
        RacerMode::Flying | RacerMode::FlightIntro => {
            if terrain.hit_test(racer.world_x, racer.world_y + probe_y) {
                racer.begin_landing();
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
        RacerMode::Jumping | RacerMode::Landing => {}
    }
}

/// Applies frame-25's alpha hitTest water clip: move the racer upward until its
/// origin leaves the water shape, zero vertical speed, and set mode 3.
pub fn resolve_racer_water(racer: &mut RaceRacer, water: &RaceTerrainMask) -> bool {
    let mut entered_water = false;
    while water.hit_test(racer.world_x, racer.world_y) {
        racer.world_y -= 1.0;
        racer.yspeed = 0.0;
        racer.mode = RacerMode::Swimming;
        entered_water = true;
    }
    entered_water
}

#[derive(Debug, Clone, PartialEq)]
pub struct GreenValleyRace {
    racers: [RaceRacer; 4],
    camera: RaceCamera,
    countdown_frame: u16,
    go: bool,
    finish_order: RaceFinishOrder,
}

impl GreenValleyRace {
    /// Constructs the source frame-23 roster. `random_units` supplies the three
    /// independent Math.random() samples used for rival levels.
    pub fn new(run_level: [f64; 3], random_units: [f64; 3]) -> Self {
        let enemy_levels = random_units.map(|unit| GREEN_VALLEY_ENEMY_LEVEL - 50.0 + unit * 100.0);
        let racer = |index: usize,
                     id: RaceRacerId,
                     levels: [f64; 3],
                     ai_level: Option<f64>,
                     palette: RacerPalette| {
            let run_level = levels[0];
            RaceRacer {
                id,
                world_x: RACE_START_X,
                start_world_x: RACE_START_X,
                world_y: RACE_START_WORLD_Y[index],
                ground_y: RACE_START_WORLD_Y[index],
                run_level,
                fly_level: levels[1],
                swim_level: levels[2],
                ai_level,
                delay: (1750.0 - ai_level.unwrap_or(run_level)) / 100.0,
                mode: RacerMode::Running,
                animation_frame: 1,
                yspeed: 0.0,
                palette,
                screen_origin: RACE_START_SCREEN_ORIGINS[index],
                source_scale: GREEN_VALLEY_SCALES[index],
            }
        };
        let rival =
            |index: usize, id, level, palette| racer(index, id, [level; 3], Some(level), palette);
        Self {
            racers: [
                rival(
                    0,
                    RaceRacerId::RivalOne,
                    enemy_levels[0],
                    RacerPalette::Green,
                ),
                rival(
                    1,
                    RaceRacerId::RivalTwo,
                    enemy_levels[1],
                    RacerPalette::Pink,
                ),
                rival(
                    2,
                    RaceRacerId::RivalThree,
                    enemy_levels[2],
                    RacerPalette::Orange,
                ),
                racer(
                    3,
                    RaceRacerId::Player,
                    run_level,
                    None,
                    RacerPalette::Yellow,
                ),
            ],
            camera: RaceCamera::new(),
            countdown_frame: 1,
            go: false,
            finish_order: RaceFinishOrder::new(),
        }
    }

    pub fn for_course(
        course: RaceCourse,
        run_level: [f64; 3],
        random_units: [f64; 3],
    ) -> Option<Self> {
        (course == RaceCourse::GreenValley).then(|| Self::new(run_level, random_units))
    }

    pub const fn racers(&self) -> &[RaceRacer; 4] {
        &self.racers
    }

    pub const fn camera(&self) -> &RaceCamera {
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

    /// Advances sprite 632's source countdown. Its frame-150 action sets `_root.go=1`.
    pub fn tick(&mut self) {
        self.tick_inner(None);
    }

    pub fn tick_with_terrain(&mut self, terrain: &RaceTerrainMask) {
        self.tick_inner(Some(terrain));
    }

    fn tick_inner(&mut self, terrain: Option<&RaceTerrainMask>) {
        self.camera.tick(self.racers[3].world_x);
        if self.go {
            for racer in &mut self.racers[..2] {
                racer.tick_active();
            }
            if register_finish_crossings(
                &mut self.finish_order,
                &self.racers,
                GREEN_VALLEY_FINISH_RECT,
            ) {
                return;
            }
            for racer in &mut self.racers[2..] {
                racer.tick_active();
            }
            if let Some(terrain) = terrain {
                for racer in &mut self.racers {
                    resolve_racer_terrain(racer, terrain);
                }
            }
            return;
        }
        if self.countdown_frame < RACE_GO_FRAME {
            self.countdown_frame += 1;
            if self.countdown_frame == RACE_GO_FRAME {
                self.go = true;
            }
        }
    }
}

const ROCKY_CLIFF_ENEMY_LEVEL: f64 = 75.0;
const ROCKY_CLIFF_START_X: f64 = -1014.0;
const ROCKY_CLIFF_START_Y: [f64; 4] = [32.5, 48.3, 64.1, 80.0];
const ROCKY_CLIFF_SCREEN_ORIGINS: [(f32, f32); 4] =
    [(52.0, -20.15), (52.0, -4.35), (52.0, 11.45), (52.0, 27.35)];
const ROCKY_CLIFF_SCALES: [f32; 4] = [1.0, 0.890_914_9, 1.109_085_1, 1.0];
const ROCKY_JUMP_SENSOR_RECT: (f64, f64, f64, f64) =
    (-821.988_358_306_884_7, 47.15, 56.989_084_625_244_13, 45.25);
const ROCKY_MODE2_SENSOR_RECT: (f64, f64, f64, f64) = (-765.0, -29.05, 40.0, 410.0);
const ROCKY_FINISH_RECT: (f64, f64, f64, f64) = (
    -47.809_654_235_839_844,
    -8.795_166_015_625,
    55.619_308_471_679_69,
    423.165_738_677_978_5,
);
const RACER_SOURCE_BOUNDS: (f64, f64) = (151.0, 105.0);
const RACER_SOURCE_BOUNDS_ORIGIN: (f64, f64) = (-34.35, -52.65);

#[derive(Debug, Clone, PartialEq)]
pub struct RockyCliffRace {
    racers: [RaceRacer; 4],
    camera: RaceCamera,
    countdown_frame: u16,
    go: bool,
    jump_triggered: [bool; 4],
    finish_order: RaceFinishOrder,
}

impl RockyCliffRace {
    pub fn new(run_level: [f64; 3], random_units: [f64; 3]) -> Self {
        let enemy_levels = random_units.map(|unit| ROCKY_CLIFF_ENEMY_LEVEL - 50.0 + unit * 100.0);
        let racer = |index: usize,
                     id: RaceRacerId,
                     levels: [f64; 3],
                     ai_level: Option<f64>,
                     palette: RacerPalette| {
            let run_level = levels[0];
            RaceRacer {
                id,
                world_x: ROCKY_CLIFF_START_X,
                start_world_x: ROCKY_CLIFF_START_X,
                world_y: ROCKY_CLIFF_START_Y[index],
                ground_y: ROCKY_CLIFF_START_Y[index],
                run_level,
                fly_level: levels[1],
                swim_level: levels[2],
                ai_level,
                delay: (1750.0 - ai_level.unwrap_or(run_level)) / 100.0,
                mode: RacerMode::Running,
                animation_frame: 1,
                yspeed: 0.0,
                palette,
                screen_origin: ROCKY_CLIFF_SCREEN_ORIGINS[index],
                source_scale: ROCKY_CLIFF_SCALES[index],
            }
        };
        let rival =
            |index: usize, id, level, palette| racer(index, id, [level; 3], Some(level), palette);
        Self {
            racers: [
                rival(
                    0,
                    RaceRacerId::RivalOne,
                    enemy_levels[0],
                    RacerPalette::Green,
                ),
                rival(
                    1,
                    RaceRacerId::RivalTwo,
                    enemy_levels[1],
                    RacerPalette::Orange,
                ),
                rival(
                    2,
                    RaceRacerId::RivalThree,
                    enemy_levels[2],
                    RacerPalette::Pink,
                ),
                racer(
                    3,
                    RaceRacerId::Player,
                    run_level,
                    None,
                    RacerPalette::Yellow,
                ),
            ],
            camera: RaceCamera::with_bounds(-780.0, -780.0, -270.0),
            countdown_frame: 1,
            go: false,
            jump_triggered: [false; 4],
            finish_order: RaceFinishOrder::new(),
        }
    }

    pub const fn racers(&self) -> &[RaceRacer; 4] {
        &self.racers
    }

    pub const fn camera(&self) -> &RaceCamera {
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

    pub const fn jump_triggered(&self, id: RaceRacerId) -> bool {
        self.jump_triggered[id.index()]
    }

    pub const fn finish_order(&self) -> &RaceFinishOrder {
        &self.finish_order
    }

    pub const fn finished(&self) -> bool {
        self.finish_order.complete()
    }

    pub fn tick(&mut self) {
        self.tick_inner(None, None);
    }

    pub fn tick_with_terrain(&mut self, terrain: &RaceTerrainMask) {
        self.tick_inner(Some(terrain), None);
    }

    pub fn tick_with_terrain_and_water(
        &mut self,
        terrain: &RaceTerrainMask,
        water: &RaceTerrainMask,
    ) {
        self.tick_inner(Some(terrain), Some(water));
    }

    fn tick_inner(&mut self, terrain: Option<&RaceTerrainMask>, water: Option<&RaceTerrainMask>) {
        let mut just_jumped = [false; 4];
        if self.go {
            for (index, racer) in self.racers.iter_mut().enumerate() {
                if !self.jump_triggered[index]
                    && (2..5).contains(&racer.animation_frame)
                    && rocky_jump_sensor_overlaps(racer)
                {
                    racer.begin_cliff_jump();
                    self.jump_triggered[index] = true;
                    just_jumped[index] = true;
                }
            }
        }

        self.camera.tick(self.racers[3].world_x);
        if self.go {
            for index in 0..2 {
                if !just_jumped[index] {
                    self.racers[index].tick_active();
                }
            }
            if register_finish_crossings(&mut self.finish_order, &self.racers, ROCKY_FINISH_RECT) {
                return;
            }
            for index in 2..4 {
                if !just_jumped[index] {
                    self.racers[index].tick_active();
                }
            }
            if let Some(terrain) = terrain {
                for racer in &mut self.racers {
                    resolve_racer_terrain(racer, terrain);
                }
            }
            if let Some(water) = water {
                for racer in &mut self.racers {
                    resolve_racer_water(racer, water);
                }
            }
            for id in [
                RaceRacerId::Player,
                RaceRacerId::RivalOne,
                RaceRacerId::RivalTwo,
                RaceRacerId::RivalThree,
            ] {
                begin_rocky_mode2_intro(&mut self.racers[id.index()]);
            }
            return;
        }
        if self.countdown_frame < RACE_GO_FRAME {
            self.countdown_frame += 1;
            if self.countdown_frame == RACE_GO_FRAME {
                self.go = true;
            }
        }
    }
}

impl RaceRacerId {
    const fn index(self) -> usize {
        match self {
            Self::RivalOne => 0,
            Self::RivalTwo => 1,
            Self::RivalThree => 2,
            Self::Player => 3,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RaceFinishOrder {
    placements: [Option<RaceRacerId>; 4],
    entered: [bool; 4],
}

impl RaceFinishOrder {
    pub const fn new() -> Self {
        Self {
            placements: [None; 4],
            entered: [false; 4],
        }
    }

    pub fn observe(&mut self, racer: RaceRacerId, overlaps_finish: bool) -> bool {
        let index = racer.index();
        if !overlaps_finish || self.entered[index] {
            return self.complete();
        }
        self.entered[index] = true;
        if let Some(place) = self.placements.iter_mut().find(|place| place.is_none()) {
            *place = Some(racer);
        }
        self.complete()
    }

    pub const fn placements(&self) -> [Option<RaceRacerId>; 4] {
        self.placements
    }

    pub fn player_place(&self) -> Option<u8> {
        self.placements
            .iter()
            .position(|racer| *racer == Some(RaceRacerId::Player))
            .map(|index| (index + 1) as u8)
    }

    pub const fn complete(&self) -> bool {
        self.placements[3].is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RaceResultText {
    pub position: &'static str,
    pub details: String,
}

pub const fn race_colour_prize(course: RaceCourse) -> Option<(u8, &'static str)> {
    match course {
        RaceCourse::GreenValley => Some((2, "Juicy Orange")),
        RaceCourse::RockyCliff => Some((3, "Crazy Red")),
        RaceCourse::ShallowLake => Some((4, "Deep Purple")),
        RaceCourse::NaturalWorld => None,
    }
}

pub fn race_result_text(
    place: u8,
    prize_already_won: bool,
    prize_name: &str,
) -> Option<RaceResultText> {
    let (position, details) = match place {
        1 if prize_already_won => (
            "You came first!",
            "You have already won the prizes for this race".to_owned(),
        ),
        1 => (
            "You came first!",
            format!(
                "You win 50 coins and have unlocked the colour \"{prize_name}\" (you can purchase this in the shop for 50 coins)"
            ),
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
    Some(RaceResultText { position, details })
}

fn racer_bounds(racer: &RaceRacer) -> (f64, f64, f64, f64) {
    let scale = f64::from(racer.source_scale);
    let left = racer.world_x + RACER_SOURCE_BOUNDS_ORIGIN.0 * scale;
    let top = racer.world_y + RACER_SOURCE_BOUNDS_ORIGIN.1 * scale;
    (
        left,
        top,
        left + RACER_SOURCE_BOUNDS.0 * scale,
        top + RACER_SOURCE_BOUNDS.1 * scale,
    )
}

fn racer_overlaps_rect(racer: &RaceRacer, rect: (f64, f64, f64, f64)) -> bool {
    let (left, top, right, bottom) = racer_bounds(racer);
    let (rect_x, rect_y, rect_width, rect_height) = rect;
    left < rect_x + rect_width && right > rect_x && top < rect_y + rect_height && bottom > rect_y
}

/// Models the second Rocky Cliff trigger (frame 25, symbol 634): mode 2 and
/// `gotoAndPlay(13)` when the racer clip overlaps it before frame 13.
pub fn begin_rocky_mode2_intro(racer: &mut RaceRacer) -> bool {
    if matches!(racer.mode, RacerMode::Flying | RacerMode::FlightIntro)
        || racer.animation_frame >= 13
        || !racer_overlaps_rect(racer, ROCKY_MODE2_SENSOR_RECT)
    {
        return false;
    }
    racer.mode = RacerMode::FlightIntro;
    racer.animation_frame = 13;
    true
}

fn register_finish_crossings(
    finish_order: &mut RaceFinishOrder,
    racers: &[RaceRacer; 4],
    finish_rect: (f64, f64, f64, f64),
) -> bool {
    for id in [
        RaceRacerId::Player,
        RaceRacerId::RivalOne,
        RaceRacerId::RivalTwo,
        RaceRacerId::RivalThree,
    ] {
        if finish_order.observe(id, racer_overlaps_rect(&racers[id.index()], finish_rect)) {
            return true;
        }
    }
    false
}

fn rocky_jump_sensor_overlaps(racer: &RaceRacer) -> bool {
    let (sensor_x, sensor_y, sensor_width, sensor_height) = ROCKY_JUMP_SENSOR_RECT;
    let scale = f64::from(racer.source_scale);
    let racer_left = racer.world_x + RACER_SOURCE_BOUNDS_ORIGIN.0 * scale;
    let racer_top = racer.world_y + RACER_SOURCE_BOUNDS_ORIGIN.1 * scale;
    let racer_right = racer_left + RACER_SOURCE_BOUNDS.0 * scale;
    let racer_bottom = racer_top + RACER_SOURCE_BOUNDS.1 * scale;
    racer_left < sensor_x + sensor_width
        && racer_right > sensor_x
        && racer_top < sensor_y + sensor_height
        && racer_bottom > sensor_y
}

#[derive(Debug, Clone, Copy)]
pub struct StandardRaceView<'a> {
    pub course: RaceCourse,
    pub racers: &'a [RaceRacer; 4],
    pub camera: &'a RaceCamera,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RaceSimulation {
    GreenValley(GreenValleyRace),
    RockyCliff(RockyCliffRace),
    ShallowLake(crate::race_shallow_lake::ShallowLakeRace),
    NaturalWorld(NaturalWorldRace),
}

impl RaceSimulation {
    pub fn for_course(
        course: RaceCourse,
        run_levels: [f64; 3],
        random_units: [f64; 3],
    ) -> Option<Self> {
        match course {
            RaceCourse::GreenValley => Some(Self::GreenValley(GreenValleyRace::new(
                run_levels,
                random_units,
            ))),
            RaceCourse::RockyCliff => Some(Self::RockyCliff(RockyCliffRace::new(
                run_levels,
                random_units,
            ))),
            RaceCourse::ShallowLake => Some(Self::ShallowLake(
                crate::race_shallow_lake::ShallowLakeRace::new(run_levels, random_units),
            )),
            RaceCourse::NaturalWorld => Some(Self::NaturalWorld(NaturalWorldRace::new(
                run_levels,
                random_units,
            ))),
        }
    }

    pub const fn course(&self) -> RaceCourse {
        match self {
            Self::GreenValley(_) => RaceCourse::GreenValley,
            Self::RockyCliff(_) => RaceCourse::RockyCliff,
            Self::ShallowLake(_) => RaceCourse::ShallowLake,
            Self::NaturalWorld(_) => RaceCourse::NaturalWorld,
        }
    }

    pub fn tick(&mut self) {
        match self {
            Self::GreenValley(race) => race.tick(),
            Self::RockyCliff(race) => race.tick(),
            Self::ShallowLake(race) => race.tick(),
            Self::NaturalWorld(race) => race.tick(),
        }
    }

    pub fn tick_with_terrain(&mut self, terrain: &RaceTerrainMask) {
        match self {
            Self::GreenValley(race) => race.tick_with_terrain(terrain),
            Self::RockyCliff(race) => race.tick_with_terrain(terrain),
            Self::ShallowLake(race) => {
                let empty_water = RaceTerrainMask::new(1, 1, vec![0], f64::MAX, f64::MAX);
                race.tick_with_course(terrain, &empty_water);
            }
            Self::NaturalWorld(race) => {
                let collisions = NaturalWorldCollisionMap::default().with_terrain(terrain.clone());
                race.tick_with_collisions(&collisions);
            }
        }
    }

    pub fn tick_with_terrain_and_water(
        &mut self,
        terrain: &RaceTerrainMask,
        water: &RaceTerrainMask,
    ) {
        match self {
            Self::GreenValley(race) => race.tick_with_terrain(terrain),
            Self::RockyCliff(race) => race.tick_with_terrain_and_water(terrain, water),
            Self::ShallowLake(race) => race.tick_with_course(terrain, water),
            Self::NaturalWorld(race) => {
                let collisions = NaturalWorldCollisionMap::default()
                    .with_terrain(terrain.clone())
                    .with_water_mask(water.clone());
                race.tick_with_collisions(&collisions);
            }
        }
    }

    pub fn tick_with_natural_world_collisions(&mut self, collisions: &NaturalWorldCollisionMap) {
        match self {
            Self::NaturalWorld(race) => race.tick_with_collisions(collisions),
            _ => self.tick(),
        }
    }

    pub fn natural_world(&self) -> Option<&NaturalWorldRace> {
        match self {
            Self::NaturalWorld(race) => Some(race),
            _ => None,
        }
    }

    pub fn natural_world_mut(&mut self) -> Option<&mut NaturalWorldRace> {
        match self {
            Self::NaturalWorld(race) => Some(race),
            _ => None,
        }
    }

    pub fn standard_view(&self) -> Option<StandardRaceView<'_>> {
        let (racers, camera) = match self {
            Self::GreenValley(race) => (race.racers(), race.camera()),
            Self::RockyCliff(race) => (race.racers(), race.camera()),
            Self::ShallowLake(race) => (race.racers(), race.camera()),
            Self::NaturalWorld(_) => return None,
        };
        Some(StandardRaceView {
            course: self.course(),
            racers,
            camera,
        })
    }

    #[deprecated(note = "Use standard_view(); Natural World has a different racer type")]
    pub fn racers(&self) -> Option<&[RaceRacer; 4]> {
        match self {
            Self::GreenValley(race) => Some(race.racers()),
            Self::RockyCliff(race) => Some(race.racers()),
            Self::ShallowLake(race) => Some(race.racers()),
            Self::NaturalWorld(_) => None,
        }
    }

    #[deprecated(note = "Use standard_view(); Natural World has a different camera type")]
    pub fn camera(&self) -> Option<&RaceCamera> {
        match self {
            Self::GreenValley(race) => Some(race.camera()),
            Self::RockyCliff(race) => Some(race.camera()),
            Self::ShallowLake(race) => Some(race.camera()),
            Self::NaturalWorld(_) => None,
        }
    }

    pub const fn countdown_asset_frame(&self) -> Option<u16> {
        match self {
            Self::GreenValley(race) => race.countdown_asset_frame(),
            Self::RockyCliff(race) => race.countdown_asset_frame(),
            Self::ShallowLake(race) => race.countdown_asset_frame(),
            Self::NaturalWorld(race) => race.countdown_asset_frame(),
        }
    }

    pub const fn finish_order(&self) -> &RaceFinishOrder {
        match self {
            Self::GreenValley(race) => race.finish_order(),
            Self::RockyCliff(race) => race.finish_order(),
            Self::ShallowLake(race) => race.finish_order(),
            Self::NaturalWorld(race) => race.finish_order(),
        }
    }

    pub const fn finished(&self) -> bool {
        self.finish_order().complete()
    }
}

#[cfg(test)]
mod standard_view_tests {
    use super::RaceSimulation;
    use crate::game_flow::RaceCourse;

    #[test]
    #[allow(deprecated)]
    fn racer_and_camera_capabilities_are_optional_for_natural_world() {
        let natural =
            RaceSimulation::for_course(RaceCourse::NaturalWorld, [0.0; 3], [0.0; 3]).unwrap();
        assert!(natural.racers().is_none());
        assert!(natural.camera().is_none());

        let green_valley =
            RaceSimulation::for_course(RaceCourse::GreenValley, [0.0; 3], [0.0; 3]).unwrap();
        assert!(green_valley.racers().is_some());
        assert!(green_valley.camera().is_some());
    }

    #[test]
    fn standard_race_view_is_absent_for_natural_world_and_present_for_course_races() {
        let natural =
            RaceSimulation::for_course(RaceCourse::NaturalWorld, [0.0; 3], [0.0; 3]).unwrap();
        assert!(natural.standard_view().is_none());

        let green_valley =
            RaceSimulation::for_course(RaceCourse::GreenValley, [0.0; 3], [0.0; 3]).unwrap();
        let view = green_valley.standard_view().unwrap();
        assert_eq!(view.course, RaceCourse::GreenValley);
        assert_eq!(view.racers.len(), 4);
    }
}
