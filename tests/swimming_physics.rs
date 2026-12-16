use duck_life_desktop::training::{SwimmingObstacle, SwimmingScene, SwimmingState};

#[test]
fn swimming_starts_centered_with_no_player_horizontal_speed() {
    let state = SwimmingState::new(100.0, 210.0);
    assert_eq!(state.xspeed, 0.0);
    assert!(state.yspeed.is_nan());
    assert_eq!(state.where_state, 2);
    assert_eq!(state.target_rotation, 10.0);
}

#[test]
fn swimming_uninitialized_yspeed_matches_source_first_frame() {
    let mut state = SwimmingState::new(70.0, 210.0);

    // Sprite530 onLoad sets xspeed and where, but leaves yspeed undefined.
    // Ruffle preserves the prior _Y when adding this NaN to the clip property.
    assert!(state.yspeed.is_nan());
    state.tick(false, false, false, false);
    assert_eq!(state.y, 210.0);
    assert!(state.yspeed.is_nan());
    assert_eq!(state.where_state, 0);
}

#[test]
fn swimming_load_transform_preserves_the_frame_19_fifteen_degree_rotation() {
    assert_eq!(SwimmingState::new(70.0, 210.0).rotation, 15.0);
}

#[test]
fn swimming_right_input_accelerates_after_current_position_update() {
    let mut state = SwimmingState::new(100.0, 210.0);
    state.tick(false, true, false, false);

    assert_eq!(state.x, 100.0);
    assert_eq!(state.xspeed, 1.0);
}

#[test]
fn swimming_up_input_selects_upper_lane_then_interpolates_toward_it() {
    let mut state = SwimmingState::new(100.0, 210.0);
    state.tick(false, false, true, false);

    assert_eq!(state.where_state, 1);
    assert_eq!(state.yspeed, 0.0);
    assert_eq!(state.y, 210.0);

    state.tick(false, false, false, false);
    assert_eq!(state.y, 192.5);
}

#[test]
fn swimming_down_wins_when_up_and_down_are_held_together() {
    let mut state = SwimmingState::new(100.0, 210.0);
    state.tick(false, false, true, true);
    assert_eq!(state.where_state, 3);
}

#[test]
fn swimming_offscreen_x_requests_round_transition_before_frame_motion() {
    let mut state = SwimmingState::new(-21.0, 210.0);
    assert!(state.tick(false, false, false, false));
}

#[test]
fn swimming_root_starts_at_frame18_speed_independent_of_skill() {
    for swim_level in [0.0, 1000.0, 1500.0] {
        assert_eq!(SwimmingScene::new(swim_level).world_xspeed, -4.0);
    }
}

#[test]
fn swimming_scene_uses_frame_19_coin_placement_and_world_speed() {
    let mut scene = SwimmingScene::new(100.0);

    assert_eq!(scene.coin.x, 890.0);
    assert_eq!(scene.coin.y, 70.0);
    assert_eq!((scene.obstacle.x, scene.obstacle.y), (890.75, 311.0));
    assert_eq!(scene.world_xspeed, -4.0);
    assert_eq!(scene.distance, 0.0);

    scene.tick_with(false, false, false, false, || 0.5);

    assert!((scene.coin.x - 885.9975).abs() < 1e-10);
    assert_eq!(scene.obstacle.x, 886.75);
    assert_eq!(scene.world_xspeed, -4.0025);
    assert_eq!(scene.distance, 2.0);
    assert_eq!(scene.collected_coins, 0);
}

#[test]
fn swimming_coin_outside_the_source_aabb_is_not_collected() {
    // Ruffle's forced-frame sweep is obstacle -> chick -> coin. After the
    // chick's first swim step, the moved coin is still ~0.53px beyond the
    // source transformed clip bounds; the old 38px approximation false-hit.
    let mut scene = SwimmingScene::new(100.0);
    scene.coin.x = 110.0;
    scene.coin.y = 181.9;

    let finished = scene.tick_with(false, false, false, false, || 0.5);

    assert!(!finished);
    assert!((scene.chick.y - 210.0).abs() < 1e-10);
    assert!((scene.coin.x - 105.9975).abs() < 1e-10);
    assert_eq!(scene.coin.y, 181.9);
    assert_eq!(scene.collected_coins, 0);
    assert!((scene.world_xspeed - -4.0025).abs() < 1e-10);
}

