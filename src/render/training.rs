use duck_life_desktop::training::FlyingState;

use super::*;

impl NativeArt {
    pub(crate) fn draw_flying_result(&self, outcome: FlyingOutcome) {
        self.draw_timeline(14);
        let panel = Color::from_rgba(74, 101, 139, 255);
        for (x, y, width) in [
            (297.0, 145.0, 58.0),
            (297.0, 185.0, 58.0),
            (325.0, 225.0, 30.0),
            (297.0, 265.0, 58.0),
        ] {
            draw_rectangle(x, y, width, 31.0, panel);
        }
        self.draw_right_ui_text(&outcome.distance.to_string(), 352.0, 171.0, 22, WHITE);
        self.draw_right_ui_text(&outcome.experience.to_string(), 352.0, 211.0, 22, WHITE);
        self.draw_right_ui_text(
            &outcome.collected_coins.to_string(),
            352.0,
            251.0,
            22,
            WHITE,
        );
        self.draw_right_ui_text(&outcome.total_coins.to_string(), 352.0, 291.0, 22, WHITE);

        draw_rectangle(408.0, 175.0, 190.0, 31.0, panel);
        let level_step = (outcome.fly_level / 10.0).floor().max(0.0);
        self.draw_ui_text(
            &format!("Flying: Level {}", level_step as u32),
            412.0,
            200.0,
            18,
            WHITE,
        );
        draw_rectangle(420.0, 216.0, 176.0, 15.0, panel);
        let fill = (176.0 * level_step * 1.16 / 100.0).clamp(0.0, 176.0) as f32;
        draw_rectangle(420.0, 216.0, fill, 15.0, YELLOW);
        draw_rectangle(420.0, 238.0, 176.0, 20.0, panel);
        let remainder = outcome.fly_level - level_step * 10.0;
        for segment in 0..5 {
            let x = 420.0 + segment as f32 * 36.0;
            let active = remainder >= f64::from(segment) * 2.0;
            draw_rectangle(
                x,
                242.0,
                25.0,
                13.0,
                if active {
                    WHITE
                } else {
                    Color::from_rgba(118, 141, 170, 255)
                },
            );
        }
    }

    pub(crate) fn draw_swimming_result(&self, outcome: SwimmingOutcome) {
        self.draw_timeline(20);
        let panel = Color::from_rgba(74, 101, 139, 255);
        let y_offset = training_result_y_offset(TrainingKind::Swimming) as f32;
        for (x, y, width) in [
            (297.0, 145.0 + y_offset, 58.0),
            (297.0, 185.0 + y_offset, 58.0),
            (325.0, 225.0 + y_offset, 30.0),
            (297.0, 265.0 + y_offset, 58.0),
        ] {
            draw_rectangle(x, y, width, 31.0, panel);
        }
        self.draw_right_ui_text(
            &outcome.distance.to_string(),
            352.0,
            171.0 + y_offset,
            22,
            WHITE,
        );
        self.draw_right_ui_text(
            &outcome.experience.to_string(),
            352.0,
            211.0 + y_offset,
            22,
            WHITE,
        );
        self.draw_right_ui_text(
            &outcome.collected_coins.to_string(),
            352.0,
            251.0 + y_offset,
            22,
            WHITE,
        );
        self.draw_right_ui_text(
            &outcome.total_coins.to_string(),
            352.0,
            291.0 + y_offset,
            22,
            WHITE,
        );

        draw_rectangle(408.0, 175.0 + y_offset, 190.0, 31.0, panel);
        let level_step = (outcome.swim_level / 10.0).floor().max(0.0);
        self.draw_ui_text(
            &format!("Swim: Level {}", level_step as u32),
            412.0,
            200.0 + y_offset,
            18,
            WHITE,
        );
        draw_rectangle(420.0, 216.0 + y_offset, 176.0, 15.0, panel);
        let fill = (176.0 * level_step * 1.16 / 100.0).clamp(0.0, 176.0) as f32;
        draw_rectangle(420.0, 216.0 + y_offset, fill, 15.0, YELLOW);
        draw_rectangle(420.0, 238.0 + y_offset, 176.0, 20.0, panel);
        let remainder = outcome.swim_level - level_step * 10.0;
        for segment in 0..5 {
            let x = 420.0 + segment as f32 * 36.0;
            let active = remainder >= f64::from(segment) * 2.0;
            draw_rectangle(
                x,
                242.0 + y_offset,
                25.0,
                13.0,
                if active {
                    WHITE
                } else {
                    Color::from_rgba(118, 141, 170, 255)
                },
            );
        }
    }

