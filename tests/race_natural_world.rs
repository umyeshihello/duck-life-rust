pub use duck_life_desktop::{game_flow, race, save_data};

#[path = "../src/race_natural_world.rs"]
mod race_natural_world;

use duck_life_desktop::game_flow::RaceCourse;
use race::{RaceRacerId, RaceTerrainMask, RacerMode, RacerPalette};
use race_natural_world::{
    NATURAL_WORLD_EVENT_FRAME, NATURAL_WORLD_GO_FRAME, NATURAL_WORLD_RESULTS_FRAME,
    NATURAL_WORLD_TERRAIN_INSTANCE_ORIGIN_WORLD, NATURAL_WORLD_TERRAIN_ORIGIN_WORLD,
    NaturalWorldAlphaMask, NaturalWorldCamera, NaturalWorldCollisionMap, NaturalWorldRace,
    NaturalWorldRect,
};
use save_data::{RuntimeData, SavedData};

#[test]
fn finish_sensor_observes_same_tick_racer_motion_before_contact_ordering() {
    let mut race = NaturalWorldRace::new([1500.0; 3], [0.5; 3]);
    let collisions = NaturalWorldCollisionMap::default();
    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 1) {
        race.tick_with_collisions(&collisions);
    }
    assert!(race.go());

    for id in [
        RaceRacerId::RivalOne,
        RaceRacerId::RivalTwo,
        RaceRacerId::RivalThree,
        RaceRacerId::Player,
    ] {
        let racer = race.racer_mut(id);
        racer.world_x = 1209.35 - 116.65 * f64::from(racer.source_scale);
        racer.world_y = 400.0;
        racer.run_level = 1500.0;
        racer.ai_level = Some(1500.0);
        racer.animation_frame = 2;
        racer.mode = RacerMode::Running;
    }

    race.tick_with_collisions(&collisions);

    assert!(
        race.finished(),
        "updated racers should overlap; positions={:?}, finishes={:?}",
        race.racers()
            .map(|racer| (racer.world_x, racer.world_y, racer.animation_frame)),
        race.finish_order().placements()
    );
    assert_eq!(
        race.finish_order().placements(),
        [
            Some(RaceRacerId::Player),
            Some(RaceRacerId::RivalOne),
            Some(RaceRacerId::RivalTwo),
            Some(RaceRacerId::RivalThree),
        ]
    );
}

#[test]
fn frame_29_roster_uses_natural_world_source_matrices_and_rival_levels() {
    let race = NaturalWorldRace::new([35.0, 80.0, 15.0], [0.0, 0.5, 0.999]);
    let racers = race.racers();

    assert_eq!(NATURAL_WORLD_EVENT_FRAME, 29);
    assert_eq!(NATURAL_WORLD_RESULTS_FRAME, 30);
    assert_eq!(NATURAL_WORLD_TERRAIN_ORIGIN_WORLD, (-1981.25, 109.25));
    assert_eq!(
        NATURAL_WORLD_TERRAIN_INSTANCE_ORIGIN_WORLD,
        (-741.25, 294.6)
    );
    assert_eq!(
        race_natural_world::NaturalWorldRace::for_course(
            RaceCourse::NaturalWorld,
            [35.0, 80.0, 15.0],
            [0.0, 0.5, 0.999]
        )
        .is_some(),
        true
    );
    assert!(
        NaturalWorldRace::for_course(
            RaceCourse::GreenValley,
            [35.0, 80.0, 15.0],
            [0.0, 0.5, 0.999]
        )
        .is_none()
    );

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
            (-1894.0, 39.75),
            (-1894.0, 72.3),
            (-1894.0, 104.85),
            (-1894.0, 137.4),
        ]
    );
    assert_eq!(
        racers.map(|racer| racer.palette),
        [
            RacerPalette::Green,
            RacerPalette::Orange,
            RacerPalette::Pink,
            RacerPalette::Yellow,
        ]
    );
    assert_eq!(
        racers.map(|racer| racer.ai_level),
        [Some(25.0), Some(75.0), Some(124.9), None]
    );
    assert_eq!(
        racers.map(|racer| racer.source_scale),
        [1.0, 0.890_914_9, 1.109_085_1, 1.0]
    );
    assert_eq!(racers.map(|racer| racer.mode), [RacerMode::Running; 4]);

    let camera = race.camera();
    assert_eq!(camera.x(), -1660.0);
    assert_eq!(camera.y(), 240.0);
    assert_eq!(
        camera.scale(),
        (0.888_885_498_046_875, 0.999_938_964_843_75)
    );
    let (camera_x, camera_y) = camera.world_to_stage(-1894.0, 39.75);
    assert!((camera_x - 112.000_91).abs() < 0.002);
    assert!((camera_y - 39.762_22).abs() < 0.002);
    let (player_x, player_y) = racers[3].screen_position(camera);
    assert!((player_x - 81.468).abs() < 0.02);
    assert!((player_y - 84.759).abs() < 0.02);
}

