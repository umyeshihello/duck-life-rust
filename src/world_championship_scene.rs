//! Source-raster placements for the live World Championship frame-52 scene.
//!
//! Root matrices/depths are from the normal UI-route display-list manifest in
//! `reverse-engineering/export`; raster origins add the exported symbol bounds
//! minima. These placements are visual-only and do not alter race contacts.

pub const WORLD_CHAMPIONSHIP_STAGE_WIDTH: f64 = 640.0;
pub const WORLD_CHAMPIONSHIP_STAGE_HEIGHT: f64 = 480.0;
pub const WORLD_CHAMPIONSHIP_CAMERA_Y: f64 = 240.2;
pub const WORLD_CHAMPIONSHIP_PARENT_SCALE_X: f64 = 1.0000038147118175;
pub const WORLD_CHAMPIONSHIP_PARENT_SCALE_Y: f64 = 1.0000610388817677;
pub const WORLD_CHAMPIONSHIP_CLOUD_ALPHA: f64 = 189.0 / 256.0;

/// Source PlaceObject3 depth-66 ColorMatrixFilter from normal-route frame 52.
/// The original clip keeps alpha and applies the same RGB row to all channels.
pub fn world_championship_rival_filter_rgba(pixel: [u8; 4]) -> [u8; 4] {
    const MATRIX: [[f32; 3]; 3] = [
        [0.364_147_96, 0.719_091_9, 0.096_759_99],
        [0.364_147_99, 0.719_091_9, 0.096_76],
        [0.364_147_96, 0.719_091_83, 0.096_759_98],
    ];
    const ADD: [f32; 3] = [-11.429_999, -11.429_999, -11.429_998];
    let mut output = [0_u8; 4];
    for row in 0..3 {
        let value = (0..3)
            .map(|column| MATRIX[row][column] * f32::from(pixel[column]))
            .sum::<f32>()
            + ADD[row];
        output[row] = value.round().clamp(0.0, 255.0) as u8;
    }
    output[3] = pixel[3];
    output
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneRasterAsset {
    Shape755,
    Sprite7Cloud,
    Sprite3GreenHill,
    Sprite5LowerHill,
    Sprite628Finish,
    Sprite626Water,
    Sprite768Terrain,
    Sprite770Water,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldChampionshipRasterPlacement {
    /// Source root display-list depth.
    pub depth: u16,
    pub asset: SceneRasterAsset,
    /// Raster crop's top-left in source root coordinates, after placement matrix.
    pub raster_origin_x: f64,
    pub raster_origin_y: f64,
    /// Projected raster crop origin in the 640x480 stage.
    pub x: f64,
    pub y: f64,
    /// Local object scale multiplied by the verified camera parent scale.
    pub scale_x: f64,
    pub scale_y: f64,
    /// PlaceObject alpha multiplier; image-internal alpha remains in the PNG.
    pub alpha_multiplier: f64,
}

#[derive(Debug, Clone, Copy)]
struct SourceRaster {
    depth: u16,
    asset: SceneRasterAsset,
    raster_origin_x: f64,
    raster_origin_y: f64,
    object_scale_x: f64,
    object_scale_y: f64,
    alpha_multiplier: f64,
}

const CLOUDS: [(f64, f64); 13] = [
    (-2697.0, 158.0),
    (-1910.0, 130.0),
    (-1426.0, 170.0),
    (-897.2, 150.15),
    (454.0, 130.0),
    (1134.0, 170.0),
    (1694.0, 330.0),
    (1734.0, 130.0),
    (2294.0, 210.0),
    (3014.0, 250.0),
    (3814.0, 130.0),
    (4494.0, 290.0),
    (-2403.0, 333.95),
];

const GREEN_HILL_X: [f64; 8] = [
    -2856.0, -1339.0, 180.0, 1697.0, 3214.0, 4731.0, 6250.0, 7767.0,
];
const LOWER_HILL_X: [f64; 8] = [
    -2855.75, -1339.75, 180.25, 1696.25, 3214.25, 4730.25, 6250.25, 7766.25,
];

fn source_rasters() -> Vec<SourceRaster> {
    let mut layers = Vec::with_capacity(35);
    layers.push(SourceRaster {
        depth: 1,
        asset: SceneRasterAsset::Shape755,
        raster_origin_x: -2850.5,
        raster_origin_y: 0.0,
        object_scale_x: 1.0,
        object_scale_y: 1.0,
        alpha_multiplier: 1.0,
    });

    for (index, (instance_x, instance_y)) in CLOUDS.into_iter().enumerate() {
        layers.push(SourceRaster {
            depth: 2 + index as u16 * 2,
            asset: SceneRasterAsset::Sprite7Cloud,
            raster_origin_x: instance_x - 106.4,
            raster_origin_y: instance_y - 103.55,
            object_scale_x: 1.0,
            object_scale_y: 1.0,
            alpha_multiplier: WORLD_CHAMPIONSHIP_CLOUD_ALPHA,
        });
    }

    for index in 0..GREEN_HILL_X.len() {
        layers.push(SourceRaster {
            depth: 28 + index as u16 * 4,
            asset: SceneRasterAsset::Sprite3GreenHill,
            raster_origin_x: GREEN_HILL_X[index] - 2.4,
            raster_origin_y: 411.3 - 71.5,
            object_scale_x: 1.0,
            object_scale_y: 1.0,
            alpha_multiplier: 1.0,
        });
        layers.push(SourceRaster {
            depth: 30 + index as u16 * 4,
            asset: SceneRasterAsset::Sprite5LowerHill,
            raster_origin_x: LOWER_HILL_X[index] - 2.35,
            raster_origin_y: 435.15 - 47.25,
            object_scale_x: 1.0,
            object_scale_y: 1.0,
            alpha_multiplier: 1.0,
        });
    }

    // Frame-52 depth 60 Shape764 has non-empty line paths at source local
    // y=-420 and y=960; with root y=1.5 and camControl y=240.2 they remain
    // outside the 0..480 stage. Omit this offstage helper from visual layers.
    layers.extend([
        SourceRaster {
            depth: 61,
            asset: SceneRasterAsset::Sprite628Finish,
            raster_origin_x: 5122.0 - 51.5 * 0.539_993_286,
            raster_origin_y: 388.0 - 720.0 * 0.539_993_286,
            object_scale_x: 0.539_993_286,
            object_scale_y: 0.539_993_286,
            alpha_multiplier: 1.0,
        },
        SourceRaster {
            depth: 64,
            asset: SceneRasterAsset::Sprite626Water,
            raster_origin_x: -309.75 - 484.6,
            raster_origin_y: -163.95 - 35.0,
            object_scale_x: 1.0,
            object_scale_y: 1.0,
            alpha_multiplier: 1.0,
        },
        SourceRaster {
            depth: 89,
            asset: SceneRasterAsset::Sprite768Terrain,
            raster_origin_x: 326.75 - 3175.25,
            raster_origin_y: 284.1 - 195.9,
            object_scale_x: 1.0,
            object_scale_y: 1.0,
            alpha_multiplier: 1.0,
        },
        SourceRaster {
            // Normal-route PlaceObject2_770_91 is at (2901.25,440), not the
            // marker's (4859,245). Keep the old contact mask unchanged.
            depth: 91,
            asset: SceneRasterAsset::Sprite770Water,
            raster_origin_x: 2901.25 - 470.75,
            raster_origin_y: 440.0 - 20.0,
            object_scale_x: 1.0,
            object_scale_y: 1.0,
            alpha_multiplier: 1.0,
        },
    ]);

    layers.sort_by_key(|layer| layer.depth);
    layers
}

/// Converts one source root point through cam604's stage-size scale and
/// inverse camera translation. The camera's smoothing/clamps live elsewhere.
pub fn world_championship_point_to_stage(world_x: f64, world_y: f64, camera_x: f64) -> (f64, f64) {
    (
        WORLD_CHAMPIONSHIP_STAGE_WIDTH * 0.5
            + (world_x - camera_x) * WORLD_CHAMPIONSHIP_PARENT_SCALE_X,
        WORLD_CHAMPIONSHIP_STAGE_HEIGHT * 0.5
            + (world_y - WORLD_CHAMPIONSHIP_CAMERA_Y) * WORLD_CHAMPIONSHIP_PARENT_SCALE_Y,
    )
}

/// Returns every visible source raster in root-depth order, already projected
/// by the verified camera transform. Invisible collision clips are omitted.
pub fn world_championship_source_raster_placements(
    camera_x: f64,
) -> Vec<WorldChampionshipRasterPlacement> {
    source_rasters()
        .into_iter()
        .map(|source| {
            let (x, y) = world_championship_point_to_stage(
                source.raster_origin_x,
                source.raster_origin_y,
                camera_x,
            );
            WorldChampionshipRasterPlacement {
                depth: source.depth,
                asset: source.asset,
                raster_origin_x: source.raster_origin_x,
                raster_origin_y: source.raster_origin_y,
                x,
                y,
                scale_x: source.object_scale_x * WORLD_CHAMPIONSHIP_PARENT_SCALE_X,
                scale_y: source.object_scale_y * WORLD_CHAMPIONSHIP_PARENT_SCALE_Y,
                alpha_multiplier: source.alpha_multiplier,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_zero_sprite634_collision_ramp_is_not_a_visible_scene_raster() {
        let placements = world_championship_source_raster_placements(-2530.0);
        assert!(!placements.iter().any(|placement| placement.depth == 85));
    }
}