    pub(crate) fn draw_running_result(&self, outcome: RunningOutcome) {
        self.draw_timeline(17);
        let panel = Color::from_rgba(74, 101, 139, 255);
        let values = [
            outcome.distance.to_string(),
            outcome.experience.to_string(),
            outcome.collected_coins.to_string(),
            outcome.total_coins.to_string(),
        ];
        for (index, value) in values.iter().enumerate() {
            let (x, width) = if index == 2 {
                (325.0, 30.0)
            } else {
                (297.0, 58.0)
            };
            draw_rectangle(
                x,
                RUNNING_RESULT_LAYOUT.value_tops[index] as f32,
                width,
                31.0,
                panel,
            );
            self.draw_right_ui_text(
                value,
                352.0,
                RUNNING_RESULT_LAYOUT.value_baselines[index] as f32,
                22,
                WHITE,
            );
        }

        let [level_x, level_y, level_width, level_height] = RUNNING_RESULT_LAYOUT.level_value_rect;
        draw_rectangle(
            level_x as f32,
            level_y as f32,
            level_width as f32,
            level_height as f32,
            panel,
        );
        let level_step = (outcome.run_level / 10.0).floor().max(0.0);
        self.draw_right_ui_text(
            &(level_step as u32).to_string(),
            RUNNING_RESULT_LAYOUT.level_value_right as f32,
            RUNNING_RESULT_LAYOUT.level_value_baseline as f32,
            18,
            WHITE,
        );

        let [bar_x, bar_y, bar_width, bar_height] = RUNNING_RESULT_LAYOUT.bar_rect;
        draw_rectangle(
            bar_x as f32,
            bar_y as f32,
            bar_width as f32,
            bar_height as f32,
            WHITE,
        );
        let fill =
            (bar_width as f64 * level_step * 1.16 / 100.0).clamp(0.0, f64::from(bar_width)) as f32;
        draw_rectangle(bar_x as f32, bar_y as f32, fill, bar_height as f32, YELLOW);
        let remainder = outcome.run_level - level_step * 10.0;
        for segment in 0..5 {
            let x =
                RUNNING_RESULT_LAYOUT.segment_x + segment * RUNNING_RESULT_LAYOUT.segment_spacing;
            let active = remainder >= f64::from(segment) * 2.0;
            draw_rectangle(
                x as f32,
                RUNNING_RESULT_LAYOUT.segment_y as f32,
                RUNNING_RESULT_LAYOUT.segment_width as f32,
                RUNNING_RESULT_LAYOUT.segment_height as f32,
                if active { YELLOW } else { WHITE },
            );
        }
    }

