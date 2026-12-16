#[path = "../src/flying_composition.rs"]
mod flying_composition;

use flying_composition::{
    ChildBounds, CropOrigin, PartRole, PlaybackMode, SourceBounds, describe_flying_composition,
    flying_chick_local_bounds,
};

fn part(
    composition: &flying_composition::FlyingComposition,
    role: PartRole,
) -> &flying_composition::PartPlacement {
    composition
        .parts
        .iter()
        .find(|placement| placement.role == role)
        .expect("composition includes each source display-list part")
}

#[test]
fn root_colour_selects_the_sprite120_frame() {
    let default_yellow = describe_flying_composition(1, 0, 0).unwrap();
    let blue = describe_flying_composition(1, 10, 0).unwrap();
    assert_eq!(
        part(&default_yellow, PartRole::ColouredBody).character_id,
        120
    );
    assert_eq!(part(&default_yellow, PartRole::ColouredBody).frame, 1);
    assert_eq!(part(&blue, PartRole::ColouredBody).frame, 11);
    assert_eq!(
        part(&blue, PartRole::ColouredBody).playback,
        PlaybackMode::Stopped
    );
    assert!(describe_flying_composition(1, 11, 0).is_none());
}

#[test]
fn root_hat_selects_the_sprite54_frame() {
    let no_hat = describe_flying_composition(1, 0, 0).unwrap();
    let spiky_hat = describe_flying_composition(1, 0, 4).unwrap();
    let crown = describe_flying_composition(1, 0, 5).unwrap();
    assert_eq!(part(&no_hat, PartRole::FaceAndHat).character_id, 54);
    assert_eq!(part(&no_hat, PartRole::FaceAndHat).frame, 1);
    assert_eq!(part(&spiky_hat, PartRole::FaceAndHat).frame, 5);
    assert_eq!(part(&crown, PartRole::FaceAndHat).frame, 6);
    assert_eq!(
        part(&spiky_hat, PartRole::FaceAndHat).playback,
        PlaybackMode::Stopped
    );
    assert_eq!(
        part(&crown, PartRole::FaceAndHat).source_bounds,
        ChildBounds::Known(SourceBounds {
            left: -36.15,
            top: -25.15,
            right: 11.0,
            bottom: 7.15,
        })
    );
}

#[test]
fn source_frame_one_has_the_nested_parts_and_initial_matrices() {
    let composition = describe_flying_composition(1, 0, 0).unwrap();
    assert_eq!(composition.parent_frame, 1);
    assert_eq!(composition.parts.map(|part| part.depth), [1, 3, 4, 6]);

    let body = part(&composition, PartRole::ColouredBody);
    assert_eq!(
        body.transform,
        flying_composition::AffineTransform {
            a: 0.0,
            b: -1.0,
            c: 1.0,
            d: 0.0,
            tx: -87.6,
            ty: -2.6,
        }
    );
    let outline = part(&composition, PartRole::Outline);
    assert_eq!(outline.character_id, 477);
    assert_eq!(
        outline.transform,
        flying_composition::AffineTransform {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: -90.0,
            ty: 0.0,
        }
    );
    let stroke = part(&composition, PartRole::FlightStroke);
    assert_eq!(
        stroke.transform,
        flying_composition::AffineTransform {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: -96.8,
            ty: -5.05,
        }
    );
    let face = part(&composition, PartRole::FaceAndHat);
    assert_eq!(
        face.transform,
        flying_composition::AffineTransform {
            a: 65218.0 / 65536.0,
            b: -1487.0 / 65536.0,
            c: 1487.0 / 65536.0,
            d: 65218.0 / 65536.0,
            tx: -67.4,
            ty: -3.1,
        }
    );
}

#[test]
fn source_frame_thirty_has_the_terminal_matrices() {
    let composition = describe_flying_composition(30, 0, 0).unwrap();
    assert_eq!(composition.parent_frame, 30);
    assert_eq!(part(&composition, PartRole::ColouredBody).transform.tx, 2.4);
    assert_eq!(
        part(&composition, PartRole::ColouredBody).transform.ty,
        -2.6
    );
    assert_eq!(part(&composition, PartRole::Outline).transform.tx, 0.0);
    assert_eq!(part(&composition, PartRole::Outline).transform.ty, 0.0);
    assert_eq!(
        part(&composition, PartRole::FlightStroke).transform.tx,
        -6.8
    );
    assert_eq!(
        part(&composition, PartRole::FlightStroke).transform.ty,
        -5.05
    );
    assert_eq!(part(&composition, PartRole::FaceAndHat).transform.tx, 22.6);
    assert_eq!(part(&composition, PartRole::FaceAndHat).transform.ty, -3.1);
}

