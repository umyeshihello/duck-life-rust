pub mod save_data {
    pub use duck_life_desktop::save_data::*;
}

#[path = "../src/race_amateur.rs"]
mod race_amateur;

use race_amateur::{AmateurEvent, amateur_gate_route};

#[test]
fn amateur_gate_buttons_route_to_the_source_event_frames() {
    assert_eq!(amateur_gate_route(677), Some(AmateurEvent::BanisterClimb));
    assert_eq!(amateur_gate_route(680), Some(AmateurEvent::LeapOfFaith));
    assert_eq!(amateur_gate_route(683), Some(AmateurEvent::SwimmingPool));
    assert_eq!(amateur_gate_route(688), Some(AmateurEvent::RooftopJumping));
    assert_eq!(amateur_gate_route(999), None);
    assert_eq!(race_amateur::AMATEUR_GATE_FRAME, 31);
    assert_eq!(race_amateur::AMATEUR_GATE_MENU_TARGET_FRAME, 9);
    assert_eq!(AmateurEvent::BanisterClimb.event_frame(), 32);
    assert_eq!(AmateurEvent::LeapOfFaith.event_frame(), 34);
    assert_eq!(AmateurEvent::SwimmingPool.event_frame(), 36);
    assert_eq!(AmateurEvent::RooftopJumping.event_frame(), 38);
    assert_eq!(AmateurEvent::BanisterClimb.result_frame(), 33);
    assert_eq!(AmateurEvent::LeapOfFaith.result_frame(), 35);
    assert_eq!(AmateurEvent::SwimmingPool.result_frame(), 37);
    assert_eq!(AmateurEvent::RooftopJumping.result_frame(), 39);
    assert_eq!(AmateurEvent::BanisterClimb.label(), "Banister Climb");
    assert_eq!(AmateurEvent::LeapOfFaith.label(), "Leap of Faith");
    assert_eq!(AmateurEvent::SwimmingPool.label(), "Swimming Pool");
    assert_eq!(AmateurEvent::RooftopJumping.label(), "Rooftop Jumping");
}

#[test]
fn amateur_event_specs_preserve_source_sensor_layouts_and_camera_callback_order() {
    let expected = [
        (
            AmateurEvent::BanisterClimb,
            124,
            400.0,
            100.0,
            100.0,
            4,
            4,
            2,
            43,
            720.0,
        ),
        (
            AmateurEvent::LeapOfFaith,
            45,
            400.0,
            200.0,
            200.0,
            4,
            4,
            3,
            67,
            60.0,
        ),
        (
            AmateurEvent::SwimmingPool,
            43,
            400.0,
            100.0,
            200.0,
            4,
            4,
            3,
            93,
            -850.0,
        ),
        (
            AmateurEvent::RooftopJumping,
            45,
            600.0,
            200.0,
            200.0,
            4,
            5,
            3,
            49,
            2300.0,
        ),
    ];
    assert_eq!(AmateurEvent::ALL.len(), 4);
    assert_eq!(
        race_amateur::AmateurRacerId::ALL,
        [
            race_amateur::AmateurRacerId::RivalOne,
            race_amateur::AmateurRacerId::RivalTwo,
            race_amateur::AmateurRacerId::RivalThree,
            race_amateur::AmateurRacerId::Player,
        ]
    );
    assert_eq!(
        race_amateur::AmateurRacerId::ALL.map(|id| id.ground_probe_y_offset()),
        [25.0, 25.0, 23.0, 30.0]
    );
    for (
        event,
        camera_depth,
        enemy,
        fly_div,
        swim_div,
        jumps,
        flights,
        swims,
        finish_depth,
        finish_x,
    ) in expected
    {
        let spec = event.spec();
        assert_eq!(spec.gate_frame, 31);
        assert_eq!(amateur_gate_route(spec.gate_button_symbol), Some(event));
        assert_eq!(spec.event_frame, event.event_frame());
        assert_eq!(spec.result_frame, event.result_frame());
        assert_eq!(spec.enemy_level, enemy);
        assert_eq!(spec.flight_divisor, fly_div);
        assert_eq!(spec.swim_divisor, swim_div);
        assert_eq!(spec.jump_sensors.len(), jumps);
        assert_eq!(spec.flight_sensors.len(), flights);
        assert_eq!(spec.swim_sensors.len(), swims);
        assert_eq!(spec.finish_sensor.depth, finish_depth);
        assert_eq!(spec.finish_sensor.x, finish_x);
        assert_eq!(spec.camera_depth, camera_depth);
        assert_eq!(
            spec.camera_updates_after_racers,
            camera_depth > spec.racers[0].depth
        );
        assert!(
            spec.jump_sensors
                .iter()
                .all(|sensor| sensor.symbol_id == 602)
        );
        assert!(
            spec.flight_sensors
                .iter()
                .all(|sensor| sensor.symbol_id == 634)
        );
        assert_eq!(spec.ground_sensor.symbol_id, 710);
    }
}