    pub(crate) fn draw_flying_chick(
        &self,
        state: &FlyingState,
        runtime: &RuntimeData,
        active_ticks: u64,
    ) {
        let Some(colour) = source_selection(runtime.colour, 10) else {
            return;
        };
        let Some(root_hat) = source_selection(runtime.hat, 5) else {
            return;
        };
        // Root frame 13's PlaceObject2 matrix puts Sprite486 at x=50; the
        // live AS2 `_Y` is the state value updated by FlyingState.
        // Sprite486 selects Sprite54 frames1..5 for hats0..4. The exported
        // Sprite54 load helper selects frame6 for hat5 only under chick ancestry.
        let hat = root_hat;
        let Some(commands) = flying_renderer::flying_draw_commands_at_tick(
            state.animation_frame,
            colour,
            hat,
            50.0,
            state.y,
            state.rotation,
            active_ticks,
        ) else {
            return;
        };

        for command in commands {
            let texture = match command.role {
                flying_composition::PartRole::ColouredBody => {
                    self.flying_body_frames.get(usize::from(command.frame - 1))
                }
                flying_composition::PartRole::Outline => Some(&self.flying_outline_texture),
                flying_composition::PartRole::FlightStroke => self
                    .flying_stroke_frames
                    .get(usize::from(command.frame - 1)),
                flying_composition::PartRole::FaceAndHat => self
                    .flying_face_hat_frames
                    .get(usize::from(command.frame - 1)),
                flying_composition::PartRole::FaceBase => Some(&self.flying_face_base_texture),
                flying_composition::PartRole::AnimatedHat => self
                    .flying_nested_hat_frames
                    .get(usize::from(command.frame - 1)),
            };
            let Some(texture) = texture else {
                continue;
            };
            let width = f64::from(command.width);
            let height = f64::from(command.height);
            let transform = command.transform;
            let vertices = [(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)]
                .into_iter()
                .map(|(u, v)| {
                    let x = transform.a * u + transform.c * v + transform.tx;
                    let y = transform.b * u + transform.d * v + transform.ty;
                    Vertex::new(
                        x as f32,
                        y as f32,
                        0.0,
                        (u / width) as f32,
                        (v / height) as f32,
                        WHITE,
                    )
                })
                .collect();
            draw_mesh(&Mesh {
                vertices,
                indices: vec![0, 1, 2, 0, 2, 3],
                texture: Some(texture.clone()),
            });
        }
    }

    pub(crate) fn draw_running_chick(
        &self,
        source_frame: usize,
        x: f32,
        y: f32,
        scale: f32,
        rotation: f32,
        runtime: &RuntimeData,
    ) {
        use duck_life_desktop::running_composition::{Matrix, frame, selected_hat_frame};
        let composition = frame(source_frame.clamp(1, 15));
        let (colour, hat_index) = running_cosmetic_frame_indices(runtime.colour, runtime.hat);
        if let Some(texture) = self.running_colour_frames.get(colour) {
            let colour_bounds = if colour == 0 {
                (-330.0, -480.0, 363.0, 480.0)
            } else {
                (-330.0, -480.0, 330.0, 480.0)
            };
            draw_running_source_layer(
                texture,
                colour_bounds,
                composition.colour,
                x,
                y,
                scale,
                rotation,
            );
        }
        if let Some(shape) = composition.pose_shape {
            if let Some(texture) = self.running_pose_shapes.get(&shape) {
                let bounds = running_shape_bounds(shape);
                draw_running_source_layer(texture, bounds, composition.pose, x, y, scale, rotation);
            }
        }
        if let (Some(hat_matrix), Some(hat_frame)) = (
            composition.hat,
            hat_index.and_then(|index| selected_hat_frame(index as u8, true)),
        ) {
            if let Some(texture) = self.running_hat_frames.get(hat_frame - 1) {
                // DefineSprite54's per-frame raster crop spans its source 48x41px character bounds.
                draw_running_source_layer(
                    texture,
                    (-480.0, -410.0, 480.0, 410.0),
                    hat_matrix,
                    x,
                    y,
                    scale,
                    rotation,
                );
            }
        }
        if let Some(shape) = composition.extra_shape {
            if let Some(texture) = self.running_pose_shapes.get(&shape) {
                draw_running_source_layer(
                    texture,
                    running_shape_bounds(shape),
                    Matrix {
                        a: 1.0,
                        b: 0.0,
                        c: 0.0,
                        d: 1.0,
                        tx: 0.0,
                        ty: 0.0,
                    },
                    x,
                    y,
                    scale,
                    rotation,
                );
            }
        }
        if let Some(shape) = composition.helper_shape {
            if let Some(texture) = self.running_pose_shapes.get(&shape) {
                draw_running_source_layer(
                    texture,
                    running_shape_bounds(shape),
                    composition.helper,
                    x,
                    y,
                    scale,
                    rotation,
                );
            }
        }
    }

