use duck_life_desktop::{
    game_flow::{
        Action, GameFlow, GameScreen, RUNNING_RESULT_LAYOUT, RaceCourse, RaceTier, TrainingKind,
        hub_action_at, race_event_action_at, race_event_action_at_for_course,
        race_result_icon_texture_origin, race_results_action_at, race_selection_action_at,
        race_tier_selection_action_at, training_instruction_action, training_result_action_at,
        training_result_y_offset, world_championship_crown_action_at,
        world_championship_event_action_at, world_championship_finished_action_at,
        world_championship_gate_action_at, world_championship_results_action_at,
        world_championship_timeout_action_at, wrap_text_by_measure,
    },
    race_amateur::AmateurEvent,
    race_expert::ExpertCourse,
    save_data::RuntimeData,
};

#[test]
fn championship_gate_next_starts_the_frame_52_race() {
    assert_eq!(
        world_championship_gate_action_at(480.0, 445.0),
        Some(Action::StartWorldChampionship)
    );

    let mut flow = GameFlow::new();
    flow.apply(Action::Play);
    flow.apply(Action::SkipStory);
    flow.apply(Action::EnterRace);
    assert!(flow.apply(Action::SelectRaceTier(RaceTier::WorldChampionship)));
    assert_eq!(flow.screen().timeline_frame(), 49);
    assert!(flow.apply(Action::StartWorldChampionship));
    assert_eq!(flow.screen().timeline_frame(), 52);
}

#[test]
fn championship_screen_buttons_match_source_gate_result_and_endgame_bounds() {
    assert_eq!(
        world_championship_event_action_at(570.0, 450.0),
        Some(Action::ExitRace)
    );
    assert_eq!(
        world_championship_results_action_at(160.0, 445.0),
        Some(Action::ContinueWorldChampionship)
    );
    assert_eq!(
        world_championship_finished_action_at(480.0, 445.0),
        Some(Action::AdvanceWorldChampionship)
    );
    assert_eq!(
        world_championship_crown_action_at(160.0, 445.0),
        Some(Action::LeaveWorldChampionship { equip_crown: false })
    );
    assert_eq!(
        world_championship_crown_action_at(480.0, 445.0),
        Some(Action::LeaveWorldChampionship { equip_crown: true })
    );
    assert_eq!(
        world_championship_timeout_action_at(90.0, 445.0),
        Some(Action::ExitRace)
    );
}

#[test]
fn championship_winner_visits_frames_53_54_55_then_returns_to_farm() {
    let mut flow = GameFlow::new();
    flow.apply(Action::Play);
    flow.apply(Action::SkipStory);
    flow.apply(Action::EnterRace);
    flow.apply(Action::SelectRaceTier(RaceTier::WorldChampionship));
    flow.apply(Action::StartWorldChampionship);

    assert!(flow.apply(Action::FinishWorldChampionship));
    assert_eq!(flow.screen(), GameScreen::WorldChampionshipResults);
    assert_eq!(flow.screen().timeline_frame(), 53);
    assert!(flow.apply(Action::ContinueWorldChampionship));
    assert_eq!(flow.screen(), GameScreen::WorldChampionshipGameFinished);
    assert_eq!(flow.screen().timeline_frame(), 54);
    assert!(flow.apply(Action::AdvanceWorldChampionship));
    assert_eq!(flow.screen(), GameScreen::WorldChampionshipCrownUnlocked);
    assert_eq!(flow.screen().timeline_frame(), 55);
    assert!(flow.apply(Action::LeaveWorldChampionship { equip_crown: true }));
    assert_eq!(flow.screen(), GameScreen::FarmHub);
}