#[test]
fn amateur_rosters_use_source_start_transforms_and_random_enemy_levels() {
    use race_amateur::{AmateurMode, AmateurRace, AmateurRacerId};

    let expected = [
        (
            AmateurEvent::BanisterClimb,
            400.0,
            -31.5,
            [229.75, 292.6, 355.45, 418.4],
            140.0,
            142.0,
            450.0,
        ),
        (
            AmateurEvent::LeapOfFaith,
            400.0,
            -879.5,
            [59.75, 122.6, 185.45, 248.4],
            -610.0,
            -610.0,
            -200.0,
        ),
        (
            AmateurEvent::SwimmingPool,
            400.0,
            -2289.5,
            [59.75, 122.6, 185.45, 248.4],
            -2090.0,
            -2090.0,
            -1050.0,
        ),
        (
            AmateurEvent::RooftopJumping,
            600.0,
            -2734.0,
            [39.75, 55.95, 72.15, 88.4],
            -2460.0,
            -2460.0,
            2050.0,
        ),
    ];

    for (event, enemy_base, start_x, ys, camera, min_x, max_x) in expected {
        let race = AmateurRace::new(event, [35.0, 80.0, 15.0], [0.0, 0.5, 0.999]);
        assert_eq!(race.event(), event);
        assert_eq!(race.event_frame(), event.event_frame());
        assert_eq!(race.result_frame(), event.result_frame());
        assert_eq!(
            race.racers().map(|r| r.id),
            [
                AmateurRacerId::RivalOne,
                AmateurRacerId::RivalTwo,
                AmateurRacerId::RivalThree,
                AmateurRacerId::Player,
            ]
        );
        assert_eq!(
            race.racers().map(|r| (r.world_x, r.world_y)),
            [
                (start_x, ys[0]),
                (start_x, ys[1]),
                (start_x, ys[2]),
                (start_x, ys[3]),
            ]
        );
        assert_eq!(
            race.racers().map(|r| r.scale),
            [1.0, 0.890_914_9, 1.109_085_1, 1.0]
        );
        assert_eq!(
            race.racers().map(|r| r.ai_level),
            [
                Some(enemy_base - 50.0),
                Some(enemy_base),
                Some(enemy_base + 49.9),
                None,
            ]
        );
        assert_eq!(race.racers()[0].run_level, enemy_base - 50.0);
        assert_eq!(race.racers()[0].fly_level, enemy_base - 50.0);
        assert_eq!(race.racers()[0].swim_level, enemy_base - 50.0);
        assert_eq!(race.racers()[3].run_level, 35.0);
        assert_eq!(race.racers()[3].fly_level, 80.0);
        assert_eq!(race.racers()[3].swim_level, 15.0);
        assert!(race.racers().iter().all(|r| r.mode == AmateurMode::Running));
        assert_eq!(race.camera().x(), camera);
        assert_eq!(race.camera().bounds(), (min_x, max_x));
    }
}

