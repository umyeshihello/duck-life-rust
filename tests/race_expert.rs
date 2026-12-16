#[allow(dead_code)]
#[path = "../src/race_expert.rs"]
mod race_expert;

use race_expert::{
    ExpertAlphaMask, ExpertAward, ExpertCourse, ExpertNavigationAction, ExpertProgress, ExpertRace,
    ExpertRacerId, ExpertRacerMode, ExpertUnlock,
};

#[test]
fn expert_finish_frames_record_first_crossing_order_and_route_to_the_matching_results() {
    for course in ExpertCourse::ALL {
        let mut race = ExpertRace::new(course, [0.0; 3], [0.5; 3]);
        let finish = course.layout().finish_rect;
        for id in [
            ExpertRacerId::RivalOne,
            ExpertRacerId::RivalTwo,
            ExpertRacerId::RivalThree,
            ExpertRacerId::Player,
        ] {
            let racer = race.racer_mut(id);
            racer.world_x = finish.x + 40.0;
            racer.world_y = finish.y + 100.0;
        }
        for _ in 0..149 {
            race.tick();
        }
        race.tick();

        assert!(
            race.finished(),
            "{course:?} should finish when all source finish clips are crossed"
        );
        assert_eq!(race.root_transition(), Some(course.result_frame()));
        assert_eq!(
            race.finish_order().placements(),
            [
                Some(ExpertRacerId::Player),
                Some(ExpertRacerId::RivalOne),
                Some(ExpertRacerId::RivalTwo),
                Some(ExpertRacerId::RivalThree),
            ]
        );
        let mut progress = ExpertProgress::default();
        let result = race
            .settle_result(&mut progress)
            .expect("finished race result");
        assert_eq!(result.award, Some(course.award()));
        assert_eq!(progress.money, 200.0);
    }
}

#[test]
fn expert_first_place_awards_200_once_and_unlocks_the_frame_specific_prize() {
    let cases = [
        (
            ExpertCourse::UpTheVolcano,
            ExpertUnlock::Colour8,
            "colour8",
            "Snow White",
            50,
            "colour \\\"Snow White\\\" (you can purchase this in the shop for 50 coins)",
        ),
        (
            ExpertCourse::OverTheVolcano,
            ExpertUnlock::Colour9,
            "colour9",
            "Lime Green",
            50,
            "colour \\\"Lime Green\\\" (you can purchase this in the shop for 50 coins)",
        ),
        (
            ExpertCourse::AcrossTheRiver,
            ExpertUnlock::Colour10,
            "colour10",
            "Sky Blue",
            50,
            "colour \\\"Sky Blue\\\" (you can purchase this in the shop for 50 coins)",
        ),
        (
            ExpertCourse::VolcanoChallenge,
            ExpertUnlock::Hat4,
            "hat4",
            "Liberty Spikes",
            100,
            "Liberty Spikes (you can purchase this in the shop for 100 coins)",
        ),
    ];
    for (course, unlock, key, name, shop_cost, details_suffix) in cases {
        let mut progress = ExpertProgress::default();
        let result = race_expert::settle_expert_result(course, 1, &mut progress).unwrap();
        assert_eq!(result.position, "You came first!");
        assert_eq!(
            result.details,
            format!("You win 200 coins and have unlocked the {details_suffix}")
        );
        assert_eq!(
            result.award,
            Some(ExpertAward {
                coins: 200,
                unlock,
                unlock_key: key,
                name,
                shop_cost
            })
        );
        assert_eq!(progress.money, 200.0);
        assert!(progress.is_unlocked(course));

        let duplicate = race_expert::settle_expert_result(course, 1, &mut progress).unwrap();
        assert_eq!(
            duplicate.details,
            "You have already won the prizes for this race"
        );
        assert_eq!(duplicate.award, None);
        assert_eq!(progress.money, 200.0);
    }
}

