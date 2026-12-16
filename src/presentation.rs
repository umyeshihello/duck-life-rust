//! Stage-coordinate hitboxes, display copy, and UI layout sourced from SWF timelines.
use crate::{
    game_flow::{Action, RaceCourse, RaceTier, SettingsAction, TrainingKind},
    race_amateur::AmateurEvent,
    race_expert::ExpertCourse,
    save_data::{RuntimeData, ShopItem},
};

/// Hit regions measured from the original 640x480 farm screenshot and
/// checked against live Ruffle clicks.
pub fn hub_action_at(x: f32, y: f32) -> Option<Action> {
    let inside = |left: f32, top: f32, right: f32, bottom: f32| {
        x >= left && x <= right && y >= top && y <= bottom
    };
    if inside(269.0, 10.0, 381.0, 38.0) {
        Some(Action::EnterRace)
    } else if inside(269.0, 46.0, 381.0, 70.0) {
        Some(Action::StartTraining(TrainingKind::Running))
    } else if inside(269.0, 80.0, 381.0, 104.0) {
        Some(Action::StartTraining(TrainingKind::Flying))
    } else if inside(269.0, 114.0, 381.0, 140.0) {
        Some(Action::StartTraining(TrainingKind::Swimming))
    } else if inside(390.0, 10.0, 450.0, 70.0) {
        Some(Action::OpenShop)
    } else if inside(390.0, 80.0, 450.0, 140.0) {
        Some(Action::OpenSettings)
    } else if inside(540.0, 110.0, 630.0, 140.0) {
        Some(Action::OpenStats)
    } else {
        None
    }
}

pub fn race_selection_action_at(x: f32, y: f32, runtime: &RuntimeData) -> Option<Action> {
    let inside = |left: f32, top: f32, right: f32, bottom: f32| {
        x >= left && x <= right && y >= top && y <= bottom
    };
    if inside(10.0, 420.0, 195.0, 470.0) {
        Some(Action::Back)
    } else if inside(10.0, 140.0, 310.0, 202.0) {
        Some(Action::SelectRaceTier(RaceTier::Beginner))
    } else if inside(10.0, 210.0, 310.0, 272.0) {
        Some(Action::SelectRaceTier(RaceTier::Amateur))
    } else if inside(10.0, 279.0, 310.0, 341.0) {
        Some(Action::SelectRaceTier(RaceTier::Expert))
    } else if inside(10.0, 349.0, 310.0, 410.0)
        && runtime.colour_unlocks.iter().all(|&value| value == 1.0)
        && runtime.hat_unlocks[..3].iter().all(|&value| value == 1.0)
    {
        Some(Action::SelectRaceTier(RaceTier::WorldChampionship))
    } else {
        None
    }
}

/// Hit regions for the four Beginner Races buttons on root frame 22.
/// Button symbols 581/587/592/597 route to event frames 23/25/27/29.
pub fn race_tier_selection_action_at(tier: RaceTier, x: f32, y: f32) -> Option<Action> {
    let inside = |left: f32, top: f32, right: f32, bottom: f32| {
        x >= left && x <= right && y >= top && y <= bottom
    };
    if inside(10.0, 420.0, 195.0, 470.0) {
        return Some(Action::Back);
    }
    if tier == RaceTier::Expert {
        if inside(10.0, 140.0, 310.0, 202.0) {
            Some(Action::SelectExpertEvent(ExpertCourse::UpTheVolcano))
        } else if inside(10.0, 210.0, 310.0, 272.0) {
            Some(Action::SelectExpertEvent(ExpertCourse::OverTheVolcano))
        } else if inside(10.0, 279.0, 310.0, 341.0) {
            Some(Action::SelectExpertEvent(ExpertCourse::AcrossTheRiver))
        } else if inside(10.0, 349.0, 310.0, 410.0) {
            Some(Action::SelectExpertEvent(ExpertCourse::VolcanoChallenge))
        } else {
            None
        }
    } else if tier == RaceTier::Amateur {
        if inside(10.0, 140.0, 310.0, 202.0) {
            Some(Action::SelectAmateurEvent(AmateurEvent::BanisterClimb))
        } else if inside(10.0, 210.0, 310.0, 272.0) {
            Some(Action::SelectAmateurEvent(AmateurEvent::LeapOfFaith))
        } else if inside(10.0, 279.0, 310.0, 341.0) {
            Some(Action::SelectAmateurEvent(AmateurEvent::SwimmingPool))
        } else if inside(10.0, 349.0, 310.0, 410.0) {
            Some(Action::SelectAmateurEvent(AmateurEvent::RooftopJumping))
        } else {
            None
        }
    } else if tier != RaceTier::Beginner {
        None
    } else if inside(10.0, 140.0, 310.0, 202.0) {
        Some(Action::SelectRaceCourse(RaceCourse::GreenValley))
    } else if inside(10.0, 210.0, 310.0, 272.0) {
        Some(Action::SelectRaceCourse(RaceCourse::RockyCliff))
    } else if inside(10.0, 279.0, 310.0, 341.0) {
        Some(Action::SelectRaceCourse(RaceCourse::ShallowLake))
    } else if inside(10.0, 349.0, 310.0, 410.0) {
        Some(Action::SelectRaceCourse(RaceCourse::NaturalWorld))
    } else {
        None
    }
}

