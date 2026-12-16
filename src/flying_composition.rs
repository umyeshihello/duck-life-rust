//! Source-driven composition metadata for DefineSprite_486.
//!
//! This module only describes native sprite parts; it never loads or runs the SWF.
//! Parent MATRIX values were decoded MSB-first from `reverse-engineering/swf-dump.txt`
//! (DefineSprite 486, dump lines 2443–2595). SWF translations are twips, converted
//! to pixels at 20 twips/pixel. Child-frame selection comes from the Sprite486
//! load handlers under `reverse-engineering/export/scripts/DefineSprite_486/frame_1/`.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AffineTransform {
    /// SWF affine matrix: x' = a*x + c*y + tx; y' = b*x + d*y + ty.
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    /// Translation in pixels, not twips.
    pub tx: f64,
    pub ty: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CropOrigin {
    /// The SWF local origin's location inside the exported raster crop, in pixels.
    Known { x: f64, y: f64 },
    /// Retain an explicit state for any future registration lacking source evidence.
    #[allow(dead_code)]
    Unresolved { reason: &'static str },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CropRegistration {
    /// Exported PNG/SVG viewport dimensions; not the MovieClip's current visible bounds.
    pub width: u16,
    pub height: u16,
    pub origin: CropOrigin,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SourceBounds {
    /// Exact child-local source bounds, in pixels, before its parent Sprite486 matrix.
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ChildBounds {
    Known(SourceBounds),
    /// A selected MovieClip frame contains an independently advancing child timeline.
    /// Entries are one-based child frames and give exact bounds for that child-frame state.
    AnimatedFrames {
        frame_bounds: &'static [SourceBounds],
    },
    Unresolved {
        reason: &'static str,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartRole {
    /// Child Sprite120: colour selection controls its stopped frame.
    ColouredBody,
    /// Static Shape477 outline, displayed above the body.
    Outline,
    /// Child Sprite485's eight-frame flying stroke.
    FlightStroke,
    /// Child Sprite54: eye/beak and selected static hat variant.
    FaceAndHat,
    /// Shape42, the stable face base inside Sprite54 frame4.
    #[allow(dead_code)]
    FaceBase,
    /// Sprite51's independently advancing nested hat animation.
    #[allow(dead_code)]
    AnimatedHat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackMode {
    Static,
    /// The load handler selects a frame with gotoAndStop.
    Stopped,
    /// The child timeline advances once per SWF frame and loops through eight frames.
    Timeline,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PartPlacement {
    pub role: PartRole,
    /// Source display-list depth; render in ascending order.
    pub depth: u8,
    pub character_id: u16,
    /// One-based child frame selected for this parent frame.
    pub frame: u8,
    pub playback: PlaybackMode,
    /// Parent-frame SWF transform, before crop-origin compensation.
    pub transform: AffineTransform,
    /// Exported-crop dimensions and registration evidence for this child asset.
    pub crop: CropRegistration,
    /// Child-local visual bounds for the selected child frame, when source geometry allows it.
    pub source_bounds: ChildBounds,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlyingComposition {
    /// One-based DefineSprite_486 frame, in the source range 1..=30.
    pub parent_frame: u8,
    /// Sprite486 display list in ascending depth order: 120, 477, 485, 54.
    pub parts: [PartPlacement; 4],
}

const PARENT_BODY_TX_TWIPS: [i16; 30] = [
    -1752, -1690, -1628, -1566, -1504, -1442, -1380, -1318, -1255, -1193, -1131, -1069, -1007,
    -945, -883, -821, -759, -697, -635, -573, -511, -449, -386, -324, -262, -200, -138, -76, -14,
    48,
];

const BODY_CROP: CropRegistration = CropRegistration {
    width: 35,
    height: 48,
    // `shapes/109.svg` has a 34.65x48 viewport and local-origin translation (16.5,24).
    origin: CropOrigin::Known { x: 16.5, y: 24.0 },
};

const OUTLINE_CROP: CropRegistration = CropRegistration {
    width: 57,
    height: 37,
    // `shapes/477.svg` is 57x37 with the source origin at (28.5,21) in its centered path.
    origin: CropOrigin::Known { x: 28.5, y: 21.0 },
};

const FLIGHT_STROKE_CROP: CropRegistration = CropRegistration {
    width: 20,
    height: 31,
    // Shapes 478–484 span x=-12.75..7.05 and y=-14..16.9 in Sprite485
    // local space; the shared raster origin is therefore at (12.75, 14).
    origin: CropOrigin::Known { x: 12.75, y: 14.0 },
};

const FACE_AND_HAT_CROP: CropRegistration = CropRegistration {
    width: 48,
    height: 41,
    // Sprite54's source union is x=-36.15..11 (Shape53 left edge) and
    // y=-29.15..11.15 (Shape52/Shape45); local (0,0) lands at (36.15,29.15).
    // The frame 2/3/5/6 alpha bounds corroborate this offset on the shared canvas.
    origin: CropOrigin::Known { x: 36.15, y: 29.15 },
};

const OUTLINE_SOURCE_BOUNDS: SourceBounds = SourceBounds {
    left: -28.5,
    top: -21.0,
    right: 28.5,
    bottom: 16.0,
};

const FACE_FRAME_1_SOURCE_BOUNDS: SourceBounds = SourceBounds {
    // Shape42.svg viewport is 21.5x13.8 with local origin at (10.5,6.65).
    // Sprite44's separate helper is alpha-zero (its CXFORM alpha multiplier is 0).
    left: -10.5,
    top: -6.65,
    right: 11.0,
    bottom: 7.15,
};
const FACE_FRAME_2_SOURCE_BOUNDS: SourceBounds = SourceBounds {
    // Shape45.svg viewport 41.5x32.65, translated by (30.5,21.5).
    left: -30.5,
    top: -21.5,
    right: 11.0,
    bottom: 11.15,
};
const FACE_FRAME_3_SOURCE_BOUNDS: SourceBounds = SourceBounds {
    // Shape46.svg viewport 42.7x31.15, translated by (31.7,24).
    left: -31.7,
    top: -24.0,
    right: 11.0,
    bottom: 7.15,
};
const FACE_FRAME_5_SOURCE_BOUNDS: SourceBounds = SourceBounds {
    // Shape52.svg viewport 46.2x38.25, translated by (35.2,29.15).
    left: -35.2,
    top: -29.15,
    right: 11.0,
    bottom: 9.1,
};
const FACE_FRAME_6_SOURCE_BOUNDS: SourceBounds = SourceBounds {
    // Hat5's chick-ancestry load handler selects Sprite54 frame6, Shape53.svg.
    // Its 47.15x32.3 viewport is translated by (36.15,25.15).
    left: -36.15,
    top: -25.15,
    right: 11.0,
    bottom: 7.15,
};

// Sprite54 frame4 places Sprite51 at (-17.55,-4.3). Sprite51 frame order is
// [47,48,48,49,50,49,48,48,48,47]; frame47 itself is placed at (7.25,5.9).
// These are composite bounds including Shape42, before Sprite54's parent MATRIX.
const FACE_FRAME_4_NESTED_BOUNDS: [SourceBounds; 10] = [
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

const FLIGHT_STROKE_SOURCE_BOUNDS: [SourceBounds; 8] = [
    // Sprite485 frames use Shapes 478, 479, 480 (scaled), 481, 482, 483, 480, 484.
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
    // Frame3's Shape480 box passes through SWF x-scale .96063232421875 and tx=-0.5.
    SourceBounds {
        left: -12.75 * 0.96063232421875 - 0.5,
        top: 0.6,
        right: 6.3 * 0.96063232421875 - 0.5,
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

const BODY_MATRIX: (f64, f64, f64, f64) = (0.0, -1.0, 1.0, 0.0);
const IDENTITY_MATRIX: (f64, f64, f64, f64) = (1.0, 0.0, 0.0, 1.0);
// Exact 16.16 fixed-point values from the Sprite54 parent MATRIX.
const FACE_MATRIX: (f64, f64, f64, f64) = (
    65218.0 / 65536.0,
    -1487.0 / 65536.0,
    1487.0 / 65536.0,
    65218.0 / 65536.0,
);

const fn transform(matrix: (f64, f64, f64, f64), tx_twips: i16, ty_twips: i16) -> AffineTransform {
    AffineTransform {
        a: matrix.0,
        b: matrix.1,
        c: matrix.2,
        d: matrix.3,
        tx: tx_twips as f64 / 20.0,
        ty: ty_twips as f64 / 20.0,
    }
}

/// Describe the source-correct nested parts for one flying-training tick.
///
/// Inputs use the source's one-based parent frame and zero-based `_root.colour` / `_root.hat`
/// values. Invalid frames or selection values return `None`; no clamping or invented defaults
/// are applied. The colour mapping is Sprite120 frames 1–11 for colour 0–10; hats 0–5 select
/// Sprite54 frames 1–6 (hat5's crown frame is selected by its chick-ancestry load handler).
/// Sprite485 is an independent eight-frame child timeline.
#[must_use]
pub fn describe_flying_composition(
    parent_frame: u8,
    colour: u8,
    hat: u8,
) -> Option<FlyingComposition> {
    if !(1..=30).contains(&parent_frame) || colour > 10 || hat > 5 {
        return None;
    }

    let body_tx = PARENT_BODY_TX_TWIPS[usize::from(parent_frame - 1)];
    let stroke_frame = (parent_frame - 1) % 8 + 1;

    Some(FlyingComposition {
        parent_frame,
        parts: [
            PartPlacement {
                role: PartRole::ColouredBody,
                depth: 1,
                character_id: 120,
                frame: colour + 1,
                playback: PlaybackMode::Stopped,
                transform: transform(BODY_MATRIX, body_tx, -52),
                crop: BODY_CROP,
                source_bounds: ChildBounds::Known(SourceBounds {
                    left: -16.5,
                    top: -24.0,
                    right: if colour == 0 { 18.15 } else { 16.5 },
                    bottom: 24.0,
                }),
            },
            PartPlacement {
                role: PartRole::Outline,
                depth: 3,
                character_id: 477,
                frame: 1,
                playback: PlaybackMode::Static,
                transform: transform(IDENTITY_MATRIX, body_tx - 48, 0),
                crop: OUTLINE_CROP,
                source_bounds: ChildBounds::Known(OUTLINE_SOURCE_BOUNDS),
            },
            PartPlacement {
                role: PartRole::FlightStroke,
                depth: 4,
                character_id: 485,
                frame: stroke_frame,
                playback: PlaybackMode::Timeline,
                transform: transform(IDENTITY_MATRIX, body_tx - 184, -101),
                crop: FLIGHT_STROKE_CROP,
                source_bounds: ChildBounds::Known(
                    FLIGHT_STROKE_SOURCE_BOUNDS[usize::from(stroke_frame - 1)],
                ),
            },
            PartPlacement {
                role: PartRole::FaceAndHat,
                depth: 6,
                character_id: 54,
                frame: hat + 1,
                playback: PlaybackMode::Stopped,
                transform: transform(FACE_MATRIX, body_tx + 404, -62),
                crop: FACE_AND_HAT_CROP,
                source_bounds: match hat {
                    0 => ChildBounds::Known(FACE_FRAME_1_SOURCE_BOUNDS),
                    1 => ChildBounds::Known(FACE_FRAME_2_SOURCE_BOUNDS),
                    2 => ChildBounds::Known(FACE_FRAME_3_SOURCE_BOUNDS),
                    3 => ChildBounds::AnimatedFrames {
                        frame_bounds: &FACE_FRAME_4_NESTED_BOUNDS,
                    },
                    4 => ChildBounds::Known(FACE_FRAME_5_SOURCE_BOUNDS),
                    5 => ChildBounds::Known(FACE_FRAME_6_SOURCE_BOUNDS),
                    _ => ChildBounds::Unresolved {
                        reason: "Selected Sprite54 frame has not been registered yet.",
                    },
                },
            },
        ],
    })
}

fn transform_source_bounds(bounds: SourceBounds, transform: AffineTransform) -> SourceBounds {
    let corners = [
        (bounds.left, bounds.top),
        (bounds.left, bounds.bottom),
        (bounds.right, bounds.top),
        (bounds.right, bounds.bottom),
    ];
    let mut result = SourceBounds {
        left: f64::INFINITY,
        top: f64::INFINITY,
        right: f64::NEG_INFINITY,
        bottom: f64::NEG_INFINITY,
    };
    for (x, y) in corners {
        let transformed_x = transform.a * x + transform.c * y + transform.tx;
        let transformed_y = transform.b * x + transform.d * y + transform.ty;
        result.left = result.left.min(transformed_x);
        result.right = result.right.max(transformed_x);
        result.top = result.top.min(transformed_y);
        result.bottom = result.bottom.max(transformed_y);
    }
    result
}

fn union_source_bounds(first: SourceBounds, second: SourceBounds) -> SourceBounds {
    SourceBounds {
        left: first.left.min(second.left),
        top: first.top.min(second.top),
        right: first.right.max(second.right),
        bottom: first.bottom.max(second.bottom),
    }
}

/// Return Sprite486's union bounds in its local coordinates for the actual
/// selected child frames. `stroke_frame` and `nested_hat_frame` are the live
/// independent timelines of Sprite485 and hat3's Sprite51, respectively.
#[must_use]
pub fn flying_chick_local_bounds(
    parent_frame: u8,
    colour: u8,
    hat: u8,
    stroke_frame: u8,
    nested_hat_frame: u8,
) -> Option<SourceBounds> {
    if !(1..=8).contains(&stroke_frame) || !(1..=10).contains(&nested_hat_frame) {
        return None;
    }
    let composition = describe_flying_composition(parent_frame, colour, hat)?;
    let mut result = None;
    for part in composition.parts {
        let source_bounds = match (part.role, part.source_bounds) {
            (PartRole::FlightStroke, _) => {
                FLIGHT_STROKE_SOURCE_BOUNDS[usize::from(stroke_frame - 1)]
            }
            (_, ChildBounds::Known(bounds)) => bounds,
            (_, ChildBounds::AnimatedFrames { frame_bounds }) => {
                *frame_bounds.get(usize::from(nested_hat_frame - 1))?
            }
            (_, ChildBounds::Unresolved { .. }) => return None,
        };
        let transformed = transform_source_bounds(source_bounds, part.transform);
        result = Some(result.map_or(transformed, |bounds| {
            union_source_bounds(bounds, transformed)
        }));
    }
    result
}
