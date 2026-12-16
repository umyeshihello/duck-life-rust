use super::as2_round;
use crate::flying_composition::{SourceBounds, flying_chick_local_bounds};

/// Per-frame physics recovered from the AS2 chick handler in frame 13.
/// Source: reverse-engineering/export/scripts/frame_13/PlaceObject2_486_42/
///         CLIPACTIONRECORD onClipEvent(enterFrame).as
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlyingState {
    pub y: f64,
    pub xspeed: f64,
    pub yspeed: f64,
    pub rotation: f64,
    pub dist: f64,
    /// Current frame of DefineSprite_486. It advances from frame 1 to frame 30,
    /// where the source timeline executes stop().
    pub animation_frame: u8,
    /// Value assigned to `_root.xspeed` for scrolling/collectibles this frame.
    pub world_xspeed: f64,
    pub finished: bool,
}

impl FlyingState {
    /// Mirrors the chick's onClipEvent(load): xspeed = 20 + flylvl / 10; yspeed = 0.
    pub fn new(fly_level: f64, y: f64) -> Self {
        let xspeed = 20.0 + fly_level / 10.0;
        Self {
            y,
            xspeed,
            yspeed: 0.0,
            rotation: 0.0,
            dist: 0.0,
            animation_frame: 1,
            world_xspeed: xspeed,
            finished: false,
        }
    }

    /// Advances exactly one 50 Hz AS2 frame. `left`/`right` correspond to key codes 37/39.
    /// Returns true on the frame where the original calls `_root.nextFrame()` at y > 430.
    pub fn tick(&mut self, left: bool, right: bool) -> bool {
        if self.y < 25.0 {
            self.y = 25.0;
            self.yspeed = 0.0;
        }
        if self.y > 430.0 {
            self.finished = true;
        }
        if self.rotation < -90.0 {
            self.rotation = -90.0;
        }
        if self.rotation > 90.0 {
            self.rotation = 90.0;
        }

        self.dist += as2_round(self.xspeed);
        self.xspeed *= 0.999;
        self.y += self.yspeed;

        let mut speed = 20.0 - self.xspeed;
        if speed < 0.0 {
            speed = 0.0;
        }
        self.yspeed += speed / 40.0;
        self.world_xspeed = self.xspeed;

        if left {
            self.yspeed -= 0.5;
            self.xspeed -= 0.05;
        }
        if right {
            self.yspeed += 0.5;
            self.xspeed += 0.05;
        }

        self.rotation = (self.yspeed / self.xspeed).atan() / 0.017453292519943295;
        if self.xspeed < 0.0 {
            self.rotation += 180.0;
        }

        if self.animation_frame < 30 {
            self.animation_frame += 1;
        }
        self.finished
    }

    pub const fn sprite_frame_index(&self) -> usize {
        self.animation_frame as usize - 1
    }

    /// Advance the active flying frame in the Ruffle 0.8.0 callback order:
    /// Sprite486 at depth42 writes movement, rotation, and `_root.xspeed` first;
    /// Sprite474 depth36 then depth34 each scroll, wrap, hitTest, and collect.
    pub fn tick_with_coins<F>(
        &mut self,
        coins: &mut FlyingCoins,
        left: bool,
        right: bool,
        colour: Option<u8>,
        hat: Option<u8>,
        active_ticks: u64,
        random_height: F,
    ) -> (bool, u32)
    where
        F: FnMut() -> f64,
    {
        let finished = self.tick(left, right);
        let collected = coins.tick_with_chick(
            self.world_xspeed,
            50.0,
            self,
            colour,
            hat,
            active_ticks,
            random_height,
        );
        (finished, collected)
    }
}

/// Source DefineSprite_468 starts stopped on frame 1; its frame 40 action
/// advances root frame 12 to active-flight frame 13.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlyingStartTransition {
    frame: u8,
}

impl FlyingStartTransition {
    pub const fn new() -> Self {
        Self { frame: 1 }
    }

    pub const fn frame(&self) -> u8 {
        self.frame
    }

    /// Advances one 50 Hz sprite tick and signals when frame 40 calls nextFrame.
    pub fn tick(&mut self) -> bool {
        if self.frame < 40 {
            self.frame += 1;
        }
        self.frame == 40
    }
}

/// One moving flying-game collectible. The SWF uses two instances of the same coin clip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlyingCoin {
    pub x: f64,
    pub y: f64,
}

/// Collectible movement from frame 13's two coin enterFrame handlers.
/// Respawn heights are injected so the tick remains deterministic and testable;
/// the game supplies random values in the original 10..=430 stage range.
#[derive(Debug, Clone, PartialEq)]
pub struct FlyingCoins {
    pub items: Vec<FlyingCoin>,
    pub collected: u32,
}

impl FlyingCoins {
    pub fn new(items: Vec<FlyingCoin>) -> Self {
        Self {
            items,
            collected: 0,
        }
    }