/// Source frame-23 Menu control; the Ruffle reference places it at bottom-right.
pub fn race_event_action_at(x: f32, y: f32) -> Option<Action> {
    ((510.0..=630.0).contains(&x) && (430.0..=470.0).contains(&y)).then_some(Action::ExitRace)
}

/// Frame 49's left button skips back home; symbol 758 starts the race at frame 52.
pub fn world_championship_gate_action_at(x: f32, y: f32) -> Option<Action> {
    if !(420.0..=470.0).contains(&y) {
        return None;
    }
    if (10.0..=315.0).contains(&x) {
        Some(Action::Back)
    } else if (325.0..=630.0).contains(&x) {
        Some(Action::StartWorldChampionship)
    } else {
        None
    }
}

/// Sprite 639's Menu button on the frame-52 event.
pub fn world_championship_event_action_at(x: f32, y: f32) -> Option<Action> {
    race_event_action_at(x, y)
}

/// The frame-53 result button occupies the green Menu button on the left.
pub fn world_championship_results_action_at(x: f32, y: f32) -> Option<Action> {
    ((10.0..=310.0).contains(&x) && (420.0..=470.0).contains(&y))
        .then_some(Action::ContinueWorldChampionship)
}

/// Frame 54's Next button advances to the crown-unlocked frame.
pub fn world_championship_finished_action_at(x: f32, y: f32) -> Option<Action> {
    ((325.0..=630.0).contains(&x) && (420.0..=470.0).contains(&y))
        .then_some(Action::AdvanceWorldChampionship)
}

/// Both frame-55 buttons return home; Next equips the newly unlocked crown.
pub fn world_championship_crown_action_at(x: f32, y: f32) -> Option<Action> {
    if !(420.0..=470.0).contains(&y) {
        return None;
    }
    if (10.0..=315.0).contains(&x) {
        Some(Action::LeaveWorldChampionship { equip_crown: false })
    } else if (325.0..=630.0).contains(&x) {
        Some(Action::LeaveWorldChampionship { equip_crown: true })
    } else {
        None
    }
}

/// Frame 56's Menu button exits to the farm.
pub fn world_championship_timeout_action_at(x: f32, y: f32) -> Option<Action> {
    ((10.0..=195.0).contains(&x) && (420.0..=470.0).contains(&y)).then_some(Action::ExitRace)
}

/// Frame 27 places the Shallow Lake Menu button left of the usual race HUD.
pub fn race_event_action_at_for_course(course: RaceCourse, x: f32, y: f32) -> Option<Action> {
    if course == RaceCourse::ShallowLake {
        ((400.0..=520.0).contains(&x) && (430.0..=470.0).contains(&y)).then_some(Action::ExitRace)
    } else {
        race_event_action_at(x, y)
    }
}

pub fn race_results_action_at(x: f32, y: f32) -> Option<Action> {
    ((10.0..=201.0).contains(&x) && (420.0..=470.0).contains(&y)).then_some(Action::ExitRace)
}

/// Texture origins compensate for the negative local bounds of exported Sprite 652.
pub const fn race_result_icon_texture_origin(rank: usize) -> Option<(f32, f32)> {
    match rank {
        0 => Some((17.0, 130.0)),
        1 => Some((16.0, 199.0)),
        2 => Some((17.0, 267.0)),
        3 => Some((16.0, 336.0)),
        _ => None,
    }
}