#[test]
fn farm_hub_hitboxes_match_original_controls() {
    // Coordinates are in the native 640x480 stage, excluding Ruffle's 24px toolbar.
    assert_eq!(hub_action_at(325.0, 24.0), Some(Action::EnterRace));
    assert_eq!(
        hub_action_at(325.0, 58.0),
        Some(Action::StartTraining(TrainingKind::Running))
    );
    assert_eq!(
        hub_action_at(325.0, 92.0),
        Some(Action::StartTraining(TrainingKind::Flying))
    );
    assert_eq!(
        hub_action_at(325.0, 127.0),
        Some(Action::StartTraining(TrainingKind::Swimming))
    );
    assert_eq!(hub_action_at(420.0, 40.0), Some(Action::OpenShop));
    assert_eq!(hub_action_at(420.0, 110.0), Some(Action::OpenSettings));
    assert_eq!(hub_action_at(584.0, 125.0), Some(Action::OpenStats));
    assert_eq!(hub_action_at(250.0, 24.0), None);
}

#[test]
fn training_instruction_begin_is_space_only() {
    assert_eq!(training_instruction_action(true), Some(Action::Begin));
    assert_eq!(training_instruction_action(false), None);
}

#[test]
fn training_result_buttons_map_to_retry_and_menu() {
    assert_eq!(
        training_result_action_at(160.0, 380.0),
        Some(Action::RetryTraining)
    );
    assert_eq!(
        training_result_action_at(480.0, 380.0),
        Some(Action::Continue)
    );
    assert_eq!(training_result_action_at(320.0, 300.0), None);
}

#[test]
fn each_screen_maps_to_its_exported_root_timeline_reference_frame() {
    assert_eq!(GameScreen::Title.timeline_frame(), 3);
    assert_eq!(GameScreen::Story { page: 1 }.timeline_frame(), 4);
    assert_eq!(GameScreen::Story { page: 5 }.timeline_frame(), 8);
    assert_eq!(GameScreen::FarmHub.timeline_frame(), 9);
    assert_eq!(GameScreen::Shop.timeline_frame(), 10);
    assert_eq!(GameScreen::Settings.timeline_frame(), 11);
    assert_eq!(GameScreen::Stats.timeline_frame(), 57);
    assert_eq!(
        GameScreen::TrainingInstructions(TrainingKind::Flying).timeline_frame(),
        12
    );
    assert_eq!(
        GameScreen::TrainingActive(TrainingKind::Flying).timeline_frame(),
        13
    );
    assert_eq!(
        GameScreen::TrainingResults(TrainingKind::Flying).timeline_frame(),
        14
    );
    assert_eq!(
        GameScreen::TrainingInstructions(TrainingKind::Running).timeline_frame(),
        15
    );
    assert_eq!(
        GameScreen::TrainingActive(TrainingKind::Running).timeline_frame(),
        16
    );
    assert_eq!(
        GameScreen::TrainingResults(TrainingKind::Running).timeline_frame(),
        17
    );
    assert_eq!(
        GameScreen::TrainingInstructions(TrainingKind::Swimming).timeline_frame(),
        18
    );
    assert_eq!(
        GameScreen::TrainingActive(TrainingKind::Swimming).timeline_frame(),
        19
    );
    assert_eq!(
        GameScreen::TrainingResults(TrainingKind::Swimming).timeline_frame(),
        20
    );
    assert_eq!(GameScreen::RaceSelection.timeline_frame(), 21);
}

#[test]
fn final_story_page_advances_to_the_farm_hub() {
    let mut flow = GameFlow::new();
    flow.apply(Action::Play);
    for _ in 0..4 {
        flow.apply(Action::NextStory);
    }
    assert_eq!(flow.screen(), GameScreen::Story { page: 5 });
    assert!(flow.apply(Action::NextStory));
    assert_eq!(flow.screen(), GameScreen::FarmHub);
}

#[test]
fn play_enters_story_and_skip_enters_farm_hub() {
    let mut flow = GameFlow::new();
    assert_eq!(flow.screen(), GameScreen::Title);

    assert!(flow.apply(Action::Play));
    assert!(matches!(flow.screen(), GameScreen::Story { .. }));
    assert!(flow.apply(Action::SkipStory));
    assert_eq!(flow.screen(), GameScreen::FarmHub);
}