#[test]
fn swimming_coin_hit_test_uses_transformed_clip_bounds_at_the_upper_edge() {
    let mut scene = SwimmingScene::new(100.0);
    scene.coin.x = 74.0;
    scene.coin.y = 180.0;

    scene.tick_with(false, false, false, false, || 0.5);

    assert_eq!(scene.collected_coins, 1);
    assert!((scene.coin.x - 1009.9975).abs() < 1e-10);
    assert_eq!(scene.coin.y, 200.0);
}

#[test]
fn swimming_coin_collection_wraps_and_increments_the_result_count() {
    let mut scene = SwimmingScene::new(100.0);
    scene.coin.x = 90.0;
    scene.coin.y = 210.0;

    scene.tick_with(false, false, false, false, || 127.0 / 300.0);

    assert!((scene.coin.x - 1025.9975).abs() < 1e-10);
    assert_eq!(scene.coin.y, 177.0);
    assert_eq!(scene.collected_coins, 1);
}

#[test]
fn swimming_coin_wraps_below_minus_150_before_respawning() {
    let mut scene = SwimmingScene::new(100.0);
    scene.coin.x = -148.0;
    scene.coin.y = 210.0;

    scene.tick_with(false, false, false, false, || 73.0 / 300.0);

    assert!((scene.coin.x - 787.9975).abs() < 1e-10);
    assert_eq!(scene.coin.y, 123.0);
    assert_eq!(scene.collected_coins, 0);
}

#[test]
fn swimming_obstacle_restores_its_cropped_sprite_origin_and_variant_frame() {
    let obstacle = SwimmingObstacle::new(890.75, 311.0, 100.0);

    assert_eq!(obstacle.x, 890.75);
    assert_eq!(obstacle.y, 311.0);
    let (draw_x, draw_y, frame) = obstacle.render_pose();
    assert!((draw_x - 684.95).abs() < 0.01);
    assert!((draw_y - 23.15).abs() < 0.01);
    assert_eq!(frame, 0);
}

#[test]
fn swimming_obstacle_alpha_masks_cover_opaque_and_transparent_samples_for_all_frames() {
    let samples = [
        ((-18.0, -170.0), (-22.0, -170.0)),
        ((4.0, -249.0), (-30.0, -249.0)),
        ((35.0, -195.0), (-201.0, -197.0)),
        ((-6.0, -232.0), (-51.0, -285.0)),
        ((25.0, -187.0), (-81.0, -197.0)),
        ((-165.0, -244.0), (-205.0, -287.0)),
    ];

    for (index, (opaque, transparent)) in samples.into_iter().enumerate() {
        let mut obstacle = SwimmingObstacle::new(100.0, 200.0, 0.0);
        obstacle.variant = index as u8 + 1;
        assert!(obstacle.source_shape_hit_test(100.0 + opaque.0, 200.0 + opaque.1));
        assert!(!obstacle.source_shape_hit_test(100.0 + transparent.0, 200.0 + transparent.1));
    }
}

#[test]
fn swimming_obstacle_wrap_selects_source_frame_and_coin_lane() {
    let mut obstacle = SwimmingObstacle::new(890.75, 311.0, 100.0);
    obstacle.x = -247.0;
    let mut coin = duck_life_desktop::training::SwimmingCoin { x: 100.0, y: 123.0 };
    let mut chick = SwimmingState::new(70.0, 210.0);
    let mut distance = 0.0;

    let world_xspeed = obstacle.tick_with(&mut coin, &mut chick, &mut distance, || 2);

    assert_eq!(obstacle.x, 889.0);
    assert_eq!(obstacle.variant, 2);
    assert_eq!(coin.y, 350.0);
    assert_eq!(world_xspeed, -4.0025);
    assert_eq!(distance, 2.0);
}

