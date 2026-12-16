//! Source-derived models for the four Amateur race events on root frames 32–39.
//!
//! The module is intentionally independent of the shared race flow so the
//! event data and simulation can be integrated without changing common files.

use crate::save_data::{RuntimeData, SavedData};

pub const AMATEUR_GATE_FRAME: u8 = 31;
pub const AMATEUR_GO_FRAME: u16 = 150;
pub const AMATEUR_GATE_MENU_TARGET_FRAME: u8 = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AmateurEvent {
    BanisterClimb,
    LeapOfFaith,
    SwimmingPool,
    RooftopJumping,
}

impl AmateurEvent {
    pub const ALL: [Self; 4] = [
        Self::BanisterClimb,
        Self::LeapOfFaith,
        Self::SwimmingPool,
        Self::RooftopJumping,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::BanisterClimb => "Banister Climb",
            Self::LeapOfFaith => "Leap of Faith",
            Self::SwimmingPool => "Swimming Pool",
            Self::RooftopJumping => "Rooftop Jumping",
        }
    }

    pub const fn event_frame(self) -> u8 {
        match self {
            Self::BanisterClimb => 32,
            Self::LeapOfFaith => 34,
            Self::SwimmingPool => 36,
            Self::RooftopJumping => 38,
        }
    }

    pub const fn result_frame(self) -> u8 {
        self.event_frame() + 1
    }
}