    pub(crate) fn draw_training(&self, training: &ActiveTraining, runtime: &RuntimeData) {
        let index = match training.kind {
            TrainingKind::Flying => 0,
            TrainingKind::Running => 1,
            TrainingKind::Swimming => 2,
        };
        let background = &self.training_backgrounds[index];
        draw_texture_ex(
            background,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(STAGE_W, STAGE_H)),
                ..Default::default()
            },
        );

        if let Some(coins) = training.flying_coins.as_ref() {
            if !self.flying_coin_frames.is_empty() {
                let frame = &self.flying_coin_frames
                    [(training.ticks as usize / 6) % self.flying_coin_frames.len()];
                for coin in &coins.items {
                    draw_texture_ex(
                        frame,
                        coin.x as f32 - 11.0,
                        coin.y as f32 - 11.0,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(22.0, 22.0)),
                            ..Default::default()
                        },
                    );
                }
            }
        }

        if let TrainingPhysics::Swimming(scene) = &training.physics {
            if let Some(frame) = self.flying_coin_frames.first() {
                draw_texture_ex(
                    frame,
                    scene.coin.x as f32 - 11.0,
                    scene.coin.y as f32 - 11.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(22.0, 22.0)),
                        ..Default::default()
                    },
                );
            }
        }

        if let TrainingPhysics::Running(scene) = &training.physics {
            if !self.flying_coin_frames.is_empty() {
                let frame = &self.flying_coin_frames
                    [(training.ticks as usize / 6) % self.flying_coin_frames.len()];
                for coin in &scene.coins {
                    draw_texture_ex(
                        frame,
                        coin.x as f32 - 11.0,
                        coin.y as f32 - 11.0,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(22.0, 22.0)),
                            ..Default::default()
                        },
                    );
                }
            }
        }

        if let TrainingPhysics::Running(scene) = &training.physics {
            for obstacle in &scene.obstacles {
                let (x, y, scale, rotation, frame_index) = obstacle.render_pose();
                if let Some(sprite) = self.running_obstacle_frames.get(frame_index) {
                    draw_texture_ex(
                        sprite,
                        x,
                        y,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(sprite.width() * scale, sprite.height() * scale)),
                            rotation,
                            ..Default::default()
                        },
                    );
                }
            }
        }

        if let TrainingPhysics::Flying(state) = &training.physics {
            self.draw_flying_chick(state, runtime, training.ticks);
        } else if let (TrainingPhysics::Running(scene), Some((x, y, scale, rotation))) =
            (&training.physics, training.sprite_pose())
        {
            self.draw_running_chick(
                scene.chick.animation_frame as usize,
                x,
                y,
                scale,
                rotation,
                runtime,
            );
        } else if let Some((x, y, scale, rotation)) = training.sprite_pose() {
            let frames = &self.training_sprites[index];
            if !frames.is_empty() {
                let frame_index = training_sprite_frame_index(&training.physics);
                let sprite = frames.get(frame_index).unwrap_or(&frames[0]);
                draw_texture_ex(
                    sprite,
                    x - sprite.width() * scale * 0.5,
                    y - sprite.height() * scale * 0.5,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(sprite.width() * scale, sprite.height() * scale)),
                        rotation,
                        ..Default::default()
                    },
                );
            }
        }

        if let TrainingPhysics::Swimming(scene) = &training.physics {
            let (x, y, frame_index) = scene.obstacle.render_pose();
            if let Some(sprite) = self.swimming_obstacle_frames.get(frame_index) {
                draw_texture_ex(
                    sprite,
                    x,
                    y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(sprite.width(), sprite.height())),
                        ..Default::default()
                    },
                );
            }
        }

        let score = training.score().round() as u64;
        let score_text = score.to_string();
        let measure = measure_text(&score_text, None, 74, 1.0);
        draw_text(
            &score_text,
            STAGE_W - measure.width - 6.0,
            83.0,
            74.0,
            Color::new(0.91, 0.97, 1.0, 1.0),
        );
    }
}