#[test]
fn amateur_countdown_gates_frame_based_running_and_the_camera_tracks_afterward() {
    use race_amateur::{AmateurCamera, AmateurRace};

    let mut race = AmateurRace::new(
        AmateurEvent::BanisterClimb,
        [100.0, 80.0, 15.0],
        [0.2, 0.4, 0.6],
    );
    let start = race.racers()[3].world_x;
    assert_eq!(race.countdown_frame(), 1);
    assert_eq!(race.countdown_asset_frame(), Some(1));
    assert!(!race.go());
    assert_eq!(
        race.racers()[3].screen_position(race.camera()),
        (148.5, 418.4)
    );

    for _ in 0..148 {
        race.tick();
    }
    assert_eq!(race.countdown_frame(), 149);
    assert!(!race.go());
    assert_eq!(race.racers()[3].world_x, start);
    race.tick();
    assert_eq!(race.countdown_frame(), 150);
    assert_eq!(race.countdown_asset_frame(), None);
    assert!(race.go());
    assert_eq!(race.racers()[3].world_x, start);

    for _ in 0..16 {
        race.tick();
    }
    assert_eq!(race.racers()[3].animation_frame, 1);
    race.tick();
    assert_eq!(race.racers()[3].animation_frame, 2);
    assert_eq!(race.racers()[3].world_x, start);
    race.tick();
    assert_eq!(race.racers()[3].animation_frame, 3);
    assert!((race.racers()[3].world_x - start - (100.0 / 100.0 - 100.0 / 150.0)).abs() < 1e-9);

    let mut rooftop_camera = AmateurCamera::for_event(AmateurEvent::RooftopJumping);
    rooftop_camera.tick(0.0);
    assert_eq!(rooftop_camera.x(), -2152.5);
    for _ in 0..500 {
        rooftop_camera.tick(10_000.0);
    }
    assert_eq!(rooftop_camera.x(), 2050.0);
}

#[test]
fn amateur_per_frame_sensor_contacts_drive_jump_flight_swim_and_landing_modes() {
    use race_amateur::{AmateurFrameContacts, AmateurMode, AmateurRace, AmateurRacerId};

    let mut jump_race = AmateurRace::new(AmateurEvent::BanisterClimb, [0.0; 3], [0.5; 3]);
    for _ in 0..149 {
        jump_race.tick();
    }
    for _ in 0..17 {
        jump_race.tick();
    }
    let player_y_before_jump_frame = jump_race.racers()[3].world_y;
    let mut jump = AmateurFrameContacts::default();
    jump.racers[AmateurRacerId::Player.index()].jump_sensor_mask = 1;
    jump_race.tick_with_contacts(jump);
    assert_eq!(jump_race.racers()[3].mode, AmateurMode::Paused);
    assert_eq!(jump_race.racers()[3].animation_frame, 13);
    assert_eq!(
        jump_race.racers()[3].world_y,
        player_y_before_jump_frame + 15.0
    );
    assert_eq!(jump_race.racers()[3].jumped_sensor_mask(), 1);

    let mut launch_race = AmateurRace::new(AmateurEvent::LeapOfFaith, [0.0; 3], [0.5; 3]);
    for _ in 0..149 {
        launch_race.tick();
    }
    let mut launch = AmateurFrameContacts::default();
    launch.racers[AmateurRacerId::Player.index()].flight_sensor_mask = 1;
    launch_race.tick_with_contacts(launch);
    assert_eq!(launch_race.racers()[3].mode, AmateurMode::Flying);
    assert_eq!(launch_race.racers()[3].animation_frame, 13);
    let x_at_launch = launch_race.racers()[3].world_x;
    let y_at_launch = launch_race.racers()[3].world_y;
    for _ in 0..10 {
        launch_race.tick();
    }
    assert_eq!(launch_race.racers()[3].animation_frame, 23);
    assert_eq!(launch_race.racers()[3].mode, AmateurMode::Flying);
    assert!(
        (launch_race.racers()[3].world_x - x_at_launch - (10.0 * (20.0 + 0.0) / 200.0 + 70.0))
            .abs()
            < 1e-9
    );
    assert_eq!(launch_race.racers()[3].world_y, y_at_launch + 10.0);

    let mut swim_race = AmateurRace::new(AmateurEvent::BanisterClimb, [0.0, 0.0, 15.0], [0.5; 3]);
    for _ in 0..149 {
        swim_race.tick();
    }
    let mut swim = AmateurFrameContacts::default();
    swim.racers[3].swim_sensor_mask = 1;
    swim.racers[3].surface_penetration = 3;
    swim_race.tick_with_contacts(swim);
    assert_eq!(swim_race.racers()[3].mode, AmateurMode::Swimming);
    let swim_x = swim_race.racers()[3].world_x;
    let swim_y = swim_race.racers()[3].world_y;
    swim_race.tick();
    assert_eq!(swim_race.racers()[3].animation_frame, 31);
    assert!((swim_race.racers()[3].world_x - swim_x - 1.15).abs() < 1e-9);
    assert_eq!(swim_race.racers()[3].world_y, swim_y);
}

