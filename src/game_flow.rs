//! High-level scene flow translated from the SWF root timeline.

pub use crate::presentation::*;

use crate::{race_amateur::AmateurEvent, race_expert::ExpertCourse};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainingKind {
    Flying,
    Running,
    Swimming,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaceTier {
    Beginner,
    Amateur,
    Expert,
    WorldChampionship,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaceCourse {
    GreenValley,
    RockyCliff,
    ShallowLake,
    NaturalWorld,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameScreen {
    Title,
    Story { page: u8 },
    FarmHub,
    Shop,
    Settings,
    Stats,
    RaceSelection,
    RaceTierSelection(RaceTier),
    RaceEvent(RaceCourse),
    RaceResults(RaceCourse),
    AmateurRaceEvent(AmateurEvent),
    AmateurRaceResults(AmateurEvent),
    ExpertRaceEvent(ExpertCourse),
    ExpertRaceResults(ExpertCourse),
    WorldChampionshipRace,
    WorldChampionshipResults,
    WorldChampionshipGameFinished,
    WorldChampionshipCrownUnlocked,
    WorldChampionshipRaceOver,
    TrainingInstructions(TrainingKind),
    TrainingActive(TrainingKind),
    TrainingResults(TrainingKind),
}

impl GameScreen {
    /// Main-timeline screenshot frame used as the native scene's visual baseline.
    pub const fn timeline_frame(self) -> u8 {
        match self {
            Self::Title => 3,
            Self::Story { page } => 3 + page,
            Self::FarmHub => 9,
            Self::Shop => 10,
            Self::Settings => 11,
            Self::Stats => 57,
            Self::RaceSelection => 21,
            Self::RaceTierSelection(RaceTier::Beginner) => 22,
            Self::RaceTierSelection(RaceTier::Amateur) => 31,
            Self::RaceTierSelection(RaceTier::Expert) => 40,
            Self::RaceTierSelection(RaceTier::WorldChampionship) => 49,
            Self::RaceEvent(RaceCourse::GreenValley) => 23,
            Self::RaceEvent(RaceCourse::RockyCliff) => 25,
            Self::RaceEvent(RaceCourse::ShallowLake) => 27,
            Self::RaceEvent(RaceCourse::NaturalWorld) => 29,
            Self::RaceResults(RaceCourse::GreenValley) => 24,
            Self::RaceResults(RaceCourse::RockyCliff) => 26,
            Self::RaceResults(RaceCourse::ShallowLake) => 28,
            Self::RaceResults(RaceCourse::NaturalWorld) => 30,
            Self::AmateurRaceEvent(event) => event.event_frame(),
            Self::AmateurRaceResults(event) => event.result_frame(),
            Self::ExpertRaceEvent(course) => course.event_frame() as u8,
            Self::ExpertRaceResults(course) => course.result_frame() as u8,
            Self::WorldChampionshipRace => 52,
            Self::WorldChampionshipResults => 53,
            Self::WorldChampionshipGameFinished => 54,
            Self::WorldChampionshipCrownUnlocked => 55,
            Self::WorldChampionshipRaceOver => 56,
            Self::TrainingInstructions(TrainingKind::Flying) => 12,
            Self::TrainingActive(TrainingKind::Flying) => 13,
            Self::TrainingResults(TrainingKind::Flying) => 14,
            Self::TrainingInstructions(TrainingKind::Running) => 15,
            Self::TrainingActive(TrainingKind::Running) => 16,
            Self::TrainingResults(TrainingKind::Running) => 17,
            Self::TrainingInstructions(TrainingKind::Swimming) => 18,
            Self::TrainingActive(TrainingKind::Swimming) => 19,
            Self::TrainingResults(TrainingKind::Swimming) => 20,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Play,
    NextStory,
    SkipStory,
    OpenShop,
    OpenSettings,
    OpenStats,
    EnterRace,
    SelectRaceTier(RaceTier),
    SelectRaceCourse(RaceCourse),
    SelectAmateurEvent(AmateurEvent),
    SelectExpertEvent(ExpertCourse),
    StartWorldChampionship,
    FinishWorldChampionship,
    TimeoutWorldChampionship,
    ContinueWorldChampionship,
    AdvanceWorldChampionship,
    LeaveWorldChampionship { equip_crown: bool },
    ExitRace,
    FinishRace(RaceCourse),
    FinishAmateurRace(AmateurEvent),
    FinishExpertRace(ExpertCourse),
    StartTraining(TrainingKind),
    Begin,
    FinishTraining,
    RetryTraining,
    Continue,
    Back,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAction {
    QualityHigh,
    QualityMedium,
    QualityLow,
    MusicOn,
    MusicOff,
    ClearData,
    Back,
}

const STORY_PAGES: u8 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameFlow {
    screen: GameScreen,
}

impl GameFlow {
    pub const fn new() -> Self {
        Self {
            screen: GameScreen::Title,
        }
    }

    pub const fn screen(&self) -> GameScreen {
        self.screen
    }

    /// Applies a valid root-timeline action. Invalid actions are ignored.
    pub fn apply(&mut self, action: Action) -> bool {
        let next = match (self.screen, action) {
            (GameScreen::Title, Action::Play) => GameScreen::Story { page: 1 },
            (GameScreen::Story { .. }, Action::SkipStory) => GameScreen::FarmHub,
            (GameScreen::Story { page }, Action::NextStory) if page < STORY_PAGES => {
                GameScreen::Story { page: page + 1 }
            }
            (GameScreen::Story { .. }, Action::NextStory) => GameScreen::FarmHub,
            (GameScreen::FarmHub, Action::OpenShop) => GameScreen::Shop,
            (GameScreen::FarmHub, Action::OpenSettings) => GameScreen::Settings,
            (GameScreen::FarmHub, Action::OpenStats) => GameScreen::Stats,
            (GameScreen::FarmHub, Action::EnterRace) => GameScreen::RaceSelection,
            (GameScreen::RaceSelection, Action::SelectRaceTier(tier)) => {
                GameScreen::RaceTierSelection(tier)
            }
            (
                GameScreen::RaceTierSelection(RaceTier::Beginner),
                Action::SelectRaceCourse(course),
            ) => GameScreen::RaceEvent(course),
            (
                GameScreen::RaceTierSelection(RaceTier::Amateur),
                Action::SelectAmateurEvent(event),
            ) => GameScreen::AmateurRaceEvent(event),
            (
                GameScreen::RaceTierSelection(RaceTier::Expert),
                Action::SelectExpertEvent(course),
            ) => GameScreen::ExpertRaceEvent(course),
            (
                GameScreen::RaceTierSelection(RaceTier::WorldChampionship),
                Action::StartWorldChampionship,
            ) => GameScreen::WorldChampionshipRace,
            (GameScreen::WorldChampionshipRace, Action::FinishWorldChampionship) => {
                GameScreen::WorldChampionshipResults
            }
            (GameScreen::WorldChampionshipRace, Action::TimeoutWorldChampionship) => {
                GameScreen::WorldChampionshipRaceOver
            }
            (GameScreen::WorldChampionshipResults, Action::ContinueWorldChampionship) => {
                GameScreen::WorldChampionshipGameFinished
            }
            (GameScreen::WorldChampionshipGameFinished, Action::AdvanceWorldChampionship) => {
                GameScreen::WorldChampionshipCrownUnlocked
            }
            (GameScreen::WorldChampionshipCrownUnlocked, Action::LeaveWorldChampionship { .. }) => {
                GameScreen::FarmHub
            }
            (GameScreen::RaceEvent(course), Action::FinishRace(finished_course))
                if course == finished_course =>
            {
                GameScreen::RaceResults(course)
            }
            (GameScreen::AmateurRaceEvent(event), Action::FinishAmateurRace(finished_event))
                if event == finished_event =>
            {
                GameScreen::AmateurRaceResults(event)
            }
            (GameScreen::ExpertRaceEvent(course), Action::FinishExpertRace(finished_course))
                if course == finished_course =>
            {
                GameScreen::ExpertRaceResults(course)
            }
            (GameScreen::RaceEvent(_), Action::ExitRace)
            | (GameScreen::RaceResults(_), Action::ExitRace)
            | (GameScreen::AmateurRaceEvent(_), Action::ExitRace)
            | (GameScreen::AmateurRaceResults(_), Action::ExitRace)
            | (GameScreen::ExpertRaceEvent(_), Action::ExitRace)
            | (GameScreen::ExpertRaceResults(_), Action::ExitRace)
            | (GameScreen::WorldChampionshipRace, Action::ExitRace)
            | (GameScreen::WorldChampionshipResults, Action::ExitRace)
            | (GameScreen::WorldChampionshipRaceOver, Action::ExitRace) => GameScreen::FarmHub,
            (GameScreen::RaceEvent(_), Action::Back) => {
                GameScreen::RaceTierSelection(RaceTier::Beginner)
            }
            (GameScreen::AmateurRaceEvent(_), Action::Back) => {
                GameScreen::RaceTierSelection(RaceTier::Amateur)
            }
            (GameScreen::ExpertRaceEvent(_), Action::Back) => {
                GameScreen::RaceTierSelection(RaceTier::Expert)
            }
            (GameScreen::FarmHub, Action::StartTraining(kind)) => {
                GameScreen::TrainingInstructions(kind)
            }
            (GameScreen::TrainingInstructions(kind), Action::Begin) => {
                GameScreen::TrainingActive(kind)
            }
            (GameScreen::TrainingActive(kind), Action::FinishTraining) => {
                GameScreen::TrainingResults(kind)
            }
            (GameScreen::TrainingResults(kind), Action::RetryTraining) => {
                GameScreen::TrainingInstructions(kind)
            }
            (GameScreen::TrainingResults(_), Action::Continue)
            | (GameScreen::TrainingInstructions(_), Action::Back)
            | (GameScreen::Shop, Action::Back)
            | (GameScreen::Settings, Action::Back)
            | (GameScreen::Stats, Action::Back)
            | (GameScreen::RaceSelection, Action::Back)
            | (GameScreen::RaceTierSelection(_), Action::Back) => GameScreen::FarmHub,
            _ => return false,
        };
        self.screen = next;
        true
    }
}

impl Default for GameFlow {
    fn default() -> Self {
        Self::new()
    }
}