#[test]
fn sprite485_frame_advances_on_the_eight_frame_child_timeline() {
    let frame1 = describe_flying_composition(1, 0, 0).unwrap();
    let frame8 = describe_flying_composition(8, 0, 0).unwrap();
    let frame9 = describe_flying_composition(9, 0, 0).unwrap();
    let frame30 = describe_flying_composition(30, 0, 0).unwrap();
    assert_eq!(part(&frame1, PartRole::FlightStroke).frame, 1);
    assert_eq!(
        part(&frame1, PartRole::FlightStroke).playback,
        PlaybackMode::Timeline
    );
    assert_eq!(part(&frame8, PartRole::FlightStroke).frame, 8);
    assert_eq!(part(&frame9, PartRole::FlightStroke).frame, 1);
    assert_eq!(part(&frame30, PartRole::FlightStroke).frame, 6);
    assert!(describe_flying_composition(0, 0, 0).is_none());
    assert!(describe_flying_composition(31, 0, 0).is_none());
}

#[test]
fn sprite485_all_eight_frames_have_source_local_bounds() {
    let expected = [
        SourceBounds {
            left: -12.55,
            top: 0.15,
            right: 5.55,
            bottom: 16.9,
        },
        SourceBounds {
            left: -12.65,
            top: 0.35,
            right: 5.55,
            bottom: 10.0,
        },
        SourceBounds {
            left: -12.748062133789062,
            top: 0.6,
            right: 5.551983642578125,
            bottom: 2.65,
        },
        SourceBounds {
            left: -12.75,
            top: -7.0,
            right: 7.05,
            bottom: 2.65,
        },
        SourceBounds {
            left: -12.55,
            top: -14.0,
            right: 6.8,
            bottom: 2.75,
        },
        SourceBounds {
            left: -12.75,
            top: -7.0,
            right: 5.55,
            bottom: 2.65,
        },
        SourceBounds {
            left: -12.75,
            top: 0.6,
            right: 6.3,
            bottom: 2.65,
        },
        SourceBounds {
            left: -12.65,
            top: 0.35,
            right: 7.05,
            bottom: 10.0,
        },
    ];
    for (frame, expected_bounds) in expected.into_iter().enumerate() {
        let composition = describe_flying_composition((frame + 1) as u8, 0, 0).unwrap();
        assert_eq!(
            part(&composition, PartRole::FlightStroke).source_bounds,
            ChildBounds::Known(expected_bounds),
            "Sprite485 frame {}",
            frame + 1,
        );
    }
}

#[test]
fn crop_origins_only_claim_source_derived_registration() {
    let composition = describe_flying_composition(1, 0, 0).unwrap();
    assert_eq!(
        part(&composition, PartRole::ColouredBody).crop.origin,
        CropOrigin::Known { x: 16.5, y: 24.0 },
    );
    assert_eq!(
        part(&composition, PartRole::Outline).crop.origin,
        CropOrigin::Known { x: 28.5, y: 21.0 },
    );
    assert_eq!(
        part(&composition, PartRole::FlightStroke).crop.origin,
        CropOrigin::Known { x: 12.75, y: 14.0 },
    );
    assert_eq!(
        part(&composition, PartRole::FaceAndHat).crop.origin,
        CropOrigin::Known { x: 36.15, y: 29.15 },
    );
}

#[test]
fn sprite54_frame2_bounds_follow_shape45_local_geometry() {
    let frame2 = describe_flying_composition(1, 0, 1).unwrap();
    assert_eq!(
        part(&frame2, PartRole::FaceAndHat).source_bounds,
        ChildBounds::Known(SourceBounds {
            left: -30.5,
            top: -21.5,
            right: 11.0,
            bottom: 11.15,
        }),
    );
}

#[test]
fn sprite54_frame3_bounds_follow_shape46_local_geometry() {
    let frame3 = describe_flying_composition(1, 0, 2).unwrap();
    assert_eq!(
        part(&frame3, PartRole::FaceAndHat).source_bounds,
        ChildBounds::Known(SourceBounds {
            left: -31.7,
            top: -24.0,
            right: 11.0,
            bottom: 7.15,
        }),
    );
}

