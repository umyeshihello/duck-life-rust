use duck_life_desktop::training::{FlyingStartTransition, FlyingState};

#[test]
fn flying_start_transition_advances_to_source_frame40_before_finishing() {
    let mut transition = FlyingStartTransition::new();
    assert_eq!(transition.frame(), 1);
    for _ in 0..38 {
        assert!(!transition.tick());
    }
    assert_eq!(transition.frame(), 39);
    assert!(transition.tick());
    assert_eq!(transition.frame(), 40);
}

#[test]
fn flying_chick_clip_advances_through_frame30_then_stays_stopped() {
    let mut state = FlyingState::new(0.0, 200.0);
    assert_eq!(state.animation_frame, 1);

    for _ in 0..29 {
        state.tick(false, false);
    }
    assert_eq!(state.animation_frame, 30);

    for _ in 0..10 {
        state.tick(false, false);
    }
    assert_eq!(state.animation_frame, 30);
}

#[test]
fn flying_initial_speed_is_derived_from_saved_fly_level() {
    let state = FlyingState::new(20.0, 200.0);
    assert_eq!(state.xspeed, 22.0);
    assert_eq!(state.yspeed, 0.0);
    assert_eq!(state.dist, 0.0);
}

#[test]
fn flying_frame_accumulates_distance_before_drag_and_gravity() {
    let mut state = FlyingState::new(0.0, 200.0);
    let finished = state.tick(false, false);

    assert!(!finished);
    assert_eq!(state.dist, 20.0);
    assert!((state.xspeed - 19.98).abs() < 1e-10);
    assert!((state.yspeed - 0.0005).abs() < 1e-10);
    assert!((state.y - 200.0).abs() < 1e-10);
}

#[test]
fn flying_left_input_tilts_up_and_reduces_forward_speed() {
    let mut state = FlyingState::new(0.0, 200.0);
    state.tick(true, false);

    assert!((state.xspeed - 19.93).abs() < 1e-10);
    assert!((state.yspeed - (-0.4995)).abs() < 1e-10);
    assert!(state.rotation < 0.0);
}

#[test]
fn flying_ceiling_clamps_y_and_clears_vertical_velocity() {
    let mut state = FlyingState::new(0.0, 24.0);
    state.yspeed = -3.0;
    state.tick(false, false);

    assert_eq!(state.y, 25.0);
    assert!((state.yspeed - 0.0005).abs() < 1e-10);
}

#[test]
fn flying_crossing_bottom_marks_the_training_round_finished() {
    let mut state = FlyingState::new(0.0, 431.0);
    assert!(state.tick(false, false));
}
