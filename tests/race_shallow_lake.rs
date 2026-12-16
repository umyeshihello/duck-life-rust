pub use duck_life_desktop::{game_flow, race, save_data};

#[path = "../src/race_shallow_lake.rs"]
mod race_shallow_lake;

use game_flow::RaceCourse;
use race::{RaceRacerId, RaceTerrainMask, RacerMode, RacerPalette};
use race_shallow_lake::{
    LAKE_GO_FRAME, SHALLOW_LAKE_EVENT_FRAME, SHALLOW_LAKE_RESULT_FRAME, SHALLOW_LAKE_STAGE_SIZE,
    SHALLOW_LAKE_TICK_HZ, ShallowLakeRace,
};
use save_data::{RuntimeData, SavedData};

#[test]
fn frame_27_roster_uses_source_levels_placements_and_tints() {
    let race = ShallowLakeRace::new([35.0, 80.0, 15.0], [0.0, 0.5, 0.999]);
    let racers = race.racers();

    assert_eq!(SHALLOW_LAKE_EVENT_FRAME, 27);
    assert_eq!(SHALLOW_LAKE_RESULT_FRAME, 28);
    assert_eq!(SHALLOW_LAKE_TICK_HZ, 50);
    assert_eq!(SHALLOW_LAKE_STAGE_SIZE, (640, 480));
    assert_eq!(race.course(), RaceCourse::ShallowLake);
    assert_eq!(
        racers.map(|racer| racer.id),
        [
            RaceRacerId::RivalOne,
            RaceRacerId::RivalTwo,
            RaceRacerId::RivalThree,
            RaceRacerId::Player,
        ]
    );
    assert_eq!(
        racers.map(|racer| (racer.world_x, racer.world_y)),
        [
            (-24.0, 179.75),
            (-24.0, 242.3),
            (-24.0, 304.85),
            (-24.0, 367.4)
        ]
    );
    assert_eq!(
        racers.map(|racer| racer.palette),
        [
            RacerPalette::Green,
            RacerPalette::Pink,
            RacerPalette::Orange,
            RacerPalette::Yellow,
        ]
    );
    assert_eq!(
        racers.map(|racer| racer.ai_level),
        [Some(25.0), Some(75.0), Some(124.9), None]
    );
    assert_eq!(racers[0].run_level, 25.0);
    assert_eq!(racers[0].fly_level, 25.0);
    assert_eq!(racers[0].swim_level, 25.0);
    assert_eq!(
        [racers[1].source_scale, racers[2].source_scale],
        [0.890_914_9, 1.109_085_1]
    );
    assert_eq!(racers.map(|racer| racer.mode), [RacerMode::Running; 4]);
}

#[test]
fn countdown_sprite_stops_on_frame_150_then_releases_racers() {
    let mut race = ShallowLakeRace::new([0.0; 3], [0.5; 3]);
    assert_eq!(race.countdown_frame(), 1);
    assert_eq!(race.countdown_asset_frame(), Some(1));
    assert!(!race.go());

    for _ in 0..148 {
        race.tick();
    }
    assert_eq!(race.countdown_frame(), 149);
    assert!(!race.go());
    assert_eq!(race.racers()[3].world_x, -24.0);

    race.tick();
    assert_eq!(race.countdown_frame(), LAKE_GO_FRAME);
    assert!(race.go());
    assert_eq!(race.countdown_asset_frame(), None);
    assert_eq!(race.racers()[3].world_x, -24.0);

    race.tick();
    assert_eq!(race.countdown_frame(), LAKE_GO_FRAME);
    assert_eq!(race.racers()[3].world_y, 367.4);
    assert_eq!(race.racers()[3].yspeed, 1.0);
}