#[test]
fn sprite54_frame4_bounds_follow_each_nested_sprite51_frame() {
    let frame4 = describe_flying_composition(1, 0, 3).unwrap();
    let expected = [
        SourceBounds {
            left: -30.85,
            top: -17.85,
            right: 11.0,
            bottom: 9.2,
        },
        SourceBounds {
            left: -29.9,
            top: -16.65,
            right: 11.0,
            bottom: 9.2,
        },
        SourceBounds {
            left: -29.9,
            top: -16.65,
            right: 11.0,
            bottom: 9.2,
        },
        SourceBounds {
            left: -29.15,
            top: -15.95,
            right: 11.0,
            bottom: 9.2,
        },
        SourceBounds {
            left: -27.35,
            top: -13.9,
            right: 11.0,
            bottom: 9.2,
        },
        SourceBounds {
            left: -29.15,
            top: -15.95,
            right: 11.0,
            bottom: 9.2,
        },
        SourceBounds {
            left: -29.9,
            top: -16.65,
            right: 11.0,
            bottom: 9.2,
        },
        SourceBounds {
            left: -29.9,
            top: -16.65,
            right: 11.0,
            bottom: 9.2,
        },
        SourceBounds {
            left: -29.9,
            top: -16.65,
            right: 11.0,
            bottom: 9.2,
        },
        SourceBounds {
            left: -30.85,
            top: -17.85,
            right: 11.0,
            bottom: 9.2,
        },
    ];
    match part(&frame4, PartRole::FaceAndHat).source_bounds {
        ChildBounds::AnimatedFrames { frame_bounds } => assert_eq!(frame_bounds, &expected),
        other => panic!("expected Sprite51 timeline bounds, got {other:?}"),
    }
}

#[test]
fn sprite54_frame5_bounds_follow_shape52_local_geometry() {
    let frame5 = describe_flying_composition(1, 0, 4).unwrap();
    assert_eq!(
        part(&frame5, PartRole::FaceAndHat).source_bounds,
        ChildBounds::Known(SourceBounds {
            left: -35.2,
            top: -29.15,
            right: 11.0,
            bottom: 9.1,
        }),
    );
}

#[test]
fn source_child_bounds_follow_the_selected_sprite_frame() {
    let default_yellow = describe_flying_composition(1, 0, 0).unwrap();
    let brown = describe_flying_composition(1, 1, 0).unwrap();
    let outline = part(&default_yellow, PartRole::Outline);
    assert_eq!(
        outline.source_bounds,
        ChildBounds::Known(SourceBounds {
            left: -28.5,
            top: -21.0,
            right: 28.5,
            bottom: 16.0,
        }),
    );
    assert_eq!(
        part(&default_yellow, PartRole::ColouredBody).source_bounds,
        ChildBounds::Known(SourceBounds {
            left: -16.5,
            top: -24.0,
            right: 18.15,
            bottom: 24.0,
        }),
    );
    assert_eq!(
        part(&brown, PartRole::ColouredBody).source_bounds,
        ChildBounds::Known(SourceBounds {
            left: -16.5,
            top: -24.0,
            right: 16.5,
            bottom: 24.0,
        }),
    );

    let stroke_frame3 = describe_flying_composition(3, 0, 0).unwrap();
    assert_eq!(
        part(&stroke_frame3, PartRole::FlightStroke).source_bounds,
        ChildBounds::Known(SourceBounds {
            left: -12.748062133789062,
            top: 0.6,
            right: 5.551983642578125,
            bottom: 2.65,
        }),
    );
    assert_eq!(
        part(&default_yellow, PartRole::FaceAndHat).source_bounds,
        ChildBounds::Known(SourceBounds {
            left: -10.5,
            top: -6.65,
            right: 11.0,
            bottom: 7.15,
        }),
    );
}

#[test]
fn sprite486_union_bounds_follow_selected_frames_and_hat_composition() {
    let default = flying_chick_local_bounds(13, 0, 0, 5, 3).unwrap();
    assert_eq!(
        (default.left, default.right, default.top, default.bottom),
        (-81.25, -19.041_143_035_888_67, -21.0, 16.0)
    );

    let hat3 = flying_chick_local_bounds(13, 5, 3, 5, 3).unwrap();
    assert!((hat3.right - -18.994_628_906_25).abs() < 1e-9);

    let hat5_crown = flying_chick_local_bounds(13, 0, 5, 5, 3).unwrap();
    assert!((hat5_crown.top - -28.377_552_795_302_65).abs() < 1e-9);
}
