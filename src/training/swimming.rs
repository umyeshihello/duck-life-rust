use super::as2_round;

/// Player movement and lane-selection physics from the Swimming Training chick
/// handler. The original has separate moving obstacle/coin clips that update
/// world progress and collision response; those are not part of this state.
/// Source: reverse-engineering/export/scripts/frame_19/PlaceObject2_530_42/
///         CLIPACTIONRECORD onClipEvent(enterFrame).as
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwimmingState {
    pub x: f64,
    pub y: f64,
    pub xspeed: f64,
    pub yspeed: f64,
    pub rotation: f64,
    pub target_rotation: f64,
    pub target_y: f64,
    pub where_state: i32,
    pub finish_requested: bool,
    /// Sprite529 starts at frame 1 on load, then is at frame 2 by the first
    /// frame-19 obstacle callback (normal-route Ruffle trace).
    pub sprite529_frame: u8,
    /// Root `_root.hat` selection used by Sprite55 → Sprite54.
    pub hat: u8,
    /// Sprite51's 10-frame child timeline, relevant to hat frame 4.
    pub sprite51_frame: u8,
}

impl SwimmingState {
    /// Mirrors the observed load state for the default hat.
    pub fn new(x: f64, y: f64) -> Self {
        Self::new_with_hat(x, y, 0.0)
    }

    /// Mirrors Sprite55's load handler: root hat values 0–5 select Sprite54
    /// frames 1–6; values outside that exact integer range leave frame 1 active.
    pub fn new_with_hat(x: f64, y: f64, root_hat: f64) -> Self {
        let hat = (0..=5)
            .find(|candidate| root_hat == f64::from(*candidate))
            .unwrap_or(0);
        Self {
            x,
            y,
            xspeed: 0.0,
            yspeed: f64::NAN,
            rotation: 15.0,
            target_rotation: 10.0,
            target_y: 210.0,
            where_state: 2,
            finish_requested: false,
            sprite529_frame: 2,
            hat,
            // Like Sprite529, the nested Sprite51 timeline advances from its
            // load frame before the first Sprite544 obstacle callback.
            sprite51_frame: if hat == 3 { 2 } else { 1 },
        }
    }

    /// Live Sprite530 probe dimensions include the selected Sprite54 hat frame,
    /// Sprite51 child pose when present, and the current Sprite529 fin frame.
    pub fn source_probe_dimensions(&self) -> (f64, f64) {
        let bounds = swimming_chick_aabb(*self);
        (bounds.right - bounds.left, bounds.bottom - bounds.top)
    }