#[test]
fn natural_world_camera_follows_by_one_eighth_and_uses_course_clamps() {
    let mut camera = NaturalWorldCamera::new();
    camera.tick(-1000.0);
    assert_eq!(camera.x(), -1577.5);
    for _ in 0..500 {
        camera.tick(5000.0);
    }
    assert_eq!(camera.x(), 950.0);
    for _ in 0..500 {
        camera.tick(-5000.0);
    }
    assert_eq!(camera.x(), -1660.0);
}

#[test]
fn countdown_sets_go_on_sprite_632_frame_150_before_any_racer_moves() {
    let mut race = NaturalWorldRace::new([0.0; 3], [0.5; 3]);
    assert_eq!(race.countdown_frame(), 1);
    assert!(!race.go());
    assert_eq!(race.countdown_asset_frame(), Some(1));
    let player_start_x = race.racers()[3].world_x;

    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 2) {
        race.tick();
    }
    assert_eq!(race.countdown_frame(), NATURAL_WORLD_GO_FRAME - 1);
    assert!(!race.go());
    assert_eq!(race.racers()[3].world_x, player_start_x);

    race.tick();
    assert_eq!(race.countdown_frame(), NATURAL_WORLD_GO_FRAME);
    assert!(race.go());
    assert_eq!(race.countdown_asset_frame(), None);
    assert_eq!(race.racers()[3].world_x, player_start_x);

    race.tick();
    assert_eq!(race.countdown_frame(), NATURAL_WORLD_GO_FRAME);
    assert_eq!(race.racers()[3].world_x, player_start_x);
}

#[test]
fn natural_world_running_uses_only_skill_over_100_and_frame_12_returns_to_idle() {
    let mut race = NaturalWorldRace::new([100.0, 0.0, 0.0], [0.5; 3]);
    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 1) {
        race.tick();
    }
    let player_start_x = race.racers()[3].world_x;

    for _ in 0..28 {
        race.tick();
    }

    let player = &race.racers()[3];
    assert_eq!(player.animation_frame, 1);
    assert!((player.world_x - (player_start_x + 11.0)).abs() < 1e-9);
    assert_eq!(player.delay, 16.5);

    race.tick();
    assert_eq!(race.racers()[3].animation_frame, 1);
    assert!((race.racers()[3].world_x - (player_start_x + 11.0)).abs() < 1e-9);
}

#[test]
fn natural_world_flight_uses_player_flight_level_and_source_vertical_step() {
    let mut race = NaturalWorldRace::new([10.0, 80.0, 15.0], [0.5; 3]);
    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 1) {
        race.tick();
    }
    let player = race.racer_mut(RaceRacerId::Player);
    player.mode = RacerMode::Flying;
    player.animation_frame = 23;
    let start = (player.world_x, player.world_y);

    race.tick();

    let player = &race.racers()[3];
    assert_eq!(player.mode, RacerMode::Flying);
    assert!((player.world_x - (start.0 + 0.5)).abs() < 1e-9);
    assert!((player.world_y - (start.1 + 1.0)).abs() < 1e-9);
}

#[test]
fn natural_world_swimming_locks_to_sprite_frame_31_and_uses_half_skill() {
    let mut race = NaturalWorldRace::new([10.0, 80.0, 15.0], [0.5; 3]);
    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 1) {
        race.tick();
    }
    let player = race.racer_mut(RaceRacerId::Player);
    player.mode = RacerMode::Swimming;
    player.animation_frame = 4;
    let start = (player.world_x, player.world_y);

    race.tick();

    let player = &race.racers()[3];
    assert_eq!(player.animation_frame, 31);
    assert!((player.world_x - (start.0 + 1.075)).abs() < 1e-9);
    assert_eq!(player.world_y, start.1);
}

