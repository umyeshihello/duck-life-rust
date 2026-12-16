use duck_life_desktop::{
    race_progress::{RaceProgressMarkers, race_progress_marker_draw_origin},
    save_data::{RuntimeData, SavedData},
};

#[test]
fn fresh_save_has_no_race_completion_markers() {
    let runtime = SavedData::default().load_hub();
    let markers = RaceProgressMarkers::from_runtime(&runtime);

    assert_eq!(markers.central_by_row, [false; 4]);
    assert_eq!(markers.beginner_gate_by_row, [false; 4]);
    assert_eq!(markers.amateur_gate_by_row, [false; 4]);
    assert_eq!(markers.expert_gate_by_row, [false; 4]);
}

#[test]
fn race_central_tier_markers_require_every_source_prize_flag() {
    let mut runtime = RuntimeData::default();
    runtime.hat_unlocks[0] = 1.0;
    runtime.colour_unlocks[0..3].fill(1.0);
    let markers = RaceProgressMarkers::from_runtime(&runtime);
    assert!(markers.central_by_row[0]);

    runtime.colour_unlocks[2] = 0.0;
    assert!(!RaceProgressMarkers::from_runtime(&runtime).central_by_row[0]);

    runtime.hat_unlocks[1] = 1.0;
    runtime.colour_unlocks[3..6].fill(1.0);
    runtime.hat_unlocks[2] = 1.0;
    runtime.colour_unlocks[6..9].fill(1.0);
    runtime.hat_unlocks[3] = 1.0;
    let markers = RaceProgressMarkers::from_runtime(&runtime);
    assert_eq!(markers.central_by_row, [false, true, true, true]);
}

#[test]
fn race_gate_rows_follow_the_source_placeobject_unlock_checks() {
    let mut runtime = RuntimeData::default();
    runtime.hat_unlocks[0] = 1.0;
    runtime.colour_unlocks[1] = 1.0;
    runtime.colour_unlocks[2] = 1.0;
    runtime.colour_unlocks[0] = 1.0;
    assert_eq!(
        RaceProgressMarkers::from_runtime(&runtime).beginner_gate_by_row,
        [true, true, true, true]
    );
    runtime.hat_unlocks[0] = 0.0;
    assert_eq!(
        RaceProgressMarkers::from_runtime(&runtime).beginner_gate_by_row,
        [false, true, true, true]
    );

    runtime.hat_unlocks[1] = 1.0;
    runtime.colour_unlocks[5] = 1.0;
    runtime.colour_unlocks[4] = 1.0;
    runtime.colour_unlocks[3] = 1.0;
    assert_eq!(
        RaceProgressMarkers::from_runtime(&runtime).amateur_gate_by_row,
        [true, true, true, true]
    );
    runtime.hat_unlocks[1] = 0.0;
    assert_eq!(
        RaceProgressMarkers::from_runtime(&runtime).amateur_gate_by_row,
        [true, true, true, false]
    );

    runtime.hat_unlocks[2] = 1.0;
    runtime.colour_unlocks[8] = 1.0;
    runtime.colour_unlocks[7] = 1.0;
    runtime.colour_unlocks[6] = 1.0;
    assert_eq!(
        RaceProgressMarkers::from_runtime(&runtime).expert_gate_by_row,
        [true, true, true, true]
    );
    runtime.hat_unlocks[2] = 0.0;
    assert_eq!(
        RaceProgressMarkers::from_runtime(&runtime).expert_gate_by_row,
        [true, true, true, false]
    );
}

#[test]
fn visible_rows_follow_the_main_timeline_frame_and_source_flags() {
    let mut runtime = RuntimeData::default();
    runtime.colour_unlocks[0] = 1.0;
    runtime.hat_unlocks[3] = 1.0;
    let markers = RaceProgressMarkers::from_runtime(&runtime);

    assert_eq!(
        markers.rows_for_frame(21),
        Some([false, false, false, true])
    );
    assert_eq!(
        markers.rows_for_frame(22),
        Some([false, false, false, true])
    );
    assert_eq!(markers.rows_for_frame(31), Some([false; 4]));
    assert_eq!(markers.rows_for_frame(40), Some([false; 4]));
    assert_eq!(markers.rows_for_frame(49), None);
}

#[test]
fn marker_draw_origins_subtract_shape573_registration_bounds() {
    let positions = [
        (275.95, 161.55),
        (275.95, 231.55),
        (275.95, 301.55),
        (275.95, 371.55),
    ];
    for (row, expected) in positions.into_iter().enumerate() {
        let (x, y) = race_progress_marker_draw_origin(row).unwrap();
        assert!((x - expected.0).abs() < 0.001);
        assert!((y - expected.1).abs() < 0.001);
    }
    assert_eq!(race_progress_marker_draw_origin(4), None);
}

#[test]
fn unlock_markers_require_exact_source_flag_value_one() {
    let mut runtime = RuntimeData::default();
    runtime.colour_unlocks[0] = 0.5;
    runtime.hat_unlocks[0] = 1.0;

    let markers = RaceProgressMarkers::from_runtime(&runtime);

    assert!(!markers.beginner_gate_by_row[3]);
    assert!(!markers.central_by_row[0]);
}
