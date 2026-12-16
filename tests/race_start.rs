use duck_life_desktop::{
    game_flow::RaceCourse,
    race::{
        GreenValleyRace, RACE_GO_FRAME, ROCKY_WATER_ORIGIN_WORLD, RaceCamera, RaceFinishOrder,
        RaceRacerId, RaceResultText, RaceSimulation, RaceTerrainMask, RacerMode, RacerPalette,
        RockyCliffRace, begin_rocky_mode2_intro, race_colour_prize, race_result_text,
        resolve_racer_water,
    },
};

fn rocky_support_mask() -> RaceTerrainMask {
    RaceTerrainMask::new(1200, 371, vec![255; 1200 * 371], -2000.0, 109.0)
}

fn rocky_source_terrain_mask() -> RaceTerrainMask {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets/native/sprites/DefineSprite_624/1.png");
    let bytes = std::fs::read(path).unwrap();
    let image = macroquad::texture::Image::from_file_with_format(&bytes, None).unwrap();
    let alpha = image
        .get_image_data()
        .iter()
        .map(|pixel| pixel[3])
        .collect();
    RaceTerrainMask::new(
        image.width(),
        image.height(),
        alpha,
        duck_life_desktop::race::RACE_TERRAIN_ORIGIN_WORLD.0,
        duck_life_desktop::race::RACE_TERRAIN_ORIGIN_WORLD.1,
    )
}

fn rocky_source_water_mask() -> RaceTerrainMask {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets/native/sprites/DefineSprite_626/1.png");
    let bytes = std::fs::read(path).unwrap();
    let image = macroquad::texture::Image::from_file_with_format(&bytes, None).unwrap();
    let alpha = image
        .get_image_data()
        .iter()
        .map(|pixel| pixel[3])
        .collect();
    RaceTerrainMask::new(
        image.width(),
        image.height(),
        alpha,
        ROCKY_WATER_ORIGIN_WORLD.0,
        ROCKY_WATER_ORIGIN_WORLD.1,
    )
}

#[test]
fn green_valley_roster_matches_source_placements_and_enemy_level_rolls() {
    let race = GreenValleyRace::new([35.0, 80.0, 15.0], [0.0, 0.5, 0.999]);
    let racers = race.racers();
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
            (-1917.65, 34.65),
            (-1917.65, 70.75),
            (-1917.65, 106.85),
            (-1917.65, 142.95),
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
        [Some(20.0), Some(70.0), Some(119.9), None]
    );
    assert_eq!(racers[0].run_level, 20.0);
    assert_eq!(racers[0].fly_level, 20.0);
    assert_eq!(racers[0].swim_level, 20.0);
    assert_eq!(racers[3].run_level, 35.0);
    assert_eq!(racers[3].fly_level, 80.0);
    assert_eq!(racers[3].swim_level, 15.0);
    assert!(racers.iter().all(|racer| racer.mode == RacerMode::Running));
}

#[test]
fn countdown_reaches_go_on_source_frame_150_and_stays_stopped() {
    let mut race = GreenValleyRace::new([0.0; 3], [0.2; 3]);
    assert_eq!(race.countdown_frame(), 1);
    assert!(!race.go());

    for _ in 0..148 {
        race.tick();
    }
    assert_eq!(race.countdown_frame(), 149);
    assert!(!race.go());

    race.tick();
    assert_eq!(race.countdown_frame(), RACE_GO_FRAME);
    assert!(race.go());
    assert_eq!(race.countdown_asset_frame(), None);

    race.tick();
    assert_eq!(race.countdown_frame(), RACE_GO_FRAME);
    assert!(race.go());
}

