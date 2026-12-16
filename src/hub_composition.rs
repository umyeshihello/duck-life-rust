use crate::hub::EatingDirection;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    /// Source translation in SWF twips.
    pub tx: f32,
    /// Source translation in SWF twips.
    pub ty: f32,
}

impl Matrix {
    pub const fn new(a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32) -> Self {
        Self { a, b, c, d, tx, ty }
    }

    /// Compose `self` outside `child`: transform a point by `child`, then `self`.
    pub fn compose(self, child: Self) -> Self {
        Self {
            a: self.a * child.a + self.c * child.b,
            b: self.b * child.a + self.d * child.b,
            c: self.a * child.c + self.c * child.d,
            d: self.b * child.c + self.d * child.d,
            tx: self.a * child.tx + self.c * child.ty + self.tx,
            ty: self.b * child.tx + self.d * child.ty + self.ty,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sprite300Pose {
    pub skill_symbol: Option<u16>,
    pub skill_frame: Option<u8>,
    pub chick_matrix: Matrix,
}

const SPRITE293_MATRICES: [Matrix; 60] = [
    Matrix::new(1.0, 0.0, 0.0, 1.0, -45.0, 110.0),
    Matrix::new(
        0.9999237,
        -0.008972168,
        0.008972168,
        0.9999237,
        -45.0,
        110.0,
    ),
    Matrix::new(
        0.99923706,
        -0.035873413,
        0.035873413,
        0.99923706,
        -45.0,
        110.0,
    ),
    Matrix::new(0.9958954, -0.0871582, 0.0871582, 0.9958954, -45.0, 110.0),
    Matrix::new(
        0.98776245,
        -0.15272522,
        0.15272522,
        0.98776245,
        -45.0,
        110.0,
    ),
    Matrix::new(0.9704132, -0.23828125, 0.23828125, 0.9704132, -45.0, 110.0),
    Matrix::new(0.9385681, -0.34202576, 0.34202576, 0.9385681, -45.0, 110.0),
    Matrix::new(
        0.88905334,
        -0.45484924,
        0.45484924,
        0.88905334,
        -45.0,
        110.0,
    ),
    Matrix::new(0.8120575, -0.58088684, 0.58088684, 0.8120575, -45.0, 110.0),
    Matrix::new(
        0.70710754,
        -0.70710754,
        0.70710754,
        0.70710754,
        -45.0,
        110.0,
    ),
    Matrix::new(0.8039551, -0.59198, 0.59198, 0.8039551, -45.0, 111.0),
    Matrix::new(0.87501526, -0.4811859, 0.4811859, 0.87501526, -44.0, 110.0),
    Matrix::new(0.9258423, -0.37478638, 0.37478638, 0.9258423, -45.0, 110.0),
    Matrix::new(0.96009827, -0.276474, 0.276474, 0.96009827, -45.0, 109.0),
    Matrix::new(0.9807739, -0.19506836, 0.19506836, 0.9807739, -45.0, 109.0),
    Matrix::new(
        0.99201965,
        -0.12272644,
        0.12272644,
        0.99201965,
        -45.0,
        110.0,
    ),
    Matrix::new(
        0.99731445,
        -0.06997681,
        0.06997681,
        0.99731445,
        -45.0,
        110.0,
    ),
    Matrix::new(0.9994049, -0.03074646, 0.03074646, 0.9994049, -46.0, 110.0),
    Matrix::new(
        0.9999542,
        -0.0052337646,
        0.0052337646,
        0.9999542,
        -45.0,
        110.0,
    ),
    Matrix::new(1.0, 0.0, 0.0, 1.0, -45.0, 110.0),
    Matrix::new(
        0.9998932,
        -0.009796143,
        0.009796143,
        0.9998932,
        -45.0,
        110.0,
    ),
    Matrix::new(
        0.9985962,
        -0.048965454,
        0.048965454,
        0.9985962,
        -45.0,
        110.0,
    ),
    Matrix::new(0.9929962, -0.11404419, 0.11404419, 0.9929962, -45.0, 110.0),
    Matrix::new(
        0.97805786,
        -0.20428467,
        0.20428467,
        0.97805786,
        -45.0,
        110.0,
    ),
    Matrix::new(
        0.94688416,
        -0.31767273,
        0.31767273,
        0.94688416,
        -45.0,
        110.0,
    ),
    Matrix::new(
        0.89108276,
        -0.45010376,
        0.45010376,
        0.89108276,
        -45.0,
        110.0,
    ),
    Matrix::new(0.8035126, -0.5917816, 0.5917816, 0.8035126, -45.0, 110.0),
    Matrix::new(0.672287, -0.7371826, 0.7371826, 0.672287, -45.0, 110.0),
    Matrix::new(0.49519348, -0.8678131, 0.8678131, 0.49519348, -45.0, 110.0),
    Matrix::new(0.64294434, -0.7628937, 0.7628937, 0.64294434, -45.0, 110.0),
    Matrix::new(0.760376, -0.64611816, 0.64611816, 0.760376, -45.0, 108.0),
    Matrix::new(0.84791565, -0.5265045, 0.5265045, 0.84791565, -46.0, 109.0),
    Matrix::new(0.9098053, -0.41123962, 0.41123962, 0.9098053, -44.0, 109.0),
    Matrix::new(0.95088196, -0.3055725, 0.3055725, 0.95088196, -45.0, 109.0),
    Matrix::new(
        0.97613525,
        -0.21302795,
        0.21302795,
        0.97613525,
        -45.0,
        109.0,
    ),
    Matrix::new(0.9901428, -0.13580322, 0.13580322, 0.9901428, -45.0, 110.0),
    Matrix::new(
        0.99684143,
        -0.07511902,
        0.07511902,
        0.99684143,
        -46.0,
        109.0,
    ),
    Matrix::new(
        0.9993286,
        -0.031600952,
        0.031600952,
        0.9993286,
        -46.0,
        110.0,
    ),
    Matrix::new(
        0.99993896,
        -0.005432129,
        0.005432129,
        0.99993896,
        -46.0,
        110.0,
    ),
    Matrix::new(1.0, 0.0, 0.0, 1.0, -45.0, 110.0),
    Matrix::new(
        0.99983215,
        -0.013748169,
        0.013748169,
        0.99983215,
        -45.0,
        110.0,
    ),
    Matrix::new(0.997818, -0.061523438, 0.061523438, 0.997818, -45.0, 110.0),
    Matrix::new(0.989563, -0.1396637, 0.1396637, 0.989563, -45.0, 110.0),
    Matrix::new(0.967926, -0.24685669, 0.24685669, 0.967926, -45.0, 109.0),
    Matrix::new(0.9220886, -0.3827057, 0.3827057, 0.9220886, -44.0, 110.0),
    Matrix::new(0.84288025, -0.5340729, 0.5340729, 0.84288025, -45.0, 110.0),
    Matrix::new(0.7157898, -0.6946411, 0.6946411, 0.7157898, -45.0, 110.0),
    Matrix::new(0.5330353, -0.84291077, 0.84291077, 0.5330353, -45.0, 110.0),
    Matrix::new(0.29078674, -0.9551697, 0.9551697, 0.29078674, -45.0, 110.0),
    Matrix::new(
        0.49223328,
        -0.86738586,
        0.86738586,
        0.49223328,
        -45.0,
        110.0,
    ),
    Matrix::new(0.65567017, -0.7515259, 0.7515259, 0.65567017, -45.0, 110.0),
    Matrix::new(0.77952576, -0.6225281, 0.6225281, 0.77952576, -45.0, 110.0),
    Matrix::new(
        0.86802673,
        -0.49246216,
        0.49246216,
        0.86802673,
        -45.0,
        111.0,
    ),
    Matrix::new(0.9283905, -0.3672943, 0.3672943, 0.9283905, -44.0, 109.0),
    Matrix::new(0.96466064, -0.25914, 0.25914, 0.96466064, -46.0, 110.0),
    Matrix::new(
        0.98542786,
        -0.16569519,
        0.16569519,
        0.98542786,
        -45.0,
        110.0,
    ),
    Matrix::new(
        0.99531555,
        -0.092285156,
        0.092285156,
        0.99531555,
        -45.0,
        111.0,
    ),
    Matrix::new(
        0.99902344,
        -0.03996277,
        0.03996277,
        0.99902344,
        -45.0,
        110.0,
    ),
    Matrix::new(0.9998932, -0.00920105, 0.00920105, 0.9998932, -45.0, 110.0),
    Matrix::new(1.0, 0.0, 0.0, 1.0, -45.0, 110.0),
];

pub fn sprite300_pose(frame: u8, skill_seed: bool) -> Sprite300Pose {
    let frame = frame.clamp(1, 60);
    let skill_symbol = match frame {
        1..=9 => Some(291),
        10..=28 => Some(296),
        29..=48 => Some(299),
        _ => None,
    };
    Sprite300Pose {
        skill_symbol,
        skill_frame: skill_symbol.map(|_| if skill_seed { 2 } else { 1 }),
        chick_matrix: SPRITE293_MATRICES[usize::from(frame - 1)],
    }
}

pub fn sprite301_wrapper_matrix(direction: EatingDirection) -> Matrix {
    match direction {
        EatingDirection::Right => Matrix::new(1.0, 0.0, 0.0, 1.0, 60.0, -15.0),
        EatingDirection::Left => Matrix::new(-1.0, 0.0, 0.0, 1.0, -40.0, -10.0),
    }
}

/// Sprite120 uses exact ActionScript equality checks for root colours 0..10.
pub fn sprite120_colour_frame(root_colour: f64) -> u8 {
    (0..=10)
        .find(|value| root_colour == f64::from(*value))
        .map_or(1, |value| value + 1)
}

/// Sprite54's direct handler selects hats 0–4. In the hub eating hierarchy,
/// the nested Sprite44 ancestry handler additionally selects frame6 for hat5.
pub fn sprite54_hat_frame(root_hat: f64, inside_chick_ancestor: bool) -> u8 {
    match (0..=5).find(|value| root_hat == f64::from(*value)) {
        Some(value @ 0..=4) => value + 1,
        Some(5) if inside_chick_ancestor => 6,
        _ => 1,
    }
}

/// The hub parent and child timelines have separate display-list depths; the
/// renderer keeps the actual source symbol identity instead of using Sprite300
/// flattened PNGs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubLayerSource {
    Shape(u16),
    Sprite(u16),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HubEatingLayer {
    pub source: HubLayerSource,
    /// One-based source frame for sprite layers; shapes use frame 1.
    pub frame: u8,
    /// Full transform from the Sprite301 chick pivot, in twips.
    pub matrix: Matrix,
    /// (xmin,xmax,ymin,ymax) from the source symbol bounds, in twips.
    pub bounds: (f32, f32, f32, f32),
}

fn sprite300_skill_child_matrix(symbol: u16) -> Matrix {
    match symbol {
        291 => Matrix::new(1.0, 0.0, 0.0, 1.0, 565.0, 332.0),
        296 => Matrix::new(1.0, 0.0, 0.0, 1.0, 600.0, 379.0),
        299 => Matrix::new(1.0, 0.0, 0.0, 1.0, 602.0, 460.0),
        _ => Matrix::new(1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
    }
}

fn sprite300_skill_child_bounds(symbol: u16) -> (f32, f32, f32, f32) {
    match symbol {
        291 => (-310.0, 310.0, -242.0, 242.0),
        296 => (-260.0, 260.0, -211.0, 211.0),
        299 => (-192.0, 193.0, -145.0, 145.0),
        _ => (0.0, 0.0, 0.0, 0.0),
    }
}

const IDENTITY: Matrix = Matrix::new(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
const SPRITE293_COLOUR_MATRIX: Matrix = Matrix::new(
    0.99871826,
    -0.00038147,
    0.00038147,
    0.99871826,
    -5.0,
    -160.0,
);
const SPRITE293_HAT_MATRIX: Matrix = Matrix::new(1.0, 0.0, 0.0, 1.0, 245.0, -438.0);
const SPRITE54_SYMBOL_BOUNDS: (f32, f32, f32, f32) = (-723.0, 220.0, -583.0, 223.0);

pub fn hub_eating_layers(
    parent_frame: u8,
    skill_seed: bool,
    root_colour: f64,
    root_hat: f64,
    direction: EatingDirection,
) -> Vec<HubEatingLayer> {
    let pose = sprite300_pose(parent_frame, skill_seed);
    let wrapper = sprite301_wrapper_matrix(direction);
    let chick_matrix = wrapper.compose(pose.chick_matrix);
    let colour = sprite120_colour_frame(root_colour);
    let colour_bounds = if colour == 1 {
        (-330.0, 363.0, -480.0, 480.0)
    } else {
        (-330.0, 330.0, -480.0, 480.0)
    };
    let hat = sprite54_hat_frame(root_hat, true);

    let mut layers = vec![HubEatingLayer {
        source: HubLayerSource::Shape(56),
        frame: 1,
        matrix: wrapper.compose(IDENTITY),
        bounds: (-120.0, 120.0, 427.0, 570.0),
    }];
    if let (Some(symbol), Some(frame)) = (pose.skill_symbol, pose.skill_frame) {
        layers.push(HubEatingLayer {
            source: HubLayerSource::Sprite(symbol),
            frame,
            matrix: wrapper.compose(sprite300_skill_child_matrix(symbol)),
            bounds: sprite300_skill_child_bounds(symbol),
        });
    }
    layers.push(HubEatingLayer {
        source: HubLayerSource::Sprite(120),
        frame: colour,
        matrix: chick_matrix.compose(SPRITE293_COLOUR_MATRIX),
        bounds: colour_bounds,
    });
    layers.push(HubEatingLayer {
        source: HubLayerSource::Shape(292),
        frame: 1,
        matrix: chick_matrix,
        bounds: (-375.0, 465.0, -680.0, 360.0),
    });
    layers.push(HubEatingLayer {
        source: HubLayerSource::Sprite(54),
        frame: hat,
        matrix: chick_matrix.compose(SPRITE293_HAT_MATRIX),
        bounds: SPRITE54_SYMBOL_BOUNDS,
    });
    layers
}
