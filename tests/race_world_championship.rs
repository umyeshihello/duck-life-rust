#[allow(dead_code)]
#[path = "../src/race_world_championship.rs"]
mod race_world_championship;

use duck_life_desktop::save_data::{RuntimeData, SavedData};
use race_world_championship::{
    CHAMPIONSHIP_COIN_PRIZE, CHAMPIONSHIP_RIVAL_LEVEL, ChampionshipEntrant, ChampionshipMode,
    ChampionshipScreen, ChampionshipUnlocks, RACE_GO_FRAME, RESULTS_AUTO_ADVANCE_FRAME,
    RaceContacts, WorldChampionshipFlow, WorldChampionshipRace, WorldChampionshipResult,
    WorldChampionshipSave, result_from_finish,
};

fn unlocked() -> ChampionshipUnlocks {
    ChampionshipUnlocks {
        colour_unlocks: [1.0; 9],
        hat_unlocks: [1.0, 1.0, 1.0, 0.0],
    }
}

#[test]
fn source_placements_define_world_championship_start_and_finish_world_coordinates() {
    let race = WorldChampionshipRace::new([1500.0; 3], 500.0);
    assert_eq!(
        race.racer(ChampionshipEntrant::Player)
            .unwrap()
            .world_position(),
        (-2804.0, 413.9)
    );
    assert_eq!(
        race.racer(ChampionshipEntrant::Rival)
            .unwrap()
            .world_position(),
        (-2804.0, 351.25)
    );
    assert_eq!(race_world_championship::WORLD_CHAMPIONSHIP_FINISH_X, 5122.0);
    assert_eq!(
        race_world_championship::WORLD_CHAMPIONSHIP_TERRAIN_INSTANCE_ORIGIN,
        (326.75, 284.1)
    );
    assert_eq!(
        race_world_championship::WORLD_CHAMPIONSHIP_TERRAIN_RASTER_ORIGIN,
        (-2848.5, 88.2)
    );
    assert_eq!(
        race_world_championship::WORLD_CHAMPIONSHIP_RAMP_INSTANCE_ORIGIN,
        (-175.0, 214.0)
    );
    assert_eq!(
        race_world_championship::WORLD_CHAMPIONSHIP_RAMP_RASTER_ORIGIN,
        (-195.0, 9.0)
    );
    assert_eq!(
        race_world_championship::WORLD_CHAMPIONSHIP_WATER_INSTANCE_ORIGIN,
        (-309.75, -163.95)
    );
    assert_eq!(
        race_world_championship::WORLD_CHAMPIONSHIP_WATER_RASTER_ORIGIN,
        (-794.35, -198.95)
    );
    assert_eq!(
        race_world_championship::WORLD_CHAMPIONSHIP_SECOND_WATER_INSTANCE_ORIGIN,
        (4859.0, 245.0)
    );
    assert_eq!(
        race_world_championship::WORLD_CHAMPIONSHIP_SECOND_WATER_RASTER_ORIGIN,
        (4388.25, 225.0)
    );
    assert_eq!(
        race_world_championship::WORLD_CHAMPIONSHIP_JUMP_SENSOR_INSTANCE_ORIGIN,
        (-224.0, 64.0)
    );
    assert_eq!(
        race_world_championship::WORLD_CHAMPIONSHIP_JUMP_SENSOR_SCALE_X,
        1.2295379638671875
    );
    assert_eq!(
        race_world_championship::WORLD_CHAMPIONSHIP_JUMP_SENSOR_LOCAL_BOUNDS,
        (-21.95, -22.65, 24.4, 22.65)
    );
}

#[test]
fn frame_52_instances_follow_global_placeobject_creation_order_not_depth_order() {
    assert_eq!(
        race_world_championship::WORLD_CHAMPIONSHIP_ROOT_OBJECT_CREATION_ORDER,
        [628, 626, 622, 622, 632, 602, 634, 766, 768, 770, 639, 604]
    );
}

