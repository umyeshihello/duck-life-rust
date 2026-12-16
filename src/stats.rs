use crate::save_data::{RuntimeData, displayed_skill_level};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatsSummary {
    /// Display order follows `RuntimeData::levels`: stamina, run, fly, swim.
    pub displayed_levels: [u32; 4],
    pub total_level: u32,
    pub total_xp: u32,
    pub coins: u64,
    pub rank: &'static str,
    pub next_rank: &'static str,
    pub duck_type: &'static str,
}

impl StatsSummary {
    pub fn from_runtime(runtime: &RuntimeData) -> Self {
        let displayed_levels = runtime.levels.map(displayed_skill_level);
        let total_level = displayed_levels.iter().sum();
        let total_raw_levels = runtime.levels.iter().sum::<f64>();
        let total_xp = as2_round(total_raw_levels / 2.0).max(0.0) as u32;

        Self {
            displayed_levels,
            total_level,
            total_xp,
            coins: runtime.money.round().max(0.0) as u64,
            rank: rank_for_total(total_level),
            next_rank: next_rank_for_total(total_level),
            duck_type: duck_type(runtime.levels),
        }
    }
}

fn rank_for_total(total: u32) -> &'static str {
    if total > 499 {
        "Duck God"
    } else if total > 399 {
        "King of Ducks"
    } else if total > 299 {
        "Professional"
    } else if total > 199 {
        "Speedy Duck"
    } else if total > 159 {
        "Amateur"
    } else if total > 99 {
        "Trainee"
    } else if total > 49 {
        "Beginner"
    } else if total > 19 {
        "Duckling"
    } else {
        "Baby Duckling"
    }
}

fn next_rank_for_total(total: u32) -> &'static str {
    // The source tests `_root.total499`, which is never assigned. Preserve its
    // observed false/default behavior instead of silently repairing the typo.
    if total > 399 {
        "Duck God"
    } else if total > 299 {
        "King of Ducks"
    } else if total > 199 {
        "Professional"
    } else if total > 159 {
        "Speedy Duck"
    } else if total > 99 {
        "Amateur"
    } else if total > 49 {
        "Trainee"
    } else if total > 19 {
        "Beginner"
    } else {
        "Duckling"
    }
}

fn duck_type(levels: [f64; 4]) -> &'static str {
    let [stamina, running, flying, swimming] = levels;
    if stamina > flying && stamina > running && stamina > swimming {
        "Energetic"
    } else if swimming > flying && swimming > running && swimming > stamina {
        "Swimmer"
    } else if flying > stamina && flying > running && flying > swimming {
        "Pilot"
    } else if running > flying && running > stamina && running > swimming {
        "Sprinter"
    } else {
        "Neutral"
    }
}

fn as2_round(value: f64) -> f64 {
    if value.is_finite() {
        (value + 0.5).floor()
    } else {
        value
    }
}