    /// Advances one 50 Hz frame. Arrows map to key codes 37, 39, 38, and 40.
    pub fn tick(&mut self, left: bool, right: bool, up: bool, down: bool) -> bool {
        if self.x < -20.0 {
            self.finish_requested = true;
        }
        self.xspeed *= 0.85;
        self.x += self.xspeed;
        if left && self.x > 70.0 {
            self.xspeed -= 1.0;
        }
        if right && self.x < 580.0 {
            self.xspeed += 1.0;
        }

        if self.where_state == 1 {
            self.target_rotation = 0.0;
            self.target_y = 70.0;
        }
        if self.where_state == 2 {
            if self.y < 210.0 {
                self.yspeed += 0.5;
            } else {
                self.yspeed -= 0.45;
            }
            let next_y = self.y + self.yspeed;
            // The SWF leaves yspeed undefined on load. Ruffle's MovieClip _Y
            // setter ignores the resulting NaN and retains the previous y.
            if !next_y.is_nan() {
                self.y = next_y;
            }
        }
        if self.where_state == 3 {
            self.target_rotation = 100.0;
            self.target_y = 350.0;
        }
        if self.where_state == 4 {
            self.target_rotation = 270.0;
            self.target_y = 210.0;
        }
        if self.where_state != 2 {
            self.rotation += (self.target_rotation - self.rotation) / 8.0;
            self.y += (self.target_y - self.y) / 8.0;
        }

        if self.y < 71.0 {
            self.where_state = 2;
        }
        if self.y > 349.0 {
            self.where_state = 2;
        }
        if self.y > 205.0 && self.y < 215.0 {
            self.where_state = 0;
            self.target_rotation = 10.0;
            self.target_y = 210.0;
            if self.where_state != 4 {
                if up {
                    self.where_state = 1;
                    self.yspeed = 0.0;
                }
                if down {
                    self.where_state = 3;
                    self.yspeed = 0.0;
                }
            }
        }
        self.sprite529_frame = if self.sprite529_frame >= 8 {
            1
        } else {
            self.sprite529_frame + 1
        };
        self.sprite51_frame = if self.hat == 3 {
            if self.sprite51_frame >= 10 {
                1
            } else {
                self.sprite51_frame + 1
            }
        } else {
            1
        };
        self.finish_requested
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct SwimmingClipAabb {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
}

impl SwimmingClipAabb {
    fn from_rotated_rect(
        x: f64,
        y: f64,
        rotation_degrees: f64,
        rect: (f64, f64, f64, f64),
    ) -> Self {
        let (left, right, top, bottom) = rect;
        let radians = rotation_degrees.to_radians();
        let (sin, cos) = radians.sin_cos();
        let corners = [(left, top), (left, bottom), (right, top), (right, bottom)].map(
            |(local_x, local_y)| {
                (
                    x + local_x * cos - local_y * sin,
                    y + local_x * sin + local_y * cos,
                )
            },
        );
        Self {
            left: corners
                .iter()
                .map(|(x, _)| *x)
                .fold(f64::INFINITY, f64::min),
            right: corners
                .iter()
                .map(|(x, _)| *x)
                .fold(f64::NEG_INFINITY, f64::max),
            top: corners
                .iter()
                .map(|(_, y)| *y)
                .fold(f64::INFINITY, f64::min),
            bottom: corners
                .iter()
                .map(|(_, y)| *y)
                .fold(f64::NEG_INFINITY, f64::max),
        }
    }

    fn translated(rect: (f64, f64, f64, f64), x: f64, y: f64) -> Self {
        let (left, right, top, bottom) = rect;
        Self {
            left: left + x,
            right: right + x,
            top: top + y,
            bottom: bottom + y,
        }
    }

    fn union(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            right: self.right.max(other.right),
            top: self.top.min(other.top),
            bottom: self.bottom.max(other.bottom),
        }
    }

    fn intersects(self, other: Self) -> bool {
        self.left <= other.right
            && self.right >= other.left
            && self.top <= other.bottom
            && self.bottom >= other.top
    }
}

fn swimming_sprite54_local_bounds(hat: u8, sprite51_frame: u8) -> (f64, f64, f64, f64) {
    // Sprite54 frame RECT unions from source child shapes. Each hat value maps
    // 0..5 to frames 1..6; these bounds already include Sprite44 at (-12,4.7).
    const FRAME_BOUNDS: [(f64, f64, f64, f64); 6] = [
        (-14.05, 11.0, -6.65, 7.15),
        (-30.5, 11.0, -21.5, 11.15),
        (-31.7, 11.0, -24.0, 7.15),
        (-30.85, 11.0, -17.85, 9.2),
        (-35.2, 11.0, -29.15, 9.1),
        (-36.15, 11.0, -25.15, 7.15),
    ];
    // Hat 3 selects Sprite54 frame 4, which contains the looping ten-frame
    // Sprite51 child at (-17.55,-4.3). These are that frame's source RECT unions.
    const HAT3_BOUNDS_BY_SPRITE51_FRAME: [(f64, f64, f64, f64); 10] = [
        (-30.85, 11.0, -17.85, 9.2),
        (-29.9, 11.0, -16.65, 9.2),
        (-29.9, 11.0, -16.65, 9.2),
        (-29.15, 11.0, -15.95, 9.2),
        (-27.35, 11.0, -13.9, 9.2),
        (-29.15, 11.0, -15.95, 9.2),
        (-29.9, 11.0, -16.65, 9.2),
        (-29.9, 11.0, -16.65, 9.2),
        (-30.85, 11.0, -17.85, 9.2),
        (-30.85, 11.0, -17.85, 9.2),
    ];
    if hat == 3 {
        HAT3_BOUNDS_BY_SPRITE51_FRAME[usize::from(sprite51_frame.clamp(1, 10) - 1)]
    } else {
        FRAME_BOUNDS[usize::from(hat.min(5))]
    }
}

fn swimming_chick_aabb(chick: SwimmingState) -> SwimmingClipAabb {
    // DefineShape121 is the body silhouette: (-21,16,-28.5,23.5). The fill
    // Sprite120 frames sit inside it at (-2.5,-2.5) for all 11 saved colours.
    let body = SwimmingClipAabb::from_rotated_rect(
        chick.x,
        chick.y,
        chick.rotation,
        (-21.0, 16.0, -28.5, 23.5),
    );

    // Sprite529 is placed at y=498 twips (24.9px) and its eight-frame timeline
    // selects Shapes524–528. Their source bounds differ only at the lower edge.
    let fin_bottom = match chick.sprite529_frame.clamp(1, 8) {
        4 | 6 => 29.75,
        5 => 31.0,
        _ => 28.5,
    };
    let fin = SwimmingClipAabb::from_rotated_rect(
        chick.x,
        chick.y,
        chick.rotation,
        (-6.0, 5.75, 21.35, fin_bottom),
    );

    // Sprite55's enterFrame replaces its local rotation with -parent.rotation,
    // so the Sprite54 bounds remain upright while the wrapper anchor is carried
    // by the chick rotation. The frame19 MATRIX's .9659271 diagonal pairs with
    // .25881958 off-diagonal rotation terms (about unit scale); the live Ruffle
    // hat3 trace confirms ~100% Sprite55 scale after this counterrotation.
    let radians = chick.rotation.to_radians();
    let (sin, cos) = radians.sin_cos();
    let face_anchor_x = chick.x + 0.05 * cos - (-13.2) * sin;
    let face_anchor_y = chick.y + 0.05 * sin + (-13.2) * cos;
    let (left, right, top, bottom) =
        swimming_sprite54_local_bounds(chick.hat, chick.sprite51_frame);
    let face_local = (left + 10.0, right + 10.0, top - 3.15, bottom - 3.15);
    let face = SwimmingClipAabb::translated(face_local, face_anchor_x, face_anchor_y);
    body.union(fin).union(face)
}

/// Sprite474's Shape472 bounds are ±11. Swimming coin hitTest uses the live
/// Sprite530 composite MovieClip AABB, including its current root rotation.
fn swimming_coin_intersects_chick_aabb(coin: SwimmingCoin, chick: SwimmingState) -> bool {
    let chick_bounds = swimming_chick_aabb(chick);
    let coin_bounds = SwimmingClipAabb::translated((-11.0, 11.0, -11.0, 11.0), coin.x, coin.y);
    chick_bounds.intersects(coin_bounds)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwimmingCoin {
    pub x: f64,
    pub y: f64,
}

/// Offline 1-bit masks from the six exported DefineSprite_544 PNGs (488×460),
/// thresholded at alpha 128 and sampled at the nearest raster pixel. This better
/// tracks point hits than alpha>0, but can still differ from Flash vector hitTest
/// near antialiased subpixel edges. The shared crop origin is (-205.8,-287.85).
const SWIMMING_OBSTACLE_MASK_WIDTH: usize = 488;
const SWIMMING_OBSTACLE_MASK_HEIGHT: usize = 460;
const SWIMMING_OBSTACLE_MASK_ORIGIN_X: f64 = -205.8;
const SWIMMING_OBSTACLE_MASK_ORIGIN_Y: f64 = -287.85;
const SWIMMING_OBSTACLE_MASKS: [&[u8]; 6] = [
    include_bytes!("../../assets/native/masks/swimming/sprite544-frame1.mask"),
    include_bytes!("../../assets/native/masks/swimming/sprite544-frame2.mask"),
    include_bytes!("../../assets/native/masks/swimming/sprite544-frame3.mask"),
    include_bytes!("../../assets/native/masks/swimming/sprite544-frame4.mask"),
    include_bytes!("../../assets/native/masks/swimming/sprite544-frame5.mask"),
    include_bytes!("../../assets/native/masks/swimming/sprite544-frame6.mask"),
];
const SWIMMING_COLLISION_ITERATION_LIMIT: usize = 1024;

/// Moving symbol-544 obstacle controller from frame 19. It uses the source
/// four-probe shove order and exported frame alpha masks for shape-hit testing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwimmingObstacle {
    pub x: f64,
    pub y: f64,
    pub xspeed: f64,
    pub variant: u8,
}

impl SwimmingObstacle {
    pub fn new(x: f64, y: f64, swim_level: f64) -> Self {
        Self {
            x,
            y,
            xspeed: -(3.0 + swim_level / 100.0),
            variant: 1,
        }
    }