#[test]
fn frame_29_jump_sensor_triggers_once_only_during_run_frames_2_through_4() {
    let mut race = NaturalWorldRace::new([0.0; 3], [0.5; 3]);
    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 1) {
        race.tick();
    }
    let player = race.racer_mut(RaceRacerId::Player);
    player.world_x = -790.0;
    player.world_y = 100.0;
    player.animation_frame = 3;
    player.yspeed = 0.0;

    race.tick_with_collisions(&NaturalWorldCollisionMap::default());

    let player = &race.racers()[3];
    assert_eq!(player.mode, RacerMode::Jumping);
    assert_eq!(player.animation_frame, 13);
    assert_eq!(player.world_y, 98.0);
    assert!(race.jump_triggered(RaceRacerId::Player));

    let jump_x = player.world_x;
    for _ in 0..10 {
        race.tick_with_collisions(&NaturalWorldCollisionMap::default());
    }
    let player = &race.racers()[3];
    assert_eq!(player.mode, RacerMode::Flying);
    assert_eq!(player.animation_frame, 23);
    assert_eq!(player.world_x, jump_x + 70.0);
}

#[test]
fn natural_world_jump_animation_adds_70_at_source_frame_23_then_enters_flight() {
    let mut race = NaturalWorldRace::new([0.0; 3], [0.5; 3]);
    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 1) {
        race.tick();
    }
    let player = race.racer_mut(RaceRacerId::Player);
    player.world_x = -790.0;
    player.world_y = 100.0;
    player.animation_frame = 3;
    let jump_x = player.world_x;
    race.tick_with_collisions(&NaturalWorldCollisionMap::default());

    for _ in 0..10 {
        race.tick_with_collisions(&NaturalWorldCollisionMap::default());
    }

    let player = &race.racers()[3];
    assert_eq!(player.mode, RacerMode::Flying);
    assert_eq!(player.animation_frame, 23);
    assert_eq!(player.world_x, jump_x + 70.0);
}

#[test]
fn water_region_sets_mode_three_after_the_racer_point_enters_sprite_626() {
    let mut race = NaturalWorldRace::new([0.0; 3], [0.5; 3]);
    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 1) {
        race.tick();
    }
    let player = race.racer_mut(RaceRacerId::Player);
    player.world_x = 600.0;
    player.world_y = 450.0;
    player.animation_frame = 1;
    player.delay = 100.0;
    let collisions = NaturalWorldCollisionMap::default().with_water_mask(RaceTerrainMask::new(
        1,
        1,
        vec![255],
        599.5,
        449.5,
    ));

    race.tick_with_collisions(&collisions);

    assert_eq!(race.racers()[3].mode, RacerMode::Swimming);
}

#[test]
fn modeled_racer_callbacks_apply_motion_before_terrain_contact() {
    // The source callback phases are water -> racer movement -> terrain. This
    // fixture overlaps both water and ground, so one tick must swim first and
    // leave the ground collision in running mode.
    let mut race = NaturalWorldRace::new([0.0; 3], [0.5; 3]);
    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 1) {
        race.tick();
    }
    let player = race.racer_mut(RaceRacerId::Player);
    player.world_x = 10.0;
    player.world_y = 105.0;
    player.mode = RacerMode::Swimming;
    player.animation_frame = 31;
    player.yspeed = 0.0;
    player.delay = 100.0;

    let mut collisions = NaturalWorldCollisionMap::default().with_terrain(RaceTerrainMask::new(
        3,
        1,
        vec![255; 3],
        10.0,
        124.0,
    ));
    collisions.water_sensor = NaturalWorldRect::new(0.0, 100.0, 100.0, 100.0);

    race.tick_with_collisions(&collisions);

    let player = &race.racers()[3];
    assert_eq!(player.mode, RacerMode::Running);
    assert_eq!(player.animation_frame, 1);
    assert_eq!(player.world_y, 98.0);
    assert_eq!(player.world_x, 11.0);
}