#[test]
fn shallow_lake_runner_follows_frame_27_without_a_50_unit_burst() {
    let mut race = ShallowLakeRace::new([100.0, 0.0, 0.0], [0.2; 3]);
    for _ in 0..149 {
        race.tick();
    }
    assert!(race.go());

    for _ in 0..17 {
        race.tick();
    }
    assert_eq!(race.racers()[3].animation_frame, 2);
    assert_eq!(race.racers()[3].world_x, -24.0);

    for _ in 0..10 {
        race.tick();
    }
    assert_eq!(race.racers()[3].animation_frame, 12);
    assert_eq!(race.racers()[3].world_x, -14.0);

    race.tick();
    assert_eq!(race.racers()[3].animation_frame, 13);
    assert_eq!(race.racers()[3].world_x, -13.0);

    race.tick();
    assert_eq!(race.racers()[3].animation_frame, 1);
    assert_eq!(race.racers()[3].world_x, -13.0);
}

#[test]
fn water_contact_enters_swim_mode_and_ground_contact_returns_to_running() {
    use race::RaceTerrainMask;

    let mut race = ShallowLakeRace::new([0.0, 0.0, 100.0], [0.5; 3]);
    for _ in 0..149 {
        race.tick();
    }
    race.tick();
    race.tick();
    let player = race.racers()[3];
    let empty = RaceTerrainMask::new(1, 1, vec![0], -30.0, 350.0);
    let water = RaceTerrainMask::new(1, 1, vec![255], -24.0, 370.0);

    race.tick_with_course(&empty, &water);
    assert_eq!(race.racers()[3].mode, RacerMode::Swimming);
    assert_eq!(race.racers()[3].world_y, player.world_y + 1.0);
    assert_eq!(race.racers()[3].yspeed, 0.0);

    let before_swim_x = race.racers()[3].world_x;
    race.tick_with_course(&empty, &water);
    assert_eq!(race.racers()[3].animation_frame, 31);
    assert_eq!(race.racers()[3].world_x - before_swim_x, 1.5);
    assert_eq!(race.racers()[3].mode, RacerMode::Swimming);

    let swimmer = race.racers()[3];
    let land = RaceTerrainMask::new(
        1,
        1,
        vec![255],
        swimmer.world_x + 1.0,
        swimmer.world_y + 30.0,
    );
    race.tick_with_course(&land, &water);
    assert_eq!(race.racers()[3].mode, RacerMode::Running);
    assert_eq!(race.racers()[3].animation_frame, 1);
    assert_eq!(race.racers()[3].world_y, swimmer.world_y - 1.0);
}

#[test]
fn source_jump_sensor_runs_the_13_to_23_flight_and_24_to_30_landing_frames() {
    use race::RaceTerrainMask;
    use race_shallow_lake::LakeWorldRect;

    let mut race = ShallowLakeRace::new([100.0, 100.0, 100.0], [0.5; 3]);
    for _ in 0..149 {
        race.tick();
    }
    for _ in 0..17 {
        race.tick();
    }
    let no_collision = RaceTerrainMask::new(1, 1, vec![0], -1000.0, -1000.0);
    let jump_zone = LakeWorldRect::new(-100.0, 100.0, 200.0, 900.0);
    let outside = LakeWorldRect::new(10_000.0, 10_000.0, 1.0, 1.0);

    race.tick_with_course_and_sensors(&no_collision, &no_collision, jump_zone, outside);
    assert_eq!(race.racers()[3].mode, RacerMode::Jumping);
    assert_eq!(race.racers()[3].animation_frame, 13);
    assert!(race.jump_triggered(RaceRacerId::Player));

    let before_jump_end = race.racers()[3].world_x;
    for _ in 0..10 {
        race.tick();
    }
    assert_eq!(race.racers()[3].mode, RacerMode::Flying);
    assert_eq!(race.racers()[3].animation_frame, 23);
    assert_eq!(race.racers()[3].world_x, before_jump_end + 70.0);

    let before_flight = race.racers()[3];
    let next_x = before_flight.world_x + (20.0 + before_flight.fly_level) / 100.0;
    let next_y = before_flight.world_y + 1.0;
    let landing = RaceTerrainMask::new(1, 1, vec![255], next_x.floor(), (next_y + 30.0).floor());
    race.tick_with_course_and_sensors(&landing, &no_collision, outside, outside);
    assert_eq!(race.racers()[3].mode, RacerMode::Landing);
    assert_eq!(race.racers()[3].animation_frame, 23);
    assert_eq!(race.racers()[3].yspeed, 0.0);

    for _ in 0..7 {
        race.tick();
    }
    assert_eq!(race.racers()[3].mode, RacerMode::Running);
    assert_eq!(race.racers()[3].animation_frame, 30);
}