    /// Direct PlaceObject transforms from root frame 13: depth 34 at
    /// (1348.55, 290), then depth 36 at (988.55, 150). Motion/wrapping and
    /// collection follow the ActionScript handlers.
    pub fn original_start() -> Self {
        Self::new(vec![
            FlyingCoin {
                x: 1_348.55,
                y: 290.0,
            },
            FlyingCoin {
                x: 988.55,
                y: 150.0,
            },
        ])
    }

    /// Advance with the default frame13/yaw-zero Sprite486 pose for simple callers.
    /// Production active flight uses `tick_with_chick` with the selected appearance.
    pub fn tick(
        &mut self,
        world_xspeed: f64,
        player_x: f64,
        player_y: f64,
        respawn_heights: &[f64],
    ) -> u32 {
        let mut heights = respawn_heights.iter().copied();
        self.tick_with(world_xspeed, player_x, player_y, || {
            heights.next().unwrap_or(210.0)
        })
    }

    pub fn tick_with<F>(
        &mut self,
        world_xspeed: f64,
        player_x: f64,
        player_y: f64,
        random_height: F,
    ) -> u32
    where
        F: FnMut() -> f64,
    {
        let mut chick = FlyingState::new(0.0, player_y);
        chick.animation_frame = 13;
        self.tick_with_chick(
            world_xspeed,
            player_x,
            &chick,
            Some(0),
            Some(0),
            12,
            random_height,
        )
    }

    /// Follow the source handler after Sprite486's callback: each Sprite474
    /// reads the updated root speed, moves, wraps below -150, and then calls
    /// `hitTest(_root.chick)`. That MovieClip-to-MovieClip test compares the
    /// transformed AABBs of Shape472 (±11) and the currently selected Sprite486
    /// composition; its child matrices, live rotation, and nested timeline bounds
    /// are all applied before the overlap decision.
    pub fn tick_with_chick<F>(
        &mut self,
        world_xspeed: f64,
        chick_root_x: f64,
        chick: &FlyingState,
        colour: Option<u8>,
        hat: Option<u8>,
        active_ticks: u64,
        mut random_height: F,
    ) -> u32
    where
        F: FnMut() -> f64,
    {
        let before = self.collected;
        for coin in self.items.iter_mut().rev() {
            coin.x -= world_xspeed;
            if coin.x < -150.0 {
                coin.x += 940.0;
                coin.y = random_height();
            }
            let overlaps =
                flying_coin_hits_chick(*coin, chick_root_x, chick, colour, hat, active_ticks);
            if overlaps {
                coin.x += 940.0;
                coin.y = random_height();
                self.collected += 1;
            }
        }
        self.collected - before
    }
}

fn transform_flying_bounds(
    bounds: SourceBounds,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    tx: f64,
    ty: f64,
) -> SourceBounds {
    let corners = [
        (bounds.left, bounds.top),
        (bounds.left, bounds.bottom),
        (bounds.right, bounds.top),
        (bounds.right, bounds.bottom),
    ];
    let mut transformed = SourceBounds {
        left: f64::INFINITY,
        top: f64::INFINITY,
        right: f64::NEG_INFINITY,
        bottom: f64::NEG_INFINITY,
    };
    for (local_x, local_y) in corners {
        let x = a * local_x + c * local_y + tx;
        let y = b * local_x + d * local_y + ty;
        transformed.left = transformed.left.min(x);
        transformed.right = transformed.right.max(x);
        transformed.top = transformed.top.min(y);
        transformed.bottom = transformed.bottom.max(y);
    }
    transformed
}

fn flying_bounds_intersect(first: SourceBounds, second: SourceBounds) -> bool {
    first.left <= second.right
        && second.left <= first.right
        && first.top <= second.bottom
        && second.top <= first.bottom
}

fn flying_coin_hits_chick(
    coin: FlyingCoin,
    chick_root_x: f64,
    chick: &FlyingState,
    colour: Option<u8>,
    hat: Option<u8>,
    active_ticks: u64,
) -> bool {
    let (Some(colour), Some(hat)) = (colour, hat) else {
        return false;
    };
    let stroke_frame = (active_ticks % 8) as u8 + 1;
    let nested_hat_frame = (active_ticks % 10) as u8 + 1;
    let Some(local_bounds) = flying_chick_local_bounds(
        chick.animation_frame,
        colour,
        hat,
        stroke_frame,
        nested_hat_frame,
    ) else {
        return false;
    };
    let radians = chick.rotation.to_radians();
    let (sin, cos) = radians.sin_cos();
    let chick_bounds =
        transform_flying_bounds(local_bounds, cos, sin, -sin, cos, chick_root_x, chick.y);
    let coin_bounds = SourceBounds {
        left: coin.x - 11.0,
        top: coin.y - 11.0,
        right: coin.x + 11.0,
        bottom: coin.y + 11.0,
    };
    flying_bounds_intersect(coin_bounds, chick_bounds)
}
