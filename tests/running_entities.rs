use duck_life_desktop::{
    save_data::RuntimeData,
    training::{RunningCoin, RunningObstacle, RunningScene, RunningState, running_xp},
};
use std::cell::Cell;

#[test]
fn running_obstacle_scrolls_and_rotates_from_root_speed() {
    let mut obstacle = RunningObstacle::new(660.0, 398.0);
    let mut chick = RunningState::new(0.0, 70.0, 391.0);
    let respawn_calls = Cell::new(0);

    let hit = obstacle.tick_with(1.0, &mut chick, || {
        respawn_calls.set(respawn_calls.get() + 1);
        (100.0, 2)
    });

    assert!(!hit);
    assert_eq!(obstacle.x, 656.0);
    assert_eq!(obstacle.rotation, -8.0);
    assert_eq!(obstacle.variant, 1);
    assert_eq!(respawn_calls.get(), 0);
}

#[test]
fn running_obstacle_wraps_at_minus_30_and_chooses_injected_variant() {
    let mut obstacle = RunningObstacle::new(-29.0, 398.0);
    let mut chick = RunningState::new(0.0, 70.0, 391.0);

    let hit = obstacle.tick_with(1.0, &mut chick, || (300.0, 2));

    assert!(!hit);
    assert_eq!(obstacle.x, 907.0);
    assert_eq!(obstacle.variant, 2);
}

#[test]
fn running_obstacle_hit_shoves_by_current_animation_frame_then_falls() {
    let mut obstacle = RunningObstacle::new(100.0, 391.0);
    let mut chick = RunningState::new(0.0, 100.0, 391.0);
    chick.animation_frame = 5;

    assert!(obstacle.tick_with(0.0, &mut chick, || (0.0, 1)));

    assert_eq!(chick.x, 125.0);
    assert_eq!(chick.animation_frame, 15);
}

#[test]
fn running_obstacle_hit_after_frame_12_does_not_shove_again() {
    let mut obstacle = RunningObstacle::new(100.0, 391.0);
    let mut chick = RunningState::new(0.0, 100.0, 391.0);
    chick.animation_frame = 13;

    assert!(obstacle.tick_with(0.0, &mut chick, || (0.0, 1)));

    assert_eq!(chick.x, 100.0);
    assert_eq!(chick.animation_frame, 15);
}

#[test]
fn running_scene_starts_with_the_frame_16_hazard_placement() {
    let scene = RunningScene::new(0.0);

    assert_eq!((scene.chick.x, scene.chick.y), (70.0, 391.0));
    assert_eq!(scene.obstacles, vec![RunningObstacle::new(660.0, 398.0)]);
    assert_eq!(
        scene.coins,
        vec![
            RunningCoin::new(1348.55, 290.0),
            RunningCoin::new(988.55, 150.0),
        ]
    );
}

#[test]
fn running_coin_misses_ruffle_post_scroll_center_30() {
    let mut scene = RunningScene::new(0.0);
    scene.coins[0] = RunningCoin::new(31.0, 391.0);

    scene.tick_with_coin_respawn(false, || (100.0, 1), || 265.0);

    // Normal-route Ruffle frame16 first tick: post-scroll coin x=30 did not hit.
    assert_eq!(scene.collected_coins, 0);
    assert_eq!(scene.coins[0].x, 30.0);
    assert_eq!(scene.coins[0].y, 391.0);
}

#[test]
fn running_coin_hits_ruffle_post_scroll_center_100() {
    let mut scene = RunningScene::new(0.0);
    scene.coins[0] = RunningCoin::new(101.0, 391.0);

    scene.tick_with_coin_respawn(false, || (100.0, 1), || 265.0);

    // Normal-route Ruffle frame16 first tick: post-scroll coin x=100 hit.
    assert_eq!(scene.collected_coins, 1);
    assert_eq!(scene.coins[0].x, 1_040.0);
    assert_eq!(scene.coins[0].y, 265.0);
}