#[test]
fn story_next_advances_without_skipping_directly_to_training() {
    let mut flow = GameFlow::new();
    flow.apply(Action::Play);
    let before = flow.screen();
    assert!(flow.apply(Action::NextStory));
    assert_ne!(flow.screen(), before);
    assert!(matches!(flow.screen(), GameScreen::Story { .. }));
}

#[test]
fn each_training_activity_has_instruction_active_and_result_states() {
    for kind in [
        TrainingKind::Flying,
        TrainingKind::Running,
        TrainingKind::Swimming,
    ] {
        let mut flow = GameFlow::new();
        flow.apply(Action::Play);
        flow.apply(Action::SkipStory);
        assert!(flow.apply(Action::StartTraining(kind)));
        assert_eq!(flow.screen(), GameScreen::TrainingInstructions(kind));
        assert!(flow.apply(Action::Begin));
        assert_eq!(flow.screen(), GameScreen::TrainingActive(kind));
        assert!(flow.apply(Action::FinishTraining));
        assert_eq!(flow.screen(), GameScreen::TrainingResults(kind));
        assert!(flow.apply(Action::RetryTraining));
        assert_eq!(flow.screen(), GameScreen::TrainingInstructions(kind));
        assert!(flow.apply(Action::Begin));
        assert_eq!(flow.screen(), GameScreen::TrainingActive(kind));
        assert!(flow.apply(Action::FinishTraining));
        assert!(flow.apply(Action::Continue));
        assert_eq!(flow.screen(), GameScreen::FarmHub);
    }
}

#[test]
fn farm_hub_navigation_opens_shop_settings_stats_and_race_selection() {
    for (action, expected) in [
        (Action::OpenShop, GameScreen::Shop),
        (Action::OpenSettings, GameScreen::Settings),
        (Action::OpenStats, GameScreen::Stats),
        (Action::EnterRace, GameScreen::RaceSelection),
    ] {
        let mut flow = GameFlow::new();
        flow.apply(Action::Play);
        flow.apply(Action::SkipStory);
        assert!(flow.apply(action));
        assert_eq!(flow.screen(), expected);
    }
}

#[test]
fn invalid_action_does_not_change_current_screen() {
    let mut flow = GameFlow::new();
    let before = flow.screen();
    assert!(!flow.apply(Action::Begin));
    assert_eq!(flow.screen(), before);
}

#[test]
fn training_result_layout_offsets_match_source_timeline_rows() {
    assert_eq!(training_result_y_offset(TrainingKind::Flying), 0);
    assert_eq!(training_result_y_offset(TrainingKind::Running), 0);
    assert_eq!(training_result_y_offset(TrainingKind::Swimming), 20);
}

#[test]
fn running_result_overlay_uses_frame_17_dynamic_field_positions() {
    assert_eq!(RUNNING_RESULT_LAYOUT.value_tops, [137, 176, 215, 255]);
    assert_eq!(RUNNING_RESULT_LAYOUT.value_baselines, [160, 199, 238, 278]);
    assert_eq!(RUNNING_RESULT_LAYOUT.level_value_rect, [570, 170, 20, 22]);
    assert_eq!(RUNNING_RESULT_LAYOUT.level_value_right, 584);
    assert_eq!(RUNNING_RESULT_LAYOUT.level_value_baseline, 188);
    assert_eq!(RUNNING_RESULT_LAYOUT.bar_rect, [417, 207, 176, 12]);
    assert_eq!(RUNNING_RESULT_LAYOUT.segment_y, 232);
}