#[test]
fn expert_non_winning_result_copy_does_not_award_or_unlock() {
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
        let mut progress = ExpertProgress::default();
        let result =
            race_expert::settle_expert_result(ExpertCourse::VolcanoChallenge, place, &mut progress)
                .unwrap();
        assert_eq!(result.position, position);
        assert_eq!(result.details, details);
        assert_eq!(result.award, None);
        assert_eq!(progress.money, 0.0);
        assert!(!progress.is_unlocked(ExpertCourse::VolcanoChallenge));
    }
    assert!(
        race_expert::settle_expert_result(
            ExpertCourse::AcrossTheRiver,
            0,
            &mut ExpertProgress::default()
        )
        .is_none()
    );
}

#[test]
fn expert_exit_clip_routes_the_player_back_to_farm_root_frame_9() {
    let mut race = ExpertRace::new(ExpertCourse::UpTheVolcano, [0.0; 3], [0.5; 3]);
    let exit = ExpertCourse::UpTheVolcano.layout().exit_sensor;
    let player = race.racer_mut(ExpertRacerId::Player);
    player.world_x = exit.x + 200.0;
    player.world_y = exit.y + 100.0;

    for _ in 0..149 {
        race.tick();
    }
    race.tick();
    assert_eq!(race.root_transition(), Some(9));
    assert_eq!(race.root_colour(), Some(6));
    assert!(!race.finished());
}

#[test]
fn expert_alpha_masks_sample_source_world_coordinates_with_scale_and_transparency() {
    let mask = ExpertAlphaMask::new(626, 2, 2, vec![0, 255, 0, 0], -10.0, 20.0, 2.0, 0.5);
    assert!(!mask.hit_test(-9.5, 20.25));
    assert!(mask.hit_test(-7.5, 20.25));
    assert!(!mask.hit_test(-6.0, 20.25));
    assert!(!mask.hit_test(-7.5, 20.5));
}

#[test]
fn expert_launch_sensor_plays_frame13_once_then_flight_adds_the_source_70_units() {
    let mut race = ExpertRace::new(ExpertCourse::OverTheVolcano, [0.0; 3], [0.5; 3]);
    let sensor = ExpertCourse::OverTheVolcano.layout().launch_sensor;
    let player = race.racer_mut(ExpertRacerId::Player);
    player.world_x = sensor.x + 28.0;
    player.world_y = 90.0;
    player.animation_frame = 2;
    let launch_y = player.world_y;
    let launch_x = player.world_x;

    for _ in 0..149 {
        race.tick();
    }
    race.tick();
    assert!(race.jump_triggered(ExpertRacerId::Player));
    assert_eq!(race.racers()[3].mode, ExpertRacerMode::Jumping);
    assert_eq!(race.racers()[3].animation_frame, 13);
    assert_eq!(race.racers()[3].world_y, launch_y - 2.0);

    for _ in 0..10 {
        race.tick();
    }
    assert_eq!(race.racers()[3].mode, ExpertRacerMode::Flying);
    assert_eq!(race.racers()[3].animation_frame, 23);
    assert_eq!(race.racers()[3].world_x, launch_x + 70.0);
}

#[test]
fn expert_support_clip_contact_switches_to_swimming_mode_and_source_swim_speed() {
    let mut race = ExpertRace::new(ExpertCourse::AcrossTheRiver, [0.0, 0.0, 20.0], [0.5; 3]);
    let player = race.racer_mut(ExpertRacerId::Player);
    player.world_x = 500.0;
    player.world_y = 300.0;
    player.delay = 1000.0;
    let support = ExpertAlphaMask::new(626, 1, 1, vec![255], 500.0, 300.0, 1.0, 1.0);

    for _ in 0..149 {
        race.tick();
    }
    race.tick_with_terrain(std::slice::from_ref(&support));
    assert_eq!(race.racers()[3].mode, ExpertRacerMode::Swimming);
    assert_eq!(race.racers()[3].world_y, 299.0);
    assert_eq!(race.racers()[3].yspeed, 0.0);

    let swim_x = race.racers()[3].world_x;
    race.tick();
    assert_eq!(race.racers()[3].animation_frame, 31);
    assert!((race.racers()[3].world_x - (swim_x + 1.1)).abs() < 1e-9);
}