#[test]
fn swimming_obstacle_zero_roll_preserves_its_current_art_and_coin_lane() {
    let mut obstacle = SwimmingObstacle::new(890.75, 311.0, 100.0);
    obstacle.x = -247.0;
    obstacle.variant = 4;
    let mut coin = duck_life_desktop::training::SwimmingCoin { x: 100.0, y: 123.0 };
    let mut chick = SwimmingState::new(70.0, 210.0);
    let mut distance = 0.0;

    obstacle.tick_with(&mut coin, &mut chick, &mut distance, || 0);

    assert_eq!(obstacle.variant, 4);
    assert_eq!(coin.y, 123.0);
}

#[test]
fn swimming_obstacle_ruffle_transparent_top_probe_then_right_probe_match() {
    // Ruffle normal-route trace: after Sprite544 moves to (100,273), the top
    // probe maps to transparent frame2 pixel (176,194), then the right probe
    // hits and shoves x from 70 to 55.
    let mut obstacle = SwimmingObstacle::new(103.0, 273.0, 0.0);
    obstacle.variant = 2;
    let mut coin = duck_life_desktop::training::SwimmingCoin { x: 500.0, y: 70.0 };
    let mut chick = SwimmingState::new(70.0, 210.0);
    let mut distance = 0.0;

    obstacle.tick_with(&mut coin, &mut chick, &mut distance, || 1);

    assert!(!obstacle.source_shape_hit_test(70.0, 179.025));
    assert!(obstacle.source_shape_hit_test(95.4, 210.0));
    assert_eq!(chick.x, 55.0);
    assert_eq!(chick.y, 210.0);
    assert_eq!(chick.xspeed, -15.0);
    assert!(chick.yspeed.is_nan());
}

#[test]
fn swimming_obstacle_ruffle_opaque_top_probe_uses_measured_clip_height() {
    // Ruffle normal-route trace: chick _width/_height=(50.8,61.95), obstacle
    // moves to (90,259), and frame2's opaque top sample shoves y=210→227.
    let mut obstacle = SwimmingObstacle::new(93.0, 259.0, 0.0);
    obstacle.variant = 2;
    let mut coin = duck_life_desktop::training::SwimmingCoin { x: 500.0, y: 70.0 };
    let mut chick = SwimmingState::new(70.0, 210.0);
    let mut distance = 0.0;

    obstacle.tick_with(&mut coin, &mut chick, &mut distance, || 1);

    assert!(obstacle.source_shape_hit_test(70.0, 179.025));
    assert_eq!(chick.x, 70.0);
    assert_eq!(chick.y, 227.0);
    assert!(chick.yspeed.is_nan());
}

#[test]
fn swimming_obstacle_probe_uses_live_bounds_after_rotation_changes() {
    // Ruffle tick40: default Sprite530 at rotation 10.03128°, Sprite529 frame1,
    // reports _width/_height=48.1×60.75. In frame2 at this source-derived
    // obstacle location, the live right probe is transparent, but the stale
    // 50.8px width lands on an opaque mask pixel and shoves the chick left.
    let mut obstacle = SwimmingObstacle::new(103.0, 362.85, 0.0);
    obstacle.variant = 2;
    let mut coin = duck_life_desktop::training::SwimmingCoin { x: 500.0, y: 70.0 };
    let mut chick = SwimmingState::new(70.0, 210.0);
    chick.rotation = 10.0312807328552;
    let mut distance = 0.0;

    obstacle.tick_with(&mut coin, &mut chick, &mut distance, || 1);

    assert_eq!(chick.x, 70.0);
    assert_eq!(chick.xspeed, 0.0);
    assert_eq!(chick.y, 210.0);
}