    /// PNG frames use the union-cropped symbol bounds; restore the SWF origin.
    pub fn render_pose(&self) -> (f32, f32, usize) {
        (
            self.x as f32 - 205.8,
            self.y as f32 - 287.85,
            usize::from(self.variant.clamp(1, 6) - 1),
        )
    }

    /// Source-shaped point hit test in stage/root coordinates. The embedded
    /// alpha raster is an approximation of Flash's vector shape hit test near
    /// antialiased subpixel edges.
    pub fn source_shape_hit_test(&self, x: f64, y: f64) -> bool {
        let local_x = x - self.x;
        let local_y = y - self.y;
        let pixel_x = (local_x - SWIMMING_OBSTACLE_MASK_ORIGIN_X).round();
        let pixel_y = (local_y - SWIMMING_OBSTACLE_MASK_ORIGIN_Y).round();
        if pixel_x < 0.0
            || pixel_y < 0.0
            || pixel_x >= SWIMMING_OBSTACLE_MASK_WIDTH as f64
            || pixel_y >= SWIMMING_OBSTACLE_MASK_HEIGHT as f64
        {
            return false;
        }
        let pixel_index = pixel_y as usize * SWIMMING_OBSTACLE_MASK_WIDTH + pixel_x as usize;
        let frame_mask = SWIMMING_OBSTACLE_MASKS[usize::from(self.variant.clamp(1, 6) - 1)];
        frame_mask[pixel_index >> 3] & (1 << (pixel_index & 7)) != 0
    }

