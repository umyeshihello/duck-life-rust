use duck_life_desktop::{
    game_flow::{GameScreen, RaceCourse, TrainingKind},
    music::{MusicTrack, music_track_for_screen},
    race_amateur::AmateurEvent,
};

#[test]
fn hub_screens_use_the_source_hub_track() {
    for screen in [
        GameScreen::FarmHub,
        GameScreen::Shop,
        GameScreen::Settings,
        GameScreen::Stats,
        GameScreen::RaceSelection,
    ] {
        assert_eq!(music_track_for_screen(screen, true), Some(MusicTrack::Hub));
    }
}

#[test]
fn training_active_uses_its_source_track_while_instructions_and_results_use_setup_track() {
    for kind in [
        TrainingKind::Flying,
        TrainingKind::Running,
        TrainingKind::Swimming,
    ] {
        assert_eq!(
            music_track_for_screen(GameScreen::TrainingInstructions(kind), true),
            Some(MusicTrack::TrainingMenu)
        );
        assert_eq!(
            music_track_for_screen(GameScreen::TrainingActive(kind), true),
            Some(MusicTrack::Training)
        );
        assert_eq!(
            music_track_for_screen(GameScreen::TrainingResults(kind), true),
            Some(MusicTrack::TrainingMenu)
        );
    }
}

#[test]
fn disabled_music_selects_no_track_on_every_screen() {
    assert_eq!(music_track_for_screen(GameScreen::FarmHub, false), None);
    assert_eq!(
        music_track_for_screen(GameScreen::TrainingActive(TrainingKind::Flying), false),
        None
    );
}

#[test]
fn race_event_has_no_track_until_race_audio_is_ported() {
    for course in [
        RaceCourse::GreenValley,
        RaceCourse::RockyCliff,
        RaceCourse::ShallowLake,
        RaceCourse::NaturalWorld,
    ] {
        assert_eq!(
            music_track_for_screen(GameScreen::RaceEvent(course), true),
            None
        );
    }
    for event in AmateurEvent::ALL {
        assert_eq!(
            music_track_for_screen(GameScreen::AmateurRaceEvent(event), true),
            None
        );
        assert_eq!(
            music_track_for_screen(GameScreen::AmateurRaceResults(event), true),
            None
        );
    }
}