#[test]
fn automatic_flight_sensor_starts_frame_13_without_manual_jump_offset() {
    use race::RaceTerrainMask;
    use race_shallow_lake::LakeWorldRect;

    let mut race = ShallowLakeRace::new([100.0; 3], [0.5; 3]);
    for _ in 0..149 {
        race.tick();
    }
    for _ in 0..17 {
        race.tick();
    }
    let before = race.racers()[3];
    let empty = RaceTerrainMask::new(1, 1, vec![0], -1000.0, -1000.0);
    let outside = LakeWorldRect::new(10_000.0, 10_000.0, 1.0, 1.0);
    let launch = LakeWorldRect::new(-100.0, 100.0, 200.0, 900.0);

    race.tick_with_course_and_sensors(&empty, &empty, outside, launch);

    assert_eq!(race.racers()[3].mode, RacerMode::Jumping);
    assert_eq!(race.racers()[3].animation_frame, 13);
    assert_eq!(race.racers()[3].world_y, before.world_y + before.yspeed);
    assert!(!race.jump_triggered(RaceRacerId::Player));
}

#[test]
fn running_terrain_probe_clears_overlap_and_resets_source_vertical_speed() {
    let mut race = ShallowLakeRace::new([0.0; 3], [0.5; 3]);
    let ground = RaceTerrainMask::new(1, 1, vec![255], -24.0, 397.0);
    let water = RaceTerrainMask::new(1, 1, vec![0], 5000.0, 5000.0);

    race.tick_with_course(&ground, &water);

    assert_eq!(race.racers()[3].mode, RacerMode::Running);
    assert_eq!(race.racers()[3].world_y, 366.4);
    assert_eq!(race.racers()[3].yspeed, 0.0);
}

#[test]
fn energy_camera_marker_follows_player_at_one_eighth_per_frame_and_clamps() {
    let mut race = ShallowLakeRace::new([1500.0; 3], [0.0, 0.5, 0.999]);
    for _ in 0..149 {
        race.tick();
    }
    while race.racers()[3].world_x <= 210.0 {
        race.tick();
    }

    let marker_before = race.energy_marker_x();
    let player_x_before = race.racers()[3].world_x;
    race.tick();
    let expected = (marker_before + (player_x_before - marker_before) / 8.0).clamp(210.0, 950.0);
    assert_eq!(race.energy_marker_x(), expected);

    for _ in 0..1000 {
        race.tick();
    }
    assert_eq!(race.energy_marker_x(), 950.0);
}

fn flat_finish_terrain() -> RaceTerrainMask {
    let width = 2400;
    let height = 800;
    let mut alpha = vec![0; width * height];
    for row in 400..height {
        alpha[row * width..(row + 1) * width].fill(255);
    }
    RaceTerrainMask::new(width, height, alpha, -500.0, 0.0)
}

fn completed_player_first_race() -> ShallowLakeRace {
    let mut race = ShallowLakeRace::new([1500.0; 3], [0.0, 0.5, 0.999]);
    let terrain = flat_finish_terrain();
    let dry = RaceTerrainMask::new(1, 1, vec![0], 5000.0, 5000.0);
    for _ in 0..149 {
        race.tick_with_course(&terrain, &dry);
    }
    for _ in 0..20_000 {
        if race.finished() {
            break;
        }
        race.tick_with_course(&terrain, &dry);
    }
    race
}