#[test]
fn amateur_ground_hit_resolves_running_water_and_flight_contacts() {
    use race_amateur::{AmateurFrameContacts, AmateurMode, AmateurRace};

    let mut running = AmateurRace::new(AmateurEvent::BanisterClimb, [0.0; 3], [0.5; 3]);
    for _ in 0..149 {
        running.tick();
    }
    let y = running.racers()[3].world_y;
    let mut floor = AmateurFrameContacts::default();
    floor.racers[3].ground_penetration = 3;
    running.tick_with_contacts(floor);
    assert_eq!(running.racers()[3].world_y, y - 3.0);
    assert_eq!(running.racers()[3].yspeed, 0.0);
    assert_eq!(running.racers()[3].mode, AmateurMode::Running);

    let mut swimming = AmateurRace::new(AmateurEvent::SwimmingPool, [0.0; 3], [0.5; 3]);
    for _ in 0..149 {
        swimming.tick();
    }
    let mut water = AmateurFrameContacts::default();
    water.racers[3].swim_sensor_mask = 1;
    water.racers[3].surface_penetration = 2;
    swimming.tick_with_contacts(water);
    assert_eq!(swimming.racers()[3].mode, AmateurMode::Swimming);
    let y = swimming.racers()[3].world_y;
    let mut shore = AmateurFrameContacts::default();
    shore.racers[3].ground_penetration = 3;
    swimming.tick_with_contacts(shore);
    assert_eq!(swimming.racers()[3].mode, AmateurMode::Running);
    assert_eq!(swimming.racers()[3].animation_frame, 1);
    assert_eq!(swimming.racers()[3].world_y, y - 3.0);

    let mut landing = AmateurRace::new(AmateurEvent::LeapOfFaith, [0.0; 3], [0.5; 3]);
    for _ in 0..149 {
        landing.tick();
    }
    let mut launch = AmateurFrameContacts::default();
    launch.racers[3].flight_sensor_mask = 1;
    landing.tick_with_contacts(launch);
    for _ in 0..10 {
        landing.tick();
    }
    assert_eq!(landing.racers()[3].animation_frame, 23);
    let mut land_on_floor = AmateurFrameContacts::default();
    land_on_floor.racers[3].ground_penetration = 1;
    landing.tick_with_contacts(land_on_floor);
    assert_eq!(landing.racers()[3].mode, AmateurMode::Paused);
    assert_eq!(landing.racers()[3].yspeed, 0.0);
    for _ in 0..7 {
        landing.tick();
    }
    assert_eq!(landing.racers()[3].mode, AmateurMode::Running);
    assert_eq!(landing.racers()[3].animation_frame, 30);
}

