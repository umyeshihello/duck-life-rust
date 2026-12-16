//! Macroquad rendering organized by scene family.
mod hub;
mod race;
mod training;
use std::collections::HashMap;

use crate::app::training_session::{
    ActiveTraining, FlyingOutcome, RunningOutcome, SwimmingOutcome, TrainingPhysics,
    running_cosmetic_frame_indices, source_selection, training_sprite_frame_index,
};
use crate::platform::assets::*;

use super::*;

fn running_shape_bounds(shape: u16) -> (f32, f32, f32, f32) {
    match shape {
        56 => (-120.0, 427.0, 120.0, 570.0),
        121 => (-420.0, -570.0, 320.0, 470.0),
        122 => (-390.0, -604.0, 484.0, 574.0),
        123 => (-345.0, -630.0, 566.0, 573.0),
        124 => (-285.0, -705.0, 626.0, 495.0),
        125 => (-177.0, -806.0, 718.0, 395.0),
        126 => (-43.0, -857.0, 826.0, 319.0),
        127 => (106.0, -889.0, 925.0, 268.0),
        128 => (293.0, -827.0, 1068.0, 320.0),
        129 => (427.0, -651.0, 1174.0, 476.0),
        130 => (513.0, -605.0, 1275.0, 540.0),
        131 => (557.0, -607.0, 1364.0, 540.0),
        132 => (-377.0, -600.0, 454.0, 561.0),
        133 => (24.0, -491.0, 245.0, -269.0),
        134 => (-387.0, -511.0, 487.0, 620.0),
        135 => (66.0, -392.0, 287.0, -171.0),
        _ => (0.0, 0.0, 0.0, 0.0),
    }
}

fn draw_running_source_layer(
    texture: &Texture2D,
    bounds: (f32, f32, f32, f32),
    matrix: duck_life_desktop::running_composition::Matrix,
    x: f32,
    y: f32,
    scale: f32,
    rotation: f32,
) {
    let (left, top, right, bottom) = bounds;
    let (sin, cos) = rotation.sin_cos();
    let point = |u: f32, v: f32| {
        let local_x = (matrix.a * u + matrix.c * v + matrix.tx) / 20.0;
        let local_y = (matrix.b * u + matrix.d * v + matrix.ty) / 20.0;
        (
            x + scale * (cos * local_x - sin * local_y),
            y + scale * (sin * local_x + cos * local_y),
        )
    };
    let corners = [
        point(left, top),
        point(right, top),
        point(right, bottom),
        point(left, bottom),
    ];
    let width = texture.width();
    let height = texture.height();
    draw_mesh(&Mesh {
        vertices: corners
            .into_iter()
            .enumerate()
            .map(|(i, (px, py))| {
                let (u, v) = match i {
                    0 => (0.0, 0.0),
                    1 => (1.0, 0.0),
                    2 => (1.0, 1.0),
                    _ => (0.0, 1.0),
                };
                Vertex::new(px, py, 0.0, u, v, WHITE)
            })
            .collect(),
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: Some(texture.clone()),
    });
    let _ = (width, height);
}

