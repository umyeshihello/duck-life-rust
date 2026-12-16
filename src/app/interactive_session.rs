use super::{
    race_session::RaceSession,
    training_session::{TrainingResult, TrainingSession},
};
use duck_life_desktop::game_flow::{GameScreen, TrainingKind};

pub(super) enum InteractiveSession {
    Training(TrainingSession),
    Race(RaceSession),
}

impl InteractiveSession {
    pub(super) fn matches_screen(&self, screen: GameScreen) -> bool {
        match self {
            Self::Training(training) => match training {
                TrainingSession::StartingFlying(_) => {
                    screen == GameScreen::TrainingInstructions(TrainingKind::Flying)
                }
                TrainingSession::Active(active) => {
                    screen == GameScreen::TrainingActive(active.kind)
                }
                TrainingSession::Results(result) => {
                    let kind = training_result_kind(*result);
                    screen == GameScreen::TrainingResults(kind)
                        || screen == GameScreen::TrainingInstructions(kind)
                }
            },
            Self::Race(race) => race.matches_screen(screen),
        }
    }

    pub(super) fn training(&self) -> Option<&TrainingSession> {
        match self {
            Self::Training(training) => Some(training),
            Self::Race(_) => None,
        }
    }

    pub(super) fn training_mut(&mut self) -> Option<&mut TrainingSession> {
        match self {
            Self::Training(training) => Some(training),
            Self::Race(_) => None,
        }
    }

    pub(super) fn race(&self) -> Option<&RaceSession> {
        match self {
            Self::Training(_) => None,
            Self::Race(race) => Some(race),
        }
    }

    pub(super) fn race_mut(&mut self) -> Option<&mut RaceSession> {
        match self {
            Self::Training(_) => None,
            Self::Race(race) => Some(race),
        }
    }
}

fn training_result_kind(result: TrainingResult) -> TrainingKind {
    match result {
        TrainingResult::Flying(_) => TrainingKind::Flying,
        TrainingResult::Running(_) => TrainingKind::Running,
        TrainingResult::Swimming(_) => TrainingKind::Swimming,
    }
}

#[cfg(test)]
mod tests {
    use super::super::training_session::{FlyingOutcome, TrainingResult, TrainingSession};
    use super::InteractiveSession;
    use duck_life_desktop::game_flow::{GameScreen, RaceCourse, TrainingKind};

    #[test]
    fn flying_start_session_matches_only_flying_instructions() {
        let session = InteractiveSession::Training(TrainingSession::starting_flying());

        assert!(session.matches_screen(GameScreen::TrainingInstructions(TrainingKind::Flying)));
        assert!(!session.matches_screen(GameScreen::TrainingActive(TrainingKind::Flying)));
        assert!(!session.matches_screen(GameScreen::TrainingInstructions(TrainingKind::Running)));
        assert!(!session.matches_screen(GameScreen::RaceEvent(RaceCourse::GreenValley)));
    }

    #[test]
    fn flying_results_remain_owned_through_retry_instructions() {
        let session = InteractiveSession::Training(TrainingSession::Results(
            TrainingResult::Flying(FlyingOutcome {
                distance: 12,
                experience: 3,
                collected_coins: 1,
                total_coins: 4,
                fly_level: 20.0,
            }),
        ));

        assert!(session.matches_screen(GameScreen::TrainingResults(TrainingKind::Flying)));
        assert!(session.matches_screen(GameScreen::TrainingInstructions(TrainingKind::Flying)));
        assert!(!session.matches_screen(GameScreen::TrainingResults(TrainingKind::Running)));
    }
}