#[test]
fn amateur_event_specific_flight_and_swim_speeds_use_their_root_script_divisors() {
    use race_amateur::{AmateurFrameContacts, AmateurMode, AmateurRace};

    for (event, flight_divisor, swim_divisor) in [
        (AmateurEvent::BanisterClimb, 100.0, 100.0),
        (AmateurEvent::LeapOfFaith, 200.0, 200.0),
        (AmateurEvent::SwimmingPool, 100.0, 200.0),
        (AmateurEvent::RooftopJumping, 200.0, 200.0),
    ] {
        let mut flying = AmateurRace::new(event, [0.0, 80.0, 30.0], [0.5; 3]);
        for _ in 0..149 {
            flying.tick();
        }
        let mut enter_flight = AmateurFrameContacts::default();
        enter_flight.racers[3].flight_sensor_mask = 1;
        flying.tick_with_contacts(enter_flight);
        assert_eq!(flying.racers()[3].mode, AmateurMode::Flying);
        let x = flying.racers()[3].world_x;
        flying.tick();
        assert!((flying.racers()[3].world_x - x - 100.0 / flight_divisor).abs() < 1e-9);

        let mut swimming = AmateurRace::new(event, [0.0, 80.0, 30.0], [0.5; 3]);
        for _ in 0..149 {
            swimming.tick();
        }
        let mut enter_water = AmateurFrameContacts::default();
        enter_water.racers[3].swim_sensor_mask = 1;
        enter_water.racers[3].surface_penetration = 1;
        swimming.tick_with_contacts(enter_water);
        assert_eq!(swimming.racers()[3].mode, AmateurMode::Swimming);
        let x = swimming.racers()[3].world_x;
        swimming.tick();
        assert!((swimming.racers()[3].world_x - x - (1.0 + 30.0 / swim_divisor)).abs() < 1e-9);
    }
}

#[test]
fn amateur_finish_contacts_follow_source_order_and_transition_to_each_result_frame() {
    use race_amateur::{AmateurRace, AmateurRacerId};

    for (event, result_frame) in [
        (AmateurEvent::BanisterClimb, 33),
        (AmateurEvent::LeapOfFaith, 35),
        (AmateurEvent::SwimmingPool, 37),
        (AmateurEvent::RooftopJumping, 39),
    ] {
        let mut race = AmateurRace::new(event, [0.0; 3], [0.5; 3]);
        assert!(!race.observe_finish_frame([false, false, false, true]));
        assert_eq!(race.finish_order().player_place(), Some(1));
        assert!(race.observe_finish_frame([true, true, true, true]));
        assert_eq!(
            race.finish_order().placements(),
            [
                Some(AmateurRacerId::Player),
                Some(AmateurRacerId::RivalOne),
                Some(AmateurRacerId::RivalTwo),
                Some(AmateurRacerId::RivalThree),
            ]
        );
        assert_eq!(race.result_transition_frame(), Some(result_frame));
        assert!(race.observe_finish_frame([true; 4]));
        assert_eq!(
            race.finish_order().placements()[0],
            Some(AmateurRacerId::Player)
        );
    }
}

