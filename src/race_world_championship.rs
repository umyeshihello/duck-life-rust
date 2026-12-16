//! Source-derived World Championship flow and race model.
//!
//! Evidence is in `reverse-engineering/export/scripts`: gate button 572 checks
//! colour2..colour10 and hat2..hat4 before root frame 49; button 758 routes
//! frame 49 to race frame 52. Frame 52 initializes `enelvl = 1490`, and
//! `DefineSprite_632/frame_150` sets `_root.go = 1`. The finish / stamina
//! handlers are under `frame_52/`; result and endgame handlers are root frames
//! 53--56. Frame-52 object construction order in `swf-dump.txt` is finish
//! 628, water 626, rival chick2 622, player chick 622, countdown 632, jump
//! sensor 602, ramp 634, marker 766, terrain 768, water 770, energy 639, then
//! camera 604 (root tags 2909--2926). A Ruffle 0.8.0 forced-frame one-sweep
//! trace observed callbacks: cam604@102 -> water770@91 -> terrain768@89 ->
//! ramp634@85 -> jump602@83 -> player622@73 -> rival622@66 -> water626@64 ->
//! finish628@61. The probe bypasses normal frame49 history. The native model
//! now preserves the measured ramp634 -> sensor602 -> player622 suborder for
//! simultaneous contacts (regression-tested); other contact phases and normal
//! entry history are not yet proven to match.
//! Collision booleans are supplied by the renderer's source-shape /
//! alpha-mask hit testing so this module does not invent map transforms.

pub const RACE_GO_FRAME: u16 = 150;
pub const RESULTS_AUTO_ADVANCE_FRAME: u16 = 388;
pub const WORLD_CHAMPIONSHIP_GATE_FRAME: u8 = 49;
pub const WORLD_CHAMPIONSHIP_RACE_FRAME: u8 = 52;
pub const WORLD_CHAMPIONSHIP_RESULTS_FRAME: u8 = 53;
pub const GAME_FINISHED_FRAME: u8 = 54;
pub const CROWN_UNLOCKED_FRAME: u8 = 55;
pub const RACE_OVER_FRAME: u8 = 56;
pub const FARM_HUB_FRAME: u8 = 9;
pub const RACE_CENTRAL_FRAME: u8 = 21;
pub const WORLD_CHAMPIONSHIP_PLAYER_START: (f64, f64) = (-2804.0, 413.9);
pub const WORLD_CHAMPIONSHIP_RIVAL_START: (f64, f64) = (-2804.0, 351.25);
pub const WORLD_CHAMPIONSHIP_FINISH_X: f64 = 5122.0;
/// PlaceObject transforms for frame-52 terrain/ramp/water instances.
pub const WORLD_CHAMPIONSHIP_TERRAIN_INSTANCE_ORIGIN: (f64, f64) = (326.75, 284.1);
pub const WORLD_CHAMPIONSHIP_RAMP_INSTANCE_ORIGIN: (f64, f64) = (-175.0, 214.0);
pub const WORLD_CHAMPIONSHIP_WATER_INSTANCE_ORIGIN: (f64, f64) = (-309.75, -163.95);
pub const WORLD_CHAMPIONSHIP_SECOND_WATER_INSTANCE_ORIGIN: (f64, f64) = (4859.0, 245.0);
/// Alpha-mask raster origins are the instance transforms plus local SVG bounds minima.
pub const WORLD_CHAMPIONSHIP_TERRAIN_RASTER_ORIGIN: (f64, f64) = (-2848.5, 88.2);
pub const WORLD_CHAMPIONSHIP_RAMP_RASTER_ORIGIN: (f64, f64) = (-195.0, 9.0);
pub const WORLD_CHAMPIONSHIP_WATER_RASTER_ORIGIN: (f64, f64) = (-794.35, -198.95);
pub const WORLD_CHAMPIONSHIP_SECOND_WATER_RASTER_ORIGIN: (f64, f64) = (4388.25, 225.0);
/// Frame-52 Sprite 602 hitbox transform and local Shape601 bounds.
pub const WORLD_CHAMPIONSHIP_JUMP_SENSOR_INSTANCE_ORIGIN: (f64, f64) = (-224.0, 64.0);
pub const WORLD_CHAMPIONSHIP_JUMP_SENSOR_SCALE_X: f64 = 1.2295379638671875;
pub const WORLD_CHAMPIONSHIP_JUMP_SENSOR_LOCAL_BOUNDS: (f64, f64, f64, f64) =
    (-21.95, -22.65, 24.4, 22.65);