#[test]
fn launch_strip_switches_a_running_racer_to_flight_while_animation_is_pre_13() {
    let mut race = NaturalWorldRace::new([0.0; 3], [0.5; 3]);
    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 1) {
        race.tick();
    }
    let rival = race.racer_mut(RaceRacerId::RivalOne);
    rival.world_x = -730.0;
    rival.world_y = 300.0;
    rival.animation_frame = 2;
    let start_x = rival.world_x;

    race.tick_with_collisions(&NaturalWorldCollisionMap::default());

    let rival = &race.racers()[0];
    assert_eq!(rival.mode, RacerMode::Flying);
    assert_eq!(rival.animation_frame, 13);
    assert!(rival.world_x > start_x);
}

#[test]
fn source_terrain_mask_uses_player_probe_and_clears_ground_overlap_before_motion() {
    let mut race = NaturalWorldRace::new([0.0; 3], [0.5; 3]);
    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 1) {
        race.tick();
    }
    let player = race.racer_mut(RaceRacerId::Player);
    player.world_x = -1000.0;
    player.world_y = 200.0;
    player.yspeed = 0.0;
    player.animation_frame = 1;
    player.delay = 100.0;
    let terrain = race::RaceTerrainMask::new(1, 1, vec![255], -1000.0, 225.0);
    let collisions = NaturalWorldCollisionMap::default().with_terrain(terrain);

    race.tick_with_collisions(&collisions);

    let player = &race.racers()[3];
    assert_eq!(player.world_y, 199.0);
    assert_eq!(player.yspeed, 0.0);
}

#[test]
fn terrain_contact_lands_flying_racer_and_finishes_source_landing_frames() {
    let mut race = NaturalWorldRace::new([0.0; 3], [0.5; 3]);
    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 1) {
        race.tick();
    }
    let player = race.racer_mut(RaceRacerId::Player);
    player.world_x = -1000.0;
    player.world_y = 200.0;
    player.mode = RacerMode::Flying;
    player.animation_frame = 23;
    player.yspeed = 3.0;
    let collisions = NaturalWorldCollisionMap::default().with_terrain(race::RaceTerrainMask::new(
        1,
        1,
        vec![255],
        -1000.0,
        226.0,
    ));

    race.tick_with_collisions(&collisions);
    assert_eq!(race.racers()[3].mode, RacerMode::Landing);
    assert_eq!(race.racers()[3].animation_frame, 23);
    assert_eq!(race.racers()[3].yspeed, 0.0);

    for _ in 0..7 {
        race.tick_with_collisions(&collisions);
    }
    assert_eq!(race.racers()[3].mode, RacerMode::Running);
    assert_eq!(race.racers()[3].animation_frame, 30);
}

#[test]
fn swimming_racer_resumes_running_when_source_terrain_mask_is_reached() {
    let mut race = NaturalWorldRace::new([0.0; 3], [0.5; 3]);
    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 1) {
        race.tick();
    }
    let player = race.racer_mut(RaceRacerId::Player);
    player.world_x = -1000.0;
    player.world_y = 200.0;
    player.mode = RacerMode::Swimming;
    player.animation_frame = 31;
    player.yspeed = 4.0;
    player.delay = 100.0;
    let collisions = NaturalWorldCollisionMap::default().with_terrain(race::RaceTerrainMask::new(
        2,
        1,
        vec![255, 255],
        -1000.0,
        225.0,
    ));

    race.tick_with_collisions(&collisions);

    let player = &race.racers()[3];
    assert_eq!(player.mode, RacerMode::Running);
    assert_eq!(player.animation_frame, 1);
    assert_eq!(player.world_y, 199.0);
    assert_eq!(player.yspeed, 0.0);
}