    /// Advance one frame-19 obstacle clip tick. Returns its new root speed.
    pub fn tick_with<F>(
        &mut self,
        coin: &mut SwimmingCoin,
        chick: &mut SwimmingState,
        distance: &mut f64,
        mut random_variant: F,
    ) -> f64
    where
        F: FnMut() -> u8,
    {
        self.x += self.xspeed;
        self.xspeed -= 0.0025;
        *distance += -as2_round(self.xspeed / 2.0);

        // Sprite530's live MovieClip bounds include the current rotated body,
        // animated Sprite529 fin frame, and counter-rotating Sprite55 face.
        let (chick_width, chick_height) = chick.source_probe_dimensions();

        // Preserve the ActionScript point-probe order; each loop moves the
        // chick one pixel until its probe leaves the current obstacle shape.
        for _ in 0..SWIMMING_COLLISION_ITERATION_LIMIT {
            if !self.source_shape_hit_test(chick.x, chick.y - chick_height / 2.0) {
                break;
            }
            chick.yspeed += 1.0;
            chick.y += 1.0;
        }
        for _ in 0..SWIMMING_COLLISION_ITERATION_LIMIT {
            if !self.source_shape_hit_test(chick.x + chick_width / 2.0, chick.y) {
                break;
            }
            chick.xspeed -= 1.0;
            chick.x -= 1.0;
        }
        for _ in 0..SWIMMING_COLLISION_ITERATION_LIMIT {
            if !self.source_shape_hit_test(chick.x, chick.y + chick_height / 2.0) {
                break;
            }
            chick.yspeed -= 1.0;
            chick.y -= 1.0;
        }
        for _ in 0..SWIMMING_COLLISION_ITERATION_LIMIT {
            if !self.source_shape_hit_test(chick.x - chick_width / 2.0, chick.y) {
                break;
            }
            chick.xspeed += 1.0;
            chick.x += 1.0;
        }

        if self.x < -250.0 {
            self.x += 1140.0;
            let variant = random_variant();
            if (1..=6).contains(&variant) {
                self.variant = variant;
                coin.y = if variant.is_multiple_of(2) {
                    350.0
                } else {
                    70.0
                };
            }
        }
        self.xspeed
    }
}

/// Frame-19 swimming player, coin, and symbol-544 world progression. Obstacle
/// hit probes use exported source-frame alpha masks in ActionScript order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwimmingScene {
    pub chick: SwimmingState,
    pub obstacle: SwimmingObstacle,
    pub coin: SwimmingCoin,
    pub collected_coins: u32,
    pub world_xspeed: f64,
    pub distance: f64,
}

