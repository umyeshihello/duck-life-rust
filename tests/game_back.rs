use duck_life_desktop::game_flow::{Action, GameFlow, GameScreen, TrainingKind};

#[test]
fn training_instruction_back_returns_to_farm_hub() {
    let mut flow = GameFlow::new();
    flow.apply(Action::Play);
    flow.apply(Action::SkipStory);
    flow.apply(Action::StartTraining(TrainingKind::Flying));

    assert!(flow.apply(Action::Back));
    assert_eq!(flow.screen(), GameScreen::FarmHub);
}
