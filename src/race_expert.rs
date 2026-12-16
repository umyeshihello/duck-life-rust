//! Source-derived data and frame-based simulation for Expert-tier races.
//!
//! This module is intentionally independent of `game_flow`: callers map the
//! returned root-frame targets into their shared scene flow.

pub const EXPERT_TIER_ROOT_FRAME: u16 = 40;
pub const RACE_CENTRAL_ROOT_FRAME: u16 = 21;
pub const EXPERT_TIER_GATE_BUTTON: u16 = 569;
pub const EXPERT_RESULT_MENU_BUTTON: u16 = 378;
pub const EXPERT_EVENT_ROOT_FRAMES: [u16; 4] = [41, 43, 45, 47];
pub const EXPERT_RESULT_ROOT_FRAMES: [u16; 4] = [42, 44, 46, 48];
pub const EXPERT_HOME_ROOT_FRAME: u16 = 9;

/// The Expert tier button on Race Central (frame 21) navigates directly to frame 40.
pub const fn expert_tier_gate_target(source_frame: u16, button_id: u16) -> Option<u16> {
    if source_frame == RACE_CENTRAL_ROOT_FRAME && button_id == EXPERT_TIER_GATE_BUTTON {
        Some(EXPERT_TIER_ROOT_FRAME)
    } else {
        None
    }
}