fn completed_player_last_race() -> ShallowLakeRace {
    let mut race = ShallowLakeRace::new([24.0, 0.0, 0.0], [0.0, 0.5, 0.999]);
    let terrain = flat_finish_terrain();
    let dry = RaceTerrainMask::new(1, 1, vec![0], 5000.0, 5000.0);
    for _ in 0..149 {
        race.tick_with_course(&terrain, &dry);
    }
    for _ in 0..20_000 {
        if race.finished() {
            break;
        }
        race.tick_with_course(&terrain, &dry);
    }
    race
}

#[test]
fn frame_28_records_four_finishers_and_awards_deep_purple_once_for_first() {
    let mut race = completed_player_first_race();
    assert!(race.finished());
    assert_eq!(race.timeline_frame(), SHALLOW_LAKE_RESULT_FRAME);
    assert_eq!(race.finish_order().player_place(), Some(1));
    assert!(race.finish_order().placements().iter().all(Option::is_some));

    let mut runtime = RuntimeData::default();
    let mut saved = SavedData::default();
    let result = race
        .settle_results(&mut runtime, &mut saved)
        .expect("finished race must have result text")
        .clone();
    assert_eq!(result.position, "You came first!");
    assert_eq!(
        result.details,
        "You win 50 coins and have unlocked the colour \"Deep Purple\" (you can purchase this in the shop for 50 coins)"
    );
    assert_eq!(runtime.money, 50.0);
    assert_eq!(runtime.colour_unlocks[2], 1.0);
    assert_eq!(saved.get("colour4"), Some(1.0));
    assert_eq!(race.result_text(), Some(&result));

    race.settle_results(&mut runtime, &mut saved);
    assert_eq!(runtime.money, 50.0);
}

#[test]
fn already_unlocked_first_place_displays_source_message_without_awarding_again() {
    let mut race = completed_player_first_race();
    let mut runtime = RuntimeData::default();
    runtime.money = 17.0;
    runtime.colour_unlocks[2] = 1.0;
    let mut saved = SavedData::default();
    saved.set("colour4", 1.0);

    let result = race
        .settle_results(&mut runtime, &mut saved)
        .expect("finished race must have result text");
    assert_eq!(
        result.details,
        "You have already won the prizes for this race"
    );
    assert_eq!(runtime.money, 17.0);
    assert_eq!(saved.get("colour4"), Some(1.0));
}

#[test]
fn nonwinner_result_does_not_change_coins_or_colour_unlocks() {
    let mut race = completed_player_last_race();
    assert!(race.finished());
    assert_eq!(race.finish_order().player_place(), Some(4));
    let mut runtime = RuntimeData::default();
    runtime.money = 9.0;
    let mut saved = SavedData::default();

    let result = race
        .settle_results(&mut runtime, &mut saved)
        .expect("finished race must have result text");
    assert_eq!(result.position, "You came last");
    assert_eq!(
        result.details,
        "Oh no! Train up your duck then come back and try again"
    );
    assert_eq!(runtime.money, 9.0);
    assert_eq!(runtime.colour_unlocks[2], 0.0);
    assert_eq!(saved.get("colour4"), None);
}