pub const WORLD_CHAMPIONSHIP_CAMERA_START_X: f64 = -2478.5;
pub const WORLD_CHAMPIONSHIP_CAMERA_MIN_X: f64 = -2530.0;
pub const WORLD_CHAMPIONSHIP_CAMERA_MAX_X: f64 = 4859.0;
/// Frame-52 root PlaceObject tag order from `swf-dump.txt` (tag IDs 2909–2926).
pub const WORLD_CHAMPIONSHIP_ROOT_OBJECT_CREATION_ORDER: [u16; 12] =
    [628, 626, 622, 622, 632, 602, 634, 766, 768, 770, 639, 604];
pub const CHAMPIONSHIP_RIVAL_LEVEL: f64 = 1490.0;
pub const CHAMPIONSHIP_COIN_PRIZE: u32 = 200_000;
pub const GAME_FINISHED_TITLE: &str = "GAME FINISHED";
pub const GAME_FINISHED_COPY: &str = "Yes, thats it. No more duck races for you, but you can still play the training games if you want. Or, you can start again with a new duck by pressing Clear on the settings menu. Game by Simon. Check out incision.org.uk!";
pub const CROWN_UNLOCKED_TITLE: &str = "Crown Unlocked!";
pub const CROWN_UNLOCKED_COPY: &str = "For the king of ducks";
pub const RACE_OVER_TITLE: &str = "Race Over";
pub const RACE_OVER_COPY: &str = "You ran out of energy!";

const COUNTDOWN_INITIAL_FRAME: u16 = 1;
const ENERGY_DRAIN_PER_TICK: f64 = 0.01;
const RACER_RUN_FIRST_FRAME: u8 = 2;
const RACER_RUN_LAST_FRAME: u8 = 12;
const RACER_JUMP_FIRST_FRAME: u8 = 13;
const RACER_JUMP_LAST_FRAME: u8 = 23;
const RACER_LAND_LAST_FRAME: u8 = 30;
const RACER_SWIM_FRAME: u8 = 31;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChampionshipScreen {
    RaceCentral,
    Gate,
    Race,
    Results,
    GameFinished,
    CrownUnlocked,
    RaceOver,
    FarmHub,
}

impl ChampionshipScreen {
    pub const fn timeline_frame(self) -> u8 {
        match self {
            Self::RaceCentral => RACE_CENTRAL_FRAME,
            Self::Gate => WORLD_CHAMPIONSHIP_GATE_FRAME,
            Self::Race => WORLD_CHAMPIONSHIP_RACE_FRAME,
            Self::Results => WORLD_CHAMPIONSHIP_RESULTS_FRAME,
            Self::GameFinished => GAME_FINISHED_FRAME,
            Self::CrownUnlocked => CROWN_UNLOCKED_FRAME,
            Self::RaceOver => RACE_OVER_FRAME,
            Self::FarmHub => FARM_HUB_FRAME,
        }
    }
}

/// The source's frame-21 button 572 requires exact numeric 1 flags for
/// `colour2..colour10` and `hat2..hat4`; `hat5` is not part of the gate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChampionshipUnlocks {
    pub colour_unlocks: [f64; 9],
    /// Entries correspond to hat2, hat3, hat4, hat5.
    pub hat_unlocks: [f64; 4],
}

impl ChampionshipUnlocks {
    pub fn world_championship_unlocked(&self) -> bool {
        self.colour_unlocks.iter().all(|&value| value == 1.0)
            && self.hat_unlocks[..3].iter().all(|&value| value == 1.0)
    }
}