#[test]
fn expert_water_forces_frame13_flight_and_terrain_contact_enters_landing_pose() {
    let mut race = ExpertRace::new(ExpertCourse::OverTheVolcano, [0.0; 3], [0.5; 3]);
    let water = ExpertCourse::OverTheVolcano.layout().water_sensor;
    let player = race.racer_mut(ExpertRacerId::Player);
    player.world_x = water.x + 20.0;
    player.world_y = 250.0;
    player.animation_frame = 2;
    let water_y = player.world_y;

    for _ in 0..149 {
        race.tick();
    }
    race.tick();
    assert_eq!(race.racers()[3].mode, ExpertRacerMode::Flying);
    assert_eq!(race.racers()[3].animation_frame, 13);
    assert_eq!(race.racers()[3].world_y, water_y);

    let landing_x = race.racers()[3].world_x + 0.1;
    let landing_probe_y = race.racers()[3].world_y + 1.0 + 30.0;
    let ground = ExpertAlphaMask::new(
        746,
        1,
        1,
        vec![255],
        landing_x.floor(),
        landing_probe_y.floor(),
        1.0,
        1.0,
    );
    race.tick_with_terrain(std::slice::from_ref(&ground));
    assert_eq!(race.racers()[3].mode, ExpertRacerMode::Landing);
    assert_eq!(race.racers()[3].yspeed, 0.0);
    for _ in 0..16 {
        race.tick();
    }
    assert_eq!(race.racers()[3].mode, ExpertRacerMode::Running);
    assert_eq!(race.racers()[3].animation_frame, 30);
}

#[test]
fn expert_roster_uses_root_skill_levels_random_enemy_level_and_exact_start_lanes() {
    let race = ExpertRace::new(
        ExpertCourse::UpTheVolcano,
        [35.0, 80.0, 15.0],
        [0.0, 0.5, 0.999],
    );
    let racers = race.racers();
    assert_eq!(
        racers.map(|racer| racer.id),
        [
            ExpertRacerId::RivalOne,
            ExpertRacerId::RivalTwo,
            ExpertRacerId::RivalThree,
            ExpertRacerId::Player
        ]
    );
    assert_eq!(racers.map(|racer| racer.world_x), [-2734.0; 4]);
    assert_eq!(
        racers.map(|racer| racer.world_y),
        [245.25, 301.45, 357.65, 413.9]
    );
    assert_eq!(
        racers.map(|racer| racer.ai_level),
        [Some(1050.0), Some(1100.0), Some(1149.9), None]
    );
    assert_eq!(racers[0].run_level, 1050.0);
    assert_eq!(racers[0].fly_level, 1050.0);
    assert_eq!(racers[0].swim_level, 1050.0);
    assert_eq!(racers[3].run_level, 35.0);
    assert_eq!(racers[3].fly_level, 80.0);
    assert_eq!(racers[3].swim_level, 15.0);
    assert_eq!(
        racers.map(|racer| racer.mode),
        [ExpertRacerMode::Running; 4]
    );
}

#[test]
fn expert_countdown_releases_all_four_event_frames_at_sprite_frame_150() {
    let mut race = ExpertRace::new(ExpertCourse::AcrossTheRiver, [0.0; 3], [0.5; 3]);
    assert_eq!(race.countdown_frame(), 1);
    assert!(!race.go());
    for _ in 0..148 {
        race.tick();
    }
    assert_eq!(race.countdown_frame(), 149);
    assert!(!race.go());
    race.tick();
    assert_eq!(race.countdown_frame(), 150);
    assert!(race.go());
    assert_eq!(race.countdown_asset_frame(), None);
}

#[test]
fn expert_running_uses_source_initial_delay_and_frame_pose_x_terms() {
    let mut race = ExpertRace::new(ExpertCourse::OverTheVolcano, [100.0, 50.0, 20.0], [0.5; 3]);
    let start_x = race.racers()[3].world_x;
    for _ in 0..149 {
        race.tick();
    }
    assert!(race.go());
    race.tick();
    for _ in 0..31 {
        race.tick();
    }
    assert_eq!(race.racers()[3].animation_frame, 1);
    assert_eq!(race.racers()[3].world_x, start_x);
    race.tick();
    assert_eq!(race.racers()[3].animation_frame, 2);
    assert_eq!(race.racers()[3].delay, 16.5);
    race.tick();
    assert_eq!(race.racers()[3].animation_frame, 3);
    assert!((race.racers()[3].world_x - (start_x + 1.0 / 3.0)).abs() < 1e-9);
}