#[test]
fn go_starts_the_source_running_delay_cycle_and_frame12_distance_step() {
    let mut race = GreenValleyRace::new([0.0; 3], [0.2; 3]);
    let player_start_x = race.racers()[3].world_x;
    for _ in 0..149 {
        race.tick();
    }
    assert!(race.go());
    assert_eq!(race.racers()[3].world_x, player_start_x);

    for _ in 0..17 {
        race.tick();
    }
    assert_eq!(race.racers()[3].animation_frame, 1);
    assert_eq!(race.racers()[3].world_x, player_start_x);

    race.tick();
    assert_eq!(race.racers()[3].animation_frame, 2);
    for _ in 0..10 {
        race.tick();
    }
    assert_eq!(race.racers()[3].animation_frame, 12);
    assert_eq!(race.racers()[3].sprite_frame_index(), 11);
    assert_eq!(race.racers()[3].world_x, player_start_x);

    race.tick();
    assert_eq!(race.racers()[3].animation_frame, 1);
    assert_eq!(race.racers()[3].world_x, player_start_x + 50.0);
    assert!((race.racers()[3].screen_position(race.camera()).0 - 78.0).abs() < 1e-3);
}

#[test]
fn running_animation_frame_applies_source_positive_and_negative_x_terms() {
    let mut race = GreenValleyRace::new([100.0, 0.0, 0.0], [0.2; 3]);
    for _ in 0..149 {
        race.tick();
    }
    for _ in 0..17 {
        race.tick();
    }
    assert_eq!(race.racers()[3].animation_frame, 2);
    let before = race.racers()[3].world_x;

    race.tick();

    let delta = race.racers()[3].world_x - before;
    assert!((delta - (100.0 / 100.0 - 100.0 / 150.0)).abs() < 1e-9);
    assert_eq!(race.racers()[3].animation_frame, 3);
}

#[test]
fn ruffle_start_layout_positions_four_tinted_ducks_in_four_lanes() {
    let race = GreenValleyRace::new([0.0; 3], [0.2; 3]);
    assert_eq!(
        race.racers().map(|racer| racer.screen_origin),
        [(28.0, -18.0), (28.0, 16.0), (28.0, 57.0), (28.0, 91.0),]
    );
    assert_eq!(
        race.racers().map(|racer| racer.source_scale),
        [1.0, 1.109_085_1, 0.890_914_9, 1.0]
    );
}

#[test]
fn source_camera_centers_its_world_point_and_keeps_race_start_anchored() {
    let camera = RaceCamera::new();
    assert_eq!(camera.world_to_stage(-1660.0, 240.0), (320.0, 240.0));
    let race = GreenValleyRace::new([35.0, 80.0, 15.0], [0.0, 0.5, 0.999]);
    assert_eq!(race.racers()[0].screen_position(&camera), (28.0, -18.0));
}

#[test]
fn source_camera_follows_one_eighth_per_frame_and_clamps_to_course_limits() {
    let mut camera = RaceCamera::new();
    camera.tick(-1000.0);
    assert!((camera.x() - -1577.5).abs() < 1e-9);
    for _ in 0..100 {
        camera.tick(-1000.0);
    }
    assert_eq!(camera.x(), -1330.0);
    camera.tick(-10_000.0);
    assert_eq!(camera.x(), -1660.0);
}

#[test]
fn source_placeobject3_color_matrices_map_default_yellow_to_racer_palettes() {
    let yellow = [255, 255, 0, 255];
    assert_eq!(
        RacerPalette::Green.transform_rgba(yellow),
        [161, 255, 12, 255]
    );
    assert_eq!(
        RacerPalette::Pink.transform_rgba(yellow),
        [255, 173, 255, 255]
    );
    assert_eq!(
        RacerPalette::Orange.transform_rgba(yellow),
        [255, 209, 56, 255]
    );
    assert_eq!(RacerPalette::Yellow.transform_rgba(yellow), yellow);
}