impl Default for ChampionshipUnlocks {
    fn default() -> Self {
        Self {
            colour_unlocks: [0.0; 9],
            hat_unlocks: [0.0; 4],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldChampionshipSave {
    pub money: f64,
    pub hat5_unlock: f64,
    pub equipped_hat: f64,
}

impl Default for WorldChampionshipSave {
    fn default() -> Self {
        Self {
            money: 0.0,
            hat5_unlock: 0.0,
            equipped_hat: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChampionshipEntrant {
    Player,
    Rival,
}

impl ChampionshipEntrant {
    const fn index(self) -> usize {
        match self {
            Self::Player => 0,
            Self::Rival => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChampionshipMode {
    Running,
    Jumping,
    Flying,
    Landing,
    Swimming,
}

/// A caller supplies contacts measured against the event's source hit-test
/// shapes. `ground_correction_pixels` is the number of `while(hitTest)`
/// iterations found at the current point; zero with `ground_hit=true` means one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RaceContacts {
    pub jump_sensor: bool,
    pub jump_ramp: bool,
    pub water_hit: bool,
    pub ground_hit: bool,
    pub ground_correction_pixels: u16,
    pub finish_line: bool,
}

impl RaceContacts {
    pub const fn both_clear() -> [Self; 2] {
        [Self {
            jump_sensor: false,
            jump_ramp: false,
            water_hit: false,
            ground_hit: false,
            ground_correction_pixels: 0,
            finish_line: false,
        }; 2]
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChampionshipRacer {
    entrant: ChampionshipEntrant,
    run_level: f64,
    fly_level: f64,
    swim_level: f64,
    initial_delay: f64,
    delay: f64,
    distance: f64,
    vertical_offset: f64,
    yspeed: f64,
    mode: ChampionshipMode,
    animation_frame: u8,
    jump_sensor_used: bool,
    jump_animation_active: bool,
}

impl ChampionshipRacer {
    fn new(entrant: ChampionshipEntrant, skills: [f64; 3]) -> Self {
        let run_level = skills[0];
        let initial_delay = (1750.0 - run_level) / 50.0;
        Self {
            entrant,
            run_level,
            fly_level: skills[1],
            swim_level: skills[2],
            initial_delay,
            delay: initial_delay,
            distance: 0.0,
            vertical_offset: 0.0,
            yspeed: 0.0,
            mode: ChampionshipMode::Running,
            animation_frame: 1,
            jump_sensor_used: false,
            jump_animation_active: false,
        }
    }

    pub const fn entrant(&self) -> ChampionshipEntrant {
        self.entrant
    }

    pub const fn run_level(&self) -> f64 {
        self.run_level
    }

    pub const fn fly_level(&self) -> f64 {
        self.fly_level
    }

    pub const fn swim_level(&self) -> f64 {
        self.swim_level
    }

    pub const fn initial_delay(&self) -> f64 {
        self.initial_delay
    }

    pub const fn delay(&self) -> f64 {
        self.delay
    }

    /// Relative horizontal movement from the renderer-provided start transform.
    pub const fn distance(&self) -> f64 {
        self.distance
    }

    /// Relative vertical movement from the renderer-provided start transform.
    pub const fn vertical_offset(&self) -> f64 {
        self.vertical_offset
    }

    /// Current source-space transform. Root frame 52 places the player at
    /// (-2804, 413.9) and chick2 at (-2804, 351.25).
    pub fn world_position(&self) -> (f64, f64) {
        let (start_x, start_y) = match self.entrant {
            ChampionshipEntrant::Player => WORLD_CHAMPIONSHIP_PLAYER_START,
            ChampionshipEntrant::Rival => WORLD_CHAMPIONSHIP_RIVAL_START,
        };
        (start_x + self.distance, start_y + self.vertical_offset)
    }

    pub const fn yspeed(&self) -> f64 {
        self.yspeed
    }

    pub const fn mode(&self) -> ChampionshipMode {
        self.mode
    }

    pub const fn animation_frame(&self) -> u8 {
        self.animation_frame
    }

    pub const fn jump_sensor_used(&self) -> bool {
        self.jump_sensor_used
    }

    fn tick_active(&mut self) {
        match self.mode {
            ChampionshipMode::Running => {
                self.vertical_offset += self.yspeed;
                self.yspeed += 1.0;
                if self.animation_frame > RACER_RUN_LAST_FRAME {
                    self.animation_frame = 1;
                }
                if self.animation_frame == 1 {
                    self.delay -= 1.0;
                    if self.delay <= 0.0 {
                        // Frame 52's initial load uses /50; subsequent cycles use /100.
                        self.delay = (1750.0 - self.run_level) / 100.0;
                        self.animation_frame = RACER_RUN_FIRST_FRAME;
                    }
                } else {
                    self.distance += self.run_level / 100.0;
                    if self.animation_frame < RACER_RUN_LAST_FRAME {
                        // DefineSprite_622 frames 2..11 subtract level / 150.
                        self.distance -= self.run_level / 150.0;
                        self.animation_frame += 1;
                    } else {
                        // Frame 12 adds 50 and returns to frame 1.
                        self.distance += 50.0;
                        self.animation_frame = 1;
                    }
                }
            }
            ChampionshipMode::Jumping => {
                if self.animation_frame < RACER_JUMP_LAST_FRAME {
                    self.animation_frame += 1;
                }
                if self.animation_frame == RACER_JUMP_LAST_FRAME {
                    // DefineSprite_622 frame 23 applies this displacement once.
                    self.distance += 70.0;
                    self.mode = ChampionshipMode::Flying;
                }
            }
            ChampionshipMode::Landing => {
                if self.animation_frame < RACER_LAND_LAST_FRAME {
                    self.animation_frame += 1;
                }
                if self.animation_frame == RACER_LAND_LAST_FRAME {
                    // Source frame 30 changes mode to running.
                    self.mode = ChampionshipMode::Running;
                }
            }
            ChampionshipMode::Flying => {
                self.vertical_offset += 1.0;
                self.distance += (20.0 + self.fly_level) / 200.0;
                if self.jump_animation_active {
                    if self.animation_frame < RACER_JUMP_LAST_FRAME {
                        self.animation_frame += 1;
                    }
                    if self.animation_frame == RACER_JUMP_LAST_FRAME {
                        // Ramp contact sets mode=2 before playing frame 13;
                        // frame 23 contributes its one-time +70 displacement.
                        self.distance += 70.0;
                        self.jump_animation_active = false;
                    }
                }
            }
            ChampionshipMode::Swimming => {
                self.animation_frame = RACER_SWIM_FRAME;
                // Frame 52 uses 1 + swilvl / 200 (not /100).
                self.distance += 1.0 + self.swim_level / 200.0;
            }
        }
    }

    fn start_jump(&mut self, raise_two_pixels: bool) {
        if raise_two_pixels {
            self.vertical_offset -= 2.0;
        }
        self.animation_frame = RACER_JUMP_FIRST_FRAME;
        self.mode = ChampionshipMode::Jumping;
        self.jump_animation_active = false;
    }

    fn start_ramp_takeoff(&mut self) {
        self.animation_frame = RACER_JUMP_FIRST_FRAME;
        // Frame 634 sets mode=2 immediately, unlike sensor 602's mode=0 path.
        self.mode = ChampionshipMode::Flying;
        self.jump_animation_active = true;
    }

    fn resolve_contacts(&mut self, contacts: RaceContacts) {
        if contacts.water_hit {
            self.mode = ChampionshipMode::Swimming;
        }

        if !contacts.ground_hit {
            return;
        }
        let correction = if contacts.ground_correction_pixels == 0 {
            1.0
        } else {
            f64::from(contacts.ground_correction_pixels)
        };
        match self.mode {
            ChampionshipMode::Running => {
                self.vertical_offset -= correction;
                self.yspeed = 0.0;
            }
            ChampionshipMode::Flying => {
                self.yspeed = 0.0;
                self.mode = ChampionshipMode::Landing;
            }
            ChampionshipMode::Swimming => {
                self.vertical_offset -= correction;
                self.yspeed = 0.0;
                self.mode = ChampionshipMode::Running;
                self.animation_frame = 1;
            }
            ChampionshipMode::Jumping | ChampionshipMode::Landing => {}
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChampionshipFinishOrder {
    first: Option<ChampionshipEntrant>,
    second: Option<ChampionshipEntrant>,
    entered: [bool; 2],
}

impl ChampionshipFinishOrder {
    pub const fn new() -> Self {
        Self {
            first: None,
            second: None,
            entered: [false; 2],
        }
    }

    pub const fn first(&self) -> Option<ChampionshipEntrant> {
        self.first
    }

    pub const fn second(&self) -> Option<ChampionshipEntrant> {
        self.second
    }

    pub const fn complete(&self) -> bool {
        self.first.is_some() && self.second.is_some()
    }

    pub fn player_place(&self) -> Option<u8> {
        if self.first == Some(ChampionshipEntrant::Player) {
            Some(1)
        } else if self.second == Some(ChampionshipEntrant::Player) {
            Some(2)
        } else {
            None
        }
    }

    pub fn player_has_finished(&self) -> bool {
        self.player_place().is_some()
    }

    fn observe(&mut self, entrant: ChampionshipEntrant, overlaps: bool) -> ChampionshipFinishEvent {
        if !overlaps {
            return ChampionshipFinishEvent::NoCrossing;
        }
        let index = entrant.index();
        if self.entered[index] {
            return ChampionshipFinishEvent::Duplicate;
        }
        self.entered[index] = true;
        if self.first.is_none() {
            self.first = Some(entrant);
            return ChampionshipFinishEvent::First(entrant);
        }
        self.second = Some(entrant);
        // Frame 52's handler calls _root.nextFrame() only in chick2's
        // second-place branch. Preserve that ordering quirk rather than
        // inventing a symmetric transition for chick/player.
        if entrant == ChampionshipEntrant::Rival {
            ChampionshipFinishEvent::ResultsReady
        } else {
            ChampionshipFinishEvent::SecondWithoutTransition(entrant)
        }
    }
}

impl Default for ChampionshipFinishOrder {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChampionshipFinishEvent {
    NoCrossing,
    Duplicate,
    First(ChampionshipEntrant),
    SecondWithoutTransition(ChampionshipEntrant),
    ResultsReady,
}

impl ChampionshipFinishEvent {
    pub const fn results_ready(self) -> bool {
        matches!(self, Self::ResultsReady)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaceTickEvent {
    Countdown,
    Go,
    Racing,
    ResultsReady,
    RaceOver,
    Stopped,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorldChampionshipRace {
    racers: [ChampionshipRacer; 2],
    countdown_frame: u16,
    go: bool,
    stamina_level: f64,
    energy_remaining: f64,
    finish_order: ChampionshipFinishOrder,
    result_animation_frame: Option<u16>,
    results_ready: bool,
    race_over: bool,
}

impl WorldChampionshipRace {
    /// Creates source frame 52's two-entrant field. Rival skills use `enelvl`
    /// 1490; the player's run/fly/swim skills are supplied from root save data.
    pub fn new(player_skills: [f64; 3], stamina_level: f64) -> Self {
        let energy_remaining = 1.0 + stamina_level;
        Self {
            racers: [
                ChampionshipRacer::new(ChampionshipEntrant::Player, player_skills),
                ChampionshipRacer::new(ChampionshipEntrant::Rival, [CHAMPIONSHIP_RIVAL_LEVEL; 3]),
            ],
            countdown_frame: COUNTDOWN_INITIAL_FRAME,
            go: false,
            stamina_level,
            energy_remaining,
            finish_order: ChampionshipFinishOrder::new(),
            result_animation_frame: None,
            results_ready: false,
            race_over: false,
        }
    }

    pub const fn entrants(&self) -> [ChampionshipEntrant; 2] {
        [ChampionshipEntrant::Player, ChampionshipEntrant::Rival]
    }

    pub fn racers(&self) -> &[ChampionshipRacer; 2] {
        &self.racers
    }

    pub fn racer(&self, entrant: ChampionshipEntrant) -> Option<&ChampionshipRacer> {
        self.racers.get(entrant.index())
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

    pub const fn energy_remaining(&self) -> f64 {
        self.energy_remaining
    }

    pub const fn stamina_level(&self) -> f64 {
        self.stamina_level
    }

    pub const fn results_ready(&self) -> bool {
        self.results_ready
    }

    pub const fn race_over(&self) -> bool {
        self.race_over
    }

    pub const fn finish_order(&self) -> &ChampionshipFinishOrder {
        &self.finish_order
    }

    pub const fn result_animation_frame(&self) -> Option<u16> {
        self.result_animation_frame
    }

    pub fn tick(&mut self) -> RaceTickEvent {
        self.tick_with_contacts(RaceContacts::both_clear())
    }

    /// Advances the frame-52 race. Contacts are indexed `[player, rival]` and
    /// correspond to the frame-52 `hitTest` callbacks. The original countdown
    /// sets `_root.go` on frame 150 and movement starts on the following tick.
    pub fn tick_with_contacts(&mut self, contacts: [RaceContacts; 2]) -> RaceTickEvent {
        if self.results_ready || self.race_over {
            return RaceTickEvent::Stopped;
        }
        if !self.go {
            if self.countdown_frame < RACE_GO_FRAME {
                self.countdown_frame += 1;
                if self.countdown_frame == RACE_GO_FRAME {
                    self.go = true;
                    return RaceTickEvent::Go;
                }
            }
            return RaceTickEvent::Countdown;
        }

        // DefineSprite_638 is stopped on frame 1 until a racer sets `first`.
        // Its frame-388 action advances the root to results frame 53.
        if let Some(frame) = &mut self.result_animation_frame {
            if *frame < RESULTS_AUTO_ADVANCE_FRAME {
                *frame += 1;
            }
            if *frame == RESULTS_AUTO_ADVANCE_FRAME {
                self.results_ready = true;
                return RaceTickEvent::ResultsReady;
            }
        }

        let mut skip_racer_tick = [false; 2];
        for (index, racer) in self.racers.iter_mut().enumerate() {
            let contact = contacts[index];
            // Ruffle's measured frame-52 sweep runs ramp 634 before jump sensor
            // 602; ramp's gotoAndPlay(13) makes the sensor's frame<5 guard false.
            if contact.jump_ramp
                && racer.mode != ChampionshipMode::Flying
                && racer.animation_frame < RACER_JUMP_FIRST_FRAME
            {
                racer.start_ramp_takeoff();
            }
            if !racer.jump_sensor_used
                && (2..5).contains(&racer.animation_frame)
                && contact.jump_sensor
            {
                racer.start_jump(true);
                racer.jump_sensor_used = true;
                // Sensor 602 leaves source mode=0, so chick's later enterFrame
                // handler does not run/fly this tick. A ramp launch is mode=2,
                // and the chick handler does move in this same frame.
                skip_racer_tick[index] = true;
            }
        }

        for (index, racer) in self.racers.iter_mut().enumerate() {
            if !skip_racer_tick[index] {
                racer.tick_active();
            }
            racer.resolve_contacts(contacts[index]);
        }

        // The source finish clip checks `chick` before `chick2` every frame.
        for entrant in [ChampionshipEntrant::Player, ChampionshipEntrant::Rival] {
            let event = self
                .finish_order
                .observe(entrant, contacts[entrant.index()].finish_line);
            match event {
                ChampionshipFinishEvent::First(_) => {
                    self.result_animation_frame = Some(1);
                }
                ChampionshipFinishEvent::ResultsReady => {
                    self.results_ready = true;
                    return RaceTickEvent::ResultsReady;
                }
                ChampionshipFinishEvent::NoCrossing
                | ChampionshipFinishEvent::Duplicate
                | ChampionshipFinishEvent::SecondWithoutTransition(_) => {}
            }
        }

        // Sprite 639 drains energy only while neither `first` nor `second` is
        // the player. A first-place player freezes the meter while awaiting the
        // rival; a player recorded second also freezes it, matching the source.
        if !self.finish_order.player_has_finished() {
            self.energy_remaining -= ENERGY_DRAIN_PER_TICK;
            if self.energy_remaining <= 0.0 {
                self.race_over = true;
                return RaceTickEvent::RaceOver;
            }
        }
        RaceTickEvent::Racing
    }

    pub fn observe_finish(
        &mut self,
        entrant: ChampionshipEntrant,
        overlaps_finish: bool,
    ) -> ChampionshipFinishEvent {
        if !self.go || self.results_ready || self.race_over {
            return ChampionshipFinishEvent::NoCrossing;
        }
        let event = self.finish_order.observe(entrant, overlaps_finish);
        match event {
            ChampionshipFinishEvent::First(_) => self.result_animation_frame = Some(1),
            ChampionshipFinishEvent::ResultsReady => self.results_ready = true,
            ChampionshipFinishEvent::NoCrossing
            | ChampionshipFinishEvent::Duplicate
            | ChampionshipFinishEvent::SecondWithoutTransition(_) => {}
        }
        event
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldChampionshipResult {
    champion: bool,
}

impl WorldChampionshipResult {
    pub const fn champion() -> Self {
        Self { champion: true }
    }

    pub const fn lost() -> Self {
        Self { champion: false }
    }

    pub const fn is_champion(self) -> bool {
        self.champion
    }

    pub const fn position(self) -> &'static str {
        if self.champion {
            "You came first!"
        } else {
            "You came last!"
        }
    }

    pub const fn details(self) -> &'static str {
        if self.champion {
            "You win 200,000 coins and have saved the farm! You are now champion of the world of racing ducks!"
        } else {
            "So close yet so far. Train up your duck then come back and try again"
        }
    }

    /// Amount promised by frame 53's result text. The exported result action
    /// has no money assignment; frame 55 only persists `hat5`, so the actual
    /// source money delta is zero.
    pub const fn displayed_coins(self) -> u32 {
        if self.champion {
            CHAMPIONSHIP_COIN_PRIZE
        } else {
            0
        }
    }

    pub const fn credited_coins(self) -> u32 {
        0
    }
}

/// Reproduces the result-frame 53 branches (`first == 1` / `second == 1`).
pub const fn result_from_finish(
    first: Option<ChampionshipEntrant>,
    second: Option<ChampionshipEntrant>,
) -> Option<WorldChampionshipResult> {
    if matches!(first, Some(ChampionshipEntrant::Player)) {
        Some(WorldChampionshipResult::champion())
    } else if matches!(second, Some(ChampionshipEntrant::Player)) {
        Some(WorldChampionshipResult::lost())
    } else {
        None
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorldChampionshipFlow {
    screen: ChampionshipScreen,
    race: Option<WorldChampionshipRace>,
    result: Option<WorldChampionshipResult>,
    save: WorldChampionshipSave,
    runtime_hat5: f64,
}

impl WorldChampionshipFlow {
    /// `runtime_hat5` is the root variable checked by frame 54; it is kept
    /// separate from the SharedObject flag written when frame 55 is entered.
    pub fn new(save: WorldChampionshipSave, runtime_hat5: f64) -> Self {
        Self {
            screen: ChampionshipScreen::RaceCentral,
            race: None,
            result: None,
            save,
            runtime_hat5,
        }
    }

    pub const fn screen(&self) -> ChampionshipScreen {
        self.screen
    }

    pub const fn save(&self) -> &WorldChampionshipSave {
        &self.save
    }

    pub const fn result(&self) -> Option<WorldChampionshipResult> {
        self.result
    }

    pub const fn race(&self) -> Option<&WorldChampionshipRace> {
        self.race.as_ref()
    }

    /// Models the source World Championship button on root frame 21.
    pub fn select_world_championship_gate(&mut self, unlocks: &ChampionshipUnlocks) -> bool {
        if self.screen != ChampionshipScreen::RaceCentral || !unlocks.world_championship_unlocked()
        {
            return false;
        }
        self.screen = ChampionshipScreen::Gate;
        true
    }

    /// Models button 758 on root frame 49 (`gotoAndStop(52)`).
    pub fn enter_championship(&mut self) -> bool {
        self.enter_championship_with_skills([0.0; 3], 0.0)
    }

    pub fn enter_championship_with_skills(
        &mut self,
        player_skills: [f64; 3],
        stamina_level: f64,
    ) -> bool {
        if self.screen != ChampionshipScreen::Gate {
            return false;
        }
        self.race = Some(WorldChampionshipRace::new(player_skills, stamina_level));
        self.result = None;
        self.screen = ChampionshipScreen::Race;
        true
    }

    pub fn tick_race(&mut self, contacts: [RaceContacts; 2]) -> RaceTickEvent {
        if self.screen != ChampionshipScreen::Race {
            return RaceTickEvent::Stopped;
        }
        let event = self.race.as_mut().map_or(RaceTickEvent::Stopped, |race| {
            race.tick_with_contacts(contacts)
        });
        match event {
            RaceTickEvent::ResultsReady => {
                if let Some(race) = &self.race {
                    self.result = result_from_finish(
                        race.finish_order().first(),
                        race.finish_order().second(),
                    );
                }
                self.screen = ChampionshipScreen::Results;
            }
            RaceTickEvent::RaceOver => self.screen = ChampionshipScreen::RaceOver,
            RaceTickEvent::Countdown
            | RaceTickEvent::Go
            | RaceTickEvent::Racing
            | RaceTickEvent::Stopped => {}
        }
        event
    }

    pub fn observe_finish(
        &mut self,
        entrant: ChampionshipEntrant,
        overlaps_finish: bool,
    ) -> ChampionshipFinishEvent {
        if self.screen != ChampionshipScreen::Race {
            return ChampionshipFinishEvent::NoCrossing;
        }
        let event = self
            .race
            .as_mut()
            .map_or(ChampionshipFinishEvent::NoCrossing, |race| {
                race.observe_finish(entrant, overlaps_finish)
            });
        if event.results_ready() {
            if let Some(race) = &self.race {
                self.result =
                    result_from_finish(race.finish_order().first(), race.finish_order().second());
            }
            self.screen = ChampionshipScreen::Results;
        }
        event
    }

    /// Frame 53's result button sends a winner to frame 54 (unless crown5 was
    /// already loaded), and sends the losing branch directly to the hub frame 9.
    pub fn press_result_button(&mut self) -> bool {
        if self.screen != ChampionshipScreen::Results {
            return false;
        }
        match self.result {
            Some(result) if result.is_champion() && self.runtime_hat5 != 1.0 => {
                self.screen = ChampionshipScreen::GameFinished;
            }
            Some(_) => self.screen = ChampionshipScreen::FarmHub,
            None => return false,
        }
        true
    }

    /// Advances from frame 54 to frame 55; entering frame 55 flushes `hat5=1`.
    pub fn advance_game_finished(&mut self) -> bool {
        if self.screen != ChampionshipScreen::GameFinished {
            return false;
        }
        self.save.hat5_unlock = 1.0;
        self.screen = ChampionshipScreen::CrownUnlocked;
        true
    }

    /// Both buttons on frame 55 return to the hub. The source button 788 also
    /// sets live `hat = 5`, so `equip_crown=true` models that path.
    pub fn leave_crown_unlocked(&mut self, equip_crown: bool) -> bool {
        if self.screen != ChampionshipScreen::CrownUnlocked {
            return false;
        }
        if equip_crown {
            self.save.equipped_hat = 5.0;
        }
        self.screen = ChampionshipScreen::FarmHub;
        true
    }

    /// Sprite 639's Menu handler sends an active race or frame-56 timeout home.
    pub fn exit_to_farm_hub(&mut self) -> bool {
        if !matches!(
            self.screen,
            ChampionshipScreen::Gate | ChampionshipScreen::Race | ChampionshipScreen::RaceOver
        ) {
            return false;
        }
        self.screen = ChampionshipScreen::FarmHub;
        true
    }
}
