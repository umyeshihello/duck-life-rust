use duck_life_desktop::training::{FlyingCoin, FlyingCoins, FlyingState};

fn source_flight_pose(y: f64, rotation: f64) -> FlyingState {
    let mut state = FlyingState::new(0.0, y);
    state.animation_frame = 13;
    state.rotation = rotation;
    state
}

#[test]
fn initial_flying_coin_transforms_match_root_frame_13() {
    let coins = FlyingCoins::original_start();
    assert_eq!(
        coins.items,
        vec![
            FlyingCoin {
                x: 1_348.55,
                y: 290.0
            },
            FlyingCoin {
                x: 988.55,
                y: 150.0
            },
        ]
    );
}

#[test]
fn flying_coins_scroll_by_the_chicks_current_world_speed() {
    let mut coins = FlyingCoins::new(vec![
        FlyingCoin { x: 500.0, y: 100.0 },
        FlyingCoin { x: 300.0, y: 320.0 },
    ]);

    let collected = coins.tick(20.0, 100.0, 200.0, &[250.0, 260.0]);

    assert_eq!(collected, 0);
    assert_eq!(coins.items[0], FlyingCoin { x: 480.0, y: 100.0 });
    assert_eq!(coins.items[1], FlyingCoin { x: 280.0, y: 320.0 });
}

#[test]
fn flying_coin_hit_increments_collected_and_repositions_by_source_wrap_distance() {
    let mut coins = FlyingCoins::new(vec![FlyingCoin { x: 90.0, y: 200.0 }]);

    let collected = coins.tick(10.0, 100.0, 200.0, &[330.0]);

    assert_eq!(collected, 1);
    assert_eq!(coins.collected, 1);
    assert_eq!(
        coins.items[0],
        FlyingCoin {
            x: 1020.0,
            y: 330.0
        }
    );
}

#[test]
fn flying_coin_wraps_at_minus_150_and_uses_the_injected_respawn_height() {
    let mut coins = FlyingCoins::new(vec![FlyingCoin { x: -130.0, y: 20.0 }]);

    let collected = coins.tick(30.0, 100.0, 200.0, &[275.0]);

    assert_eq!(collected, 0);
    assert_eq!(coins.items[0], FlyingCoin { x: 780.0, y: 275.0 });
}

#[test]
fn flying_coin_respawn_randomness_is_consumed_only_on_wrap_or_collection() {
    let mut coins = FlyingCoins::new(vec![FlyingCoin { x: 500.0, y: 100.0 }]);
    let mut random_calls = 0;
    coins.tick_with(0.0, 100.0, 200.0, || {
        random_calls += 1;
        300.0
    });
    assert_eq!(random_calls, 0);

    coins.items[0].x = -151.0;
    coins.tick_with(0.0, 100.0, 200.0, || {
        random_calls += 1;
        300.0
    });
    assert_eq!(random_calls, 1);
}

#[test]
fn flying_coin_does_not_collect_outside_the_hit_area() {
    let mut coins = FlyingCoins::new(vec![FlyingCoin { x: 150.0, y: 200.0 }]);

    assert_eq!(coins.tick(0.0, 100.0, 200.0, &[300.0]), 0);
    assert_eq!(coins.collected, 0);
}

#[test]
fn sprite474_coin_picks_up_at_the_sprite486_left_aabb_boundary() {
    // Frame13/colour0/hat0/active tick12 source composition has local Sprite486
    // bounds [-81.25,-19.04114303588867] x [-21,16] after child MATRICES
    // (including Shape477, Sprite485 frame5 and Sprite54 frame1). At root
    // (50,220), its world left edge is -31.25. Sprite474 Shape472 is ±11, so
    // this coin at x=-42.24 overlaps the edge by 0.01 px. The old ±38x28
    // center-distance approximation misses this real source-bound pickup.
    let mut coins = FlyingCoins::new(vec![FlyingCoin {
        x: -42.24,
        y: 220.0,
    }]);

    let collected = coins.tick_with(0.0, 50.0, 220.0, || 300.0);

    assert_eq!(collected, 1);
    assert_eq!(coins.collected, 1);
    assert_eq!(
        coins.items[0],
        FlyingCoin {
            x: 897.76,
            y: 300.0
        }
    );
}

#[test]
fn sprite474_coin_does_not_pick_up_beyond_the_sprite486_right_aabb_boundary() {
    // The same selected frame13 source composition ends at world x=30.9588569.
    // A coin centered at x=60 begins at x=49, leaving 18.0411 px of clear space;
    // the former fixed ±38 center test incorrectly collects it.
    let mut coins = FlyingCoins::new(vec![FlyingCoin { x: 60.0, y: 220.0 }]);

    let collected = coins.tick_with(0.0, 50.0, 220.0, || 300.0);

    assert_eq!(collected, 0);
    assert_eq!(coins.collected, 0);
    assert_eq!(coins.items[0], FlyingCoin { x: 60.0, y: 220.0 });
}