#[test]
fn swimming_obstacle_probe_uses_wider_bounds_at_lower_lane_rotation() {
    // Ruffle tick225: rotation 99.43582°, Sprite529 frame2, _width/_height
    // is 63.05×45.0. The source right probe hits this frame2 pixel; the stale
    // 50.8px width samples the adjacent transparent pixel instead.
    let mut obstacle = SwimmingObstacle::new(103.0, 377.85, 0.0);
    obstacle.variant = 2;
    let mut coin = duck_life_desktop::training::SwimmingCoin { x: 500.0, y: 70.0 };
    let mut chick = SwimmingState::new(70.0, 210.0);
    chick.rotation = 99.4358170571099;
    let mut distance = 0.0;

    obstacle.tick_with(&mut coin, &mut chick, &mut distance, || 1);

    assert_eq!(chick.x, 69.0);
    assert_eq!(chick.xspeed, -1.0);
    assert_eq!(chick.y, 210.0);
}

#[test]
fn swimming_sprite529_cycles_in_source_order_during_training() {
    let mut chick = SwimmingState::new(70.0, 210.0);
    assert_eq!(chick.sprite529_frame, 2);

    for expected_frame in [3, 4, 5, 6, 7, 8, 1, 2] {
        chick.tick(false, false, false, false);
        assert_eq!(chick.sprite529_frame, expected_frame);
    }
}

#[test]
fn swimming_hat3_sprite51_child_cycles_ten_source_frames() {
    let mut chick = SwimmingState::new_with_hat(70.0, 210.0, 3.0);
    assert_eq!(chick.sprite51_frame, 2);

    for expected_frame in [3, 4, 5, 6, 7, 8, 9, 10, 1, 2] {
        chick.tick(false, false, false, false);
        assert_eq!(chick.sprite51_frame, expected_frame);
    }
}

#[test]
fn swimming_sprite51_child_is_absent_for_other_hats() {
    let mut chick = SwimmingState::new_with_hat(70.0, 210.0, 2.0);
    assert_eq!(chick.sprite51_frame, 1);
    for _ in 0..12 {
        chick.tick(false, false, false, false);
    }
    assert_eq!(chick.sprite51_frame, 1);
}

#[test]
fn swimming_probe_dimensions_match_normal_route_ruffle_samples() {
    let mut chick = SwimmingState::new(70.0, 210.0);
    let samples = [
        (15.0000103629805, 2, 50.8, 61.95),
        (10.0312807328552, 1, 48.1, 60.75),
        (0.0819, 6, 42.1, 58.3),
        (99.4358170571099, 2, 63.05, 45.0),
    ];

    for (rotation, sprite529_frame, expected_width, expected_height) in samples {
        chick.rotation = rotation;
        chick.sprite529_frame = sprite529_frame;
        let (width, height) = chick.source_probe_dimensions();
        assert!(
            (width - expected_width).abs() <= 0.05,
            "width at {rotation}°: {width}"
        );
        assert!(
            (height - expected_height).abs() <= 0.05,
            "height at {rotation}°: {height}"
        );
    }
}

#[test]
fn swimming_probe_dimensions_follow_selected_sprite54_hat_frame() {
    let samples = [
        // Source Sprite54 frames 2, 3, 5, and 6 are selected by root hats
        // 1, 2, 4, and 5; Sprite55 adds its source offset (10,-3.15).
        (1.0, 50.8313975986474, 66.40437551333852),
        (2.0, 50.8313975986474, 68.90437551333852),
        (4.0, 50.8313975986474, 74.05437551333851),
        (5.0, 50.8313975986474, 70.05437551333851),
    ];
    for (hat, expected_width, expected_height) in samples {
        let scene = SwimmingScene::new_with_hat(0.0, hat);
        let (width, height) = scene.chick.source_probe_dimensions();
        assert!(
            (width - expected_width).abs() < 1e-6,
            "hat {hat} width {width}"
        );
        assert!(
            (height - expected_height).abs() < 1e-6,
            "hat {hat} height {height}"
        );
    }
}

