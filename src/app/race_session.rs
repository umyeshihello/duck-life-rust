use super::race_settlement::{AmateurRaceResultView, ExpertRaceResultView, RaceResultView};
use duck_life_desktop::{
    game_flow::GameScreen,
    race::RaceSimulation,
    race_amateur::AmateurRace,
    race_expert::ExpertRace,
    race_world_championship::{
        WORLD_CHAMPIONSHIP_CAMERA_MAX_X, WORLD_CHAMPIONSHIP_CAMERA_MIN_X,
        WORLD_CHAMPIONSHIP_CAMERA_START_X, WorldChampionshipFlow,
    },
};

pub(super) struct ChampionshipSession {
    pub(super) flow: WorldChampionshipFlow,
    pub(super) camera_x: f64,
}

impl ChampionshipSession {
    pub(super) fn new(flow: WorldChampionshipFlow) -> Self {
        Self {
            flow,
            camera_x: WORLD_CHAMPIONSHIP_CAMERA_START_X,
        }
    }

    pub(super) fn enter_with_skills(
        &mut self,
        player_skills: [f64; 3],
        stamina_level: f64,
    ) -> bool {
        let entered = self
            .flow
            .enter_championship_with_skills(player_skills, stamina_level);
        if entered {
            self.camera_x = WORLD_CHAMPIONSHIP_CAMERA_START_X;
        }
        entered
    }

    pub(super) fn follow_player(&mut self, player_x: f64) {
        self.camera_x += (player_x - self.camera_x) / 8.0;
        self.camera_x = self.camera_x.clamp(
            WORLD_CHAMPIONSHIP_CAMERA_MIN_X,
            WORLD_CHAMPIONSHIP_CAMERA_MAX_X,
        );
    }
}

pub(super) enum RaceSession {
    CourseActive(RaceSimulation),
    CourseResults(RaceResultView),
    AmateurActive(AmateurRace),
    AmateurResults(AmateurRaceResultView),
    ExpertActive(ExpertRace),
    ExpertResults(ExpertRaceResultView),
}

impl RaceSession {
    pub(super) fn matches_screen(&self, screen: GameScreen) -> bool {
        match self {
            Self::CourseActive(race) => {
                matches!(screen, GameScreen::RaceEvent(course) if course == race.course())
            }
            Self::CourseResults(result) => {
                matches!(screen, GameScreen::RaceResults(course) if course == result.course)
            }
            Self::AmateurActive(race) => {
                matches!(screen, GameScreen::AmateurRaceEvent(event) if event == race.event())
            }
            Self::AmateurResults(result) => {
                matches!(screen, GameScreen::AmateurRaceResults(event) if event == result.event)
            }
            Self::ExpertActive(race) => {
                matches!(screen, GameScreen::ExpertRaceEvent(course) if course == race.course())
            }
            Self::ExpertResults(result) => {
                matches!(screen, GameScreen::ExpertRaceResults(course) if course == result.course)
            }
        }
    }
}

#[cfg(test)]
mod championship_session_tests {
    use super::ChampionshipSession;
    use duck_life_desktop::race_world_championship::{
        ChampionshipUnlocks, WORLD_CHAMPIONSHIP_CAMERA_START_X, WorldChampionshipFlow,
        WorldChampionshipSave,
    };

    #[test]
    fn successful_championship_entry_resets_the_session_camera() {
        let mut flow = WorldChampionshipFlow::new(WorldChampionshipSave::default(), 0.0);
        let unlocks = ChampionshipUnlocks {
            colour_unlocks: [1.0; 9],
            hat_unlocks: [1.0, 1.0, 1.0, 0.0],
        };
        assert!(flow.select_world_championship_gate(&unlocks));
        let mut session = ChampionshipSession::new(flow);
        session.camera_x = WORLD_CHAMPIONSHIP_CAMERA_START_X + 500.0;

        assert!(session.enter_with_skills([1500.0; 3], 500.0));
        assert_eq!(session.camera_x, WORLD_CHAMPIONSHIP_CAMERA_START_X);
    }
}

#[cfg(test)]
mod tests {
    use super::RaceSession;
    use crate::app::race_settlement::RaceResultView;
    use duck_life_desktop::{
        game_flow::{GameScreen, RaceCourse},
        race::{RaceRacerId, RaceResultText, RaceSimulation},
        race_amateur::{AmateurEvent, AmateurRace},
        race_expert::{ExpertCourse, ExpertRace},
    };

    #[test]
    fn course_session_matches_only_its_event_screen() {
        let race =
            RaceSimulation::for_course(RaceCourse::NaturalWorld, [0.0; 3], [0.5; 3]).unwrap();
        let session = RaceSession::CourseActive(race);
        assert!(session.matches_screen(GameScreen::RaceEvent(RaceCourse::NaturalWorld)));
        assert!(!session.matches_screen(GameScreen::RaceEvent(RaceCourse::GreenValley)));
        assert!(!session.matches_screen(GameScreen::RaceResults(RaceCourse::NaturalWorld)));
    }

    #[test]
    fn course_result_session_matches_only_its_results_screen() {
        let result = RaceResultView {
            course: RaceCourse::NaturalWorld,
            text: RaceResultText {
                position: "You came first!",
                details: String::new(),
            },
            placements: [
                RaceRacerId::Player,
                RaceRacerId::RivalOne,
                RaceRacerId::RivalTwo,
                RaceRacerId::RivalThree,
            ],
        };
        let session = RaceSession::CourseResults(result);
        assert!(session.matches_screen(GameScreen::RaceResults(RaceCourse::NaturalWorld)));
        assert!(!session.matches_screen(GameScreen::RaceResults(RaceCourse::GreenValley)));
        assert!(!session.matches_screen(GameScreen::RaceEvent(RaceCourse::NaturalWorld)));
    }

    #[test]
    fn amateur_session_matches_only_its_event_screen() {
        let event = AmateurEvent::BanisterClimb;
        let session = RaceSession::AmateurActive(AmateurRace::new(event, [0.0; 3], [0.5; 3]));
        assert!(session.matches_screen(GameScreen::AmateurRaceEvent(event)));
        assert!(!session.matches_screen(GameScreen::AmateurRaceEvent(AmateurEvent::SwimmingPool)));
        assert!(!session.matches_screen(GameScreen::RaceEvent(RaceCourse::GreenValley)));
    }

    #[test]
    fn expert_session_matches_only_its_event_screen() {
        let course = ExpertCourse::UpTheVolcano;
        let session = RaceSession::ExpertActive(ExpertRace::new(course, [0.0; 3], [0.5; 3]));
        assert!(session.matches_screen(GameScreen::ExpertRaceEvent(course)));
        assert!(
            !session.matches_screen(GameScreen::ExpertRaceEvent(ExpertCourse::VolcanoChallenge))
        );
        assert!(!session.matches_screen(GameScreen::AmateurRaceEvent(AmateurEvent::BanisterClimb)));
    }
}