#[test]
fn race_central_rows_select_source_tier_frames_and_menu_returns_to_hub() {
    let runtime = RuntimeData::default();
    assert_eq!(
        race_selection_action_at(160.0, 171.0, &runtime),
        Some(Action::SelectRaceTier(RaceTier::Beginner))
    );
    assert_eq!(
        race_selection_action_at(160.0, 241.0, &runtime),
        Some(Action::SelectRaceTier(RaceTier::Amateur))
    );
    assert_eq!(
        race_selection_action_at(160.0, 310.0, &runtime),
        Some(Action::SelectRaceTier(RaceTier::Expert))
    );
    assert_eq!(
        race_selection_action_at(100.0, 445.0, &runtime),
        Some(Action::Back)
    );

    for (tier, frame) in [
        (RaceTier::Beginner, 22),
        (RaceTier::Amateur, 31),
        (RaceTier::Expert, 40),
        (RaceTier::WorldChampionship, 49),
    ] {
        let mut flow = GameFlow::new();
        flow.apply(Action::Play);
        flow.apply(Action::SkipStory);
        flow.apply(Action::EnterRace);
        assert!(flow.apply(Action::SelectRaceTier(tier)));
        assert_eq!(flow.screen().timeline_frame(), frame);
        assert!(flow.apply(Action::Back));
        assert_eq!(flow.screen(), GameScreen::FarmHub);
    }
}

#[test]
fn world_championship_requires_all_source_unlock_flags_but_not_hat5() {
    let mut runtime = RuntimeData::default();
    assert_eq!(race_selection_action_at(160.0, 380.0, &runtime), None);

    runtime.colour_unlocks = [1.0; 9];
    runtime.hat_unlocks = [1.0, 1.0, 1.0, 0.0];
    assert_eq!(
        race_selection_action_at(160.0, 380.0, &runtime),
        Some(Action::SelectRaceTier(RaceTier::WorldChampionship))
    );
}

#[test]
fn beginner_gate_courses_enter_their_source_race_frames() {
    for (y, course, frame) in [
        (171.0, RaceCourse::GreenValley, 23),
        (241.0, RaceCourse::RockyCliff, 25),
        (310.0, RaceCourse::ShallowLake, 27),
        (380.0, RaceCourse::NaturalWorld, 29),
    ] {
        assert_eq!(
            race_tier_selection_action_at(RaceTier::Beginner, 160.0, y),
            Some(Action::SelectRaceCourse(course))
        );

        let mut flow = GameFlow::new();
        flow.apply(Action::Play);
        flow.apply(Action::SkipStory);
        flow.apply(Action::EnterRace);
        flow.apply(Action::SelectRaceTier(RaceTier::Beginner));
        assert!(flow.apply(Action::SelectRaceCourse(course)));
        assert_eq!(flow.screen().timeline_frame(), frame);
        assert!(flow.apply(Action::Back));
        assert_eq!(
            flow.screen(),
            GameScreen::RaceTierSelection(RaceTier::Beginner)
        );
    }

    assert_eq!(
        race_tier_selection_action_at(RaceTier::Beginner, 100.0, 445.0),
        Some(Action::Back)
    );
}

#[test]
fn amateur_gate_buttons_enter_each_source_event_and_result_frame() {
    for (y, event, event_frame, result_frame) in [
        (171.0, AmateurEvent::BanisterClimb, 32, 33),
        (241.0, AmateurEvent::LeapOfFaith, 34, 35),
        (310.0, AmateurEvent::SwimmingPool, 36, 37),
        (380.0, AmateurEvent::RooftopJumping, 38, 39),
    ] {
        assert_eq!(
            race_tier_selection_action_at(RaceTier::Amateur, 160.0, y),
            Some(Action::SelectAmateurEvent(event))
        );

        let mut flow = GameFlow::new();
        flow.apply(Action::Play);
        flow.apply(Action::SkipStory);
        flow.apply(Action::EnterRace);
        flow.apply(Action::SelectRaceTier(RaceTier::Amateur));
        assert!(flow.apply(Action::SelectAmateurEvent(event)));
        assert_eq!(flow.screen(), GameScreen::AmateurRaceEvent(event));
        assert_eq!(flow.screen().timeline_frame(), event_frame);
        assert!(flow.apply(Action::FinishAmateurRace(event)));
        assert_eq!(flow.screen(), GameScreen::AmateurRaceResults(event));
        assert_eq!(flow.screen().timeline_frame(), result_frame);
        assert_eq!(race_results_action_at(90.0, 445.0), Some(Action::ExitRace));
        assert!(flow.apply(Action::ExitRace));
        assert_eq!(flow.screen(), GameScreen::FarmHub);
    }

    let mut flow = GameFlow::new();
    flow.apply(Action::Play);
    flow.apply(Action::SkipStory);
    flow.apply(Action::EnterRace);
    flow.apply(Action::SelectRaceTier(RaceTier::Amateur));
    assert!(flow.apply(Action::SelectAmateurEvent(AmateurEvent::BanisterClimb)));
    assert!(flow.apply(Action::Back));
    assert_eq!(
        flow.screen(),
        GameScreen::RaceTierSelection(RaceTier::Amateur)
    );
}

