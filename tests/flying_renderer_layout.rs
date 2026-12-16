#[path = "../src/flying_composition.rs"]
mod flying_composition;
#[path = "../src/flying_renderer.rs"]
mod flying_renderer;

use flying_composition::{PartRole, flying_chick_local_bounds};
use flying_renderer::{FlyingDrawCommand, flying_draw_commands, flying_draw_commands_at_tick};

fn command_signature(commands: &[FlyingDrawCommand; 4]) -> [(u8, u16, u8); 4] {
    commands.map(|command| (command.depth, command.character_id, command.frame))
}

#[test]
fn flying_draw_layout_uses_source_depth_frames_and_crop_compensated_matrices() {
    // Source Sprite486 frame 9, with _root.colour=5 and _root.hat=3.
    let draws = flying_draw_commands(9, 5, 3, 150.0, 220.0, 0.0).unwrap();

    assert_eq!(
        command_signature(&draws),
        [(1, 120, 6), (3, 477, 1), (4, 485, 1), (6, 54, 4)]
    );
    assert_eq!(
        draws.map(|draw| draw.role),
        [
            PartRole::ColouredBody,
            PartRole::Outline,
            PartRole::FlightStroke,
            PartRole::FaceAndHat,
        ]
    );
    assert_eq!(
        draws.map(|draw| (draw.width, draw.height)),
        [(35, 48), (57, 37), (20, 31), (48, 41)]
    );

    // Each matrix maps the PNG's top-left pixel after compensation for the
    // source-derived local origin inside that export's crop.
    assert!((draws[0].transform.tx - 63.25).abs() < 0.000_001);
    assert!((draws[0].transform.ty - 233.9).abs() < 0.000_001);
    assert!((draws[1].transform.tx - 56.35).abs() < 0.000_001);
    assert!((draws[1].transform.ty - 199.0).abs() < 0.000_001);
    assert!((draws[2].transform.tx - 65.3).abs() < 0.000_001);
    assert!((draws[2].transform.ty - 200.95).abs() < 0.000_001);
    assert!((draws[3].transform.tx - 70.814_002_227_783_2).abs() < 0.0001);
    assert!((draws[3].transform.ty - 188.711_681_365_966_83).abs() < 0.0001);
}

#[test]
fn nonanimated_hat_frames_keep_their_sprite54_draw_command() {
    for hat in [0, 1, 2, 4] {
        let draws = flying_draw_commands_at_tick(9, 5, hat, 150.0, 220.0, 0.0, 7).unwrap();
        assert_eq!(draws.len(), 4, "root hat {hat}");
        assert_eq!(
            (draws[3].character_id, draws[3].frame),
            (54, hat + 1),
            "root hat {hat} keeps its Sprite54 frame"
        );
    }
}

#[test]
fn flying_layout_keeps_sprite485_on_its_eight_frame_child_timeline() {
    for parent_frame in 1..=30 {
        let draws = flying_draw_commands(parent_frame, 0, 0, 150.0, 220.0, 0.0).unwrap();
        assert_eq!(
            draws[2].frame,
            (parent_frame - 1) % 8 + 1,
            "parent frame {parent_frame}"
        );
    }
}

#[test]
fn sprite485_keeps_looping_after_sprite486_stops_on_frame30() {
    let child_frames = [30, 31, 32].map(|tick| {
        flying_draw_commands_at_tick(30, 0, 0, 50.0, 220.0, 0.0, tick).unwrap()[2].frame
    });

    assert_eq!(child_frames, [7, 8, 1]);
}

#[test]
fn flying_crown_selection_uses_sprite54_frame6_asset() {
    // The chick-ancestry load handler under DefineSprite_54 selects frame6 for
    // root hat5; exported native asset is DefineSprite_54/6.png.
    let frame6_asset = include_bytes!("../assets/native/sprites/DefineSprite_54/6.png");
    assert!(!frame6_asset.is_empty());

    let draws = flying_draw_commands(9, 5, 5, 150.0, 220.0, 0.0)
        .expect("root hat5 must resolve to the flying crown frame");
    assert_eq!((draws[3].character_id, draws[3].frame), (54, 6));
}

#[test]
fn sprite51_hat_animation_advances_each_tick_without_moving_parent_parts() {
    let expected_sprite51_frames = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 1];
    let mut parent_parts = None;
    let mut child_frames = Vec::new();

    for (tick, expected_frame) in expected_sprite51_frames.into_iter().enumerate() {
        let draws = flying_draw_commands_at_tick(9, 5, 3, 150.0, 220.0, 19.0, tick as u64).unwrap();
        assert_eq!(draws.len(), 5, "tick {tick}: include Shape42 and Sprite51");
        assert_eq!((draws[3].character_id, draws[3].frame), (42, 1));
        assert_eq!(draws[3].depth, 6, "Shape42 is Sprite54 depth 1");
        let nested_sprite = draws.get(4).expect("Sprite51 must be drawn after Shape42");
        assert_eq!(
            (nested_sprite.character_id, nested_sprite.frame),
            (51, expected_frame)
        );
        assert_eq!(
            nested_sprite.depth, 7,
            "Sprite51 follows Shape42 at local depth 2"
        );
        assert!((draws[3].transform.tx - 102.831_965_921_264).abs() < 0.0001);
        assert!((draws[3].transform.ty - 193.733_039_645_057_94).abs() < 0.0001);
        assert!((nested_sprite.transform.tx - 86.922_089_521_953_7).abs() < 0.0001);
        assert!((nested_sprite.transform.ty - 176.955_298_858_423_02).abs() < 0.0001);

        let current_parent_parts = [draws[0], draws[1]];
        let mut current_stroke_geometry = draws[2];
        current_stroke_geometry.frame = 1;
        assert_eq!(
            draws[2].frame,
            (tick % 8) as u8 + 1,
            "Sprite485 tick {tick}"
        );
        if let Some((previous, previous_stroke)) = &parent_parts {
            assert_eq!(
                &current_parent_parts, previous,
                "static parent parts at tick {tick}"
            );
            assert_eq!(
                &current_stroke_geometry, previous_stroke,
                "Sprite485 placement at tick {tick}"
            );
        } else {
            parent_parts = Some((current_parent_parts, current_stroke_geometry));
        }
        child_frames.push(nested_sprite.frame);
    }

    assert_eq!(child_frames, expected_sprite51_frames);
}

#[test]
fn flying_chick_collision_bounds_union_the_selected_sprite486_child_frames() {
    let default = flying_chick_local_bounds(13, 0, 0, 5, 3).unwrap();
    assert!((default.left - -81.25).abs() < 1e-10);
    assert!((default.right - -19.041_143_035_888_67).abs() < 1e-9);
    assert_eq!((default.top, default.bottom), (-21.0, 16.0));

    let hat3_sprite51_frame3 = flying_chick_local_bounds(13, 5, 3, 5, 3).unwrap();
    assert!((hat3_sprite51_frame3.right - -18.994_628_906_25).abs() < 1e-9);
    assert_eq!(
        (hat3_sprite51_frame3.top, hat3_sprite51_frame3.bottom),
        (-21.0, 16.0)
    );

    let hat5_crown = flying_chick_local_bounds(13, 0, 5, 5, 3).unwrap();
    assert!((hat5_crown.top - -28.377_552_795_302_65).abs() < 1e-9);
    assert_eq!(hat5_crown.bottom, 16.0);
}