impl SwimmingScene {
    /// Source frame-19 placements: chick at (70,210), coin at (890,70),
    /// obstacle at (890.75,311).
    pub fn new(swim_level: f64) -> Self {
        Self::new_with_hat(swim_level, 0.0)
    }

    /// Start frame19 with the saved root hat selected by Sprite55.
    pub fn new_with_hat(swim_level: f64, root_hat: f64) -> Self {
        let world_xspeed = -4.0;
        Self {
            chick: SwimmingState::new_with_hat(70.0, 210.0, root_hat),
            obstacle: SwimmingObstacle::new(890.75, 311.0, swim_level),
            coin: SwimmingCoin { x: 890.0, y: 70.0 },
            collected_coins: 0,
            world_xspeed,
            distance: 0.0,
        }
    }

    /// Ruffle 0.8.0's forced-frame trace observed obstacle -> chick -> coin.
    /// That direct root-frame jump bypasses normal history; normal-entry instance
    /// order remains unverified. The coin reads `_root.xspeed`, wraps below -150
    /// by +940, and awards on hitTest.
    /// The coin's MovieClip hitTest uses transformed clip AABBs, not shapes.
    /// The native hitbox uses source-derived initial frame bounds and current
    /// chick rotation; animated nested-frame bounds still need a runtime model.
    pub fn tick_with<F>(
        &mut self,
        left: bool,
        right: bool,
        up: bool,
        down: bool,
        mut random_unit: F,
    ) -> bool
    where
        F: FnMut() -> f64,
    {
        self.world_xspeed =
            self.obstacle
                .tick_with(&mut self.coin, &mut self.chick, &mut self.distance, || {
                    (random_unit() * 6.0).ceil() as u8
                });
        let finished = self.chick.tick(left, right, up, down);

        // Ruffle 0.8.0's forced-frame AS2 probe observed obstacle -> chick -> coin.
        // The probe bypasses normal menu/history setup; verify normal-entry instance
        // history separately. The coin here consumes this frame's root speed/chick pose.
        self.coin.x += self.world_xspeed;
        if self.coin.x < -150.0 {
            self.coin.x += 940.0;
            self.coin.y = 50.0 + random_unit() * 300.0;
        }
        let overlaps = swimming_coin_intersects_chick_aabb(self.coin, self.chick);
        if overlaps {
            self.coin.x += 940.0;
            self.coin.y = 50.0 + random_unit() * 300.0;
            self.collected_coins += 1;
        }
        finished
    }
}