#[test]
fn green_valley_menu_button_exits_to_the_farm_hub() {
    assert_eq!(race_event_action_at(570.0, 450.0), Some(Action::ExitRace));
    assert_eq!(race_event_action_at(200.0, 450.0), None);

    let mut flow = GameFlow::new();
    flow.apply(Action::Play);
    flow.apply(Action::SkipStory);
    flow.apply(Action::EnterRace);
    flow.apply(Action::SelectRaceTier(RaceTier::Beginner));
    flow.apply(Action::SelectRaceCourse(RaceCourse::GreenValley));
    assert!(flow.apply(Action::ExitRace));
    assert_eq!(flow.screen(), GameScreen::FarmHub);
}

#[test]
fn rocky_cliff_finish_action_opens_frame_26_results_and_menu_returns_home() {
    let mut flow = GameFlow::new();
    flow.apply(Action::Play);
    flow.apply(Action::SkipStory);
    flow.apply(Action::EnterRace);
    flow.apply(Action::SelectRaceTier(RaceTier::Beginner));
    flow.apply(Action::SelectRaceCourse(RaceCourse::RockyCliff));
    assert!(flow.apply(Action::FinishRace(RaceCourse::RockyCliff)));
    assert_eq!(
        flow.screen(),
        GameScreen::RaceResults(RaceCourse::RockyCliff)
    );
    assert_eq!(flow.screen().timeline_frame(), 26);
    assert_eq!(race_results_action_at(90.0, 445.0), Some(Action::ExitRace));
    assert!(flow.apply(Action::ExitRace));
    assert_eq!(flow.screen(), GameScreen::FarmHub);
}

#[test]
fn race_result_icon_origins_compensate_for_exported_symbol_crop() {
    assert_eq!(race_result_icon_texture_origin(0), Some((17.0, 130.0)));
    assert_eq!(race_result_icon_texture_origin(1), Some((16.0, 199.0)));
    assert_eq!(race_result_icon_texture_origin(2), Some((17.0, 267.0)));
    assert_eq!(race_result_icon_texture_origin(3), Some((16.0, 336.0)));
    assert_eq!(race_result_icon_texture_origin(4), None);
}

#[test]
fn source_result_copy_wraps_at_pixel_width_without_losing_words() {
    let wrapped = wrap_text_by_measure("you win fifty coins", 9.0, |text| text.len() as f32);
    assert_eq!(wrapped, ["you win", "fifty", "coins"]);
}

#[test]
fn shallow_lake_menu_hitbox_matches_source_frame27_placement() {
    assert_eq!(
        race_event_action_at_for_course(RaceCourse::ShallowLake, 455.0, 450.0),
        Some(Action::ExitRace)
    );
    assert_eq!(
        race_event_action_at_for_course(RaceCourse::ShallowLake, 570.0, 450.0),
        None
    );
    assert_eq!(
        race_event_action_at_for_course(RaceCourse::RockyCliff, 570.0, 450.0),
        Some(Action::ExitRace)
    );
}