/// The source Menu button on each Expert result frame returns to the farm at frame 9.
pub const fn expert_result_menu_target(source_frame: u16, button_id: u16) -> Option<u16> {
    if ExpertCourse::from_result_frame(source_frame).is_some()
        && button_id == EXPERT_RESULT_MENU_BUTTON
    {
        Some(EXPERT_HOME_ROOT_FRAME)
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpertCourse {
    UpTheVolcano,
    OverTheVolcano,
    AcrossTheRiver,
    VolcanoChallenge,
}

impl ExpertCourse {
    pub const ALL: [Self; 4] = [
        Self::UpTheVolcano,
        Self::OverTheVolcano,
        Self::AcrossTheRiver,
        Self::VolcanoChallenge,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::UpTheVolcano => "Up the Volcano",
            Self::OverTheVolcano => "Over the Volcano",
            Self::AcrossTheRiver => "Across the River",
            Self::VolcanoChallenge => "Volcano Challenge",
        }
    }

    pub const fn event_frame(self) -> u16 {
        match self {
            Self::UpTheVolcano => 41,
            Self::OverTheVolcano => 43,
            Self::AcrossTheRiver => 45,
            Self::VolcanoChallenge => 47,
        }
    }

    pub const fn result_frame(self) -> u16 {
        self.event_frame() + 1
    }

    /// Frame placements and clip bounds decoded from the Expert root frames.
    pub const fn layout(self) -> ExpertCourseLayout {
        let (start_world_x, start_world_y, camera, finish_rect) = match self {
            Self::UpTheVolcano => (
                -2734.0,
                [245.25, 301.45, 357.65, 413.9],
                ExpertCameraLayout {
                    start_x: -2460.5,
                    min_x: -2460.0,
                    max_x: -1700.0,
                    y: 240.0,
                },
                ExpertRect::new(-1450.0, 60.0, 55.619_308_471_679_69, 423.165_738_677_978_5),
            ),
            Self::OverTheVolcano => (
                -1504.0,
                [45.25, 61.45, 77.65, 93.9],
                ExpertCameraLayout {
                    start_x: -1230.0,
                    min_x: -1230.0,
                    max_x: -850.0,
                    y: 240.0,
                },
                ExpertRect::new(-640.0, 105.0, 55.619_308_471_679_69, 423.165_738_677_978_5),
            ),
            Self::AcrossTheRiver => (
                -363.5,
                [35.25, 84.8, 134.35, 183.9],
                ExpertCameraLayout {
                    start_x: -100.0,
                    min_x: -120.0,
                    max_x: 1340.0,
                    y: 240.0,
                },
                ExpertRect::new(1550.0, 177.0, 55.619_308_471_679_69, 423.165_738_677_978_5),
            ),
            Self::VolcanoChallenge => (
                -2734.0,
                [245.25, 301.45, 357.65, 413.9],
                ExpertCameraLayout {
                    start_x: -2460.0,
                    min_x: -2460.0,
                    max_x: 1680.0,
                    y: 240.0,
                },
                ExpertRect::new(1950.0, 110.0, 55.619_308_471_679_69, 423.165_738_677_978_5),
            ),
        };
        ExpertCourseLayout {
            start_world_x,
            start_world_y,
            racer_scale: [1.0, 0.890_914_916_992_187_5, 1.109_085_083_007_812_5, 1.0],
            camera,
            finish_rect,
            launch_sensor: ExpertRect::new(-1390.0, 50.0, 57.788_284_301_757_81, 46.0),
            water_sensor: ExpertRect::new(-1341.0, 200.0, 40.0, 410.0),
            exit_sensor: ExpertRect::new(-1104.95, 345.0, 533.0, 276.0),
            terrain: [
                ExpertMaskPlacement::new(626, -309.75, -163.95, 952, 69),
                ExpertMaskPlacement::new(742, 596.1, 359.2, 1593, 164),
                ExpertMaskPlacement::new(746, -389.95, 280.0, 4784, 402),
            ],
        }
    }

    /// Applies only the four source buttons placed on root frame 40.
    pub const fn from_gate_button(source_frame: u16, button_id: u16) -> Option<ExpertGateRoute> {
        if source_frame != EXPERT_TIER_ROOT_FRAME {
            return None;
        }
        let (course, action) = match button_id {
            // DefineButton2_729 uses nextFrame(), so frame 40 advances to 41.
            729 => (Self::UpTheVolcano, ExpertNavigationAction::NextFrame),
            733 => (
                Self::OverTheVolcano,
                ExpertNavigationAction::GotoAndStop(43),
            ),
            736 => (
                Self::AcrossTheRiver,
                ExpertNavigationAction::GotoAndStop(45),
            ),
            739 => (
                Self::VolcanoChallenge,
                ExpertNavigationAction::GotoAndStop(47),
            ),
            _ => return None,
        };
        Some(ExpertGateRoute {
            course,
            action,
            event_frame: course.event_frame(),
            result_frame: course.result_frame(),
        })
    }

    pub const fn from_event_frame(frame: u16) -> Option<Self> {
        match frame {
            41 => Some(Self::UpTheVolcano),
            43 => Some(Self::OverTheVolcano),
            45 => Some(Self::AcrossTheRiver),
            47 => Some(Self::VolcanoChallenge),
            _ => None,
        }
    }

    pub const fn from_result_frame(frame: u16) -> Option<Self> {
        match frame {
            42 => Some(Self::UpTheVolcano),
            44 => Some(Self::OverTheVolcano),
            46 => Some(Self::AcrossTheRiver),
            48 => Some(Self::VolcanoChallenge),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExpertCameraLayout {
    pub start_x: f64,
    pub min_x: f64,
    pub max_x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExpertRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl ExpertRect {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExpertMaskPlacement {
    pub symbol_id: u16,
    pub x: f64,
    pub y: f64,
    pub width: usize,
    pub height: usize,
}

impl ExpertMaskPlacement {
    pub const fn new(symbol_id: u16, x: f64, y: f64, width: usize, height: usize) -> Self {
        Self {
            symbol_id,
            x,
            y,
            width,
            height,
        }
    }

    /// Raster export pixels start at each source ShapeBounds minimum, not the
    /// root PlaceObject transform used by ActionScript hitTests.
    pub const fn raster_origin(self) -> (f64, f64) {
        let (bounds_x, bounds_y) = match self.symbol_id {
            626 => (-484.6, -35.0),
            742 => (-796.05, -81.85),
            746 => (-2391.95, -200.0),
            _ => (0.0, 0.0),
        };
        (self.x + bounds_x, self.y + bounds_y)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExpertAlphaMask {
    pub symbol_id: u16,
    width: usize,
    height: usize,
    alpha: Vec<u8>,
    origin_x: f64,
    origin_y: f64,
    scale_x: f64,
    scale_y: f64,
}

impl ExpertAlphaMask {
    pub fn new(
        symbol_id: u16,
        width: usize,
        height: usize,
        alpha: Vec<u8>,
        origin_x: f64,
        origin_y: f64,
        scale_x: f64,
        scale_y: f64,
    ) -> Self {
        assert_eq!(alpha.len(), width.saturating_mul(height));
        assert!(scale_x > 0.0 && scale_y > 0.0);
        Self {
            symbol_id,
            width,
            height,
            alpha,
            origin_x,
            origin_y,
            scale_x,
            scale_y,
        }
    }

    pub fn hit_test(&self, world_x: f64, world_y: f64) -> bool {
        let local_x = ((world_x - self.origin_x) / self.scale_x).floor();
        let local_y = ((world_y - self.origin_y) / self.scale_y).floor();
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
pub struct ExpertCourseLayout {
    /// Racer-array order is RivalOne, RivalTwo, RivalThree, Player.
    pub start_world_x: f64,
    pub start_world_y: [f64; 4],
    pub racer_scale: [f64; 4],
    pub camera: ExpertCameraLayout,
    pub finish_rect: ExpertRect,
    pub launch_sensor: ExpertRect,
    pub water_sensor: ExpertRect,
    pub exit_sensor: ExpertRect,
    /// Terrain clip image bounds and world placements; alpha data is supplied by the asset loader.
    pub terrain: [ExpertMaskPlacement; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpertUnlock {
    Colour8,
    Colour9,
    Colour10,
    Hat4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExpertAward {
    pub coins: u16,
    pub unlock: ExpertUnlock,
    pub unlock_key: &'static str,
    pub name: &'static str,
    pub shop_cost: u16,
}

impl ExpertCourse {
    pub const fn award(self) -> ExpertAward {
        match self {
            Self::UpTheVolcano => ExpertAward {
                coins: 200,
                unlock: ExpertUnlock::Colour8,
                unlock_key: "colour8",
                name: "Snow White",
                shop_cost: 50,
            },
            Self::OverTheVolcano => ExpertAward {
                coins: 200,
                unlock: ExpertUnlock::Colour9,
                unlock_key: "colour9",
                name: "Lime Green",
                shop_cost: 50,
            },
            Self::AcrossTheRiver => ExpertAward {
                coins: 200,
                unlock: ExpertUnlock::Colour10,
                unlock_key: "colour10",
                name: "Sky Blue",
                shop_cost: 50,
            },
            Self::VolcanoChallenge => ExpertAward {
                coins: 200,
                unlock: ExpertUnlock::Hat4,
                unlock_key: "hat4",
                name: "Liberty Spikes",
                shop_cost: 100,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ExpertProgress {
    pub money: f64,
    pub colour8: bool,
    pub colour9: bool,
    pub colour10: bool,
    pub hat4: bool,
}

impl ExpertProgress {
    pub const fn is_unlocked(&self, course: ExpertCourse) -> bool {
        match course {
            ExpertCourse::UpTheVolcano => self.colour8,
            ExpertCourse::OverTheVolcano => self.colour9,
            ExpertCourse::AcrossTheRiver => self.colour10,
            ExpertCourse::VolcanoChallenge => self.hat4,
        }
    }

    fn grant(&mut self, unlock: ExpertUnlock) {
        match unlock {
            ExpertUnlock::Colour8 => self.colour8 = true,
            ExpertUnlock::Colour9 => self.colour9 = true,
            ExpertUnlock::Colour10 => self.colour10 = true,
            ExpertUnlock::Hat4 => self.hat4 = true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpertResultText {
    pub position: &'static str,
    pub details: String,
    pub award: Option<ExpertAward>,
}

/// Settles the source root result script for frames 42, 44, 46 and 48.
pub fn settle_expert_result(
    course: ExpertCourse,
    place: u8,
    progress: &mut ExpertProgress,
) -> Option<ExpertResultText> {
    if place == 1 {
        let award = course.award();
        if progress.is_unlocked(course) {
            return Some(ExpertResultText {
                position: "You came first!",
                details: "You have already won the prizes for this race".to_owned(),
                award: None,
            });
        }
        progress.money += f64::from(award.coins);
        progress.grant(award.unlock);
        let details = match award.unlock {
            ExpertUnlock::Colour8 | ExpertUnlock::Colour9 | ExpertUnlock::Colour10 => format!(
                "You win 200 coins and have unlocked the colour \\\"{}\\\" (you can purchase this in the shop for {} coins)",
                award.name, award.shop_cost
            ),
            ExpertUnlock::Hat4 => format!(
                "You win 200 coins and have unlocked the {} (you can purchase this in the shop for {} coins)",
                award.name, award.shop_cost
            ),
        };
        return Some(ExpertResultText {
            position: "You came first!",
            details,
            award: Some(award),
        });
    }

    let (position, details) = match place {
        2 => (
            "You came second!",
            "So close yet so far. Train up your duck then come back and try again",
        ),
        3 => (
            "You came third",
            "At least you wern't last. Train up your duck then come back and try again",
        ),
        4 => (
            "You came last",
            "Oh no! Train up your duck then come back and try again",
        ),
        _ => return None,
    };
    Some(ExpertResultText {
        position,
        details: details.to_owned(),
        award: None,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpertRacerId {
    RivalOne,
    RivalTwo,
    RivalThree,
    Player,
}

impl ExpertRacerId {
    pub const fn index(self) -> usize {
        match self {
            Self::RivalOne => 0,
            Self::RivalTwo => 1,
            Self::RivalThree => 2,
            Self::Player => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpertRacerMode {
    Running,
    Jumping,
    Landing,
    Flying,
    Swimming,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExpertRacer {
    pub id: ExpertRacerId,
    pub world_x: f64,
    pub world_y: f64,
    pub run_level: f64,
    pub fly_level: f64,
    pub swim_level: f64,
    pub ai_level: Option<f64>,
    pub delay: f64,
    pub mode: ExpertRacerMode,
    pub animation_frame: u8,
    pub yspeed: f64,
    pub source_scale: f64,
}

impl ExpertRacer {
    fn tick_active(&mut self) {
        match self.mode {
            ExpertRacerMode::Running => {
                self.world_y += self.yspeed;
                self.yspeed += 1.0;
                if self.animation_frame > 12 {
                    self.animation_frame = 1;
                }
                if self.animation_frame == 1 {
                    self.delay -= 1.0;
                    if self.delay <= 0.0 {
                        self.delay = (1750.0 - self.run_level) / 100.0;
                        self.animation_frame = 2;
                    }
                } else {
                    self.world_x += self.run_level / 100.0;
                    if self.animation_frame <= 11 {
                        self.world_x -= self.run_level / 150.0;
                        self.animation_frame += 1;
                    } else {
                        self.world_x += 50.0;
                        self.animation_frame = 1;
                    }
                }
            }
            ExpertRacerMode::Jumping => {
                if self.animation_frame < 23 {
                    self.animation_frame += 1;
                }
                if self.animation_frame == 23 {
                    self.world_x += 70.0;
                    self.mode = ExpertRacerMode::Flying;
                }
            }
            ExpertRacerMode::Landing => {
                if self.animation_frame < 30 {
                    self.animation_frame += 1;
                }
                if self.animation_frame == 30 {
                    self.mode = ExpertRacerMode::Running;
                }
            }
            ExpertRacerMode::Flying => {
                self.world_y += 1.0;
                self.world_x += (20.0 + self.fly_level) / 200.0;
                if self.animation_frame < 30 {
                    self.animation_frame += 1;
                }
                if self.animation_frame == 30 {
                    self.mode = ExpertRacerMode::Running;
                }
            }
            ExpertRacerMode::Swimming => {
                self.animation_frame = 31;
                self.world_x += 1.0 + self.swim_level / 200.0;
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExpertCamera {
    x: f64,
    start_x: f64,
    min_x: f64,
    max_x: f64,
    y: f64,
}

impl ExpertCamera {
    pub const fn from_layout(layout: ExpertCameraLayout) -> Self {
        Self {
            x: layout.start_x,
            start_x: layout.start_x,
            min_x: layout.min_x,
            max_x: layout.max_x,
            y: layout.y,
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
            (320.0 + world_x - self.x) as f32,
            (240.0 + world_y - self.y) as f32,
        )
    }

    pub fn world_to_stage_at_start(&self, world_x: f64, world_y: f64) -> (f32, f32) {
        (
            (320.0 + world_x - self.start_x) as f32,
            (240.0 + world_y - self.y) as f32,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpertFinishOrder {
    placements: [Option<ExpertRacerId>; 4],
    entered: [bool; 4],
}

impl ExpertFinishOrder {
    pub const fn new() -> Self {
        Self {
            placements: [None; 4],
            entered: [false; 4],
        }
    }

    pub fn observe(&mut self, racer: ExpertRacerId, overlaps_finish: bool) -> bool {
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

    pub const fn placements(&self) -> [Option<ExpertRacerId>; 4] {
        self.placements
    }

    pub fn player_place(&self) -> Option<u8> {
        self.placements
            .iter()
            .position(|racer| *racer == Some(ExpertRacerId::Player))
            .map(|i| (i + 1) as u8)
    }

    pub const fn complete(&self) -> bool {
        self.placements[3].is_some()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExpertRace {
    course: ExpertCourse,
    layout: ExpertCourseLayout,
    racers: [ExpertRacer; 4],
    camera: ExpertCamera,
    countdown_frame: u16,
    go: bool,
    jump_triggered: [bool; 4],
    finish_order: ExpertFinishOrder,
    root_transition: Option<u16>,
    root_colour: Option<u8>,
}

impl ExpertRace {
    /// `random_units` are the three source Math.random() samples for rival levels.
    pub fn new(course: ExpertCourse, player_levels: [f64; 3], random_units: [f64; 3]) -> Self {
        let layout = course.layout();
        let enemy_levels = random_units.map(|unit| 1100.0 - 50.0 + unit * 100.0);
        let mut racers = [
            ExpertRacer::new(
                ExpertRacerId::RivalOne,
                layout,
                0,
                [enemy_levels[0]; 3],
                Some(enemy_levels[0]),
            ),
            ExpertRacer::new(
                ExpertRacerId::RivalTwo,
                layout,
                1,
                [enemy_levels[1]; 3],
                Some(enemy_levels[1]),
            ),
            ExpertRacer::new(
                ExpertRacerId::RivalThree,
                layout,
                2,
                [enemy_levels[2]; 3],
                Some(enemy_levels[2]),
            ),
            ExpertRacer::new(ExpertRacerId::Player, layout, 3, player_levels, None),
        ];
        for racer in &mut racers {
            racer.delay = (1750.0 - racer.ai_level.unwrap_or(racer.run_level)) / 50.0;
        }
        Self {
            course,
            layout,
            racers,
            camera: ExpertCamera::from_layout(layout.camera),
            countdown_frame: 1,
            go: false,
            jump_triggered: [false; 4],
            finish_order: ExpertFinishOrder::new(),
            root_transition: None,
            root_colour: None,
        }
    }

    pub const fn course(&self) -> ExpertCourse {
        self.course
    }

    pub const fn layout(&self) -> ExpertCourseLayout {
        self.layout
    }

    pub const fn racers(&self) -> &[ExpertRacer; 4] {
        &self.racers
    }

    pub fn racer_mut(&mut self, id: ExpertRacerId) -> &mut ExpertRacer {
        &mut self.racers[id.index()]
    }

    pub const fn camera(&self) -> &ExpertCamera {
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

    pub const fn jump_triggered(&self, id: ExpertRacerId) -> bool {
        self.jump_triggered[id.index()]
    }

    pub const fn finish_order(&self) -> &ExpertFinishOrder {
        &self.finish_order
    }

    pub const fn finished(&self) -> bool {
        self.finish_order.complete()
    }

    pub const fn root_transition(&self) -> Option<u16> {
        self.root_transition
    }

    pub const fn root_colour(&self) -> Option<u8> {
        self.root_colour
    }

    /// Settles the player's place only after all four source finish clips have crossed.
    pub fn settle_result(&self, progress: &mut ExpertProgress) -> Option<ExpertResultText> {
        if !self.finished() {
            return None;
        }
        settle_expert_result(self.course, self.finish_order.player_place()?, progress)
    }

    /// Advances one source race frame at the original 50 Hz cadence.
    pub fn tick(&mut self) {
        self.tick_with_terrain(&[]);
    }

    /// Advances the source handlers against already-decoded course alpha masks.
    pub fn tick_with_terrain(&mut self, terrain: &[ExpertAlphaMask]) {
        if self.root_transition.is_some() {
            return;
        }
        self.camera.tick(self.racers[3].world_x);
        if self.go {
            let mut just_triggered = [false; 4];
            for index in 0..self.racers.len() {
                if !self.jump_triggered[index]
                    && (2..5).contains(&self.racers[index].animation_frame)
                    && racer_overlaps_rect(&self.racers[index], self.layout.launch_sensor)
                {
                    let racer = &mut self.racers[index];
                    racer.world_y -= 2.0;
                    racer.animation_frame = 13;
                    racer.mode = ExpertRacerMode::Jumping;
                    self.jump_triggered[index] = true;
                    just_triggered[index] = true;
                } else if self.racers[index].mode != ExpertRacerMode::Flying
                    && self.racers[index].animation_frame < 13
                    && racer_overlaps_rect(&self.racers[index], self.layout.water_sensor)
                {
                    let racer = &mut self.racers[index];
                    racer.animation_frame = 13;
                    racer.mode = ExpertRacerMode::Flying;
                    just_triggered[index] = true;
                }
            }
            for (index, racer) in self.racers.iter_mut().enumerate() {
                if !just_triggered[index] {
                    racer.tick_active();
                }
            }
            for racer in &mut self.racers {
                resolve_expert_terrain(racer, terrain);
            }
            if racer_overlaps_rect(&self.racers[3], self.layout.exit_sensor) {
                self.root_colour = Some(6);
                self.root_transition = Some(EXPERT_HOME_ROOT_FRAME);
                return;
            }
            for id in [
                ExpertRacerId::Player,
                ExpertRacerId::RivalOne,
                ExpertRacerId::RivalTwo,
                ExpertRacerId::RivalThree,
            ] {
                let overlaps =
                    racer_overlaps_rect(&self.racers[id.index()], self.layout.finish_rect);
                if self.finish_order.observe(id, overlaps) {
                    self.root_transition = Some(self.course.result_frame());
                    return;
                }
            }
        } else if self.countdown_frame < 150 {
            self.countdown_frame += 1;
            if self.countdown_frame == 150 {
                self.go = true;
            }
        }
    }
}

fn resolve_expert_terrain(racer: &mut ExpertRacer, masks: &[ExpertAlphaMask]) {
    for mask in masks
        .iter()
        .filter(|mask| matches!(mask.symbol_id, 626 | 742))
    {
        let mut iterations = 0;
        while mask.hit_test(racer.world_x, racer.world_y) && iterations < 4096 {
            racer.world_y -= 1.0;
            racer.yspeed = 0.0;
            racer.mode = ExpertRacerMode::Swimming;
            iterations += 1;
        }
    }

    let Some(surface) = masks.iter().find(|mask| mask.symbol_id == 746) else {
        return;
    };
    let probe_offset = match racer.id {
        ExpertRacerId::RivalOne | ExpertRacerId::RivalTwo => 25.0,
        ExpertRacerId::RivalThree => 23.0,
        ExpertRacerId::Player => 30.0,
    };
    match racer.mode {
        ExpertRacerMode::Running => {
            let mut iterations = 0;
            while surface.hit_test(racer.world_x, racer.world_y + probe_offset) && iterations < 4096
            {
                racer.world_y -= 1.0;
                racer.yspeed = 0.0;
                iterations += 1;
            }
        }
        ExpertRacerMode::Flying => {
            if surface.hit_test(racer.world_x, racer.world_y + probe_offset) {
                racer.mode = ExpertRacerMode::Landing;
                racer.yspeed = 0.0;
            }
        }
        ExpertRacerMode::Swimming => {
            let mut iterations = 0;
            while surface.hit_test(racer.world_x, racer.world_y + probe_offset) && iterations < 4096
            {
                racer.world_y -= 1.0;
                racer.yspeed = 0.0;
                racer.mode = ExpertRacerMode::Running;
                racer.animation_frame = 1;
                iterations += 1;
            }
        }
        ExpertRacerMode::Jumping | ExpertRacerMode::Landing => {}
    }
}

fn racer_overlaps_rect(racer: &ExpertRacer, rect: ExpertRect) -> bool {
    const BOUNDS_ORIGIN: (f64, f64) = (-34.35, -52.65);
    const BOUNDS_SIZE: (f64, f64) = (151.0, 105.0);
    let left = racer.world_x + BOUNDS_ORIGIN.0 * racer.source_scale;
    let top = racer.world_y + BOUNDS_ORIGIN.1 * racer.source_scale;
    let right = left + BOUNDS_SIZE.0 * racer.source_scale;
    let bottom = top + BOUNDS_SIZE.1 * racer.source_scale;
    left < rect.x + rect.width && right > rect.x && top < rect.y + rect.height && bottom > rect.y
}

impl ExpertRacer {
    fn new(
        id: ExpertRacerId,
        layout: ExpertCourseLayout,
        lane: usize,
        levels: [f64; 3],
        ai_level: Option<f64>,
    ) -> Self {
        Self {
            id,
            world_x: layout.start_world_x,
            world_y: layout.start_world_y[lane],
            run_level: levels[0],
            fly_level: levels[1],
            swim_level: levels[2],
            ai_level,
            delay: 0.0,
            mode: ExpertRacerMode::Running,
            animation_frame: 1,
            yspeed: 0.0,
            source_scale: layout.racer_scale[lane],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpertNavigationAction {
    NextFrame,
    GotoAndStop(u16),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExpertGateRoute {
    pub course: ExpertCourse,
    pub action: ExpertNavigationAction,
    pub event_frame: u16,
    pub result_frame: u16,
}
