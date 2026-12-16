//! Source-driven render layout for the nested flying-training chick.
//!
//! Geometry and export crop registrations come from `flying_composition`; this
//! module computes the stage-space affine transform without consulting the
//! flattened DefineSprite_486 PNGs.

use crate::flying_composition::{
    AffineTransform, ChildBounds, CropOrigin, CropRegistration, PartPlacement, PartRole,
    PlaybackMode, SourceBounds, describe_flying_composition,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlyingDrawCommand {
    pub role: PartRole,
    /// Outer source display-list depth, flattened by child depth when nested.
    pub depth: u8,
    pub character_id: u16,
    pub frame: u8,
    pub width: u16,
    pub height: u16,
    /// Maps the exported PNG's pixel coordinates directly to stage coordinates.
    pub transform: AffineTransform,
}

const FACE_BASE_CROP: CropRegistration = CropRegistration {
    width: 22,
    height: 14,
    // shapes/42.svg viewport is 21.5x13.8; its SVG group translates by (10.5,6.65).
    origin: CropOrigin::Known { x: 10.5, y: 6.65 },
};

const SPRITE51_CROP: CropRegistration = CropRegistration {
    width: 27,
    height: 28,
    // Sprite51's shared frame canvas is bounded by Shape47 in frame1/10. Its
    // source bounds are x=-13.3..13.25, y=-13.55..13.5, giving this crop origin.
    origin: CropOrigin::Known { x: 13.3, y: 13.55 },
};

const FACE_BASE_SOURCE_BOUNDS: SourceBounds = SourceBounds {
    left: -10.5,
    top: -6.65,
    right: 11.0,
    bottom: 7.15,
};

// Shape children are placed at Sprite51 depth 1. Frame1/10's Shape47 is offset
// (145,118) twips; other frames use their child shape at identity. Bounds and
// crop registrations come from the corresponding exported SVG viewports.
const SPRITE51_SOURCE_BOUNDS: [SourceBounds; 10] = [
    SourceBounds {
        left: -13.3,
        top: -13.55,
        right: 13.25,
        bottom: 13.5,
    },
    SourceBounds {
        left: -12.35,
        top: -12.35,
        right: 13.25,
        bottom: 13.5,
    },
    SourceBounds {
        left: -12.35,
        top: -12.35,
        right: 13.25,
        bottom: 13.5,
    },
    SourceBounds {
        left: -11.6,
        top: -11.65,
        right: 13.25,
        bottom: 13.5,
    },
    SourceBounds {
        left: -9.8,
        top: -9.6,
        right: 13.25,
        bottom: 13.5,
    },
    SourceBounds {
        left: -11.6,
        top: -11.65,
        right: 13.25,
        bottom: 13.5,
    },
    SourceBounds {
        left: -12.35,
        top: -12.35,
        right: 13.25,
        bottom: 13.5,
    },
    SourceBounds {
        left: -12.35,
        top: -12.35,
        right: 13.25,
        bottom: 13.5,
    },
    SourceBounds {
        left: -12.35,
        top: -12.35,
        right: 13.25,
        bottom: 13.5,
    },
    SourceBounds {
        left: -13.3,
        top: -13.55,
        right: 13.25,
        bottom: 13.5,
    },
];

fn command_for_part(
    placement: PartPlacement,
    parent_x: f64,
    parent_y: f64,
    parent_rotation_degrees: f64,
) -> Option<FlyingDrawCommand> {
    let CropOrigin::Known {
        x: crop_x,
        y: crop_y,
    } = placement.crop.origin
    else {
        return None;
    };
    let source = placement.transform;
    let local_tx = source.tx - source.a * crop_x - source.c * crop_y;
    let local_ty = source.ty - source.b * crop_x - source.d * crop_y;
    let radians = parent_rotation_degrees.to_radians();
    let (sin, cos) = radians.sin_cos();
    let transform = AffineTransform {
        a: cos * source.a - sin * source.b,
        b: sin * source.a + cos * source.b,
        c: cos * source.c - sin * source.d,
        d: sin * source.c + cos * source.d,
        tx: parent_x + cos * local_tx - sin * local_ty,
        ty: parent_y + sin * local_tx + cos * local_ty,
    };
    Some(FlyingDrawCommand {
        role: placement.role,
        depth: placement.depth,
        character_id: placement.character_id,
        frame: placement.frame,
        width: placement.crop.width,
        height: placement.crop.height,
        transform,
    })
}

/// Return the source-depth-ordered PNG draws for one DefineSprite_486 frame.
///
/// `colour` and `hat` are the root's zero-based selections. `parent_x` and
/// `parent_y` are the root placement's local origin in stage pixels; the final
/// argument is the parent MovieClip's live rotation in degrees.
#[must_use]
pub fn flying_draw_commands(
    parent_frame: u8,
    colour: u8,
    hat: u8,
    parent_x: f64,
    parent_y: f64,
    parent_rotation_degrees: f64,
) -> Option<[FlyingDrawCommand; 4]> {
    let composition = describe_flying_composition(parent_frame, colour, hat)?;
    let [body, outline, stroke, face] = composition.parts;
    Some([
        command_for_part(body, parent_x, parent_y, parent_rotation_degrees)?,
        command_for_part(outline, parent_x, parent_y, parent_rotation_degrees)?,
        command_for_part(stroke, parent_x, parent_y, parent_rotation_degrees)?,
        command_for_part(face, parent_x, parent_y, parent_rotation_degrees)?,
    ])
}

/// Return a flying draw plan with Sprite485's eight-frame loop and, when hat 3
/// is selected, Sprite51's independently advancing ten-frame child timeline.
#[must_use]
pub fn flying_draw_commands_at_tick(
    parent_frame: u8,
    colour: u8,
    hat: u8,
    parent_x: f64,
    parent_y: f64,
    parent_rotation_degrees: f64,
    active_ticks: u64,
) -> Option<Vec<FlyingDrawCommand>> {
    let mut commands = flying_draw_commands(
        parent_frame,
        colour,
        hat,
        parent_x,
        parent_y,
        parent_rotation_degrees,
    )?
    .to_vec();
    commands[2].frame = (active_ticks % 8) as u8 + 1;

    if hat == 3 {
        let face = describe_flying_composition(parent_frame, colour, hat)?.parts[3];
        let nested_frame = (active_ticks % 10) as u8 + 1;
        let mut sprite51_transform = face.transform;
        // Sprite54 frame4 places Sprite51 at (-351,-86) twips, with no scale.
        sprite51_transform.tx +=
            face.transform.a * (-351.0 / 20.0) + face.transform.c * (-86.0 / 20.0);
        sprite51_transform.ty +=
            face.transform.b * (-351.0 / 20.0) + face.transform.d * (-86.0 / 20.0);
        let [face_base, animated_hat] = [
            PartPlacement {
                role: PartRole::FaceBase,
                depth: face.depth,
                character_id: 42,
                frame: 1,
                playback: PlaybackMode::Static,
                transform: face.transform,
                crop: FACE_BASE_CROP,
                source_bounds: ChildBounds::Known(FACE_BASE_SOURCE_BOUNDS),
            },
            PartPlacement {
                role: PartRole::AnimatedHat,
                // Flatten Sprite54 depth 6 + its child depth 2 to depth 7.
                depth: face.depth + 1,
                character_id: 51,
                frame: nested_frame,
                playback: PlaybackMode::Timeline,
                transform: sprite51_transform,
                crop: SPRITE51_CROP,
                source_bounds: ChildBounds::Known(
                    SPRITE51_SOURCE_BOUNDS[usize::from(nested_frame - 1)],
                ),
            },
        ];
        commands.pop(); // The static Sprite54/4 PNG includes a stale Sprite51 pose.
        commands.push(command_for_part(
            face_base,
            parent_x,
            parent_y,
            parent_rotation_degrees,
        )?);
        commands.push(command_for_part(
            animated_hat,
            parent_x,
            parent_y,
            parent_rotation_degrees,
        )?);
    }

    Some(commands)
}
