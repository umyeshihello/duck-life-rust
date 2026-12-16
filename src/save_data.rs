use std::{collections::BTreeMap, fs, io, path::Path};

/// Root-frame HUD labels use `Math.floor(skill_points / 10)` for all four skills.
pub fn displayed_skill_level(skill_points: f64) -> u32 {
    (skill_points / 10.0).floor().max(0.0) as u32
}

/// Numeric values stored in the Flash SharedObject `mydata`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SavedData {
    fields: BTreeMap<String, f64>,
}

/// Game values loaded into the root timeline. `levels` order is stamina, run,
/// flight, swim; unlock arrays cover hat2..hat5 and colour2..colour10.
#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeData {
    pub levels: [f64; 4],
    pub money: f64,
    pub colour: f64,
    pub hat: f64,
    pub skill: f64,
    pub seed: f64,
    pub hat_unlocks: [f64; 4],
    pub colour_unlocks: [f64; 9],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopItem {
    Seed,
    SkillSeed,
    Paint(u8),
    Hat(u8),
    ResetHat,
    ResetColour,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopOutcome {
    Purchased,
    SelectedFree,
    Locked,
    InsufficientFunds,
}

impl Default for RuntimeData {
    fn default() -> Self {
        Self {
            levels: [0.0; 4],
            money: 0.0,
            colour: 0.0,
            hat: 0.0,
            skill: 0.0,
            seed: 5.0,
            hat_unlocks: [0.0; 4],
            colour_unlocks: [0.0; 9],
        }
    }
}

impl RuntimeData {
    /// Frame-9 save clip caps the live stamina and training skill fields each tick.
    pub fn clamp_hub_levels(&mut self) {
        self.levels[0] = self.levels[0].min(500.0);
        for level in &mut self.levels[1..] {
            *level = level.min(1500.0);
        }
    }

    /// Awards a first-place colour prize once, matching the source race result action.
    pub fn award_race_colour(&mut self, colour: u8) -> bool {
        let Some(unlocked) = colour
            .checked_sub(2)
            .and_then(|index| self.colour_unlocks.get_mut(index as usize))
        else {
            return false;
        };
        if *unlocked == 1.0 {
            return false;
        }
        *unlocked = 1.0;
        self.money += 50.0;
        true
    }

    /// Settles frame-14 flying results: flylvl += dist / 500 and collected coins
    /// are added to the existing wallet.
    pub fn settle_flying(&mut self, distance: f64, coins: u32) {
        self.levels[2] += distance / 500.0;
        self.money += f64::from(coins);
    }

    /// Settles frame-17 running results: runlvl += dist / 50 and adds coins.
    pub fn settle_running(&mut self, distance: f64, coins: u32) {
        self.levels[1] += distance / 50.0;
        self.money += f64::from(coins);
    }

    /// Settles frame-20 swimming results: swilvl += dist / 50 and adds coins.
    pub fn settle_swimming(&mut self, distance: f64, coins: u32) {
        self.levels[3] += distance / 50.0;
        self.money += f64::from(coins);
    }

    /// Reproduces the shop release handlers on root frame 10.
    pub fn shop_action(&mut self, item: ShopItem) -> ShopOutcome {
        match item {
            ShopItem::Seed => {
                if self.money > 0.0 {
                    self.seed += 1.0;
                    self.money -= 1.0;
                    ShopOutcome::Purchased
                } else {
                    ShopOutcome::InsufficientFunds
                }
            }
            ShopItem::SkillSeed => {
                if self.money > 9.0 {
                    self.skill += 1.0;
                    self.money -= 10.0;
                    ShopOutcome::Purchased
                } else {
                    ShopOutcome::InsufficientFunds
                }
            }
            ShopItem::Paint(0) | ShopItem::ResetColour => {
                self.colour = 0.0;
                ShopOutcome::SelectedFree
            }
            ShopItem::Paint(colour) if (1..=10).contains(&colour) => {
                if colour >= 2 && self.colour_unlocks[(colour - 2) as usize] != 1.0 {
                    return ShopOutcome::Locked;
                }
                if self.money < 50.0 {
                    return ShopOutcome::InsufficientFunds;
                }
                self.colour = f64::from(colour);
                self.money -= 50.0;
                ShopOutcome::Purchased
            }
            ShopItem::Paint(_) => ShopOutcome::Locked,
            ShopItem::Hat(0) | ShopItem::ResetHat => {
                self.hat = 0.0;
                ShopOutcome::SelectedFree
            }
            ShopItem::Hat(5) => {
                if self.hat_unlocks[3] != 1.0 {
                    return ShopOutcome::Locked;
                }
                self.hat = 5.0;
                ShopOutcome::SelectedFree
            }
            ShopItem::Hat(hat @ 1..=4) => {
                if hat >= 2 && self.hat_unlocks[(hat - 2) as usize] != 1.0 {
                    return ShopOutcome::Locked;
                }
                if self.money <= 99.0 {
                    return ShopOutcome::InsufficientFunds;
                }
                self.hat = f64::from(hat);
                self.money -= 100.0;
                ShopOutcome::Purchased
            }
            ShopItem::Hat(_) => ShopOutcome::Locked,
        }
    }
}

impl SavedData {
    pub fn set(&mut self, key: &str, value: f64) {
        self.fields.insert(key.to_owned(), value);
    }

    /// Flushes a first-place unlock flag immediately, as the result ActionScript does.
    pub fn award_race_colour(&mut self, data: &mut RuntimeData, colour: u8) -> bool {
        if !data.award_race_colour(colour) {
            return false;
        }
        self.set(&format!("colour{colour}"), 1.0);
        true
    }

    /// Frame 55 writes and flushes `hat5=1`; the claimed World Championship
    /// coin amount is not assigned to money by the source ActionScript.
    pub fn unlock_world_championship_crown(&mut self, data: &mut RuntimeData) -> bool {
        let changed = self.get("hat5") != Some(1.0) || data.hat_unlocks[3] != 1.0;
        data.hat_unlocks[3] = 1.0;
        self.set("hat5", 1.0);
        changed
    }

    pub fn get(&self, key: &str) -> Option<f64> {
        self.fields.get(key).copied()
    }

    pub fn field_count(&self) -> usize {
        self.fields.len()
    }

    /// Loads the native, line-oriented equivalent of the Flash SharedObject.
    /// A missing file is a new game; malformed numeric records are reported.
    pub fn load_file(path: &Path) -> io::Result<Self> {
        let contents = match fs::read_to_string(path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(error),
        };
        let mut saved = Self::default();
        for (line_number, raw_line) in contents.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line.split_once('=').ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid save record on line {}", line_number + 1),
                )
            })?;
            let value = value.trim().parse::<f64>().map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid number on save line {}: {error}", line_number + 1),
                )
            })?;
            saved.set(key.trim(), value);
        }
        Ok(saved)
    }

    /// Writes keys in stable sorted order so interrupted sessions are easy to diagnose.
    pub fn flush_to_file(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut contents = String::from("# duck-life-native-save-v1\n");
        for (key, value) in &self.fields {
            contents.push_str(key);
            contents.push('=');
            contents.push_str(&value.to_string());
            contents.push('\n');
        }
        fs::write(path, contents)
    }

    fn get_or(&self, key: &str, default: f64) -> f64 {
        self.get(key).unwrap_or(default)
    }

    /// Reproduces the startup loader in frame 1/frame 3, including its
    /// erroneous hat2..hat5 reads from `game.data.hat` when each unlock exists.
    pub fn load_preloader(&self) -> RuntimeData {
        let mut data = self.load_core();
        let saved_hat = self.get_or("hat", 0.0);
        for (i, unlock_index) in (2..=5).enumerate() {
            let key = format!("hat{unlock_index}");
            data.hat_unlocks[i] = if self.fields.contains_key(&key) {
                saved_hat
            } else {
                0.0
            };
        }
        data
    }

    /// The farm hub reloads the numbered unlock flags from their correct keys.
    pub fn load_hub(&self) -> RuntimeData {
        let mut data = self.load_core();
        for (i, unlock_index) in (2..=5).enumerate() {
            data.hat_unlocks[i] = self.get_or(&format!("hat{unlock_index}"), 0.0);
        }
        for (i, unlock_index) in (2..=10).enumerate() {
            data.colour_unlocks[i] = self.get_or(&format!("colour{unlock_index}"), 0.0);
        }
        data
    }

    fn load_core(&self) -> RuntimeData {
        let mut data = RuntimeData {
            levels: [
                self.get_or("stalvl", 0.0),
                self.get_or("runlvl", 0.0),
                self.get_or("flylvl", 0.0),
                self.get_or("swilvl", 0.0),
            ],
            money: self.get_or("money", 0.0),
            colour: self.get_or("colour", 0.0),
            hat: self.get_or("hat", 0.0),
            skill: self.get_or("skill", 0.0),
            seed: self.get_or("seed", 5.0),
            ..RuntimeData::default()
        };
        for (i, unlock_index) in (2..=10).enumerate() {
            data.colour_unlocks[i] = self.get_or(&format!("colour{unlock_index}"), 0.0);
        }
        data
    }

    /// Mirrors the root reset button, which overwrites all 22 stored fields.
    pub fn reset(&mut self) {
        self.fields.clear();
        for key in [
            "stalvl", "runlvl", "flylvl", "swilvl", "money", "colour", "hat", "skill", "seed",
        ] {
            self.set(key, if key == "seed" { 5.0 } else { 0.0 });
        }
        for unlock_index in 2..=5 {
            self.set(&format!("hat{unlock_index}"), 0.0);
        }
        for unlock_index in 2..=10 {
            self.set(&format!("colour{unlock_index}"), 0.0);
        }
    }

    /// Mirrors the periodic hub write. Unlock flags are deliberately not
    /// overwritten here; race-result frames persist those immediately.
    pub fn autosave(&mut self, data: &RuntimeData) {
        for (key, value) in [
            ("stalvl", data.levels[0]),
            ("runlvl", data.levels[1]),
            ("flylvl", data.levels[2]),
            ("swilvl", data.levels[3]),
            ("seed", data.seed),
            ("skill", data.skill),
            ("money", data.money),
            ("colour", data.colour),
            ("hat", data.hat),
        ] {
            self.set(key, value);
        }
    }
}

/// Frame-count timer: frame 9's save clip loads with `delay=100` and resets to 100.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutosaveTimer {
    remaining: u16,
}

impl AutosaveTimer {
    pub fn new() -> Self {
        Self { remaining: 100 }
    }

    /// Returns true on the frame the original calls SharedObject.flush().
    pub fn tick(&mut self) -> bool {
        self.remaining -= 1;
        if self.remaining == 0 {
            self.remaining = 100;
            true
        } else {
            false
        }
    }
}
