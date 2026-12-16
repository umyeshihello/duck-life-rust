use duck_life_desktop::save_data::{AutosaveTimer, RuntimeData, SavedData, displayed_skill_level};
use std::{fs, path::PathBuf, process};

fn save_test_path(tag: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("save-test-{}-{tag}.dat", process::id()))
}

#[test]
fn hub_skill_labels_show_tens_level_not_raw_training_points() {
    assert_eq!(displayed_skill_level(0.0), 0);
    assert_eq!(displayed_skill_level(9.99), 0);
    assert_eq!(displayed_skill_level(10.0), 1);
    assert_eq!(displayed_skill_level(29.5), 2);
}

#[test]
fn fresh_shared_object_loads_game_defaults() {
    let data = SavedData::default();
    let game = data.load_hub();

    assert_eq!(game.levels, [0.0; 4]);
    assert_eq!(game.money, 0.0);
    assert_eq!(game.seed, 5.0);
    assert_eq!(game.skill, 0.0);
    assert_eq!(game.hat_unlocks, [0.0; 4]);
    assert_eq!(game.colour_unlocks, [0.0; 9]);
}

#[test]
fn frame_9_clamps_energy_to_500_and_other_skills_to_1500() {
    let mut runtime = RuntimeData::default();
    runtime.levels = [501.0, 1_501.0, 1_500.0, 1_499.0];

    runtime.clamp_hub_levels();

    assert_eq!(runtime.levels, [500.0, 1_500.0, 1_500.0, 1_499.0]);
}

#[test]
fn preloader_reproduces_the_original_hat_unlock_read_bug() {
    let mut data = SavedData::default();
    data.set("hat", 0.0);
    data.set("hat2", 1.0);
    data.set("hat3", 1.0);

    let preloader = data.load_preloader();
    let hub = data.load_hub();
    assert_eq!(preloader.hat_unlocks[0], 0.0);
    assert_eq!(preloader.hat_unlocks[1], 0.0);
    assert_eq!(hub.hat_unlocks[0], 1.0);
    assert_eq!(hub.hat_unlocks[1], 1.0);
}

#[test]
fn periodic_autosave_updates_core_fields_without_overwriting_unlock_flags() {
    let mut data = SavedData::default();
    data.set("colour2", 1.0);
    let mut game = RuntimeData::default();
    game.levels = [10.0, 20.0, 30.0, 40.0];
    game.seed = 8.0;
    game.skill = 2.0;
    game.money = 125.0;
    game.colour = 3.0;
    game.hat = 2.0;

    data.autosave(&game);

    assert_eq!(data.get("runlvl"), Some(20.0));
    assert_eq!(data.get("flylvl"), Some(30.0));
    assert_eq!(data.get("money"), Some(125.0));
    assert_eq!(data.get("colour2"), Some(1.0));
}

#[test]
fn reset_restores_all_twenty_two_persisted_fields() {
    let mut data = SavedData::default();
    data.set("money", 999.0);
    data.set("runlvl", 400.0);
    data.set("hat5", 1.0);
    data.set("colour10", 1.0);

    data.reset();

    assert_eq!(data.load_hub(), RuntimeData::default());
    assert_eq!(data.field_count(), 22);
}

#[test]
fn autosave_timer_flushes_after_the_frame_9_clip_load_delay_then_every_100_frames() {
    let mut timer = AutosaveTimer::new();
    for _ in 0..99 {
        assert!(!timer.tick());
    }
    assert!(timer.tick());
    for _ in 0..99 {
        assert!(!timer.tick());
    }
    assert!(timer.tick());
}

#[test]
fn missing_save_file_loads_fresh_defaults() {
    let path = save_test_path("missing");
    let _ = fs::remove_file(&path);
    let loaded = SavedData::load_file(&path).unwrap();
    assert_eq!(loaded.field_count(), 0);
    assert_eq!(loaded.load_hub(), RuntimeData::default());
}

#[test]
fn all_persisted_values_round_trip_through_native_save_file() {
    let path = save_test_path("round-trip");
    let mut data = SavedData::default();
    data.reset();
    data.set("runlvl", 123.5);
    data.set("money", 202.0);
    data.set("colour10", 1.0);
    data.set("hat4", 1.0);

    data.flush_to_file(&path).unwrap();
    let loaded = SavedData::load_file(&path).unwrap();

    assert_eq!(loaded.field_count(), 22);
    assert_eq!(loaded.get("runlvl"), Some(123.5));
    assert_eq!(loaded.get("money"), Some(202.0));
    assert_eq!(loaded.load_hub().colour_unlocks[8], 1.0);
    assert_eq!(loaded.load_hub().hat_unlocks[2], 1.0);
    fs::remove_file(path).unwrap();
}

#[test]
fn race_colour_prize_adds_fifty_coins_and_unlocks_only_once() {
    let mut runtime = RuntimeData::default();
    runtime.money = 5.0;
    assert!(runtime.award_race_colour(3));
    assert_eq!(runtime.money, 55.0);
    assert_eq!(runtime.colour_unlocks[1], 1.0);

    assert!(!runtime.award_race_colour(3));
    assert_eq!(runtime.money, 55.0);
    assert_eq!(runtime.colour_unlocks[1], 1.0);
}

#[test]
fn race_prize_flag_is_flushed_with_the_award_not_lost_on_autosave() {
    let path = save_test_path("race-prize");
    let mut saved = SavedData::default();
    let mut runtime = RuntimeData::default();

    assert!(saved.award_race_colour(&mut runtime, 3));
    saved.autosave(&runtime);
    saved.flush_to_file(&path).unwrap();
    let loaded = SavedData::load_file(&path).unwrap();

    assert_eq!(loaded.get("money"), Some(50.0));
    assert_eq!(loaded.get("colour3"), Some(1.0));
    assert_eq!(loaded.load_hub().colour_unlocks[1], 1.0);
    fs::remove_file(path).unwrap();
}
