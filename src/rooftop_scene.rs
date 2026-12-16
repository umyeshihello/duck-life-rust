pub const ROOFTOP_BACKGROUND_RGBA: [u8; 4] = [165, 216, 255, 255];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RooftopRasterAsset {
    Cloud,
    GreenHill,
    LowerHill,
    CourseFloor,
    SceneOverlay,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RooftopRaster {
    pub symbol_id: u16,
    pub depth: u16,
    pub asset: RooftopRasterAsset,
    /// Cropped PNG origin in root/world coordinates, including the source
    /// symbol's local bounds minimum and its PlaceObject transform.
    pub raster_origin: (f64, f64),
    pub size: (f64, f64),
    pub alpha_multiplier: f64,
}

impl RooftopRaster {
    pub fn screen_origin(&self, camera_x: f64, camera_y: f64) -> (f32, f32) {
        (
            (320.0 + self.raster_origin.0 - camera_x) as f32,
            (240.0 + self.raster_origin.1 - camera_y) as f32,
        )
    }
}

const fn raster(
    symbol_id: u16,
    depth: u16,
    asset: RooftopRasterAsset,
    raster_origin: (f64, f64),
    size: (f64, f64),
    alpha_multiplier: f64,
) -> RooftopRaster {
    RooftopRaster {
        symbol_id,
        depth,
        asset,
        raster_origin,
        size,
        alpha_multiplier,
    }
}

/// Frame-38 static source rasters, in root display-list depth order.
/// Live racers, sensors, countdown and HUD are intentionally excluded.
pub const ROOFTOP_STATIC_RASTERS: [RooftopRaster; 16] = [
    raster(
        7,
        2,
        RooftopRasterAsset::Cloud,
        (-2496.4, 86.45),
        (210.0, 140.0),
        189.0 / 256.0,
    ),
    raster(
        7,
        4,
        RooftopRasterAsset::Cloud,
        (-2016.4, 6.45),
        (210.0, 140.0),
        189.0 / 256.0,
    ),
    raster(
        7,
        6,
        RooftopRasterAsset::Cloud,
        (-1536.4, 46.45),
        (210.0, 140.0),
        189.0 / 256.0,
    ),
    raster(
        7,
        8,
        RooftopRasterAsset::Cloud,
        (-892.4, 6.45),
        (210.0, 140.0),
        189.0 / 256.0,
    ),
    raster(
        7,
        10,
        RooftopRasterAsset::Cloud,
        (-492.4, 46.45),
        (210.0, 140.0),
        189.0 / 256.0,
    ),
    raster(
        7,
        12,
        RooftopRasterAsset::Cloud,
        (987.6, 6.45),
        (210.0, 140.0),
        189.0 / 256.0,
    ),
    raster(
        7,
        14,
        RooftopRasterAsset::Cloud,
        (1627.6, -33.55),
        (210.0, 140.0),
        189.0 / 256.0,
    ),
    raster(
        7,
        16,
        RooftopRasterAsset::Cloud,
        (1987.6, 166.45),
        (210.0, 140.0),
        189.0 / 256.0,
    ),
    raster(
        3,
        28,
        RooftopRasterAsset::GreenHill,
        (873.6, 341.8),
        (1524.0, 143.0),
        1.0,
    ),
    raster(
        5,
        30,
        RooftopRasterAsset::LowerHill,
        (873.9, 389.9),
        (1524.0, 94.0),
        1.0,
    ),
    raster(
        3,
        32,
        RooftopRasterAsset::GreenHill,
        (-644.4, 341.8),
        (1524.0, 143.0),
        1.0,
    ),
    raster(
        5,
        34,
        RooftopRasterAsset::LowerHill,
        (-637.1, 389.9),
        (1524.0, 94.0),
        1.0,
    ),
    raster(
        3,
        36,
        RooftopRasterAsset::GreenHill,
        (-3784.4, 341.8),
        (1524.0, 143.0),
        1.0,
    ),
    raster(
        5,
        38,
        RooftopRasterAsset::LowerHill,
        (-3777.1, 389.9),
        (1524.0, 94.0),
        1.0,
    ),
    // Shape689 bounds are ±51110×910 twips; the cropped 5111×91 PNG is
    // centered on the Sprite690 instance origin (-205,545).
    raster(
        690,
        40,
        RooftopRasterAsset::CourseFloor,
        (-2760.5, 499.5),
        (5111.0, 91.0),
        1.0,
    ),
    // Shape692 bounds are (-373.45,-240)..(373.5,240) and the instance alpha
    // multiplier is 51/256.
    raster(
        693,
        54,
        RooftopRasterAsset::SceneOverlay,
        (-180.0, 0.0),
        (747.0, 480.0),
        51.0 / 256.0,
    ),
];

pub fn rooftop_static_rasters() -> &'static [RooftopRaster] {
    &ROOFTOP_STATIC_RASTERS
}

/// Frame-38 Sprite3/Sprite5 CXFORMWITHALPHA: RGB multiplier 128/256,
/// additions (128,77,0), and unchanged alpha.
pub fn transform_rooftop_hill_rgba(pixel: [u8; 4]) -> [u8; 4] {
    let channel =
        |value: u8, addition: u16| ((u16::from(value) * 128) / 256 + addition).min(255) as u8;
    [
        channel(pixel[0], 128),
        channel(pixel[1], 77),
        channel(pixel[2], 0),
        pixel[3],
    ]
}