#[test]
fn swimming_hat1_and_hat5_live_bounds_follow_sprite529_frames_and_chick_rotation() {
    // Ruffle 0.8.0 hub-frame-9 diagnostic traces: 200 live Sprite55 callbacks
    // per hat, with source callbacks preserved after entering Swimming. Compare
    // both the 15° startup pose and ~10° settled pose across Sprite529 frames1–8;
    // the trace quantizes dimensions at roughly 0.05px. See the scratch trace
    // report for route limits and source-versus-inference notes.
    let samples = [
        (
            1.0,
            15.0,
            50.8,
            [66.4, 66.4, 66.4, 67.6, 68.85, 67.6, 66.4, 66.4],
        ),
        (
            5.0,
            15.0,
            50.8,
            [70.05, 70.05, 70.05, 71.25, 72.5, 71.25, 70.05, 70.05],
        ),
        (
            1.0,
            10.0,
            48.1,
            [66.7, 66.7, 66.7, 67.9, 69.15, 67.9, 66.7, 66.7],
        ),
        (
            5.0,
            10.0,
            48.1,
            [70.35, 70.35, 70.35, 71.55, 72.8, 71.55, 70.35, 70.35],
        ),
    ];
    for (hat, rotation, expected_width, expected_heights) in samples {
        for (frame_index, expected_height) in expected_heights.into_iter().enumerate() {
            let mut chick = SwimmingState::new_with_hat(70.0, 210.0, hat);
            chick.rotation = rotation;
            chick.sprite529_frame = frame_index as u8 + 1;
            let (width, height) = chick.source_probe_dimensions();
            assert!(
                (width - expected_width).abs() <= 0.05,
                "hat {hat}, rotation {rotation}°, Sprite529 frame {}: width {width}",
                frame_index + 1
            );
            assert!(
                (height - expected_height).abs() <= 0.05,
                "hat {hat}, rotation {rotation}°, Sprite529 frame {}: height {height}",
                frame_index + 1
            );
        }
    }
}

#[test]
fn swimming_hat3_probe_dimensions_match_live_ruffle_sprite55_samples() {
    let mut chick = SwimmingState::new_with_hat(70.0, 210.0, 3.0);
    assert_eq!(chick.sprite51_frame, 2);
    assert_eq!(chick.sprite529_frame, 2);
    let initial = chick.source_probe_dimensions();
    assert!((initial.0 - 50.8).abs() <= 0.05);
    assert!((initial.1 - 61.95).abs() <= 0.05);

    // Samples are from the disposable Ruffle hat3 trace after Sprite55's
    // counterrotation handler; Sprite51 and Sprite529 animate independently.
    let samples = [
        (10.1358902620255, 10, 6, 48.15, 64.3),
        (10.0001147136626, 3, 3, 48.1, 61.85),
        (10.0000000051312, 8, 6, 48.1, 63.05),
    ];
    for (rotation, sprite51_frame, sprite529_frame, expected_width, expected_height) in samples {
        chick.rotation = rotation;
        chick.sprite51_frame = sprite51_frame;
        chick.sprite529_frame = sprite529_frame;
        let (width, height) = chick.source_probe_dimensions();
        assert!(
            (width - expected_width).abs() <= 0.05,
            "hat3 width at {rotation}° / Sprite51 {sprite51_frame}: {width}"
        );
        assert!(
            (height - expected_height).abs() <= 0.05,
            "hat3 height at {rotation}° / Sprite51 {sprite51_frame}: {height}"
        );
    }
}

#[test]
fn swimming_obstacle_hit_applies_source_point_probe_shove_order() {
    let mut obstacle = SwimmingObstacle::new(100.0, 100.0, 0.0);
    let mut coin = duck_life_desktop::training::SwimmingCoin { x: 500.0, y: 70.0 };
    let mut chick = SwimmingState::new(100.0, 210.0);
    let mut distance = 0.0;

    obstacle.tick_with(&mut coin, &mut chick, &mut distance, || 1);

    // The nearest-pixel, alpha>=128 source-raster mask leaves y=300 after the
    // ordered probes; the older RECT AABB approximation ended at y=312.
    assert_eq!(chick.y, 300.0);
    // The source only increments the uninitialized `yspeed`; NaN remains NaN.
    assert!(chick.yspeed.is_nan());
    assert_eq!(chick.x, 100.0);
    assert_eq!(chick.xspeed, 0.0);
}