#[test]
fn expert_gate_enters_up_the_volcano_results_and_returns_home() {
    let course = ExpertCourse::UpTheVolcano;
    assert_eq!(
        race_tier_selection_action_at(RaceTier::Expert, 160.0, 171.0),
        Some(Action::SelectExpertEvent(course))
    );

    let mut flow = GameFlow::new();
    flow.apply(Action::Play);
    flow.apply(Action::SkipStory);
    flow.apply(Action::EnterRace);
    flow.apply(Action::SelectRaceTier(RaceTier::Expert));
    assert!(flow.apply(Action::SelectExpertEvent(course)));
    assert_eq!(flow.screen(), GameScreen::ExpertRaceEvent(course));
    assert_eq!(flow.screen().timeline_frame(), 41);
    assert!(flow.apply(Action::FinishExpertRace(course)));
    assert_eq!(flow.screen(), GameScreen::ExpertRaceResults(course));
    assert_eq!(flow.screen().timeline_frame(), 42);
    assert_eq!(race_results_action_at(90.0, 445.0), Some(Action::ExitRace));
    assert!(flow.apply(Action::ExitRace));
    assert_eq!(flow.screen(), GameScreen::FarmHub);
}

#[test]
fn expert_gate_routes_over_the_volcano_to_its_own_root_frames() {
    let course = ExpertCourse::OverTheVolcano;
    assert_eq!(
        race_tier_selection_action_at(RaceTier::Expert, 160.0, 241.0),
        Some(Action::SelectExpertEvent(course))
    );

    let mut flow = GameFlow::new();
    flow.apply(Action::Play);
    flow.apply(Action::SkipStory);
    flow.apply(Action::EnterRace);
    flow.apply(Action::SelectRaceTier(RaceTier::Expert));
    assert!(flow.apply(Action::SelectExpertEvent(course)));
    assert_eq!(flow.screen(), GameScreen::ExpertRaceEvent(course));
    assert_eq!(flow.screen().timeline_frame(), 43);
    assert!(flow.apply(Action::FinishExpertRace(course)));
    assert_eq!(flow.screen(), GameScreen::ExpertRaceResults(course));
    assert_eq!(flow.screen().timeline_frame(), 44);
}

#[test]
fn expert_gate_routes_across_the_river_to_its_own_root_frames() {
    let course = ExpertCourse::AcrossTheRiver;
    assert_eq!(
        race_tier_selection_action_at(RaceTier::Expert, 160.0, 310.0),
        Some(Action::SelectExpertEvent(course))
    );

    let mut flow = GameFlow::new();
    flow.apply(Action::Play);
    flow.apply(Action::SkipStory);
    flow.apply(Action::EnterRace);
    flow.apply(Action::SelectRaceTier(RaceTier::Expert));
    assert!(flow.apply(Action::SelectExpertEvent(course)));
    assert_eq!(flow.screen(), GameScreen::ExpertRaceEvent(course));
    assert_eq!(flow.screen().timeline_frame(), 45);
    assert!(flow.apply(Action::FinishExpertRace(course)));
    assert_eq!(flow.screen(), GameScreen::ExpertRaceResults(course));
    assert_eq!(flow.screen().timeline_frame(), 46);
}

#[test]
fn expert_gate_routes_volcano_challenge_to_its_own_root_frames() {
    let course = ExpertCourse::VolcanoChallenge;
    assert_eq!(
        race_tier_selection_action_at(RaceTier::Expert, 160.0, 380.0),
        Some(Action::SelectExpertEvent(course))
    );

    let mut flow = GameFlow::new();
    flow.apply(Action::Play);
    flow.apply(Action::SkipStory);
    flow.apply(Action::EnterRace);
    flow.apply(Action::SelectRaceTier(RaceTier::Expert));
    assert!(flow.apply(Action::SelectExpertEvent(course)));
    assert_eq!(flow.screen(), GameScreen::ExpertRaceEvent(course));
    assert_eq!(flow.screen().timeline_frame(), 47);
    assert!(flow.apply(Action::FinishExpertRace(course)));
    assert_eq!(flow.screen(), GameScreen::ExpertRaceResults(course));
    assert_eq!(flow.screen().timeline_frame(), 48);
}