/// Resolves the four root-frame-31 buttons by their exported symbol IDs.
pub const fn amateur_gate_route(button_symbol: u16) -> Option<AmateurEvent> {
    match button_symbol {
        677 => Some(AmateurEvent::BanisterClimb),
        680 => Some(AmateurEvent::LeapOfFaith),
        683 => Some(AmateurEvent::SwimmingPool),
        688 => Some(AmateurEvent::RooftopJumping),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SourceTransform {
    pub symbol_id: u16,
    pub depth: u16,
    pub x: f64,
    pub y: f64,
    pub scale_x: f32,
    pub scale_y: f32,
}

impl SourceTransform {
    const fn new(symbol_id: u16, depth: u16, x: f64, y: f64, scale: f32) -> Self {
        Self {
            symbol_id,
            depth,
            x,
            y,
            scale_x: scale,
            scale_y: scale,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AmateurRacerPlacement {
    pub depth: u16,
    pub x: f64,
    pub y: f64,
    pub scale: f32,
}

const fn placement(depth: u16, x: f64, y: f64, scale: f32) -> AmateurRacerPlacement {
    AmateurRacerPlacement { depth, x, y, scale }
}

const RACER_SCALES: [f32; 4] = [1.0, 0.890_914_9, 1.109_085_1, 1.0];

const BANISTER_PLACEMENTS: [AmateurRacerPlacement; 4] = [
    placement(48, -31.5, 229.75, RACER_SCALES[0]),
    placement(55, -31.5, 292.6, RACER_SCALES[1]),
    placement(62, -31.5, 355.45, RACER_SCALES[2]),
    placement(69, -31.5, 418.4, RACER_SCALES[3]),
];
const LEAP_PLACEMENTS: [AmateurRacerPlacement; 4] = [
    placement(103, -879.5, 59.75, RACER_SCALES[0]),
    placement(110, -879.5, 122.6, RACER_SCALES[1]),
    placement(117, -879.5, 185.45, RACER_SCALES[2]),
    placement(124, -879.5, 248.4, RACER_SCALES[3]),
];
const POOL_PLACEMENTS: [AmateurRacerPlacement; 4] = [
    placement(49, -2289.5, 59.75, RACER_SCALES[0]),
    placement(56, -2289.5, 122.6, RACER_SCALES[1]),
    placement(63, -2289.5, 185.45, RACER_SCALES[2]),
    placement(70, -2289.5, 248.4, RACER_SCALES[3]),
];
const ROOFTOP_PLACEMENTS: [AmateurRacerPlacement; 4] = [
    placement(62, -2734.0, 39.75, RACER_SCALES[0]),
    placement(69, -2734.0, 55.95, RACER_SCALES[1]),
    placement(76, -2734.0, 72.15, RACER_SCALES[2]),
    placement(83, -2734.0, 88.4, RACER_SCALES[3]),
];

const BANISTER_JUMPS: [SourceTransform; 4] = [
    SourceTransform::new(602, 92, -602.0, 130.0, 1.229_537_96),
    SourceTransform::new(602, 94, 790.0, 90.0, 1.229_537_96),
    SourceTransform::new(602, 96, 1720.0, 160.0, 1.229_537_96),
    SourceTransform::new(602, 98, -2648.0, 90.0, 1.229_537_96),
];
const LEAP_JUMPS: [SourceTransform; 4] = [
    SourceTransform::new(602, 43, -596.0, 130.0, 1.229_537_96),
    SourceTransform::new(602, 79, 790.0, 90.0, 1.229_537_96),
    SourceTransform::new(602, 81, 1720.0, 160.0, 1.229_537_96),
    SourceTransform::new(602, 83, -2648.0, 90.0, 1.229_537_96),
];
const POOL_JUMPS: [SourceTransform; 4] = [
    SourceTransform::new(602, 102, -602.0, 130.0, 1.229_537_96),
    SourceTransform::new(602, 104, 790.0, 90.0, 1.229_537_96),
    SourceTransform::new(602, 106, 1720.0, 160.0, 1.229_537_96),
    SourceTransform::new(602, 108, -2648.0, 90.0, 1.229_537_96),
];
const ROOFTOP_JUMPS: [SourceTransform; 4] = [
    SourceTransform::new(602, 43, -602.0, 130.0, 1.229_537_96),
    SourceTransform::new(602, 56, 790.0, 90.0, 1.229_537_96),
    SourceTransform::new(602, 58, 1720.0, 160.0, 1.229_537_96),
    SourceTransform::new(602, 60, -2648.0, 90.0, 1.229_537_96),
];

const BANISTER_FLIGHT: [SourceTransform; 4] = [
    SourceTransform::new(634, 100, -550.0, 243.4, 1.0),
    SourceTransform::new(634, 102, 840.0, 225.0, 1.0),
    SourceTransform::new(634, 104, 1762.5, 73.95, 1.0),
    SourceTransform::new(634, 106, -2589.0, 240.0, 1.0),
];
const LEAP_FLIGHT: [SourceTransform; 4] = [
    SourceTransform::new(634, 85, -550.0, 243.4, 1.0),
    SourceTransform::new(634, 87, 840.0, 225.0, 1.0),
    SourceTransform::new(634, 89, 1762.5, 73.95, 1.0),
    SourceTransform::new(634, 91, -2589.0, 240.0, 1.0),
];
const POOL_FLIGHT: [SourceTransform; 4] = [
    SourceTransform::new(634, 110, -550.0, 243.4, 1.0),
    SourceTransform::new(634, 112, 840.0, 225.0, 1.0),
    SourceTransform::new(634, 114, 1762.5, 73.95, 1.0),
    SourceTransform::new(634, 116, -2589.0, 240.0, 1.0),
];
const ROOFTOP_FLIGHT: [SourceTransform; 5] = [
    SourceTransform::new(634, 113, -550.0, 243.4, 1.0),
    SourceTransform::new(634, 115, 835.0, 225.0, 1.0),
    SourceTransform::new(634, 117, 1762.5, 73.95, 1.0),
    SourceTransform::new(634, 119, -2589.0, 240.0, 1.0),
    SourceTransform::new(634, 121, 1068.05, 414.0, 1.0),
];

const BANISTER_WATER: [SourceTransform; 2] = [
    SourceTransform::new(695, 76, -1490.0, 345.0, 1.0),
    SourceTransform::new(707, 117, 1420.0, 209.8, 1.0),
];
const LEAP_WATER: [SourceTransform; 3] = [
    SourceTransform::new(626, 49, -309.75, -163.95, 1.0),
    SourceTransform::new(695, 53, -1490.0, 345.0, 1.0),
    SourceTransform::new(707, 51, 1420.0, 209.8, 1.0),
];
const POOL_WATER: [SourceTransform; 3] = [
    SourceTransform::new(626, 47, -309.75, -163.95, 1.0),
    SourceTransform::new(695, 79, -1490.0, 345.0, 1.0),
    SourceTransform::new(707, 77, 1420.0, 209.8, 1.0),
];
const ROOFTOP_WATER: [SourceTransform; 3] = [
    SourceTransform::new(626, 52, -309.75, -163.95, 1.0),
    SourceTransform::new(695, 97, -1490.0, 345.0, 1.0),
    SourceTransform::new(707, 95, 1420.0, 209.8, 1.0),
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AmateurEventSpec {
    pub event: AmateurEvent,
    pub gate_frame: u8,
    pub gate_button_symbol: u16,
    pub event_frame: u8,
    pub result_frame: u8,
    pub title: &'static str,
    pub enemy_level: f64,
    /// Display-list order: three rivals first, player last.
    pub racers: [AmateurRacerPlacement; 4],
    pub camera_start_x: f64,
    pub camera_min_x: f64,
    pub camera_max_x: f64,
    pub camera_y: f64,
    pub camera_depth: u16,
    pub camera_updates_after_racers: bool,
    pub finish_sensor: SourceTransform,
    pub jump_sensors: &'static [SourceTransform],
    pub flight_sensors: &'static [SourceTransform],
    pub swim_sensors: &'static [SourceTransform],
    pub ground_sensor: SourceTransform,
    pub flight_divisor: f64,
    pub swim_divisor: f64,
}

const BANISTER_SPEC: AmateurEventSpec = AmateurEventSpec {
    event: AmateurEvent::BanisterClimb,
    gate_frame: AMATEUR_GATE_FRAME,
    gate_button_symbol: 677,
    event_frame: 32,
    result_frame: 33,
    title: "Banister Climb",
    enemy_level: 400.0,
    racers: BANISTER_PLACEMENTS,
    camera_start_x: 140.0,
    camera_min_x: 142.0,
    camera_max_x: 450.0,
    camera_y: 240.0,
    camera_depth: 124,
    camera_updates_after_racers: true,
    finish_sensor: SourceTransform::new(628, 43, 720.0, 87.0, 0.539_993_3),
    jump_sensors: &BANISTER_JUMPS,
    flight_sensors: &BANISTER_FLIGHT,
    swim_sensors: &BANISTER_WATER,
    ground_sensor: SourceTransform::new(710, 119, 152.5, 480.0, 1.0),
    flight_divisor: 100.0,
    swim_divisor: 100.0,
};
const LEAP_SPEC: AmateurEventSpec = AmateurEventSpec {
    event: AmateurEvent::LeapOfFaith,
    gate_frame: AMATEUR_GATE_FRAME,
    gate_button_symbol: 680,
    event_frame: 34,
    result_frame: 35,
    title: "Leap of Faith",
    enemy_level: 400.0,
    racers: LEAP_PLACEMENTS,
    camera_start_x: -610.0,
    camera_min_x: -610.0,
    camera_max_x: -200.0,
    camera_y: 240.0,
    camera_depth: 45,
    camera_updates_after_racers: false,
    finish_sensor: SourceTransform::new(628, 67, 60.0, 360.0, 0.539_993_3),
    jump_sensors: &LEAP_JUMPS,
    flight_sensors: &LEAP_FLIGHT,
    swim_sensors: &LEAP_WATER,
    ground_sensor: SourceTransform::new(710, 70, 152.5, 480.0, 1.0),
    flight_divisor: 200.0,
    swim_divisor: 200.0,
};
const POOL_SPEC: AmateurEventSpec = AmateurEventSpec {
    event: AmateurEvent::SwimmingPool,
    gate_frame: AMATEUR_GATE_FRAME,
    gate_button_symbol: 683,
    event_frame: 36,
    result_frame: 37,
    title: "Swimming Pool",
    enemy_level: 400.0,
    racers: POOL_PLACEMENTS,
    camera_start_x: -2090.0,
    camera_min_x: -2090.0,
    camera_max_x: -1050.0,
    camera_y: 240.0,
    camera_depth: 43,
    camera_updates_after_racers: false,
    finish_sensor: SourceTransform::new(628, 93, -850.0, 220.0, 0.539_993_3),
    jump_sensors: &POOL_JUMPS,
    flight_sensors: &POOL_FLIGHT,
    swim_sensors: &POOL_WATER,
    ground_sensor: SourceTransform::new(710, 96, 152.5, 480.0, 1.0),
    flight_divisor: 100.0,
    swim_divisor: 200.0,
};
const ROOFTOP_SPEC: AmateurEventSpec = AmateurEventSpec {
    event: AmateurEvent::RooftopJumping,
    gate_frame: AMATEUR_GATE_FRAME,
    gate_button_symbol: 688,
    event_frame: 38,
    result_frame: 39,
    title: "Rooftop Jumping",
    enemy_level: 600.0,
    racers: ROOFTOP_PLACEMENTS,
    camera_start_x: -2460.0,
    camera_min_x: -2460.0,
    camera_max_x: 2050.0,
    camera_y: 240.0,
    camera_depth: 45,
    camera_updates_after_racers: false,
    finish_sensor: SourceTransform::new(628, 49, 2300.0, 420.0, 0.539_993_3),
    jump_sensors: &ROOFTOP_JUMPS,
    flight_sensors: &ROOFTOP_FLIGHT,
    swim_sensors: &ROOFTOP_WATER,
    ground_sensor: SourceTransform::new(710, 90, 152.5, 480.0, 1.0),
    flight_divisor: 200.0,
    swim_divisor: 200.0,
};

impl AmateurEvent {
    pub const fn spec(self) -> &'static AmateurEventSpec {
        match self {
            Self::BanisterClimb => &BANISTER_SPEC,
            Self::LeapOfFaith => &LEAP_SPEC,
            Self::SwimmingPool => &POOL_SPEC,
            Self::RooftopJumping => &ROOFTOP_SPEC,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmateurRacerId {
    RivalOne,
    RivalTwo,
    RivalThree,
    Player,
}

impl AmateurRacerId {
    pub const ALL: [Self; 4] = [
        Self::RivalOne,
        Self::RivalTwo,
        Self::RivalThree,
        Self::Player,
    ];
    pub const fn index(self) -> usize {
        match self {
            Self::RivalOne => 0,
            Self::RivalTwo => 1,
            Self::RivalThree => 2,
            Self::Player => 3,
        }
    }
    pub const fn ground_probe_y_offset(self) -> f64 {
        match self {
            Self::RivalOne | Self::RivalTwo => 25.0,
            Self::RivalThree => 23.0,
            Self::Player => 30.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmateurMode {
    /// Source `mode == 0`: animation-only jump/landing portion.
    Paused,
    Running,
    Flying,
    Swimming,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmateurPalette {
    Green,
    Orange,
    Pink,
    Yellow,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AmateurRacer {
    pub id: AmateurRacerId,
    pub world_x: f64,
    pub world_y: f64,
    pub start_world_x: f64,
    pub start_world_y: f64,
    pub scale: f32,
    pub display_depth: u16,
    pub run_level: f64,
    pub fly_level: f64,
    pub swim_level: f64,
    pub ai_level: Option<f64>,
    pub delay: f64,
    pub mode: AmateurMode,
    pub animation_frame: u8,
    pub yspeed: f64,
    pub palette: AmateurPalette,
    animation_playing: bool,
    jumped_sensors: u8,
}

impl AmateurRacer {
    pub fn screen_position(&self, camera: &AmateurCamera) -> (f32, f32) {
        camera.world_to_stage(self.world_x, self.world_y)
    }

    fn tick_active(&mut self, spec: &AmateurEventSpec) {
        let skill = self.ai_level.unwrap_or(match self.mode {
            AmateurMode::Running | AmateurMode::Paused => self.run_level,
            AmateurMode::Flying => self.fly_level,
            AmateurMode::Swimming => self.swim_level,
        });
        match self.mode {
            AmateurMode::Running => {
                self.world_y += self.yspeed;
                self.yspeed += 1.0;
                if self.animation_frame > 12 {
                    self.animation_frame = 1;
                    self.animation_playing = false;
                }
                if self.animation_frame == 1 {
                    self.delay -= 1.0;
                    if self.delay <= 0.0 {
                        self.delay = (1750.0 - skill) / 100.0;
                        self.animation_frame = 2;
                        self.animation_playing = true;
                    }
                } else {
                    self.world_x += skill / 100.0;
                    if self.animation_frame <= 11 {
                        self.world_x -= skill / 150.0;
                        self.animation_frame += 1;
                    } else {
                        self.world_x += 50.0;
                        self.animation_frame = 1;
                        self.animation_playing = false;
                    }
                }
            }
            AmateurMode::Flying => {
                self.world_y += 1.0;
                self.world_x += (20.0 + skill) / spec.flight_divisor;
                self.tick_animation();
            }
            AmateurMode::Swimming => {
                self.animation_frame = 31;
                self.animation_playing = false;
                self.world_x += 1.0 + skill / spec.swim_divisor;
            }
            AmateurMode::Paused => self.tick_animation(),
        }
    }

    fn tick_animation(&mut self) {
        if !self.animation_playing {
            return;
        }
        match self.animation_frame {
            13..=22 => {
                self.animation_frame += 1;
                if self.animation_frame == 23 {
                    self.world_x += 70.0;
                    self.mode = AmateurMode::Flying;
                    self.animation_playing = false;
                }
            }
            23 => self.animation_frame = 24,
            24..=29 => {
                self.animation_frame += 1;
                if self.animation_frame == 30 {
                    self.mode = AmateurMode::Running;
                    self.animation_playing = false;
                }
            }
            _ => self.animation_playing = false,
        }
    }

    pub const fn jumped_sensor_mask(&self) -> u8 {
        self.jumped_sensors
    }

    fn apply_contacts(&mut self, contacts: AmateurRacerContacts, spec: &AmateurEventSpec) {
        for sensor in 0..spec.jump_sensors.len().min(8) {
            let bit = 1u8 << sensor;
            if contacts.jump_sensor_mask & bit != 0
                && self.jumped_sensors & bit == 0
                && (2..5).contains(&self.animation_frame)
            {
                self.world_y -= 2.0;
                self.animation_frame = 13;
                self.animation_playing = true;
                self.jumped_sensors |= bit;
                self.mode = AmateurMode::Paused;
                break;
            }
        }
        for sensor in 0..spec.flight_sensors.len().min(8) {
            if contacts.flight_sensor_mask & (1u8 << sensor) != 0
                && self.mode != AmateurMode::Flying
                && self.animation_frame < 13
            {
                self.mode = AmateurMode::Flying;
                self.animation_frame = 13;
                self.animation_playing = true;
                break;
            }
        }
        let water_sensor_count = spec.swim_sensors.len().min(8);
        let water_sensor_mask = if water_sensor_count == 8 {
            u8::MAX
        } else {
            (1u8 << water_sensor_count) - 1
        };
        if contacts.swim_sensor_mask & water_sensor_mask != 0 && contacts.surface_penetration != 0 {
            self.world_y -= f64::from(contacts.surface_penetration);
            self.yspeed = 0.0;
            self.mode = AmateurMode::Swimming;
        }
        if contacts.ground_penetration == 0 {
            return;
        }
        let correction = f64::from(contacts.ground_penetration);
        match self.mode {
            AmateurMode::Running => {
                self.world_y -= correction;
                self.yspeed = 0.0;
            }
            AmateurMode::Flying => {
                self.mode = AmateurMode::Paused;
                self.yspeed = 0.0;
                self.animation_playing = true;
            }
            AmateurMode::Swimming => {
                self.world_y -= correction;
                self.yspeed = 0.0;
                self.mode = AmateurMode::Running;
                self.animation_frame = 1;
                self.animation_playing = false;
            }
            AmateurMode::Paused => {}
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AmateurRacerContacts {
    /// Bit i reports a hit against the i-th source `symbol 602` jump sensor.
    pub jump_sensor_mask: u8,
    /// Bit i reports a hit against the i-th source `symbol 634` flight sensor.
    pub flight_sensor_mask: u8,
    /// Bit i reports a point-alpha hit against the i-th source swim sensor.
    pub swim_sensor_mask: u8,
    /// Number of source 1 px `while(hitTest(..., true))` lift steps at water entry.
    pub surface_penetration: u8,
    /// Number of source 1 px floor-probe corrections at symbol 710.
    pub ground_penetration: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AmateurFrameContacts {
    /// Entries use source character order: rivals 1–3, then the player.
    pub racers: [AmateurRacerContacts; 4],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AmateurContactPose {
    pub x: f64,
    pub y: f64,
    pub scale: f32,
    pub animation_frame: u8,
    pub mode: AmateurMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AmateurSceneContacts {
    pub frame: AmateurFrameContacts,
    pub finish_overlaps_by_roster: [bool; 4],
}

/// Builds one frame of contact results from the exported symbol transforms.
/// The source 602/628/634 objects are vector clips and have no standalone PNG
/// export, so their source hitTests are represented by conservative AABBs.
/// Sprite 707's exported 501x41 alpha bounds are used for the water strips.
pub fn amateur_scene_contacts(
    event: AmateurEvent,
    racers: [AmateurContactPose; 4],
) -> AmateurSceneContacts {
    const RACER_W: f64 = 40.0;
    const RACER_H: f64 = 48.0;
    let spec = event.spec();
    let mut result = AmateurSceneContacts::default();

    for (index, racer) in racers.iter().enumerate() {
        let scale = f64::from(racer.scale.abs());
        let racer_w = RACER_W * scale;
        let racer_h = RACER_H * scale;
        let contacts = &mut result.frame.racers[index];

        if matches!(racer.animation_frame, 2..=4) {
            for (sensor_index, sensor) in spec.jump_sensors.iter().enumerate().take(8) {
                if overlaps_aabb(
                    racer.x,
                    racer.y,
                    racer_w,
                    racer_h,
                    sensor.x - 36.0 * f64::from(sensor.scale_x.abs()),
                    sensor.y - 36.0 * f64::from(sensor.scale_y.abs()),
                    72.0 * f64::from(sensor.scale_x.abs()),
                    72.0 * f64::from(sensor.scale_y.abs()),
                ) {
                    contacts.jump_sensor_mask |= 1 << sensor_index;
                }
            }
        }

        if racer.mode != AmateurMode::Flying && racer.animation_frame < 13 {
            for (sensor_index, sensor) in spec.flight_sensors.iter().enumerate().take(8) {
                if overlaps_aabb(
                    racer.x,
                    racer.y,
                    racer_w,
                    racer_h,
                    sensor.x - 40.0 * f64::from(sensor.scale_x.abs()),
                    sensor.y - 40.0 * f64::from(sensor.scale_y.abs()),
                    80.0 * f64::from(sensor.scale_x.abs()),
                    80.0 * f64::from(sensor.scale_y.abs()),
                ) {
                    contacts.flight_sensor_mask |= 1 << sensor_index;
                }
            }
        }

        for (sensor_index, sensor) in spec.swim_sensors.iter().enumerate().take(8) {
            let (width, height) = match sensor.symbol_id {
                626 => (600.0, 480.0),
                695 | 707 => (501.0, 41.0),
                _ => (0.0, 0.0),
            };
            if width > 0.0
                && racer.x >= sensor.x
                && racer.x <= sensor.x + width * f64::from(sensor.scale_x.abs())
                && racer.y >= sensor.y
                && racer.y <= sensor.y + height * f64::from(sensor.scale_y.abs())
            {
                contacts.swim_sensor_mask |= 1 << sensor_index;
                contacts.surface_penetration = 1;
            }
        }

        if racer.mode != AmateurMode::Paused {
            let probe_y = racer.y + AmateurRacerId::ALL[index].ground_probe_y_offset();
            if probe_y > spec.ground_sensor.y {
                contacts.ground_penetration = (probe_y - spec.ground_sensor.y)
                    .ceil()
                    .clamp(1.0, f64::from(u8::MAX))
                    as u8;
            }
        }

        let finish = spec.finish_sensor;
        result.finish_overlaps_by_roster[index] = overlaps_aabb(
            racer.x,
            racer.y,
            racer_w,
            racer_h,
            finish.x - 40.0 * f64::from(finish.scale_x.abs()),
            -100.0,
            80.0 * f64::from(finish.scale_x.abs()),
            700.0,
        );
    }
    result
}

fn overlaps_aabb(ax: f64, ay: f64, aw: f64, ah: f64, bx: f64, by: f64, bw: f64, bh: f64) -> bool {
    ax < bx + bw && ax + aw > bx && ay < by + bh && ay + ah > by
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AmateurCamera {
    x: f64,
    min_x: f64,
    max_x: f64,
    y: f64,
}

impl AmateurCamera {
    pub const fn for_event(event: AmateurEvent) -> Self {
        let spec = event.spec();
        Self {
            x: spec.camera_start_x,
            min_x: spec.camera_min_x,
            max_x: spec.camera_max_x,
            y: spec.camera_y,
        }
    }
    pub const fn x(&self) -> f64 {
        self.x
    }
    pub const fn bounds(&self) -> (f64, f64) {
        (self.min_x, self.max_x)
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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmateurFinishOrder {
    placements: [Option<AmateurRacerId>; 4],
    entered: [bool; 4],
}

impl AmateurFinishOrder {
    pub const fn new() -> Self {
        Self {
            placements: [None; 4],
            entered: [false; 4],
        }
    }

    /// Applies one source finish-clip frame. It tests player first, then the three rivals.
    pub fn observe_frame(&mut self, overlaps_by_roster: [bool; 4]) -> bool {
        for id in [
            AmateurRacerId::Player,
            AmateurRacerId::RivalOne,
            AmateurRacerId::RivalTwo,
            AmateurRacerId::RivalThree,
        ] {
            let index = id.index();
            if !overlaps_by_roster[index] || self.entered[index] {
                continue;
            }
            self.entered[index] = true;
            if let Some(slot) = self.placements.iter_mut().find(|place| place.is_none()) {
                *slot = Some(id);
            }
            if self.complete() {
                break;
            }
        }
        self.complete()
    }

    pub const fn placements(&self) -> [Option<AmateurRacerId>; 4] {
        self.placements
    }
    pub const fn complete(&self) -> bool {
        self.placements[3].is_some()
    }
    pub fn player_place(&self) -> Option<u8> {
        self.placements
            .iter()
            .position(|id| *id == Some(AmateurRacerId::Player))
            .map(|place| (place + 1) as u8)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AmateurRace {
    event: AmateurEvent,
    racers: [AmateurRacer; 4],
    camera: AmateurCamera,
    countdown_frame: u16,
    go: bool,
    finish_order: AmateurFinishOrder,
}

impl AmateurRace {
    /// Constructs the frame-32/34/36/38 roster from root skills and random samples.
    /// Each rival's run/fly/swim value is the same independent `enelvl - 50 + Math.random()*100` roll.
    pub fn new(event: AmateurEvent, player_levels: [f64; 3], random_units: [f64; 3]) -> Self {
        let spec = event.spec();
        let enemy_levels = random_units.map(|unit| spec.enemy_level - 50.0 + unit * 100.0);
        let make_racer = |index: usize, id: AmateurRacerId, palette: AmateurPalette| {
            let placement = spec.racers[index];
            let ai_level = (id != AmateurRacerId::Player).then_some(enemy_levels[index.min(2)]);
            let levels = ai_level.map(|level| [level; 3]).unwrap_or(player_levels);
            let run_level = levels[0];
            AmateurRacer {
                id,
                world_x: placement.x,
                world_y: placement.y,
                start_world_x: placement.x,
                start_world_y: placement.y,
                scale: placement.scale,
                display_depth: placement.depth,
                run_level,
                fly_level: levels[1],
                swim_level: levels[2],
                ai_level,
                delay: (1750.0 - ai_level.unwrap_or(run_level)) / 100.0,
                mode: AmateurMode::Running,
                animation_frame: 1,
                yspeed: 0.0,
                palette,
                animation_playing: false,
                jumped_sensors: 0,
            }
        };
        Self {
            event,
            racers: [
                make_racer(0, AmateurRacerId::RivalOne, AmateurPalette::Green),
                make_racer(1, AmateurRacerId::RivalTwo, AmateurPalette::Orange),
                make_racer(2, AmateurRacerId::RivalThree, AmateurPalette::Pink),
                make_racer(3, AmateurRacerId::Player, AmateurPalette::Yellow),
            ],
            camera: AmateurCamera::for_event(event),
            countdown_frame: 1,
            go: false,
            finish_order: AmateurFinishOrder::new(),
        }
    }

    pub const fn event(&self) -> AmateurEvent {
        self.event
    }
    pub const fn event_frame(&self) -> u8 {
        self.event.spec().event_frame
    }
    pub const fn result_frame(&self) -> u8 {
        self.event.spec().result_frame
    }
    pub const fn racers(&self) -> &[AmateurRacer; 4] {
        &self.racers
    }
    pub const fn camera(&self) -> &AmateurCamera {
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
    pub const fn finish_order(&self) -> &AmateurFinishOrder {
        &self.finish_order
    }
    pub const fn finished(&self) -> bool {
        self.finish_order.complete()
    }
    pub const fn result_transition_frame(&self) -> Option<u8> {
        if self.finished() {
            Some(self.result_frame())
        } else {
            None
        }
    }
    pub fn observe_finish_frame(&mut self, overlaps_by_roster: [bool; 4]) -> bool {
        self.finish_order.observe_frame(overlaps_by_roster)
    }

    /// Advances one 50 Hz source frame. The last countdown tick sets `go`;
    /// racers begin moving on the following tick, as the root scripts do.
    pub fn tick(&mut self) {
        self.tick_with_contacts(AmateurFrameContacts::default());
    }

    /// Advances one source frame using collision results from the exported clip hitTests.
    /// Masks in `contacts` are independent symbol hitTests; ground/water penetration is
    /// the number of one-pixel point-hit corrections that the source `while` loops perform.
    pub fn tick_with_contacts(&mut self, contacts: AmateurFrameContacts) {
        if self.finished() {
            return;
        }
        if !self.go {
            if self.countdown_frame < AMATEUR_GO_FRAME {
                self.countdown_frame += 1;
                if self.countdown_frame == AMATEUR_GO_FRAME {
                    self.go = true;
                }
            }
            return;
        }
        let spec = self.event.spec();
        if !spec.camera_updates_after_racers {
            self.camera
                .tick(self.racers[AmateurRacerId::Player.index()].world_x);
        }
        for (index, racer) in self.racers.iter_mut().enumerate() {
            racer.tick_active(spec);
            racer.apply_contacts(contacts.racers[index], spec);
        }
        if spec.camera_updates_after_racers {
            self.camera
                .tick(self.racers[AmateurRacerId::Player.index()].world_x);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmateurPrize {
    Colour { number: u8, name: &'static str },
    Hat { number: u8, name: &'static str },
}

impl AmateurEvent {
    pub const fn prize(self) -> AmateurPrize {
        match self {
            Self::BanisterClimb => AmateurPrize::Colour {
                number: 5,
                name: "Boring Grey",
            },
            Self::LeapOfFaith => AmateurPrize::Colour {
                number: 6,
                name: "Midnight Black",
            },
            Self::SwimmingPool => AmateurPrize::Colour {
                number: 7,
                name: "Pretty Pink",
            },
            Self::RooftopJumping => AmateurPrize::Hat {
                number: 3,
                name: "propeller hat",
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmateurResult {
    pub event: AmateurEvent,
    pub result_frame: u8,
    pub menu_target_frame: u8,
    pub place: u8,
    pub position: &'static str,
    pub details: String,
    pub prize: AmateurPrize,
    pub unlock_id: u8,
    pub unlock_key: Option<&'static str>,
    pub reward_coins: u32,
    pub reward_awarded: bool,
    pub flush_unlock_immediately: bool,
}

/// Applies the source result-frame text, 100-coin first-place reward, and one-time unlock.
/// The original immediately flushes the unlock key, but writes the new wallet total only
/// through its later autosave; `saved` therefore receives only the unlock field here.
pub fn settle_amateur_result(
    event: AmateurEvent,
    place: u8,
    runtime: &mut RuntimeData,
    saved: &mut SavedData,
) -> Option<AmateurResult> {
    let (position, details, reward_coins, reward_awarded) = match place {
        1 => {
            let prize = event.prize();
            let (already_won, reward_text) = match prize {
                AmateurPrize::Colour { number, name } => {
                    let index = usize::from(number - 2);
                    let key = match number {
                        5 => "colour5",
                        6 => "colour6",
                        7 => "colour7",
                        _ => unreachable!("Amateur source prizes are colours 5–7"),
                    };
                    let already = runtime.colour_unlocks[index] == 1.0;
                    if !already {
                        runtime.colour_unlocks[index] = 1.0;
                        runtime.money += 100.0;
                        saved.set(key, 1.0);
                    }
                    (
                        already,
                        format!(
                            "You win 100 coins and have unlocked the colour \"{name}\" (you can purchase this in the shop for 50 coins)"
                        ),
                    )
                }
                AmateurPrize::Hat { number, name } => {
                    let index = usize::from(number - 2);
                    let key = match number {
                        3 => "hat3",
                        _ => unreachable!("Amateur source prize is hat 3"),
                    };
                    let already = runtime.hat_unlocks[index] == 1.0;
                    if !already {
                        runtime.hat_unlocks[index] = 1.0;
                        runtime.money += 100.0;
                        saved.set(key, 1.0);
                    }
                    (
                        already,
                        format!(
                            "You win 100 coins and have unlocked the {name} (you can purchase this in the shop for 100 coins)"
                        ),
                    )
                }
            };
            if already_won {
                (
                    "You came first!",
                    "You have already won the prizes for this race".to_owned(),
                    0,
                    false,
                )
            } else {
                ("You came first!", reward_text, 100, true)
            }
        }
        2 => (
            "You came second!",
            "So close yet so far. Train up your duck then come back and try again".to_owned(),
            0,
            false,
        ),
        3 => (
            "You came third",
            "At least you wern't last. Train up your duck then come back and try again".to_owned(),
            0,
            false,
        ),
        4 => (
            "You came last",
            "Oh no! Train up your duck then come back and try again".to_owned(),
            0,
            false,
        ),
        _ => return None,
    };
    let prize = event.prize();
    let (unlock_id, unlock_key) = match prize {
        AmateurPrize::Colour { number, .. } => (
            number,
            Some(match number {
                5 => "colour5",
                6 => "colour6",
                7 => "colour7",
                _ => unreachable!(),
            }),
        ),
        AmateurPrize::Hat { number, .. } => (
            number,
            Some(match number {
                3 => "hat3",
                _ => unreachable!(),
            }),
        ),
    };
    Some(AmateurResult {
        event,
        result_frame: event.result_frame(),
        menu_target_frame: AMATEUR_GATE_MENU_TARGET_FRAME,
        place,
        position,
        details,
        prize,
        unlock_id,
        unlock_key,
        reward_coins,
        reward_awarded,
        flush_unlock_immediately: reward_awarded,
    })
}
