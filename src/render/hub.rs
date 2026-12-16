use super::*;

impl NativeArt {
    pub(crate) fn draw_hub(&self, runtime: &RuntimeData, feeding: &HubFeeding) {
        self.draw_timeline(9);
        let chick_x = feeding.chick_motion.x as f32;
        let chick_dx = chick_x - 490.0;
        let is_eating = feeding.eating.is_some();
        // The frame-9 reference bakes the idle chick at its original pivot.
        // Clear it once the live Sprite301 root moves or enters Sprite300.
        if is_eating || chick_dx.abs() > 0.05 {
            draw_rectangle(472.0, 373.5, 42.0, 57.0, Color::from_rgba(0, 255, 0, 255));
        }
        if !is_eating {
            let facing_left = feeding.chick_motion.wrapper_frame == 2;
            let facing_offset = if facing_left { -5.0 } else { 0.0 };
            if let Some(sprite) = self
                .hub_colour_frames
                .get(shop_colour_preview_frame(runtime.colour))
            {
                draw_texture_ex(
                    sprite,
                    474.0 + chick_dx + facing_offset,
                    376.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(sprite.width(), sprite.height())),
                        flip_x: facing_left,
                        ..Default::default()
                    },
                );
            }
            if let Some(sprite) = self.hub_hat_frames.get(hub_hat_preview_frame(runtime.hat)) {
                draw_texture_ex(
                    sprite,
                    471.0 + chick_dx + facing_offset,
                    355.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(sprite.width(), sprite.height())),
                        flip_x: facing_left,
                        ..Default::default()
                    },
                );
            }
        }
        if let Some(food_texture) = self.hub_food_frames.first() {
            for food in [&feeding.seed, &feeding.skill_seed] {
                draw_texture_ex(
                    food_texture,
                    food.x as f32,
                    food.y as f32,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(food_texture.width(), food_texture.height())),
                        ..Default::default()
                    },
                );
            }
        }
        if let Some(eating) = feeding.eating {
            let layers = hub_eating_layers(
                eating.frame,
                eating.kind == FoodKind::SkillSeed,
                runtime.colour,
                runtime.hat,
                eating.direction,
            );
            for layer in layers {
                let texture = match layer.source {
                    HubLayerSource::Shape(56) => self.running_pose_shapes.get(&56),
                    HubLayerSource::Shape(292) => Some(&self.hub_eating_shape292),
                    HubLayerSource::Sprite(120) => self
                        .hub_colour_frames
                        .get(usize::from(layer.frame.saturating_sub(1))),
                    HubLayerSource::Sprite(54) => self
                        .hub_hat_frames
                        .get(usize::from(layer.frame.saturating_sub(1))),
                    HubLayerSource::Sprite(symbol) => self
                        .hub_eating_skill_frames
                        .get(&symbol)
                        .and_then(|frames| frames.get(usize::from(layer.frame.saturating_sub(1)))),
                    _ => None,
                };
                if let Some(texture) = texture {
                    let matrix = duck_life_desktop::running_composition::Matrix {
                        a: layer.matrix.a,
                        b: layer.matrix.b,
                        c: layer.matrix.c,
                        d: layer.matrix.d,
                        tx: layer.matrix.tx,
                        ty: layer.matrix.ty,
                    };
                    let (xmin, xmax, ymin, ymax) = layer.bounds;
                    draw_running_source_layer(
                        texture,
                        (xmin, ymin, xmax, ymax),
                        matrix,
                        chick_x,
                        402.5,
                        1.0,
                        0.0,
                    );
                }
            }
        }
        let panel = Color::from_rgba(53, 80, 132, 255);
        let rows = [
            ("Energy", runtime.levels[0], 10.0, 10.0),
            ("Flying", runtime.levels[2], 140.0, 10.0),
            ("Running", runtime.levels[1], 10.0, 80.0),
            ("Swim", runtime.levels[3], 140.0, 80.0),
        ];
        for (label, level, x, y) in rows {
            draw_rectangle(x, y, 120.0, 60.0, panel);
            self.draw_ui_text(
                &format!("{label}: Level {}", displayed_skill_level(level)),
                x + 4.0,
                y + 18.0,
                11,
                WHITE,
            );
            let fill = if level <= 0.0 {
                14.0
            } else {
                (14.0 + level as f32 * 0.86).clamp(14.0, 100.0)
            };
            draw_rectangle(x + 10.0, y + 30.0, fill, 7.0, YELLOW);
            for segment in 0..5 {
                draw_rectangle(x + 10.0 + segment as f32 * 22.0, y + 45.0, 12.0, 7.0, WHITE);
            }
        }
    }

    pub(crate) fn draw_shop(&self, runtime: &RuntimeData, info: &str) {
        self.draw_timeline(10);
        let panel = Color::from_rgba(53, 80, 132, 255);
        draw_rectangle(450.0, 10.0, 180.0, 100.0, panel);
        self.draw_ui_text(
            &format!("Coins: {}", runtime.money.round().max(0.0) as u64),
            469.0,
            70.0,
            22,
            WHITE,
        );

        draw_rectangle(375.0, 177.0, 250.0, 25.0, panel);
        draw_rectangle(375.0, 215.0, 250.0, 25.0, panel);
        self.draw_ui_text(
            &format!("Amount owned: {}", runtime.seed.round() as u32),
            381.0,
            196.0,
            14,
            WHITE,
        );
        self.draw_ui_text(
            &format!("Amount owned: {}", runtime.skill.round() as u32),
            381.0,
            234.0,
            14,
            WHITE,
        );

        let colour_names = [
            "Classic Yellow",
            "Hazel Brown",
            "Juicy Orange",
            "Crazy Red",
            "Deep Purple",
            "Boring Grey",
            "Midnight Black",
            "Pretty Pink",
            "Snow White",
            "Lime Green",
            "Sky Blue",
        ];
        let hat_names = [
            "Hatless",
            "Flat Cap",
            "Bowler Hat",
            "Propeller Hat",
            "Liberty Spikes",
            "Crown",
        ];
        draw_rectangle(480.0, 260.0, 150.0, 68.0, panel);
        self.draw_ui_text("Current Colour", 486.0, 280.0, 14, WHITE);
        let colour_index = runtime.colour.round().clamp(0.0, 10.0) as usize;
        if let Some(sprite) = self
            .shop_colour_frames
            .get(shop_colour_preview_frame(runtime.colour))
        {
            draw_texture_ex(
                sprite,
                492.0,
                286.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(sprite.width(), sprite.height())),
                    ..Default::default()
                },
            );
        }
        self.draw_centered_info(colour_names[colour_index], 535.0, 286.0, 90.0, 38.0, 14);
        draw_rectangle(480.0, 340.0, 150.0, 69.0, panel);
        self.draw_ui_text("Current Hat", 486.0, 359.0, 14, WHITE);
        let hat_index = runtime.hat.round().clamp(0.0, 5.0) as usize;
        if let Some(sprite) = self
            .shop_hat_frames
            .get(shop_hat_preview_frame(runtime.hat))
        {
            draw_texture_ex(
                sprite,
                483.0,
                353.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(sprite.width(), sprite.height())),
                    ..Default::default()
                },
            );
        }
        self.draw_centered_info(hat_names[hat_index], 535.0, 368.0, 90.0, 37.0, 14);
        self.draw_centered_info(info, 329.0, 269.0, 132.0, 132.0, 13);
    }

    pub(crate) fn draw_labeled_stat(&self, label: &str, value: &str, x: f32, y: f32) {
        let label_color = Color::from_rgba(204, 215, 230, 255);
        self.draw_ui_text(label, x, y, 24, label_color);
        let width = measure_text(label, Some(&self.ui_font), 24, 1.0).width;
        self.draw_ui_text(value, x + width + 2.0, y, 24, WHITE);
    }

    pub(crate) fn draw_stats(&self, runtime: &RuntimeData) {
        self.draw_timeline(57);
        draw_rectangle(
            10.0,
            140.0,
            620.0,
            270.0,
            Color::from_rgba(76, 102, 131, 255),
        );
        let stats = StatsSummary::from_runtime(runtime);
        let row_y = [180.0, 232.0, 284.0, 336.0, 388.0];
        self.draw_labeled_stat(
            "Flying: Level ",
            &stats.displayed_levels[2].to_string(),
            24.0,
            row_y[0],
        );
        self.draw_labeled_stat(
            "Swim: Level ",
            &stats.displayed_levels[3].to_string(),
            24.0,
            row_y[1],
        );
        self.draw_labeled_stat(
            "Running: Level ",
            &stats.displayed_levels[1].to_string(),
            24.0,
            row_y[2],
        );
        self.draw_labeled_stat(
            "Energy: Level ",
            &stats.displayed_levels[0].to_string(),
            24.0,
            row_y[3],
        );
        self.draw_labeled_stat(
            "Total Level: ",
            &stats.total_level.to_string(),
            24.0,
            row_y[4],
        );
        self.draw_labeled_stat("Total XP: ", &stats.total_xp.to_string(), 325.0, row_y[0]);
        self.draw_labeled_stat("Coins: ", &stats.coins.to_string(), 325.0, row_y[1]);
        self.draw_labeled_stat("Rank: ", stats.rank, 325.0, row_y[2]);
        self.draw_labeled_stat("Next Rank: ", stats.next_rank, 325.0, row_y[3]);
        self.draw_labeled_stat("Duck Type: ", stats.duck_type, 325.0, row_y[4]);
    }

    pub(crate) fn set_quality(&self, quality: Quality) {
        let filter = if quality == Quality::Low {
            FilterMode::Nearest
        } else {
            FilterMode::Linear
        };
        for texture in self.timeline.values() {
            texture.set_filter(filter);
        }
        for texture in &self.race_countdown_frames {
            texture.set_filter(filter);
        }
        self.race_terrain_texture.set_filter(filter);
        self.world_championship_finish_texture.set_filter(filter);
        self.amateur_water_texture.set_filter(filter);
        for animation in &self.race_racer_frames {
            for texture in animation {
                texture.set_filter(filter);
            }
        }
        for texture in &self.training_backgrounds {
            texture.set_filter(filter);
        }
        for animation in &self.training_sprites {
            for texture in animation {
                texture.set_filter(filter);
            }
        }
        for texture in &self.flying_body_frames {
            texture.set_filter(filter);
        }
        self.flying_outline_texture.set_filter(filter);
        for texture in &self.flying_stroke_frames {
            texture.set_filter(filter);
        }
        for texture in &self.flying_face_hat_frames {
            texture.set_filter(filter);
        }
        for texture in &self.flying_coin_frames {
            texture.set_filter(filter);
        }
        for texture in &self.running_obstacle_frames {
            texture.set_filter(filter);
        }
        for texture in &self.swimming_obstacle_frames {
            texture.set_filter(filter);
        }
        for texture in &self.hub_food_frames {
            texture.set_filter(filter);
        }
        self.hub_eating_shape292.set_filter(filter);
        for frames in self.hub_eating_skill_frames.values() {
            for texture in frames {
                texture.set_filter(filter);
            }
        }
        for texture in &self.hub_colour_frames {
            texture.set_filter(filter);
        }
        for texture in &self.hub_hat_frames {
            texture.set_filter(filter);
        }
        for texture in &self.shop_colour_frames {
            texture.set_filter(filter);
        }
        for texture in &self.shop_hat_frames {
            texture.set_filter(filter);
        }
    }

    pub(crate) fn draw_settings(&self, options: RuntimeOptions, info: &str) {
        self.draw_timeline(11);
        let panel = Color::from_rgba(71, 107, 145, 255);
        let selected = WHITE;
        let unselected = Color::from_rgba(191, 199, 215, 255);
        draw_rectangle(20.0, 193.0, 285.0, 52.0, panel);
        self.draw_ui_text(
            "High",
            26.0,
            236.0,
            32,
            if options.quality == Quality::High {
                selected
            } else {
                unselected
            },
        );
        self.draw_ui_text(
            "Med",
            127.0,
            236.0,
            32,
            if options.quality == Quality::Medium {
                selected
            } else {
                unselected
            },
        );
        self.draw_ui_text(
            "Low",
            221.0,
            236.0,
            32,
            if options.quality == Quality::Low {
                selected
            } else {
                unselected
            },
        );
        draw_rectangle(327.0, 193.0, 300.0, 52.0, panel);
        self.draw_ui_text(
            "On",
            366.0,
            236.0,
            32,
            if options.music_enabled {
                selected
            } else {
                unselected
            },
        );
        self.draw_ui_text(
            "Off",
            523.0,
            236.0,
            32,
            if !options.music_enabled {
                selected
            } else {
                unselected
            },
        );
        draw_rectangle(
            320.0,
            266.0,
            310.0,
            136.0,
            Color::from_rgba(71, 107, 145, 255),
        );
        self.draw_centered_info(info, 326.0, 272.0, 295.0, 126.0, 13);
    }
}