#[test]
fn fourth_finish_contact_transitions_to_frame_30_in_source_check_order() {
    let mut race = NaturalWorldRace::new([0.0; 3], [0.5; 3]);
    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 1) {
        race.tick();
    }
    for racer in [
        RaceRacerId::RivalOne,
        RaceRacerId::RivalTwo,
        RaceRacerId::RivalThree,
        RaceRacerId::Player,
    ] {
        let actor = race.racer_mut(racer);
        actor.world_x = 1250.0;
        actor.world_y = 400.0;
    }

    race.tick();

    assert!(race.finished());
    assert_eq!(race.results_frame(), Some(NATURAL_WORLD_RESULTS_FRAME));
    assert_eq!(
        race.finish_order().placements(),
        [
            Some(RaceRacerId::Player),
            Some(RaceRacerId::RivalOne),
            Some(RaceRacerId::RivalTwo),
            Some(RaceRacerId::RivalThree),
        ]
    );
}

fn completed_natural_world_race(player_place: u8) -> NaturalWorldRace {
    let mut race = NaturalWorldRace::new([0.0; 3], [0.5; 3]);
    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 1) {
        race.tick();
    }
    let order = match player_place {
        1 => [
            RaceRacerId::Player,
            RaceRacerId::RivalOne,
            RaceRacerId::RivalTwo,
            RaceRacerId::RivalThree,
        ],
        2 => [
            RaceRacerId::RivalOne,
            RaceRacerId::Player,
            RaceRacerId::RivalTwo,
            RaceRacerId::RivalThree,
        ],
        3 => [
            RaceRacerId::RivalOne,
            RaceRacerId::RivalTwo,
            RaceRacerId::Player,
            RaceRacerId::RivalThree,
        ],
        4 => [
            RaceRacerId::RivalOne,
            RaceRacerId::RivalTwo,
            RaceRacerId::RivalThree,
            RaceRacerId::Player,
        ],
        _ => panic!("place must be between 1 and 4"),
    };
    for id in order {
        let racer = race.racer_mut(id);
        racer.world_x = 1250.0;
        racer.world_y = 400.0;
        race.tick();
    }
    assert!(race.finished());
    race
}

#[test]
fn first_place_awards_50_coins_and_persists_the_bowler_hat_unlock_once() {
    let mut race = completed_natural_world_race(1);
    let mut runtime = RuntimeData::default();
    let mut saved = SavedData::default();

    let result = race
        .settle_result(&mut runtime, &mut saved)
        .expect("finished race has a result");

    assert_eq!(result.place, 1);
    assert_eq!(result.position, "You came first!");
    assert_eq!(
        result.details,
        "You win 50 coins and have unlocked the bowler hat (you can purchase this in the shop for 100 coins)"
    );
    assert!(result.prize_awarded);
    assert!(result.flush_save_now);
    assert_eq!(result.menu_target_frame, 9);
    assert_eq!(race.result(), Some(&result));
    assert_eq!(runtime.money, 50.0);
    assert_eq!(runtime.hat_unlocks[0], 1.0);
    assert_eq!(saved.get("hat2"), Some(1.0));
    assert_eq!(saved.get("money"), None);

    let duplicate = race.settle_result(&mut runtime, &mut saved).unwrap();
    assert_eq!(duplicate, result);
    assert_eq!(runtime.money, 50.0);
    saved.autosave(&runtime);
    assert_eq!(saved.get("money"), Some(50.0));
}

#[test]
fn previously_unlocked_bowler_hat_suppresses_the_repeat_reward() {
    let mut race = completed_natural_world_race(1);
    let mut runtime = RuntimeData::default();
    runtime.hat_unlocks[0] = 1.0;
    let mut saved = SavedData::default();

    let result = race
        .settle_result(&mut runtime, &mut saved)
        .expect("finished race has a result");

    assert!(!result.prize_awarded);
    assert!(!result.flush_save_now);
    assert_eq!(result.position, "You came first!");
    assert_eq!(
        result.details,
        "You have already won the prizes for this race"
    );
    assert_eq!(runtime.money, 0.0);
    assert_eq!(saved.get("hat2"), None);
}