#[test]
fn flying_coin_hit_test_uses_the_selected_hat5_crown_bounds() {
    // Sprite54 frame6 (root hat5 crown) extends Sprite486's local top to
    // -28.37755279530265 px at frame13. The coin's bottom at y=192 overlaps
    // that transformed top by 0.37755 px, but does not reach the outline-only
    // y=199 top. Sprite472's x-range also overlaps the chick.
    let chick = source_flight_pose(220.0, 0.0);
    let mut coins = FlyingCoins::new(vec![FlyingCoin { x: 0.0, y: 181.0 }]);

    let collected = coins.tick_with_chick(0.0, 50.0, &chick, Some(0), Some(5), 12, || 300.0);

    assert_eq!(collected, 1);
    assert_eq!(coins.items[0], FlyingCoin { x: 940.0, y: 300.0 });
}

#[test]
fn flying_coin_hit_test_uses_hat3_nested_sprite51_frame_bounds() {
    // At active tick12 the nested Sprite51 is on frame3. Hat3's composite
    // Sprite54 frame4/Shape42+Sprite51 bounds do not extend above the outline's
    // local -21 px top, so this crown-boundary coin must remain uncollected.
    let chick = source_flight_pose(220.0, 0.0);
    let mut coins = FlyingCoins::new(vec![FlyingCoin { x: 0.0, y: 181.0 }]);

    let collected = coins.tick_with_chick(0.0, 50.0, &chick, Some(0), Some(3), 12, || 300.0);

    assert_eq!(collected, 0);
    assert_eq!(coins.items[0], FlyingCoin { x: 0.0, y: 181.0 });
}

#[test]
fn flying_coin_hit_test_transforms_the_sprite486_bounds_by_root_rotation() {
    // At 12 degrees, the source-union top moves from y=199 to y=182.5660755.
    // Sprite472 centered at y=182 has a bottom edge at 193 and therefore hits;
    // at zero rotation it would be clear of the chick.
    let chick = source_flight_pose(220.0, 12.0);
    let mut coins = FlyingCoins::new(vec![FlyingCoin { x: 0.0, y: 182.0 }]);

    let collected = coins.tick_with_chick(0.0, 50.0, &chick, Some(0), Some(0), 12, || 300.0);

    assert_eq!(collected, 1);
}

#[test]
fn flying_coin_respawns_consume_randomness_in_reverse_depth_callback_order() {
    // The normal-route Ruffle 0.8.0 trace is chick(depth42), coin(depth36),
    // coin(depth34), even though frame13's PlaceObject tags are depth34 then36.
    // Give each wrapping coin a distinct random y so the per-depth mapping is
    // observable and deterministic.
    let chick = source_flight_pose(220.0, 0.0);
    let mut coins = FlyingCoins::new(vec![
        FlyingCoin { x: -151.0, y: 40.0 }, // depth34
        FlyingCoin { x: -151.0, y: 80.0 }, // depth36
    ]);
    let mut next_y = 200.0;

    coins.tick_with_chick(0.0, 50.0, &chick, Some(0), Some(0), 12, || {
        next_y += 10.0;
        next_y
    });

    assert_eq!(coins.items[0].y, 220.0);
    assert_eq!(coins.items[1].y, 210.0);
}

#[test]
fn active_flying_update_runs_chick_handler_before_both_coin_handlers() {
    // Sprite486 frame12 advances first to frame13 and writes the post-drag root
    // speed (19.98) before depth36/depth34 Sprite474 callbacks. This placement
    // is a 0.01 px pickup only after that speed movement and frame transition.
    let mut chick = source_flight_pose(220.0, 0.0);
    chick.animation_frame = 12;
    chick.xspeed = 20.0;
    chick.yspeed = 0.0;
    let mut coins = FlyingCoins::new(vec![FlyingCoin {
        x: -22.26,
        y: 220.0,
    }]);

    let (finished, collected) =
        chick.tick_with_coins(&mut coins, false, false, Some(5), Some(3), 12, || 300.0);

    assert!(!finished);
    assert_eq!(chick.animation_frame, 13);
    assert!((chick.world_xspeed - 19.98).abs() < 1e-12);
    assert_eq!(collected, 1);
    assert_eq!(
        coins.items[0],
        FlyingCoin {
            x: 897.76,
            y: 300.0
        }
    );
}