#[test]
fn amateur_first_place_results_award_each_source_unlock_once_and_other_places_do_not() {
    use race_amateur::{AmateurEvent, settle_amateur_result};
    use save_data::{RuntimeData, SavedData};

    let awards = [
        (
            AmateurEvent::BanisterClimb,
            5,
            3,
            "colour5",
            "You win 100 coins and have unlocked the colour \"Boring Grey\" (you can purchase this in the shop for 50 coins)",
        ),
        (
            AmateurEvent::LeapOfFaith,
            6,
            4,
            "colour6",
            "You win 100 coins and have unlocked the colour \"Midnight Black\" (you can purchase this in the shop for 50 coins)",
        ),
        (
            AmateurEvent::SwimmingPool,
            7,
            5,
            "colour7",
            "You win 100 coins and have unlocked the colour \"Pretty Pink\" (you can purchase this in the shop for 50 coins)",
        ),
        (
            AmateurEvent::RooftopJumping,
            3,
            1,
            "hat3",
            "You win 100 coins and have unlocked the propeller hat (you can purchase this in the shop for 100 coins)",
        ),
    ];
    for (event, unlock_id, index, save_key, details) in awards {
        let mut runtime = RuntimeData {
            money: 25.0,
            ..RuntimeData::default()
        };
        let mut saved = SavedData::default();
        let result = settle_amateur_result(event, 1, &mut runtime, &mut saved).unwrap();
        assert_eq!(result.position, "You came first!");
        assert_eq!(result.details, details);
        assert_eq!(result.reward_coins, 100);
        assert!(result.flush_unlock_immediately);
        assert_eq!(result.unlock_id, unlock_id);
        assert_eq!(result.result_frame, event.result_frame());
        assert_eq!(result.menu_target_frame, 9);
        assert_eq!(result.unlock_key, Some(save_key));
        assert_eq!(runtime.money, 125.0);
        if save_key.starts_with("colour") {
            assert_eq!(runtime.colour_unlocks[index], 1.0);
        } else {
            assert_eq!(runtime.hat_unlocks[index], 1.0);
        }
        assert_eq!(saved.get(save_key), Some(1.0));
        assert_eq!(saved.get("money"), None);
        let repeated = settle_amateur_result(event, 1, &mut runtime, &mut saved).unwrap();
        assert!(!repeated.reward_awarded);
        assert_eq!(repeated.reward_coins, 0);
        assert!(!repeated.flush_unlock_immediately);
        assert_eq!(
            repeated.details,
            "You have already won the prizes for this race"
        );
        assert_eq!(runtime.money, 125.0);
    }

    let mut runtime = RuntimeData {
        money: 10.0,
        ..RuntimeData::default()
    };
    let mut saved = SavedData::default();
    for (place, position, details) in [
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
    ] {
        let result =
            settle_amateur_result(AmateurEvent::BanisterClimb, place, &mut runtime, &mut saved)
                .unwrap();
        assert_eq!(result.position, position);
        assert_eq!(result.details, details);
        assert_eq!(result.reward_coins, 0);
        assert!(!result.flush_unlock_immediately);
    }
    assert_eq!(runtime.money, 10.0);
    assert!(
        settle_amateur_result(AmateurEvent::BanisterClimb, 0, &mut runtime, &mut saved).is_none()
    );
}

#[test]
fn amateur_scene_contact_probes_map_source_sensor_transforms_to_race_contacts() {
    use race_amateur::{AmateurContactPose, AmateurMode, amateur_scene_contacts};

    let far = AmateurContactPose {
        x: -10_000.0,
        y: -10_000.0,
        scale: 1.0,
        animation_frame: 3,
        mode: AmateurMode::Running,
    };
    let event = AmateurEvent::BanisterClimb;
    let spec = event.spec();
    let mut racers = [far; 4];
    let jump = spec.jump_sensors[0];
    racers[0] = AmateurContactPose {
        x: jump.x,
        y: jump.y,
        ..far
    };
    let flight = spec.flight_sensors[0];
    racers[1] = AmateurContactPose {
        x: flight.x,
        y: flight.y,
        animation_frame: 1,
        ..far
    };
    let water = spec
        .swim_sensors
        .iter()
        .find(|sensor| sensor.symbol_id == 707)
        .unwrap();
    racers[2] = AmateurContactPose {
        x: water.x + 250.0,
        y: water.y + 20.0,
        ..far
    };
    racers[3] = AmateurContactPose {
        x: 10_000.0,
        y: 453.0,
        animation_frame: 1,
        ..far
    };

    let contacts = amateur_scene_contacts(event, racers);
    assert_eq!(contacts.frame.racers[0].jump_sensor_mask, 1);
    assert_eq!(contacts.frame.racers[1].flight_sensor_mask, 1);
    assert_eq!(contacts.frame.racers[2].swim_sensor_mask, 2);
    assert_eq!(contacts.frame.racers[3].ground_penetration, 3);
    assert_eq!(contacts.finish_overlaps_by_roster, [false; 4]);
}