pub(super) struct NativeArt {
    pub(super) timeline: HashMap<u8, Texture2D>,
    pub(super) race_progress_icon: Texture2D,
    pub(super) race_countdown_frames: Vec<Texture2D>,
    pub(super) race_racer_frames: [Vec<Texture2D>; 4],
    pub(super) world_championship_rival_frames: Vec<Texture2D>,
    pub(super) race_result_icons: Vec<Texture2D>,
    pub(super) race_results_background: Texture2D,
    pub(super) race_terrain_texture: Texture2D,
    pub(super) race_terrain_mask: RaceTerrainMask,
    pub(super) race_water_texture: Texture2D,
    pub(super) race_water_mask: RaceTerrainMask,
    pub(super) world_championship_ground_mask: RaceTerrainMask,
    pub(super) world_championship_ramp_mask: RaceTerrainMask,
    pub(super) world_championship_water_masks: [RaceTerrainMask; 2],
    pub(super) world_championship_finish_texture: Texture2D,
    pub(super) world_championship_gradient_texture: Texture2D,
    pub(super) world_championship_cloud_texture: Texture2D,
    pub(super) world_championship_hill_textures: [Texture2D; 2],
    pub(super) rooftop_hill_textures: [Texture2D; 2],
    pub(super) rooftop_course_texture: Texture2D,
    pub(super) rooftop_scene_texture: Texture2D,
    pub(super) world_championship_source_terrain_texture: Texture2D,
    pub(super) world_championship_far_water_texture: Texture2D,
    pub(super) expert_terrain_textures: Vec<Texture2D>,
    pub(super) expert_terrain_masks: Vec<ExpertAlphaMask>,
    pub(super) amateur_water_texture: Texture2D,
    pub(super) training_backgrounds: [Texture2D; 3],
    pub(super) training_sprites: [Vec<Texture2D>; 3],
    pub(super) running_colour_frames: Vec<Texture2D>,
    pub(super) running_hat_frames: Vec<Texture2D>,
    pub(super) running_pose_shapes: HashMap<u16, Texture2D>,
    pub(super) flying_body_frames: Vec<Texture2D>,
    pub(super) flying_outline_texture: Texture2D,
    pub(super) flying_stroke_frames: Vec<Texture2D>,
    pub(super) flying_face_hat_frames: Vec<Texture2D>,
    pub(super) flying_face_base_texture: Texture2D,
    pub(super) flying_nested_hat_frames: Vec<Texture2D>,
    pub(super) flying_start_frames: Vec<Texture2D>,
    pub(super) flying_coin_frames: Vec<Texture2D>,
    pub(super) running_obstacle_frames: Vec<Texture2D>,
    pub(super) swimming_obstacle_frames: Vec<Texture2D>,
    pub(super) hub_food_frames: Vec<Texture2D>,
    pub(super) hub_eating_shape292: Texture2D,
    pub(super) hub_eating_skill_frames: HashMap<u16, Vec<Texture2D>>,
    pub(super) hub_colour_frames: Vec<Texture2D>,
    pub(super) hub_hat_frames: Vec<Texture2D>,
    pub(super) shop_colour_frames: Vec<Texture2D>,
    pub(super) shop_hat_frames: Vec<Texture2D>,
    pub(super) ui_font: Font,
}

