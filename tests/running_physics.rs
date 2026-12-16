use duck_life_desktop::training::RunningState;

#[test]
fn running_initial_speed_is_derived_from_saved_run_level() {
    let state = RunningState::new(500.0, 150.0, 390.0);
    assert_eq!(state.xspeed, 2.0);
    assert_eq!(state.yspeed, 0.0);
    assert_eq!(state.dist, 0.0);
}

#[test]
fn running_clip_plays_on_the_next_tick_and_resets_after_source_frame_12_action() {
    let mut state = RunningState::new(0.0, 93.0, 390.0);

    state.tick(false);
    assert!(state.play_requested);
    assert_eq!(state.animation_frame, 1);
    assert_eq!(state.x, 91.95);

    state.tick(false);
    assert_eq!(state.animation_frame, 2);
    for _ in 0..10 {
        state.tick(false);
    }
    assert_eq!(state.animation_frame, 12);

    state.tick(false);
    assert_eq!(state.animation_frame, 1);
    assert!(state.x > 100.0);
    assert!(!state.clip_playing);
}

#[test]
fn running_jump_input_sets_takeoff_velocity_after_current_frame_physics() {
    let mut state = RunningState::new(500.0, 150.0, 390.0);
    state.tick(true);

    assert_eq!(state.y, 390.0);
    assert_eq!(state.yspeed, -15.0);
    assert_eq!(state.animation_frame, 1);
    assert_eq!(state.dist, 4.0);
    assert_eq!(state.world_xspeed, 2.0);
}

#[test]
fn running_jump_moves_up_and_switches_to_ascending_animation() {
    let mut state = RunningState::new(500.0, 150.0, 390.0);
    state.tick(true);
    state.tick(false);

    assert_eq!(state.y, 375.0);
    assert_eq!(state.yspeed, -14.5);
    assert_eq!(state.animation_frame, 2);
    assert!((state.x - 147.9).abs() < 1e-10);
}

#[test]
fn running_landing_resets_y_velocity_and_animation() {
    let mut state = RunningState::new(500.0, 150.0, 392.0);
    state.yspeed = 3.0;
    state.animation_frame = 13;
    state.tick(false);

    assert_eq!(state.y, 390.0);
    assert_eq!(state.yspeed, 0.0);
    assert_eq!(state.animation_frame, 1);
}

#[test]
fn running_fall_animation_uses_gravity_and_ignores_jump_input() {
    let mut state = RunningState::new(500.0, 150.0, 390.0);
    state.yspeed = 0.0;
    state.animation_frame = 15;
    state.tick(true);

    assert_eq!(state.y, 390.0);
    assert_eq!(state.yspeed, 1.0);
    assert_eq!(state.x, 150.0);
    assert_eq!(state.xspeed, 2.0);
}