#[test]
fn running_coin_rejects_old_wide_box_false_positive() {
    let mut scene = RunningScene::new(0.0);
    scene.coins[0] = RunningCoin::new(36.0, 391.0);

    scene.tick_with_coin_respawn(false, || (100.0, 1), || 265.0);

    // Source frame-1 chick bounds are [-21,21] around x=70; after scrolling,
    // the coin's right edge is 46, leaving a 3px gap. The old ±38 check hit.
    assert_eq!(scene.collected_coins, 0);
    assert_eq!(scene.coins[0].x, 35.0);
}

#[test]
fn running_coins_scroll_wrap_and_respawn_with_source_lane_range() {
    let mut coin = RunningCoin::new(-149.5, 200.0);
    let chick = RunningState::new(0.0, 500.0, 390.0);
    let mut respawn_calls = 0;

    let collected = coin.tick_with(1.0, &chick, || {
        respawn_calls += 1;
        350.0
    });

    assert!(!collected);
    assert_eq!(coin.x, 789.5);
    assert_eq!(coin.y, 350.0);
    assert_eq!(respawn_calls, 1);
}

#[test]
fn running_coin_collection_adds_one_reward_and_moves_it_ahead() {
    let mut coin = RunningCoin::new(100.0, 390.0);
    let chick = RunningState::new(0.0, 100.0, 390.0);
    let mut respawn_calls = 0;

    let collected = coin.tick_with(2.0, &chick, || {
        respawn_calls += 1;
        265.0
    });

    assert!(collected);
    assert_eq!(coin.x, 1_038.0);
    assert_eq!(coin.y, 265.0);
    assert_eq!(respawn_calls, 1);
}

#[test]
fn running_scene_records_coins_hit_before_the_chick_updates() {
    let mut scene = RunningScene::new(0.0);
    scene.coins[0] = RunningCoin::new(100.0, 390.0);

    scene.tick_with_coin_respawn(false, || (100.0, 1), || 265.0);

    assert_eq!(scene.collected_coins, 1);
    assert_eq!(scene.coins[0].x, 1_039.0);
}

#[test]
fn running_scene_ticks_the_hazard_before_the_chick_enterframe() {
    let mut scene = RunningScene::new(0.0);
    scene.chick.x = 126.0;
    scene.chick.animation_frame = 7;
    scene.obstacles[0] = RunningObstacle::new(130.0, 398.0);
    let respawn_calls = Cell::new(0);

    let hit = scene.tick_with(false, || {
        respawn_calls.set(respawn_calls.get() + 1);
        (100.0, 2)
    });

    assert!(hit);
    assert_eq!(scene.obstacles[0].x, 126.0);
    assert_eq!(scene.chick.animation_frame, 15);
    assert_eq!(scene.chick.x, 161.0);
    assert_eq!(scene.chick.y, 391.0);
    assert_eq!(scene.chick.dist, 2.0);
    assert_eq!(respawn_calls.get(), 0);
}

#[test]
fn running_obstacle_render_pose_restores_registration_and_selects_variant() {
    let mut obstacle = RunningObstacle::new(660.0, 398.0);

    let (x, y, scale, rotation, frame) = obstacle.render_pose();
    assert!((x - 637.6667).abs() < 0.01);
    assert!((y - 374.5).abs() < 0.01);
    assert!((scale - (2.0 / 3.0)).abs() < 0.001);
    assert_eq!(rotation, 0.0);
    assert_eq!(frame, 0);

    obstacle.variant = 3;
    assert_eq!(obstacle.render_pose().4, 2);
}

#[test]
fn running_sprite_frame_selection_uses_the_source_currentframe_number() {
    let mut chick = RunningState::new(0.0, 93.0, 390.0);

    assert_eq!(chick.sprite_frame_index(), 0);
    chick.animation_frame = 2;
    assert_eq!(chick.sprite_frame_index(), 1);
    chick.animation_frame = 13;
    assert_eq!(chick.sprite_frame_index(), 12);
    chick.animation_frame = 15;
    assert_eq!(chick.sprite_frame_index(), 14);
}