#[test]
fn render_model_uses_frame_27_placements_assets_and_source_progress_marker() {
    use race_shallow_lake::{
        SOURCE_AUTO_FLIGHT_SENSOR, SOURCE_FINISH_LINE, SOURCE_JUMP_SENSOR, ShallowLakeRenderState,
    };

    let race = ShallowLakeRace::new([35.0, 80.0, 15.0], [0.0, 0.5, 0.999]);
    let render: ShallowLakeRenderState = race.render_state();
    let racer_camera = race.camera();
    let (racer_screen_x, racer_screen_y) = race.racers()[0].screen_position(racer_camera);

    assert!((racer_screen_x + 58.35).abs() < 1e-4);
    assert!((racer_screen_y - 127.1).abs() < 1e-4);
    assert_eq!(render.timeline_frame, SHALLOW_LAKE_EVENT_FRAME);
    assert_eq!(render.countdown_frame, Some(1));
    assert_eq!(render.countdown_sprite_id, Some(632));
    assert_eq!(render.countdown_top_left, Some((130.05, 160.0)));
    assert_eq!(render.camera_scroll, (0.0, 0.0));
    assert_eq!(render.energy_marker_x, 210.0);
    assert_eq!(race.energy_marker_x(), 210.0);
    assert_eq!(
        render
            .racers
            .map(|racer| (racer.id, racer.sprite_frame, racer.palette)),
        [
            (RaceRacerId::RivalOne, 1, RacerPalette::Green),
            (RaceRacerId::RivalTwo, 1, RacerPalette::Pink),
            (RaceRacerId::RivalThree, 1, RacerPalette::Orange),
            (RaceRacerId::Player, 1, RacerPalette::Yellow),
        ]
    );
    assert!((render.racers[0].texture_top_left.0 - -58.35).abs() < 1e-4);
    assert!((render.racers[0].texture_top_left.1 - 127.1).abs() < 1e-4);
    assert_eq!(render.terrain.sprite_id, 624);
    assert_eq!(render.terrain.position, (-741.25, 294.6));
    assert_eq!(render.water.sprite_id, 626);
    assert_eq!(render.water.position, (536.6, 446.95));
    assert_eq!(render.finish_line.sprite_id, 628);
    assert_eq!(render.finish_line.position, (1210.35, 331.25));
    assert_eq!(
        (SOURCE_JUMP_SENSOR.x, SOURCE_JUMP_SENSOR.y),
        (-794.0, 69.75)
    );
    assert_eq!(
        (SOURCE_AUTO_FLIGHT_SENSOR.x, SOURCE_AUTO_FLIGHT_SENSOR.y),
        (-745.0, 175.95)
    );
    assert_eq!(
        (SOURCE_FINISH_LINE.x, SOURCE_FINISH_LINE.y),
        (1210.35, 331.25)
    );
}

#[test]
fn shallow_lake_production_masks_finish_with_high_skills_and_opponent_extremes() {
    let load_mask = |symbol_id: u16, world_x: f64, world_y: f64| {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "assets/native/sprites/DefineSprite_{symbol_id}/1.png"
        ));
        let bytes = std::fs::read(path).unwrap();
        let image = macroquad::texture::Image::from_file_with_format(&bytes, None).unwrap();
        let alpha = image
            .get_image_data()
            .iter()
            .map(|pixel| pixel[3])
            .collect();
        RaceTerrainMask::new(image.width(), image.height(), alpha, world_x, world_y)
    };
    let terrain = load_mask(
        624,
        race::RACE_TERRAIN_ORIGIN_WORLD.0,
        race::RACE_TERRAIN_ORIGIN_WORLD.1,
    );
    let water = load_mask(
        626,
        race::ROCKY_WATER_ORIGIN_WORLD.0,
        race::ROCKY_WATER_ORIGIN_WORLD.1,
    );

    for random_units in [[0.0; 3], [0.5; 3], [0.999; 3]] {
        let mut race = ShallowLakeRace::new([1500.0; 3], random_units);
        for _ in 0..usize::from(LAKE_GO_FRAME - 1) {
            race.tick();
        }
        let mut finish_tick = None;
        for frame in 0..5000 {
            if race.finished() {
                finish_tick = Some(frame);
                break;
            }
            race.tick_with_course(&terrain, &water);
        }
        assert!(
            finish_tick.is_some(),
            "event did not finish for opponent samples {random_units:?}; racers={:?}",
            race.racers()
        );
        println!(
            "samples={random_units:?} finish-tick={}",
            finish_tick.unwrap()
        );
        assert!(race.finish_order().player_place().is_some());
    }
}