impl NativeArt {
    pub(super) fn load() -> Self {
        let mut timeline = HashMap::new();
        for frame in 1..=57 {
            let path = asset_path(&format!("timeline/{frame}.png"));
            if crate::platform::paths::asset_exists(&path) {
                timeline.insert(frame, load_png(&path));
            }
        }
        // Fresh-save Ruffle references with hidden Sprite574 instances replace
        // the flattened exports, which baked every completion checkmark visible.
        for frame in [21, 22, 31, 40] {
            let path = asset_path(&format!("race-progress/{frame}.png"));
            timeline.insert(frame, load_png(&path));
        }
        let font_bytes =
            crate::platform::paths::read_asset(&asset_path("fonts/14_Verdana.ttf")).expect("missing exported Verdana font");
        let ui_font = load_ttf_font_from_bytes(font_bytes).expect("invalid exported Verdana font");
        let race_results_background = load_png(&asset_path("timeline/race-results-background.png"));
        let (race_terrain_texture, race_terrain_mask) = load_race_terrain();
        let (race_water_texture, race_water_mask) = load_race_water();
        let world_championship_ground_mask = load_world_championship_mask(
            "sprites/DefineSprite_768/1.png",
            WORLD_CHAMPIONSHIP_TERRAIN_RASTER_ORIGIN,
        );
        let world_championship_ramp_mask = load_world_championship_mask(
            "sprites/DefineSprite_634/1.png",
            WORLD_CHAMPIONSHIP_RAMP_RASTER_ORIGIN,
        );
        let world_championship_water_masks = [
            load_world_championship_mask(
                "sprites/DefineSprite_626/1.png",
                WORLD_CHAMPIONSHIP_WATER_RASTER_ORIGIN,
            ),
            load_world_championship_mask(
                "sprites/DefineSprite_770/1.png",
                WORLD_CHAMPIONSHIP_SECOND_WATER_RASTER_ORIGIN,
            ),
        ];
        let world_championship_finish_texture =
            load_png(&asset_path("sprites/DefineSprite_628/1.png"));
        let world_championship_gradient_texture = load_png(&asset_path("shapes/755.png"));
        let world_championship_cloud_texture =
            load_png(&asset_path("sprites/DefineSprite_7/1.png"));
        let world_championship_hill_textures = [
            load_png(&asset_path("sprites/DefineSprite_3/1.png")),
            load_png(&asset_path("sprites/DefineSprite_5/1.png")),
        ];
        let world_championship_source_terrain_texture =
            load_png(&asset_path("sprites/DefineSprite_768/1.png"));
        let world_championship_far_water_texture =
            load_png(&asset_path("sprites/DefineSprite_770/1.png"));
        let (expert_terrain_textures, expert_terrain_masks) = load_expert_terrain_assets();
        Self {
            timeline,
            race_progress_icon: load_png(&asset_path("sprites/DefineSprite_574/1.png")),
            race_countdown_frames: load_sprite_frames(632),
            race_racer_frames: load_race_racer_animations(),
            world_championship_rival_frames: load_world_championship_rival_frames(),
            race_result_icons: load_sprite_frames(652),
            race_results_background,
            race_terrain_texture,
            race_terrain_mask,
            race_water_texture,
            race_water_mask,
            world_championship_ground_mask,
            world_championship_ramp_mask,
            world_championship_water_masks,
            world_championship_finish_texture,
            world_championship_gradient_texture,
            world_championship_cloud_texture,
            world_championship_hill_textures,
            rooftop_hill_textures: [load_rooftop_hill_texture(3), load_rooftop_hill_texture(5)],
            rooftop_course_texture: load_png(&asset_path("sprites/DefineSprite_690/1.png")),
            rooftop_scene_texture: load_png(&asset_path("sprites/DefineSprite_693/1.png")),
            world_championship_source_terrain_texture,
            world_championship_far_water_texture,
            expert_terrain_textures,
            expert_terrain_masks,
            amateur_water_texture: load_png(&asset_path("sprites/DefineSprite_707/1.png")),
            training_backgrounds: [
                load_png(&asset_path("training-backgrounds/flying.png")),
                load_png(&asset_path("training-backgrounds/running.png")),
                load_png(&asset_path("training-backgrounds/swimming.png")),
            ],
            training_sprites: [Vec::new(), load_sprite_frames(288), load_sprite_frames(530)],
            running_colour_frames: load_sprite_frames(120),
            running_hat_frames: load_sprite_frames(54),
            running_pose_shapes: [
                56, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135,
            ]
            .into_iter()
            .map(|shape| (shape, load_png(&asset_path(&format!("shapes/{shape}.png")))))
            .collect(),
            flying_body_frames: load_sprite_frames(120),
            flying_outline_texture: load_png(&asset_path("shapes/477.png")),
            flying_stroke_frames: load_sprite_frames(485),
            flying_face_hat_frames: load_sprite_frames(54),
            flying_face_base_texture: load_png(&asset_path("shapes/42.png")),
            flying_nested_hat_frames: load_sprite_frames(51),
            flying_start_frames: load_sprite_frames(468),
            flying_coin_frames: load_sprite_frames(474),
            running_obstacle_frames: load_sprite_frames(513),
            swimming_obstacle_frames: load_sprite_frames(544),
            hub_food_frames: load_sprite_frames(308),
            hub_eating_shape292: load_png(&asset_path("shapes/292.png")),
            hub_eating_skill_frames: [
                (291, load_sprite_frames(291)),
                (296, load_sprite_frames(296)),
                (299, load_sprite_frames(299)),
            ]
            .into_iter()
            .collect(),
            hub_colour_frames: load_sprite_frames(120),
            hub_hat_frames: load_sprite_frames(54),
            shop_colour_frames: load_sprite_frames(407),
            shop_hat_frames: load_sprite_frames(396),
            ui_font,
        }
    }