pub fn wrap_text_by_measure(
    text: &str,
    max_width: f32,
    mut measure: impl FnMut(&str) -> f32,
) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_owned()
        } else {
            format!("{current} {word}")
        };
        if !current.is_empty() && measure(&candidate) > max_width {
            lines.push(std::mem::take(&mut current));
            current = word.to_owned();
        } else {
            current = candidate;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

pub const DEFAULT_SHOP_INFO: &str = "Roll over an object to find out more about it";
pub const DEFAULT_SETTINGS_INFO: &str = "Roll over an option to find out more about it";

pub fn training_instruction_action(space_pressed: bool) -> Option<Action> {
    space_pressed.then_some(Action::Begin)
}

pub fn training_result_action_at(x: f32, y: f32) -> Option<Action> {
    if (330.0..=430.0).contains(&y) && (10.0..=315.0).contains(&x) {
        Some(Action::RetryTraining)
    } else if (330.0..=430.0).contains(&y) && (325.0..=630.0).contains(&x) {
        Some(Action::Continue)
    } else {
        None
    }
}

/// Pixel layout of the live values in root frame 17. Field transforms and the
/// exported frame place the numeric rows above the baked default digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunningResultLayout {
    pub value_tops: [i32; 4],
    pub value_baselines: [i32; 4],
    pub level_value_rect: [i32; 4],
    pub level_value_right: i32,
    pub level_value_baseline: i32,
    pub bar_rect: [i32; 4],
    pub segment_x: i32,
    pub segment_y: i32,
    pub segment_width: i32,
    pub segment_spacing: i32,
    pub segment_height: i32,
}

pub const RUNNING_RESULT_LAYOUT: RunningResultLayout = RunningResultLayout {
    value_tops: [137, 176, 215, 255],
    value_baselines: [160, 199, 238, 278],
    level_value_rect: [570, 170, 20, 22],
    level_value_right: 584,
    level_value_baseline: 188,
    bar_rect: [417, 207, 176, 12],
    segment_x: 420,
    segment_y: 232,
    segment_width: 25,
    segment_spacing: 36,
    segment_height: 12,
};

/// Vertical offset of the dynamic result values from the common frame-14/17
/// layout. Frame 20's swimming result fields sit 20 px lower in its source art.
pub const fn training_result_y_offset(kind: TrainingKind) -> i32 {
    match kind {
        TrainingKind::Swimming => 20,
        TrainingKind::Flying | TrainingKind::Running => 0,
    }
}

pub fn shop_item_at(x: f32, y: f32) -> Option<ShopItem> {
    let item_column = |left: f32, right: f32| x >= left && x <= right;
    if y >= 170.0 && y <= 206.0 && item_column(320.0, 385.0) {
        return Some(ShopItem::Seed);
    }
    if y >= 210.0 && y <= 246.0 && item_column(320.0, 385.0) {
        return Some(ShopItem::SkillSeed);
    }
    if (184.0..=246.0).contains(&y) && (20.0..=280.0).contains(&x) {
        let hat = ((x - 20.0) / 52.0).floor() as u8 + 1;
        return (hat <= 5).then_some(ShopItem::Hat(hat));
    }
    if (310.0..=405.0).contains(&y) && (20.0..=280.0).contains(&x) {
        let row = if y <= 355.0 { 0 } else { 5 };
        let column = ((x - 20.0) / 52.0).floor() as u8;
        let colour = row + column + 1;
        return (colour <= 10).then_some(ShopItem::Paint(colour));
    }
    None
}