#[test]
fn rocky_cliff_frame_25_roster_and_camera_match_source_placements() {
    let race = RockyCliffRace::new([35.0, 80.0, 15.0], [0.0, 0.5, 1.0]);
    let racers = race.racers();
    assert_eq!(
        racers.map(|racer| (racer.world_x, racer.world_y)),
        [
            (-1014.0, 32.5),
            (-1014.0, 48.3),
            (-1014.0, 64.1),
            (-1014.0, 80.0),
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
    assert_eq!(race.camera().x(), -780.0);
    assert_eq!(race.camera().world_to_stage(-1014.0, 240.0), (86.0, 240.0));
    assert_eq!(race.countdown_frame(), 1);
}

#[test]
fn rocky_cliff_jump_sensor_starts_frame_13_then_transitions_to_flight() {
    let mut race = RockyCliffRace::new([1000.0, 0.0, 0.0], [0.5; 3]);
    let support = rocky_support_mask();
    for _ in 0..RACE_GO_FRAME {
        race.tick();
    }
    assert!(race.go());

    for _ in 0..500 {
        if race.jump_triggered(RaceRacerId::Player) {
            break;
        }
        race.tick_with_terrain(&support);
    }
    assert!(race.jump_triggered(RaceRacerId::Player));
    let player = &race.racers()[3];
    assert_eq!(player.mode, RacerMode::Jumping);
    assert_eq!(player.animation_frame, 13);
    assert_eq!(player.world_y, 76.0);
    let jump_x = player.world_x;

    for _ in 0..10 {
        race.tick();
    }
    let player = &race.racers()[3];
    assert_eq!(player.mode, RacerMode::Flying);
    assert_eq!(player.animation_frame, 23);
    assert_eq!(player.world_x, jump_x + 70.0);
    let flight_x = player.world_x;
    let flight_y = player.world_y;
    race.tick();
    let player = &race.racers()[3];
    assert!((player.world_x - (flight_x + 0.1)).abs() < 1e-9);
    assert_eq!(player.world_y, flight_y + 1.0);
}

#[test]
fn race_terrain_mask_samples_alpha_in_source_world_coordinates() {
    let mask = RaceTerrainMask::new(2, 2, vec![0, 255, 0, 0], -10.0, 20.0);
    assert!(!mask.hit_test(-10.25, 20.25));
    assert!(mask.hit_test(-8.75, 20.25));
    assert!(!mask.hit_test(-9.25, 21.25));
    assert!(!mask.hit_test(-11.0, 20.0));
}

#[test]
fn source_water_raster_origin_includes_shape_bounds_offset() {
    assert_eq!(ROCKY_WATER_ORIGIN_WORLD, (52.0, 411.95));
}

#[test]
fn rocky_cliff_landing_then_second_mode2_sensor_restarts_frame13() {
    let mut race = RockyCliffRace::new([1000.0, 0.0, 0.0], [0.5; 3]);
    let support = rocky_support_mask();
    for _ in 0..RACE_GO_FRAME {
        race.tick();
    }
    for _ in 0..500 {
        if race.jump_triggered(RaceRacerId::Player) {
            break;
        }
        race.tick_with_terrain(&support);
    }
    for _ in 0..10 {
        race.tick_with_terrain(&support);
    }
    let player = &race.racers()[3];
    assert_eq!(player.mode, RacerMode::Flying);
    let next_x = player.world_x + 0.1;
    let next_y = player.world_y + 1.0;
    let mask = RaceTerrainMask::new(1, 1, vec![255], next_x.floor(), (next_y + 30.0).floor());

    race.tick_with_terrain(&mask);
    let player = &race.racers()[3];
    assert_eq!(player.mode, RacerMode::Landing);
    assert_eq!(player.animation_frame, 23);
    assert_eq!(player.yspeed, 0.0);

    for _ in 0..7 {
        race.tick();
    }
    let player = &race.racers()[3];
    assert_eq!(player.mode, RacerMode::Running);
    assert_eq!(player.animation_frame, 30);
    race.tick();
    assert_eq!(race.racers()[3].mode, RacerMode::FlightIntro);
    assert_eq!(race.racers()[3].animation_frame, 13);
}

#[test]
fn rocky_cliff_race_assigns_all_four_source_finish_places() {
    let mut race = RockyCliffRace::new([1500.0; 3], [0.5; 3]);
    let terrain = rocky_source_terrain_mask();
    for _ in 0..RACE_GO_FRAME {
        race.tick();
    }
    for _ in 0..3000 {
        if race.finished() {
            break;
        }
        race.tick_with_terrain(&terrain);
    }

    assert!(
        race.finished(),
        "all four racers should reach the finish clip"
    );
    let placements = race.finish_order().placements();
    assert!(placements.iter().all(Option::is_some));
    let ids = placements.map(|place| place.expect("each racer must have a finishing place"));
    for (index, id) in ids.iter().enumerate() {
        assert!(!ids[index + 1..].contains(id));
    }
}

#[test]
fn finish_order_records_each_racer_once_in_first_crossing_order() {
    let mut finish = RaceFinishOrder::new();
    assert!(!finish.observe(RaceRacerId::Player, false));
    assert!(!finish.observe(RaceRacerId::Player, true));
    assert!(!finish.observe(RaceRacerId::Player, true));
    assert!(!finish.observe(RaceRacerId::RivalTwo, true));
    assert!(!finish.observe(RaceRacerId::RivalOne, true));
    assert!(finish.observe(RaceRacerId::RivalThree, true));
    assert!(finish.complete());
    assert_eq!(
        finish.placements(),
        [
            Some(RaceRacerId::Player),
            Some(RaceRacerId::RivalTwo),
            Some(RaceRacerId::RivalOne),
            Some(RaceRacerId::RivalThree),
        ]
    );
}

#[test]
fn player_place_is_the_source_finish_rank() {
    let mut finish = RaceFinishOrder::new();
    finish.observe(RaceRacerId::RivalOne, true);
    finish.observe(RaceRacerId::Player, true);
    assert_eq!(finish.player_place(), Some(2));
}

#[test]
fn beginner_race_prize_unlocks_match_source_result_frames() {
    assert_eq!(
        race_colour_prize(duck_life_desktop::game_flow::RaceCourse::GreenValley),
        Some((2, "Juicy Orange"))
    );
    assert_eq!(
        race_colour_prize(duck_life_desktop::game_flow::RaceCourse::RockyCliff),
        Some((3, "Crazy Red"))
    );
    assert_eq!(
        race_colour_prize(duck_life_desktop::game_flow::RaceCourse::ShallowLake),
        Some((4, "Deep Purple"))
    );
}

#[test]
fn rocky_water_alpha_collision_moves_racer_out_and_switches_to_swimming_mode_3() {
    let mut racer = RockyCliffRace::new([0.0; 3], [0.5; 3]).racers()[3];
    racer.world_x = 101.0;
    racer.world_y = 201.8;
    racer.yspeed = 5.0;
    racer.mode = RacerMode::Flying;
    let water = RaceTerrainMask::new(3, 3, vec![255; 9], 100.0, 200.0);

    assert!(resolve_racer_water(&mut racer, &water));
    assert_eq!(racer.mode, RacerMode::Swimming);
    assert_eq!(racer.yspeed, 0.0);
    assert!((racer.world_y - 199.8).abs() < 1e-9);
}

#[test]
fn rocky_source_water_mask_uses_the_exported_shape_bounds_origin() {
    let mut racer = RockyCliffRace::new([0.0; 3], [0.5; 3]).racers()[3];
    racer.world_x = 352.0;
    racer.world_y = 449.95;
    racer.yspeed = 4.0;
    racer.mode = RacerMode::Flying;

    assert!(resolve_racer_water(&mut racer, &rocky_source_water_mask()));
    assert_eq!(racer.mode, RacerMode::Swimming);
    assert!(racer.world_y < 449.95);
}

#[test]
fn rocky_cliff_tick_applies_water_after_terrain_and_enters_swimming_mode() {
    let mut race = RockyCliffRace::new([0.0; 3], [0.5; 3]);
    for _ in 0..RACE_GO_FRAME {
        race.tick();
    }
    let no_terrain = RaceTerrainMask::new(1, 1, vec![0], 0.0, 0.0);
    let water = RaceTerrainMask::new(20, 30, vec![255; 20 * 30], -1020.0, 70.0);

    race.tick_with_terrain_and_water(&no_terrain, &water);

    let player = race
        .racers()
        .iter()
        .find(|racer| racer.id == RaceRacerId::Player)
        .unwrap();
    assert_eq!(player.mode, RacerMode::Swimming);
    assert_eq!(player.yspeed, 0.0);
}

#[test]
fn rocky_second_mode2_sensor_starts_flight_intro_only_when_mode_and_frame_allow() {
    let mut racer = RockyCliffRace::new([0.0; 3], [0.5; 3]).racers()[3];
    racer.world_x = -750.0;
    racer.world_y = 100.0;
    racer.animation_frame = 2;
    racer.mode = RacerMode::Running;

    assert!(begin_rocky_mode2_intro(&mut racer));
    assert_eq!(racer.mode, RacerMode::FlightIntro);
    assert_eq!(racer.animation_frame, 13);
    assert!(!begin_rocky_mode2_intro(&mut racer));

    racer.mode = RacerMode::Flying;
    racer.animation_frame = 1;
    assert!(!begin_rocky_mode2_intro(&mut racer));
    racer.mode = RacerMode::Running;
    racer.animation_frame = 13;
    assert!(!begin_rocky_mode2_intro(&mut racer));
}

#[test]
fn rocky_mode2_flight_intro_advances_frames_and_applies_frame23_shift() {
    let mut racer = RockyCliffRace::new([0.0; 3], [0.5; 3]).racers()[3];
    racer.world_x = -750.0;
    racer.world_y = 100.0;
    racer.fly_level = 100.0;
    assert!(begin_rocky_mode2_intro(&mut racer));

    for _ in 0..10 {
        racer.tick_active();
    }

    assert_eq!(racer.mode, RacerMode::Flying);
    assert_eq!(racer.animation_frame, 23);
    assert_eq!(racer.world_y, 110.0);
    assert!((racer.world_x - (-674.0)).abs() < 1e-9);
}

#[test]
fn rocky_mode2_sensor_relaunches_a_landed_racer_through_frame13() {
    let mut race = RockyCliffRace::new([1500.0; 3], [0.5; 3]);
    let terrain = RaceTerrainMask::new(2200, 500, vec![255; 2200 * 500], -2000.0, 109.0);
    for _ in 0..RACE_GO_FRAME {
        race.tick();
    }

    let mut relaunched = false;
    for _ in 0..1200 {
        race.tick_with_terrain(&terrain);
        let player = race
            .racers()
            .iter()
            .find(|racer| racer.id == RaceRacerId::Player)
            .unwrap();
        if player.mode == RacerMode::FlightIntro {
            relaunched = true;
            break;
        }
        if race.finished() {
            break;
        }
    }
    assert!(
        relaunched,
        "the later source mode-2 clip should replay frame 13"
    );
}

#[test]
fn rocky_result_copy_matches_frame_26_award_and_non_winner_text() {
    assert_eq!(
        race_result_text(1, false, "Crazy Red"),
        Some(RaceResultText {
            position: "You came first!",
            details: "You win 50 coins and have unlocked the colour \"Crazy Red\" (you can purchase this in the shop for 50 coins)".into(),
        })
    );
    assert_eq!(
        race_result_text(1, true, "Crazy Red"),
        Some(RaceResultText {
            position: "You came first!",
            details: "You have already won the prizes for this race".into(),
        })
    );
    assert_eq!(
        race_result_text(2, false, "Crazy Red").unwrap().details,
        "So close yet so far. Train up your duck then come back and try again"
    );
    assert_eq!(
        race_result_text(3, false, "Crazy Red").unwrap().details,
        "At least you wern't last. Train up your duck then come back and try again"
    );
    assert_eq!(
        race_result_text(4, false, "Crazy Red").unwrap().details,
        "Oh no! Train up your duck then come back and try again"
    );
}

#[test]
fn rocky_cliff_production_wrapper_finishes_with_exported_terrain_and_water_masks() {
    let terrain = rocky_source_terrain_mask();
    let water = rocky_source_water_mask();
    for random_units in [
        [0.0, 0.0, 0.0],
        [0.5, 0.5, 0.5],
        [0.999, 0.999, 0.999],
        [0.01, 0.99, 0.37],
        [0.99, 0.01, 0.79],
    ] {
        let mut race =
            RaceSimulation::for_course(RaceCourse::RockyCliff, [1500.0; 3], random_units).unwrap();
        for _ in 0..RACE_GO_FRAME {
            race.tick();
        }
        for frame in 0..5000 {
            if race.finished() {
                println!("samples={random_units:?} all-finish-tick={frame}");
                break;
            }
            race.tick_with_terrain_and_water(&terrain, &water);
        }
        assert!(
            race.finished(),
            "race did not finish for opponent samples {random_units:?}; racers={:?}",
            race.standard_view().unwrap().racers
        );
        assert!(race.finish_order().player_place().is_some());
    }
}

#[test]
fn rocky_cliff_zero_skill_player_eventually_finishes_with_source_masks() {
    let terrain = rocky_source_terrain_mask();
    let water = rocky_source_water_mask();
    let mut race = RaceSimulation::for_course(RaceCourse::RockyCliff, [0.0; 3], [0.5; 3]).unwrap();
    for _ in 0..RACE_GO_FRAME {
        race.tick();
    }

    let mut finish_tick = None;
    for tick in 0..20_000 {
        if race.finished() {
            finish_tick = Some(tick);
            break;
        }
        race.tick_with_terrain_and_water(&terrain, &water);
    }

    assert!(
        finish_tick.is_some() && race.finished(),
        "zero-skill Rocky Cliff race did not finish: {:?}",
        race.standard_view().unwrap().racers
    );
    assert!(race.finish_order().player_place().is_some());
}

#[test]
fn natural_world_is_available_through_the_shared_race_simulation() {
    let mut race =
        RaceSimulation::for_course(RaceCourse::NaturalWorld, [35.0, 80.0, 15.0], [0.5; 3])
            .expect("Natural World should be available in the shared race runtime");

    assert_eq!(race.course(), RaceCourse::NaturalWorld);
    assert_eq!(race.countdown_asset_frame(), Some(1));
    for _ in 0..149 {
        race.tick();
    }
    assert_eq!(race.countdown_asset_frame(), None);
    assert!(!race.finished());
}

#[test]
fn natural_world_source_masks_finish_the_shared_race_model() {
    let terrain = rocky_source_terrain_mask();
    let water = rocky_source_water_mask();
    let mut race = RaceSimulation::for_course(RaceCourse::NaturalWorld, [1500.0; 3], [0.5; 3])
        .expect("Natural World is registered in the shared race runtime");
    for _ in 0..RACE_GO_FRAME {
        race.tick();
    }
    for _ in 0..20_000 {
        if race.finished() {
            break;
        }
        race.tick_with_terrain_and_water(&terrain, &water);
    }

    assert!(
        race.finished(),
        "Natural World did not finish with source masks: {:?}",
        race.natural_world().unwrap().racers()
    );
    assert!(race.finish_order().player_place().is_some());
}

#[test]
fn natural_world_source_masks_finish_across_enemy_random_extremes() {
    let terrain = rocky_source_terrain_mask();
    let water = rocky_source_water_mask();
    let random_cases = [
        [0.001, 0.001, 0.001],
        [0.999, 0.999, 0.999],
        [0.001, 0.999, 0.5],
        [0.999, 0.001, 0.5],
        [0.5, 0.001, 0.999],
        [0.5, 0.999, 0.001],
    ];

    for random_units in random_cases {
        let mut race =
            RaceSimulation::for_course(RaceCourse::NaturalWorld, [1500.0; 3], random_units)
                .expect("Natural World is registered in the shared race runtime");
        for _ in 0..RACE_GO_FRAME {
            race.tick();
        }
        for _ in 0..50_000 {
            if race.finished() {
                break;
            }
            race.tick_with_terrain_and_water(&terrain, &water);
        }
        assert!(
            race.finished(),
            "Natural World failed with random samples {random_units:?}: {:?}",
            race.natural_world().unwrap().racers()
        );
    }
}

#[test]
fn shallow_lake_is_available_through_shared_race_simulation_and_reward_table() {
    let mut race =
        RaceSimulation::for_course(RaceCourse::ShallowLake, [35.0, 80.0, 15.0], [0.5; 3])
            .expect("Shallow Lake should be a native course in the shared race runtime");
    assert_eq!(race.course(), RaceCourse::ShallowLake);
    assert_eq!(
        race_colour_prize(RaceCourse::ShallowLake),
        Some((4, "Deep Purple"))
    );
    for _ in 0..149 {
        race.tick();
    }
    assert_eq!(race.countdown_asset_frame(), None);
    assert!(!race.finished());
}