#[test]
fn running_scene_finishes_when_the_hit_chick_falls_below_the_stage() {
    let mut scene = RunningScene::new(0.0);
    scene.obstacles[0].x = 130.0;

    let finished = (0..100).any(|_| {
        scene.tick_with(false, || (0.0, 1));
        scene.is_finished()
    });

    assert!(finished, "final scene state: {scene:?}");
    assert!(scene.chick.y > 480.0);
    assert_eq!(scene.chick.animation_frame, 15);
}

#[test]
fn running_scene_does_not_invent_a_left_edge_root_transition() {
    let mut scene = RunningScene::new(0.0);
    scene.chick.x = -101.0;

    for _ in 0..10 {
        scene.tick_with(false, || (0.0, 1));
    }

    assert!(
        !scene.is_finished(),
        "only Sprite287 frame 68 advances the root"
    );
}

#[test]
fn running_zero_skill_collision_and_nested_completion_match_ruffle_trace() {
    let mut scene = RunningScene::new(0.0);
    let mut collision_ticks = Vec::new();
    let mut states = Vec::with_capacity(183);

    for tick in 1..=183 {
        if scene.tick_with(false, || (0.0, 1)) {
            collision_ticks.push(tick);
        }
        states.push((
            scene.chick.x,
            scene.chick.y,
            scene.chick.animation_frame,
            scene.chick.dist,
        ));
    }

    let (x117, y117, frame117, dist117) = states[116];
    assert_eq!(dist117, 234.0);
    assert_eq!(frame117, 7);
    assert!((x117 - 92.95).abs() < 0.001, "tick 117: {states:?}");
    assert_eq!(y117, 390.0);

    let (x118, y118, frame118, dist118) = states[117];
    assert_eq!(dist118, 236.0);
    assert_eq!(frame118, 15);
    assert!((x118 - 127.95).abs() < 0.001, "tick 118: {states:?}");
    assert_eq!(y118, 390.0);
    assert_eq!(collision_ticks.first(), Some(&118));

    let (x183, y183, frame183, dist183) = states[182];
    assert_eq!(dist183, 366.0);
    assert_eq!(frame183, 15);
    assert!((x183 - 71.6).abs() < 0.001, "tick 183: {states:?}");
    assert_eq!(y183, 2535.0);
    assert!(scene.is_finished(), "Sprite287 frame 68: {scene:?}");
    assert_eq!(scene.collected_coins, 0);

    let mut runtime = RuntimeData::default();
    runtime.settle_running(dist183, scene.collected_coins);
    assert_eq!(running_xp(dist183), 4);
    assert!((runtime.levels[1] - 7.32).abs() < 0.001);
    assert_eq!(runtime.money, 0.0);
}

#[test]
fn running_high_skill_still_finishes_via_nested_fall_transition() {
    let mut scene = RunningScene::new(500.0);
    let mut active_ticks = 0;
    let mut first_hit_tick = None;

    while active_ticks < 300 && !scene.is_finished() {
        active_ticks += 1;
        if scene.tick_with(false, || (0.0, 1)) && first_hit_tick.is_none() {
            first_hit_tick = Some(active_ticks);
        }
    }

    assert!(scene.is_finished(), "final scene state: {scene:?}");
    assert!(first_hit_tick.is_some());
    assert_eq!(scene.chick.animation_frame, 15);
    assert!(scene.chick.y > 480.0);
    assert!(scene.chick.dist > 366.0);
}

#[test]
fn running_zero_skill_unattended_distance_matches_ruffle_reference() {
    let mut scene = RunningScene::new(0.0);
    let mut active_ticks = 0;
    while active_ticks < 500 && !scene.is_finished() {
        scene.tick_with(false, || (0.0, 1));
        active_ticks += 1;
    }

    assert!(scene.is_finished(), "final scene state: {scene:?}");
    assert_eq!(active_ticks, 183);
    assert_eq!(scene.collected_coins, 0);
    assert_eq!(
        scene.chick.dist, 366.0,
        "active_ticks={active_ticks}, state={scene:?}"
    );
}