pub fn shop_hover_info_at(x: f32, y: f32, runtime: &RuntimeData) -> Option<&'static str> {
    if let Some(item) = shop_item_at(x, y) {
        return match item {
            ShopItem::Seed => {
                Some("Seed - 1 coin. This only trains energy but is super cheap. Click to buy")
            }
            ShopItem::SkillSeed => Some(
                "Skill Seed - 10 coins. This is expensive, but it trains all skills at once. Click to buy",
            ),
            ShopItem::Paint(colour @ 2..=10)
                if runtime.colour_unlocks[(colour - 2) as usize] != 1.0 =>
            {
                Some("Locked. Win races to unlock colours")
            }
            ShopItem::Paint(colour) => Some(match colour {
                1 => {
                    "Hazel Brown Paint - 50 coins. This will change your duck's colour. Click to buy"
                }
                2 => {
                    "Juicy Orange Paint - 50 coins. This will change your duck's colour. Click to buy"
                }
                3 => {
                    "Crazy Red Paint - 50 coins. This will change your duck's colour. Click to buy"
                }
                4 => {
                    "Deep Purple Paint - 50 coins. This will change your duck's colour. Click to buy"
                }
                5 => {
                    "Boring Grey Paint - 50 coins. This will change your duck's colour. Click to buy"
                }
                6 => {
                    "Midnight Black Paint - 50 coins. This will change your duck's colour. Click to buy"
                }
                7 => {
                    "Pretty Pink Paint - 50 coins. This will change your duck's colour. Click to buy"
                }
                8 => {
                    "Snow White Paint - 50 coins. This will change your duck's colour. Click to buy"
                }
                9 => {
                    "Lime Green Paint - 50 coins. This will change your duck's colour. Click to buy"
                }
                10 => {
                    "Sky Blue Paint - 50 coins. This will change your duck's colour. Click to buy"
                }
                _ => return None,
            }),
            ShopItem::Hat(hat @ 2..=4) if runtime.hat_unlocks[(hat - 2) as usize] != 1.0 => {
                Some("Locked. Win races to unlock hats")
            }
            ShopItem::Hat(1) => Some("Flat Cap - 100 coins. Click to buy"),
            ShopItem::Hat(2) => Some("Bowler Hat - 100 coins. Click to buy"),
            ShopItem::Hat(3) => Some("Propeller Hat - 100 coins. Click to buy"),
            ShopItem::Hat(4) => Some("Liberty Spikes - 100 coins. Click to buy"),
            ShopItem::Hat(5) if runtime.hat_unlocks[3] == 1.0 => Some("Crown. Click to wear"),
            ShopItem::Hat(_) => None,
            ShopItem::ResetHat | ShopItem::ResetColour => None,
        };
    }
    if (10.0..=195.0).contains(&x) && (420.0..=470.0).contains(&y) {
        Some("Back to the main menu")
    } else if (320.0..=470.0).contains(&x) && (420.0..=470.0).contains(&y) {
        Some("This button will remove any hat (for free)")
    } else if (480.0..=630.0).contains(&x) && (420.0..=470.0).contains(&y) {
        Some("This button will change your colour to classic yellow (for free)")
    } else if (450.0..=630.0).contains(&x) && (10.0..=110.0).contains(&y) {
        Some("This is how many coins you currently own")
    } else if (480.0..=630.0).contains(&x) && (260.0..=328.0).contains(&y) {
        Some("This is the colour your duck is right now")
    } else if (480.0..=630.0).contains(&x) && (340.0..=409.0).contains(&y) {
        Some("This is the hat your duck's wearing right now")
    } else if (386.0..=630.0).contains(&x) && (177.0..=206.0).contains(&y) {
        Some("Seed can be eaten at the main menu")
    } else if (20.0..=280.0).contains(&x) && (140.0..=183.0).contains(&y) {
        Some("Hats don't help your duck athletically at all. But they do make it look cute")
    } else if (20.0..=280.0).contains(&x) && (247.0..=309.0).contains(&y) {
        Some("Paint doesn't help your duck athletically at all. But it does make it look cool")
    } else {
        None
    }
}

pub fn shop_colour_preview_frame(colour: f64) -> usize {
    colour.round().clamp(0.0, 10.0) as usize
}

/// The hat clip's even frames are blank transition frames; the source starts at
/// 2, 4, 6, 8, or 10 and displays the corresponding art on the next odd frame.
pub fn shop_hat_preview_frame(hat: f64) -> usize {
    match hat.round().clamp(0.0, 5.0) as u8 {
        0 => 0,
        value => usize::from(value) * 2,
    }
}

pub fn settings_action_at(x: f32, y: f32) -> Option<SettingsAction> {
    if (198.0..=240.0).contains(&y) && (20.0..=120.0).contains(&x) {
        Some(SettingsAction::QualityHigh)
    } else if (198.0..=240.0).contains(&y) && (121.0..=215.0).contains(&x) {
        Some(SettingsAction::QualityMedium)
    } else if (198.0..=240.0).contains(&y) && (216.0..=305.0).contains(&x) {
        Some(SettingsAction::QualityLow)
    } else if (198.0..=240.0).contains(&y) && (350.0..=445.0).contains(&x) {
        Some(SettingsAction::MusicOn)
    } else if (198.0..=240.0).contains(&y) && (500.0..=610.0).contains(&x) {
        Some(SettingsAction::MusicOff)
    } else if (330.0..=390.0).contains(&y) && (80.0..=240.0).contains(&x) {
        Some(SettingsAction::ClearData)
    } else if (420.0..=470.0).contains(&y) && (10.0..=195.0).contains(&x) {
        Some(SettingsAction::Back)
    } else {
        None
    }
}

pub fn settings_hover_info_at(x: f32, y: f32) -> Option<&'static str> {
    match settings_action_at(x, y)? {
        SettingsAction::QualityHigh => Some(
            "If you have a fairly new computer, keep it on high quality. It should be able to handle it",
        ),
        SettingsAction::QualityMedium => Some(
            "Medium quality has slightly worse graphics than high quality, but is a lot faster on older or slower computers",
        ),
        SettingsAction::QualityLow => Some(
            "This mode has very bad graphics. It is only recommended if you are on an ancient computer, a virus-filled slow computer, or are on a phone or something",
        ),
        SettingsAction::MusicOn => Some("Turns game music on"),
        SettingsAction::MusicOff => Some("Turns game music off"),
        SettingsAction::ClearData => Some(
            "WARNING - If you press this button, you will lose ALL data. Everything in the shop will be locked again, you will lose all of your money, and your duck will go back to level 0 in all skills",
        ),
        SettingsAction::Back => Some("Back to the main menu"),
    }
}