    pub(super) fn draw_timeline(&self, frame: u8) {
        let texture = self
            .timeline
            .get(&frame)
            .unwrap_or_else(|| panic!("missing timeline reference frame {frame}"));
        draw_texture_ex(
            texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(STAGE_W, STAGE_H)),
                ..Default::default()
            },
        );
    }

    pub(super) fn draw_race_progress_screen(&self, frame: u8, runtime: &RuntimeData) {
        self.draw_timeline(frame);
        let markers = RaceProgressMarkers::from_runtime(runtime);
        let Some(rows) = markers.rows_for_frame(frame) else {
            return;
        };
        for (row, visible) in rows.into_iter().enumerate() {
            if !visible {
                continue;
            }
            let Some((x, y)) = race_progress_marker_draw_origin(row) else {
                continue;
            };
            draw_texture_ex(
                &self.race_progress_icon,
                x,
                y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(23.0, 18.0)),
                    ..Default::default()
                },
            );
        }
    }

    pub(super) fn draw_flying_start_transition(&self, frame: u8) {
        self.draw_timeline(12);
        if frame > 1
            && let Some(texture) = self.flying_start_frames.get(usize::from(frame - 1))
        {
            draw_texture_ex(
                texture,
                33.0,
                40.75,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(texture.width(), texture.height())),
                    ..Default::default()
                },
            );
        }
    }

    pub(super) fn draw_ui_text(&self, text: &str, x: f32, y: f32, size: u16, color: Color) {
        draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font: Some(&self.ui_font),
                font_size: size,
                font_scale: 1.0,
                color,
                ..Default::default()
            },
        );
    }

    pub(super) fn draw_wrapped_ui_text(
        &self,
        text: &str,
        x: f32,
        y: f32,
        width: f32,
        size: u16,
        color: Color,
    ) {
        let lines = wrap_text_by_measure(text, width, |line| {
            measure_text(line, Some(&self.ui_font), size, 1.0).width
        });
        for (index, line) in lines.iter().enumerate() {
            self.draw_ui_text(
                line,
                x,
                y + f32::from(size) * 1.1 * index as f32,
                size,
                color,
            );
        }
    }

    pub(super) fn draw_right_ui_text(
        &self,
        text: &str,
        right: f32,
        y: f32,
        size: u16,
        color: Color,
    ) {
        let width = measure_text(text, Some(&self.ui_font), size, 1.0).width;
        self.draw_ui_text(text, right - width, y, size, color);
    }

    pub(super) fn draw_centered_info(
        &self,
        text: &str,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        size: u16,
    ) {
        let max_width = width - 8.0;
        let mut lines = Vec::new();
        let mut current = String::new();
        for word in text.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_owned()
            } else {
                format!("{current} {word}")
            };
            if current.is_empty()
                || measure_text(&candidate, Some(&self.ui_font), size, 1.0).width <= max_width
            {
                current = candidate;
            } else {
                lines.push(current);
                current = word.to_owned();
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
        let line_height = f32::from(size) * 1.18;
        let max_lines = (height / line_height).floor() as usize;
        lines.truncate(max_lines.max(1));
        let total_height = lines.len() as f32 * line_height;
        let mut baseline = y + (height - total_height) * 0.5 + f32::from(size);
        for line in lines {
            let line_width = measure_text(&line, Some(&self.ui_font), size, 1.0).width;
            self.draw_ui_text(&line, x + (width - line_width) * 0.5, baseline, size, WHITE);
            baseline += line_height;
        }
    }
}