#[test]
fn expert_camera_follows_one_eighth_per_tick_and_clamps_each_source_track() {
    let mut race = ExpertRace::new(ExpertCourse::AcrossTheRiver, [0.0; 3], [0.5; 3]);
    assert_eq!(race.camera().x(), -100.0);
    assert_eq!(
        race.camera().world_to_stage_at_start(-363.5, 183.9),
        (56.5, 183.9)
    );

    race.racer_mut(ExpertRacerId::Player).world_x = 1_000.0;
    race.tick();
    assert!((race.camera().x() - 37.5).abs() < 1e-9);

    race.racer_mut(ExpertRacerId::Player).world_x = 20_000.0;
    race.tick();
    assert_eq!(race.camera().x(), 1340.0);
    race.racer_mut(ExpertRacerId::Player).world_x = -20_000.0;
    race.tick();
    assert_eq!(race.camera().x(), -120.0);
}

#[test]
fn expert_source_layouts_capture_each_racer_camera_finish_and_sensor_placement() {
    let expected = [
        (
            ExpertCourse::UpTheVolcano,
            -2734.0,
            [245.25, 301.45, 357.65, 413.9],
            -2460.5,
            -2460.0,
            -1700.0,
            -1450.0,
            60.0,
        ),
        (
            ExpertCourse::OverTheVolcano,
            -1504.0,
            [45.25, 61.45, 77.65, 93.9],
            -1230.0,
            -1230.0,
            -850.0,
            -640.0,
            105.0,
        ),
        (
            ExpertCourse::AcrossTheRiver,
            -363.5,
            [35.25, 84.8, 134.35, 183.9],
            -100.0,
            -120.0,
            1340.0,
            1550.0,
            177.0,
        ),
        (
            ExpertCourse::VolcanoChallenge,
            -2734.0,
            [245.25, 301.45, 357.65, 413.9],
            -2460.0,
            -2460.0,
            1680.0,
            1950.0,
            110.0,
        ),
    ];

    for (course, start_x, start_y, camera_x, min_x, max_x, finish_x, finish_y) in expected {
        let layout = course.layout();
        assert_eq!(layout.start_world_x, start_x);
        assert_eq!(layout.start_world_y, start_y);
        assert_eq!(layout.camera.start_x, camera_x);
        assert_eq!(layout.camera.min_x, min_x);
        assert_eq!(layout.camera.max_x, max_x);
        assert_eq!(layout.finish_rect.x, finish_x);
        assert_eq!(layout.finish_rect.y, finish_y);
        assert_eq!(layout.finish_rect.width, 55.619_308_471_679_69);
        assert_eq!(layout.finish_rect.height, 423.165_738_677_978_5);
        assert_eq!(layout.launch_sensor.x, -1390.0);
        assert_eq!(layout.water_sensor.x, -1341.0);
        assert_eq!(layout.exit_sensor.x, -1104.95);
        assert_eq!(layout.terrain.len(), 3);
    }
}

#[test]
fn expert_tier_gate_and_result_menu_follow_their_source_button_targets() {
    assert_eq!(race_expert::expert_tier_gate_target(21, 569), Some(40));
    assert_eq!(race_expert::expert_tier_gate_target(20, 569), None);
    assert_eq!(race_expert::expert_tier_gate_target(21, 572), None);
    for result_frame in [42, 44, 46, 48] {
        assert_eq!(
            race_expert::expert_result_menu_target(result_frame, 378),
            Some(9)
        );
    }
    assert_eq!(race_expert::expert_result_menu_target(41, 378), None);
    assert_eq!(race_expert::expert_result_menu_target(42, 379), None);
}