#[test]
fn amateur_finish_sensor_overlap_is_detected_for_each_event() {
    use race_amateur::{AmateurContactPose, AmateurMode, amateur_scene_contacts};

    for event in AmateurEvent::ALL {
        let sensor = event.spec().finish_sensor;
        let far = AmateurContactPose {
            x: -10_000.0,
            y: -10_000.0,
            scale: 1.0,
            animation_frame: 1,
            mode: AmateurMode::Running,
        };
        let mut racers = [far; 4];
        racers[3] = AmateurContactPose {
            x: sensor.x,
            y: 453.0,
            ..far
        };
        assert_eq!(
            amateur_scene_contacts(event, racers).finish_overlaps_by_roster,
            [false, false, false, true],
            "finish sensor for {:?}",
            event
        );
    }
}

#[test]
fn rooftop_background_composes_source_rasters_across_the_camera_range() {
    use duck_life_desktop::rooftop_scene::{RooftopRasterAsset, rooftop_static_rasters};
    use race_amateur::AmateurCamera;

    let layers = rooftop_static_rasters();
    assert_eq!(layers.len(), 16);
    assert!(layers.windows(2).all(|pair| pair[0].depth < pair[1].depth));
    assert!(
        layers
            .iter()
            .all(|layer| ![602, 622, 628, 632, 634, 639, 710].contains(&layer.symbol_id))
    );

    let track = layers.iter().find(|layer| layer.symbol_id == 690).unwrap();
    assert_eq!(track.depth, 40);
    assert_eq!(track.raster_origin, (-2760.5, 499.5));
    assert_eq!(track.size, (5111.0, 91.0));
    let mut camera = AmateurCamera::for_event(AmateurEvent::RooftopJumping);
    let start = track.screen_origin(camera.x(), 240.0);
    assert!((start.0 - 19.5).abs() < 0.001);
    assert!((start.1 - 499.5).abs() < 0.001);

    for _ in 0..1000 {
        camera.tick(2050.0);
    }
    assert!((camera.x() - 2050.0).abs() < 1e-6);
    let far = track.screen_origin(camera.x(), 240.0);
    assert!((far.0 + 4490.5).abs() < 0.001);

    let clouds = layers
        .iter()
        .filter(|layer| layer.asset == RooftopRasterAsset::Cloud)
        .collect::<Vec<_>>();
    assert_eq!(clouds.len(), 8);
    assert!(
        (clouds[0]
            .screen_origin(
                AmateurCamera::for_event(AmateurEvent::RooftopJumping).x(),
                240.0
            )
            .0
            - 283.6)
            .abs()
            < 0.001
    );
    assert!((clouds[7].screen_origin(camera.x(), 240.0).0 - 257.6).abs() < 0.001);
}

#[test]
fn rooftop_hill_pixels_apply_the_frame38_source_color_transform() {
    use duck_life_desktop::rooftop_scene::transform_rooftop_hill_rgba;

    assert_eq!(
        transform_rooftop_hill_rgba([0, 0, 0, 255]),
        [128, 77, 0, 255]
    );
    assert_eq!(
        transform_rooftop_hill_rgba([255, 255, 255, 255]),
        [255, 204, 127, 255]
    );
}

#[test]
fn rooftop_scene_uses_the_exported_swf_stage_background_color() {
    assert_eq!(
        duck_life_desktop::rooftop_scene::ROOFTOP_BACKGROUND_RGBA,
        [165, 216, 255, 255]
    );
}