#[test]
fn crown_unlock_persists_hat5_without_crediting_the_displayed_coin_prize() {
    let path = std::env::temp_dir().join(format!(
        "duck-life-world-championship-{}.sav",
        std::process::id()
    ));
    let mut saved = SavedData::default();
    saved.set("money", 25.0);
    let mut runtime = RuntimeData {
        money: 25.0,
        ..RuntimeData::default()
    };

    assert!(saved.unlock_world_championship_crown(&mut runtime));
    assert_eq!(runtime.hat_unlocks[3], 1.0);
    assert_eq!(runtime.money, 25.0);
    assert_eq!(saved.get("hat5"), Some(1.0));
    assert_eq!(saved.get("money"), Some(25.0));
    saved.flush_to_file(&path).unwrap();

    let reloaded = SavedData::load_file(&path).unwrap();
    let reloaded_runtime = reloaded.load_hub();
    assert_eq!(reloaded_runtime.hat_unlocks[3], 1.0);
    assert_eq!(reloaded_runtime.money, 25.0);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn endgame_screen_copy_and_frame_ids_match_the_exported_timeline() {
    use race_world_championship::{
        CROWN_UNLOCKED_COPY, CROWN_UNLOCKED_TITLE, GAME_FINISHED_COPY, GAME_FINISHED_TITLE,
        RACE_OVER_COPY, RACE_OVER_TITLE,
    };
    assert_eq!(GAME_FINISHED_TITLE, "GAME FINISHED");
    assert_eq!(
        GAME_FINISHED_COPY,
        "Yes, thats it. No more duck races for you, but you can still play the training games if you want. Or, you can start again with a new duck by pressing Clear on the settings menu. Game by Simon. Check out incision.org.uk!"
    );
    assert_eq!(CROWN_UNLOCKED_TITLE, "Crown Unlocked!");
    assert_eq!(CROWN_UNLOCKED_COPY, "For the king of ducks");
    assert_eq!(RACE_OVER_TITLE, "Race Over");
    assert_eq!(RACE_OVER_COPY, "You ran out of energy!");
    assert_eq!(ChampionshipScreen::GameFinished.timeline_frame(), 54);
    assert_eq!(ChampionshipScreen::CrownUnlocked.timeline_frame(), 55);
    assert_eq!(ChampionshipScreen::RaceOver.timeline_frame(), 56);
}

#[test]
fn gate_requires_every_colour_and_hats_two_through_four_but_not_hat_five() {
    let mut flags = unlocked();
    assert!(flags.world_championship_unlocked());

    for index in 0..flags.colour_unlocks.len() {
        flags.colour_unlocks[index] = 0.999;
        assert!(!flags.world_championship_unlocked());
        flags.colour_unlocks[index] = 1.0;
    }
    for index in 0..3 {
        flags.hat_unlocks[index] = 0.0;
        assert!(!flags.world_championship_unlocked());
        flags.hat_unlocks[index] = 1.0;
    }
    flags.hat_unlocks[3] = 0.0;
    assert!(flags.world_championship_unlocked());
}

#[test]
fn source_gate_routes_root_21_to_49_then_button_to_event_52() {
    let mut flow = WorldChampionshipFlow::new(WorldChampionshipSave::default(), 0.0);
    assert_eq!(flow.screen(), ChampionshipScreen::RaceCentral);
    assert!(!flow.select_world_championship_gate(&ChampionshipUnlocks::default()));
    assert_eq!(flow.screen().timeline_frame(), 21);

    assert!(flow.select_world_championship_gate(&unlocked()));
    assert_eq!(flow.screen(), ChampionshipScreen::Gate);
    assert_eq!(flow.screen().timeline_frame(), 49);
    assert!(flow.enter_championship());
    assert_eq!(flow.screen(), ChampionshipScreen::Race);
    assert_eq!(flow.screen().timeline_frame(), 52);
    assert!(flow.exit_to_farm_hub());
    assert_eq!(flow.screen(), ChampionshipScreen::FarmHub);
}

#[test]
fn frame_52_uses_two_entrants_source_rival_level_and_frame_150_go() {
    let mut race = WorldChampionshipRace::new([1500.0, 1200.0, 900.0], 0.0);
    assert_eq!(
        race.entrants(),
        [ChampionshipEntrant::Player, ChampionshipEntrant::Rival]
    );
    assert_eq!(
        race.racer(ChampionshipEntrant::Rival).unwrap().run_level(),
        CHAMPIONSHIP_RIVAL_LEVEL
    );
    assert_eq!(
        race.racer(ChampionshipEntrant::Player)
            .unwrap()
            .initial_delay(),
        5.0
    );
    assert_eq!(race.countdown_frame(), 1);

    for _ in 0..usize::from(RACE_GO_FRAME - 2) {
        race.tick();
    }
    assert_eq!(race.countdown_frame(), RACE_GO_FRAME - 1);
    assert!(!race.go());
    race.tick();
    assert_eq!(race.countdown_frame(), RACE_GO_FRAME);
    assert!(race.go());
}

#[test]
fn source_run_delay_cycle_and_mode_steps_match_frame_52_scripts() {
    let mut race = WorldChampionshipRace::new([1500.0, 300.0, 200.0], 0.0);
    for _ in 0..usize::from(RACE_GO_FRAME - 1) {
        race.tick();
    }
    let player = ChampionshipEntrant::Player;
    for _ in 0..5 {
        race.tick();
    }
    assert_eq!(race.racer(player).unwrap().animation_frame(), 2);
    assert_eq!(race.racer(player).unwrap().delay(), 2.5);

    race.tick();
    assert_eq!(race.racer(player).unwrap().distance(), 5.0);
    assert_eq!(race.racer(player).unwrap().animation_frame(), 3);

    let mut swimming = [RaceContacts::default(); 2];
    swimming[0].water_hit = true;
    race.tick_with_contacts(swimming);
    assert_eq!(
        race.racer(player).unwrap().mode(),
        ChampionshipMode::Swimming
    );
    assert_eq!(race.racer(player).unwrap().animation_frame(), 4);
    assert!((race.racer(player).unwrap().distance() - 10.0).abs() < 1e-9);
    race.tick();
    assert_eq!(race.racer(player).unwrap().animation_frame(), 31);
    assert!((race.racer(player).unwrap().distance() - 12.0).abs() < 1e-9);
}

#[test]
fn jump_sensor_flight_landing_and_swim_exit_follow_source_modes() {
    let mut race = WorldChampionshipRace::new([1000.0, 1000.0, 200.0], 3.0);
    for _ in 0..usize::from(RACE_GO_FRAME - 1) {
        race.tick();
    }
    let player = ChampionshipEntrant::Player;
    for _ in 0..15 {
        race.tick();
    }
    let before_jump_y = race.racer(player).unwrap().vertical_offset();
    let mut jump = [RaceContacts::default(); 2];
    jump[0].jump_sensor = true;
    race.tick_with_contacts(jump);
    assert_eq!(
        race.racer(player).unwrap().mode(),
        ChampionshipMode::Jumping
    );
    assert_eq!(race.racer(player).unwrap().animation_frame(), 13);
    assert_eq!(
        race.racer(player).unwrap().vertical_offset(),
        before_jump_y - 2.0
    );
    assert!(race.racer(player).unwrap().jump_sensor_used());

    for _ in 0..10 {
        race.tick();
    }
    assert_eq!(race.racer(player).unwrap().mode(), ChampionshipMode::Flying);
    assert_eq!(race.racer(player).unwrap().animation_frame(), 23);

    let mut land = [RaceContacts::default(); 2];
    land[0].ground_hit = true;
    race.tick_with_contacts(land);
    assert_eq!(
        race.racer(player).unwrap().mode(),
        ChampionshipMode::Landing
    );

    for _ in 0..7 {
        race.tick();
    }
    assert_eq!(
        race.racer(player).unwrap().mode(),
        ChampionshipMode::Running
    );

    let mut swim = [RaceContacts::default(); 2];
    swim[0].water_hit = true;
    race.tick_with_contacts(swim);
    assert_eq!(
        race.racer(player).unwrap().mode(),
        ChampionshipMode::Swimming
    );
    let mut shore = [RaceContacts::default(); 2];
    shore[0].ground_hit = true;
    race.tick_with_contacts(shore);
    assert_eq!(
        race.racer(player).unwrap().mode(),
        ChampionshipMode::Running
    );
    assert_eq!(race.racer(player).unwrap().animation_frame(), 1);
}

#[test]
fn launch_ramp_uses_source_mode_two_before_the_frame_23_jump_displacement() {
    let mut race = WorldChampionshipRace::new([1000.0; 3], 3.0);
    for _ in 0..usize::from(RACE_GO_FRAME - 1) {
        race.tick();
    }
    let player = ChampionshipEntrant::Player;
    let mut ramp = [RaceContacts::default(); 2];
    ramp[0].jump_ramp = true;
    race.tick_with_contacts(ramp);
    assert_eq!(race.racer(player).unwrap().mode(), ChampionshipMode::Flying);
    assert_eq!(race.racer(player).unwrap().animation_frame(), 14);
    let before = race.racer(player).unwrap().distance();

    for _ in 0..9 {
        race.tick();
    }
    let racer = race.racer(player).unwrap();
    assert_eq!(racer.animation_frame(), 23);
    assert_eq!(racer.mode(), ChampionshipMode::Flying);
    assert!((racer.distance() - before - 70.0 - 9.0 * (20.0 + 1000.0) / 200.0).abs() < 1e-9);
}

#[test]
fn ramp_contact_precedes_jump_sensor_and_moves_the_chick_in_the_same_tick() {
    // Ruffle's measured forced-frame sweep orders Sprite634 before Sprite602,
    // then the player Sprite622 enterFrame handler.
    let mut race = WorldChampionshipRace::new([1500.0; 3], 500.0);
    for _ in 0..usize::from(RACE_GO_FRAME - 1) + 5 {
        race.tick();
    }
    let player = ChampionshipEntrant::Player;
    let racer_before = race.racer(player).unwrap();
    assert_eq!(racer_before.animation_frame(), 2);
    let distance_before = racer_before.distance();
    let y_before = racer_before.vertical_offset();

    let mut contacts = [RaceContacts::default(); 2];
    contacts[0].jump_ramp = true;
    contacts[0].jump_sensor = true;
    race.tick_with_contacts(contacts);

    let racer = race.racer(player).unwrap();
    assert_eq!(racer.mode(), ChampionshipMode::Flying);
    assert!(!racer.jump_sensor_used());
    assert!((racer.distance() - distance_before - 7.6).abs() < 1e-9);
    assert!((racer.vertical_offset() - y_before - 1.0).abs() < 1e-9);
}

#[test]
fn source_finish_order_only_advances_to_results_when_rival_is_second() {
    let mut race = WorldChampionshipRace::new([1000.0; 3], 5.0);
    for _ in 0..usize::from(RACE_GO_FRAME) {
        race.tick();
    }
    assert!(
        !race
            .observe_finish(ChampionshipEntrant::Player, false)
            .results_ready()
    );
    assert!(
        !race
            .observe_finish(ChampionshipEntrant::Player, true)
            .results_ready()
    );
    assert!(
        !race
            .observe_finish(ChampionshipEntrant::Player, true)
            .results_ready()
    );
    assert!(
        race.observe_finish(ChampionshipEntrant::Rival, true)
            .results_ready()
    );
    assert_eq!(
        race.finish_order().first(),
        Some(ChampionshipEntrant::Player)
    );
    assert_eq!(
        race.finish_order().second(),
        Some(ChampionshipEntrant::Rival)
    );
    assert!(race.finish_order().complete());
}

#[test]
fn losing_finish_waits_for_sprite_638_frame_388_before_showing_frame_53() {
    let mut flow = WorldChampionshipFlow::new(WorldChampionshipSave::default(), 0.0);
    flow.select_world_championship_gate(&unlocked());
    flow.enter_championship_with_skills([1500.0; 3], 0.0);
    for _ in 0..usize::from(RACE_GO_FRAME - 1) {
        flow.tick_race(RaceContacts::both_clear());
    }
    flow.observe_finish(ChampionshipEntrant::Rival, true);
    let second = flow.observe_finish(ChampionshipEntrant::Player, true);
    assert!(!second.results_ready());
    assert_eq!(flow.screen(), ChampionshipScreen::Race);

    for _ in 0..usize::from(RESULTS_AUTO_ADVANCE_FRAME - 2) {
        flow.tick_race(RaceContacts::both_clear());
    }
    assert_eq!(flow.screen(), ChampionshipScreen::Race);
    assert_eq!(
        flow.race().unwrap().result_animation_frame(),
        Some(RESULTS_AUTO_ADVANCE_FRAME - 1)
    );
    flow.tick_race(RaceContacts::both_clear());
    assert_eq!(flow.screen(), ChampionshipScreen::Results);
    assert_eq!(flow.result(), Some(WorldChampionshipResult::lost()));
}

#[test]
fn result_copy_and_rewards_preserve_the_source_text_and_uncredited_coin_claim() {
    let winner = result_from_finish(
        Some(ChampionshipEntrant::Player),
        Some(ChampionshipEntrant::Rival),
    )
    .unwrap();
    assert_eq!(winner, WorldChampionshipResult::champion());
    assert_eq!(winner.position(), "You came first!");
    assert_eq!(
        winner.details(),
        "You win 200,000 coins and have saved the farm! You are now champion of the world of racing ducks!"
    );
    assert_eq!(winner.displayed_coins(), CHAMPIONSHIP_COIN_PRIZE);
    assert_eq!(winner.credited_coins(), 0);

    let loser = result_from_finish(
        Some(ChampionshipEntrant::Rival),
        Some(ChampionshipEntrant::Player),
    )
    .unwrap();
    assert_eq!(loser.position(), "You came last!");
    assert_eq!(
        loser.details(),
        "So close yet so far. Train up your duck then come back and try again"
    );
}

#[test]
fn winner_flows_through_frames_54_and_55_unlocks_crown_and_returns_to_hub() {
    let save = WorldChampionshipSave {
        money: 25.0,
        hat5_unlock: 0.0,
        equipped_hat: 0.0,
    };
    let mut flow = WorldChampionshipFlow::new(save, 0.0);
    flow.select_world_championship_gate(&unlocked());
    flow.enter_championship();
    for _ in 0..usize::from(RACE_GO_FRAME) {
        flow.tick_race(RaceContacts::both_clear());
    }
    let mut finish = RaceContacts::both_clear();
    finish[0].finish_line = true;
    finish[1].finish_line = true;
    flow.tick_race(finish);

    assert_eq!(flow.screen(), ChampionshipScreen::Results);
    assert_eq!(flow.screen().timeline_frame(), 53);
    assert!(flow.press_result_button());
    assert_eq!(flow.screen(), ChampionshipScreen::GameFinished);
    assert_eq!(flow.screen().timeline_frame(), 54);
    assert_eq!(flow.save().money, 25.0);
    assert!(flow.advance_game_finished());
    assert_eq!(flow.screen(), ChampionshipScreen::CrownUnlocked);
    assert_eq!(flow.screen().timeline_frame(), 55);
    assert_eq!(flow.save().hat5_unlock, 1.0);
    assert_eq!(flow.save().equipped_hat, 0.0);
    assert!(flow.leave_crown_unlocked(true));
    assert_eq!(flow.screen(), ChampionshipScreen::FarmHub);
    assert_eq!(flow.screen().timeline_frame(), 9);
    assert_eq!(flow.save().equipped_hat, 5.0);
}

#[test]
fn prior_crown_skips_game_finished_frame_and_timeout_routes_to_race_over() {
    let mut flow = WorldChampionshipFlow::new(
        WorldChampionshipSave {
            money: 0.0,
            hat5_unlock: 1.0,
            equipped_hat: 0.0,
        },
        1.0,
    );
    flow.select_world_championship_gate(&unlocked());
    flow.enter_championship();
    for _ in 0..usize::from(RACE_GO_FRAME) {
        flow.tick_race(RaceContacts::both_clear());
    }
    flow.observe_finish(ChampionshipEntrant::Player, true);
    flow.observe_finish(ChampionshipEntrant::Rival, true);
    assert!(flow.press_result_button());
    assert_eq!(flow.screen(), ChampionshipScreen::FarmHub);

    let mut timeout = WorldChampionshipFlow::new(WorldChampionshipSave::default(), 0.0);
    timeout.select_world_championship_gate(&unlocked());
    timeout.enter_championship();
    for _ in 0..usize::from(RACE_GO_FRAME + 100) {
        timeout.tick_race(RaceContacts::both_clear());
    }
    assert_eq!(timeout.screen(), ChampionshipScreen::RaceOver);
    assert_eq!(timeout.screen().timeline_frame(), 56);
}