#[test]
fn second_third_and_fourth_places_show_source_copy_without_rewards() {
    let expected = [
        (
            2,
            "You came second!",
            "So close yet so far. Train up your duck then come back and try again",
        ),
        (
            3,
            "You came third",
            "At least you wern't last. Train up your duck then come back and try again",
        ),
        (
            4,
            "You came last",
            "Oh no! Train up your duck then come back and try again",
        ),
    ];
    for (place, position, details) in expected {
        let mut race = completed_natural_world_race(place);
        let mut runtime = RuntimeData::default();
        let mut saved = SavedData::default();
        let result = race.settle_result(&mut runtime, &mut saved).unwrap();
        assert_eq!(result.place, place);
        assert_eq!(result.position, position);
        assert_eq!(result.details, details);
        assert_eq!(result.rank_sprite_frame, place);
        assert!(!result.prize_awarded);
        assert!(!result.flush_save_now);
        assert_eq!(runtime.money, 0.0);
        assert_eq!(saved.get("hat2"), None);
    }
}

#[test]
fn alpha_mask_hit_testing_ignores_transparent_pixels_and_detects_opaque_overlap() {
    let mask = NaturalWorldAlphaMask::new(2, 1, vec![0, 255], 10.0, 20.0);

    assert!(!mask.hit_test(10.5, 20.5));
    assert!(mask.hit_test(11.5, 20.5));
    assert!(!mask.overlaps_rect((10.0, 20.0, 11.0, 21.0)));
    assert!(mask.overlaps_rect((11.0, 20.0, 12.0, 21.0)));
}

#[test]
fn natural_world_water_alpha_uses_crop_raster_origin_not_instance_origin() {
    let mut alpha = vec![0; 952 * 69];
    alpha[0] = 255;
    let mask = NaturalWorldCollisionMap::default()
        .with_source_water_alpha(952, 69, alpha)
        .water_alpha_mask
        .expect("source water alpha must be installed");

    assert!(mask.hit_test(52.25, 412.2));
    assert!(!mask.hit_test(536.6, 446.95));
    assert_eq!(
        race_natural_world::NATURAL_WORLD_WATER_INSTANCE_ORIGIN_WORLD,
        (536.6, 446.95)
    );
}

#[test]
fn source_terrain_mask_uses_the_sprite_crop_origin_not_instance_translation() {
    let mut alpha = vec![0; 3277 * 371];
    alpha[3 * 3277 + 2] = 255;
    let mask = NaturalWorldCollisionMap::default()
        .with_source_terrain_alpha(alpha)
        .terrain
        .unwrap();

    assert!(mask.hit_test(-1979.25, 112.25));
    assert!(!mask.hit_test(-739.0, 297.85));
}

#[test]
fn transparent_jump_sensor_alpha_does_not_use_its_fallback_rectangle() {
    let mut race = NaturalWorldRace::new([0.0; 3], [0.5; 3]);
    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 1) {
        race.tick();
    }
    let player = race.racer_mut(RaceRacerId::Player);
    player.world_x = -790.0;
    player.world_y = 100.0;
    player.animation_frame = 3;
    let mut collisions = NaturalWorldCollisionMap::default();
    collisions.jump_alpha_mask = Some(NaturalWorldAlphaMask::new(
        80,
        80,
        vec![0; 80 * 80],
        -850.0,
        30.0,
    ));

    race.tick_with_collisions(&collisions);

    assert!(!race.jump_triggered(RaceRacerId::Player));
    assert_eq!(race.racers()[3].mode, RacerMode::Running);
}

#[test]
fn launch_trigger_animation_advances_to_frame_23_and_adds_the_source_70_pixel_step() {
    let mut race = NaturalWorldRace::new([0.0; 3], [0.5; 3]);
    for _ in 0..usize::from(NATURAL_WORLD_GO_FRAME - 1) {
        race.tick();
    }
    let rival = race.racer_mut(RaceRacerId::RivalOne);
    rival.world_x = -730.0;
    rival.world_y = 300.0;
    rival.animation_frame = 2;
    let start_x = rival.world_x;
    let collisions = NaturalWorldCollisionMap::default();
    race.tick_with_collisions(&collisions);
    assert_eq!(race.racers()[0].mode, RacerMode::Flying);

    for _ in 0..10 {
        race.tick_with_collisions(&collisions);
    }

    let rival = &race.racers()[0];
    assert_eq!(rival.animation_frame, 23);
    assert_eq!(rival.mode, RacerMode::Flying);
    let expected_x = start_x + 0.75 + 10.0 * 95.0 / 200.0 + 70.0;
    assert!((rival.world_x - expected_x).abs() < 1e-9);
}
