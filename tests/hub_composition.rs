use duck_life_desktop::hub::EatingDirection;
use duck_life_desktop::hub_composition::{
    HubLayerSource, Matrix, hub_eating_layers, sprite54_hat_frame, sprite120_colour_frame,
    sprite300_pose, sprite301_wrapper_matrix,
};

#[test]
fn sprite300_switches_skill_children_at_source_frames() {
    let cases = [
        (1, Some(291)),
        (9, Some(291)),
        (10, Some(296)),
        (28, Some(296)),
        (29, Some(299)),
        (48, Some(299)),
        (49, None),
        (60, None),
    ];
    for (frame, symbol) in cases {
        let normal = sprite300_pose(frame, false);
        let skill = sprite300_pose(frame, true);
        assert_eq!(normal.skill_symbol, symbol, "normal frame {frame}");
        assert_eq!(skill.skill_symbol, symbol, "skill frame {frame}");
        assert_eq!(normal.skill_frame, symbol.map(|_| 1));
        assert_eq!(skill.skill_frame, symbol.map(|_| 2));
    }
}

#[test]
fn sprite300_chick_matrix_uses_source_per_frame_values() {
    let f1 = sprite300_pose(1, false).chick_matrix;
    assert_eq!(f1, Matrix::new(1.0, 0.0, 0.0, 1.0, -45.0, 110.0));

    let f10 = sprite300_pose(10, false).chick_matrix;
    assert_eq!(f10.a, 0.70710754);
    assert_eq!(f10.b, -0.70710754);
    assert_eq!(f10.c, 0.70710754);
    assert_eq!(f10.d, 0.70710754);
    assert_eq!((f10.tx, f10.ty), (-45.0, 110.0));

    let f49 = sprite300_pose(49, false).chick_matrix;
    assert_eq!(f49.a, 0.29078674);
    assert_eq!(f49.b, -0.9551697);
    assert_eq!(f49.c, 0.9551697);
    assert_eq!(f49.d, 0.29078674);
    assert_eq!((f49.tx, f49.ty), (-45.0, 110.0));
}

#[test]
fn sprite301_wrappers_match_right_and_mirrored_left_source_matrices() {
    assert_eq!(
        sprite301_wrapper_matrix(EatingDirection::Right),
        Matrix::new(1.0, 0.0, 0.0, 1.0, 60.0, -15.0)
    );
    assert_eq!(
        sprite301_wrapper_matrix(EatingDirection::Left),
        Matrix::new(-1.0, 0.0, 0.0, 1.0, -40.0, -10.0)
    );
}

#[test]
fn sprite293_selects_saved_colour_and_hub_eating_hat_frames() {
    for colour in 0..=10 {
        assert_eq!(sprite120_colour_frame(f64::from(colour)), colour + 1);
    }
    for hat in 0..=4 {
        assert_eq!(sprite54_hat_frame(f64::from(hat), true), hat + 1);
    }
    assert_eq!(sprite54_hat_frame(5.0, true), 6);
    assert_eq!(sprite54_hat_frame(5.0, false), 1);
    assert_eq!(sprite54_hat_frame(3.5, true), 1);
}

#[test]
fn hub_eating_layers_keep_saved_appearance_across_parent_frames() {
    let first = hub_eating_layers(1, false, 3.0, 2.0, EatingDirection::Right);
    let middle = hub_eating_layers(29, true, 3.0, 2.0, EatingDirection::Right);
    let last = hub_eating_layers(49, false, 3.0, 2.0, EatingDirection::Right);

    assert_eq!(
        first.iter().map(|layer| layer.source).collect::<Vec<_>>(),
        vec![
            HubLayerSource::Shape(56),
            HubLayerSource::Sprite(291),
            HubLayerSource::Sprite(120),
            HubLayerSource::Shape(292),
            HubLayerSource::Sprite(54),
        ]
    );
    assert_eq!(
        last.iter().map(|layer| layer.source).collect::<Vec<_>>(),
        vec![
            HubLayerSource::Shape(56),
            HubLayerSource::Sprite(120),
            HubLayerSource::Shape(292),
            HubLayerSource::Sprite(54),
        ]
    );

    for layers in [&first, &middle, &last] {
        assert_eq!(
            layers
                .iter()
                .find(|l| l.source == HubLayerSource::Sprite(120))
                .unwrap()
                .frame,
            4
        );
        assert_eq!(
            layers
                .iter()
                .find(|l| l.source == HubLayerSource::Sprite(54))
                .unwrap()
                .frame,
            3
        );
    }
    assert_eq!(first[1].frame, 1);
    assert_eq!(middle[1].frame, 2);
    assert_ne!(
        first
            .iter()
            .find(|l| l.source == HubLayerSource::Sprite(120))
            .unwrap()
            .matrix,
        middle
            .iter()
            .find(|l| l.source == HubLayerSource::Sprite(120))
            .unwrap()
            .matrix
    );
}

#[test]
fn nested_matrix_composition_applies_sprite301_before_sprite300() {
    let wrapper = sprite301_wrapper_matrix(EatingDirection::Left);
    let pose = sprite300_pose(1, false).chick_matrix;
    let composed = wrapper.compose(pose);
    assert_eq!(composed, Matrix::new(-1.0, 0.0, 0.0, 1.0, 5.0, 100.0));
}