#[test]
fn expert_course_buttons_route_from_frame_40_to_their_source_event_frames() {
    let cases = [
        (
            729,
            ExpertCourse::UpTheVolcano,
            ExpertNavigationAction::NextFrame,
            41,
        ),
        (
            733,
            ExpertCourse::OverTheVolcano,
            ExpertNavigationAction::GotoAndStop(43),
            43,
        ),
        (
            736,
            ExpertCourse::AcrossTheRiver,
            ExpertNavigationAction::GotoAndStop(45),
            45,
        ),
        (
            739,
            ExpertCourse::VolcanoChallenge,
            ExpertNavigationAction::GotoAndStop(47),
            47,
        ),
    ];

    for (button, course, action, event_frame) in cases {
        let route = ExpertCourse::from_gate_button(40, button).expect("Expert gate button");
        assert_eq!(route.course, course);
        assert_eq!(route.action, action);
        assert_eq!(route.event_frame, event_frame);
        assert_eq!(route.result_frame, event_frame + 1);
    }

    assert_eq!(ExpertCourse::from_gate_button(39, 729), None);
    assert_eq!(ExpertCourse::from_gate_button(40, 732), None);
    assert_eq!(
        ExpertCourse::from_event_frame(41),
        Some(ExpertCourse::UpTheVolcano)
    );
    assert_eq!(ExpertCourse::from_event_frame(42), None);
    assert_eq!(
        ExpertCourse::from_result_frame(48),
        Some(ExpertCourse::VolcanoChallenge)
    );
}

#[test]
fn expert_mask_raster_origins_include_exported_symbol_shape_bounds() {
    let terrain = ExpertCourse::UpTheVolcano.layout().terrain;
    let origins = terrain.map(|placement| placement.raster_origin());
    for (actual, expected) in
        origins
            .into_iter()
            .zip([(-794.35, -198.95), (-199.95, 277.35), (-2781.9, 80.0)])
    {
        assert!((actual.0 - expected.0).abs() < 1e-9);
        assert!((actual.1 - expected.1).abs() < 1e-9);
    }
}

fn expert_source_masks(course: ExpertCourse) -> Vec<ExpertAlphaMask> {
    course
        .layout()
        .terrain
        .into_iter()
        .map(|placement| {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
                "assets/native/sprites/DefineSprite_{}/1.png",
                placement.symbol_id
            ));
            let bytes = std::fs::read(path).expect("exported Expert terrain asset");
            let image = macroquad::texture::Image::from_file_with_format(&bytes, None)
                .expect("decode exported Expert terrain alpha");
            let (raster_x, raster_y) = placement.raster_origin();
            ExpertAlphaMask::new(
                placement.symbol_id,
                image.width(),
                image.height(),
                image
                    .get_image_data()
                    .iter()
                    .map(|pixel| pixel[3])
                    .collect(),
                raster_x,
                raster_y,
                1.0,
                1.0,
            )
        })
        .collect()
}

#[test]
fn expert_up_the_volcano_source_duration_covers_extreme_rival_rolls() {
    let course = ExpertCourse::UpTheVolcano;
    let masks = expert_source_masks(course);
    for random_units in [[0.0; 3], [0.999; 3], [0.0, 0.5, 0.999]] {
        let mut race = ExpertRace::new(course, [1500.0; 3], random_units);
        let mut ticks = 0;
        while ticks < 10_000 && race.root_transition().is_none() {
            race.tick_with_terrain(&masks);
            ticks += 1;
        }
        println!(
            "UpTheVolcano random={random_units:?}: {ticks} ticks, player place {:?}",
            race.finish_order().player_place()
        );
        assert_eq!(race.root_transition(), Some(course.result_frame()));
        assert!(race.finished());
    }
}

#[test]
fn expert_source_races_reach_their_results_without_teleporting_racers_to_the_finish() {
    for course in ExpertCourse::ALL {
        let masks = expert_source_masks(course);
        let mut race = ExpertRace::new(course, [1500.0; 3], [0.5; 3]);
        let mut ticks = 0;
        while ticks < 60_000 && race.root_transition().is_none() {
            race.tick_with_terrain(&masks);
            ticks += 1;
        }
        println!(
            "{course:?}: {ticks} 50 Hz source ticks, player place {:?}",
            race.finish_order().player_place()
        );
        assert_eq!(
            race.root_transition(),
            Some(course.result_frame()),
            "{course:?} did not reach its result in {ticks} source ticks: {:?}",
            race.racers()
        );
        assert!(
            race.finished(),
            "{course:?} stopped before all four finishers"
        );
    }
}
