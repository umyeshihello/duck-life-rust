use crate::game_flow::GameScreen;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicTrack {
    Hub,
    TrainingMenu,
    Training,
}

impl MusicTrack {
    /// Source soundtrack mapping: sprite 80 frame 5 -> sound 79, frame 2 -> 76,
    /// and frame 3 -> 77.
    pub const fn sound_id(self) -> u16 {
        match self {
            Self::Hub => 79,
            Self::TrainingMenu => 76,
            Self::Training => 77,
        }
    }
}

/// Selects the extracted SWF soundtrack for the current screen; `false` models
/// the frame-11 music-off value (`_root.music == 0`).
pub fn music_track_for_screen(screen: GameScreen, enabled: bool) -> Option<MusicTrack> {
    if !enabled {
        return None;
    }
    match screen {
        GameScreen::TrainingActive(_) => Some(MusicTrack::Training),
        GameScreen::TrainingInstructions(_) | GameScreen::TrainingResults(_) => {
            Some(MusicTrack::TrainingMenu)
        }
        GameScreen::Title
        | GameScreen::Story { .. }
        | GameScreen::RaceEvent(_)
        | GameScreen::RaceResults(_)
        | GameScreen::AmateurRaceEvent(_)
        | GameScreen::AmateurRaceResults(_)
        | GameScreen::ExpertRaceEvent(_)
        | GameScreen::ExpertRaceResults(_)
        | GameScreen::WorldChampionshipRace
        | GameScreen::WorldChampionshipResults
        | GameScreen::WorldChampionshipGameFinished
        | GameScreen::WorldChampionshipCrownUnlocked
        | GameScreen::WorldChampionshipRaceOver => None,
        GameScreen::FarmHub
        | GameScreen::Shop
        | GameScreen::Settings
        | GameScreen::Stats
        | GameScreen::RaceSelection
        | GameScreen::RaceTierSelection(_) => Some(MusicTrack::Hub),
    }
}
