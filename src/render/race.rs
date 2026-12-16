use super::*;

impl NativeArt {
    pub(crate) fn draw_race_scene(&self, race: &RaceSimulation) {
        if let Some(natural_world) = race.natural_world() {
            self.draw_natural_world_scene(natural_world);
            return;
        }
        let Some(view) = race.standard_view() else {
            return;
        };
        let timeline_frame = match race.course() {
            RaceCourse::GreenValley => 23,
            RaceCourse::RockyCliff => 25,
            RaceCourse::ShallowLake => 27,
            RaceCourse::NaturalWorld => 29,
        };
        self.draw_timeline(timeline_frame);
        let lake_state = if let RaceSimulation::ShallowLake(lake) = race {
            Some(lake.render_state())
        } else {
            None
        };
        for (index, racer) in view.racers.iter().enumerate() {
            let palette_index = match racer.palette {
                RacerPalette::Green => 0,
                RacerPalette::Pink => 1,
                RacerPalette::Orange => 2,
                RacerPalette::Yellow => 3,
            };
            let frames = &self.race_racer_frames[palette_index];
            let Some(texture) = frames.get(racer.sprite_frame_index()) else {
                continue;
            };
            let (x, y, scale) = if let Some(state) = lake_state {
                let pose = state.racers[index];
                (
                    pose.texture_top_left.0 as f32,
                    pose.texture_top_left.1 as f32,
                    pose.scale as f32,
                )
            } else {
                let (x, y) = racer.screen_position(view.camera);
                (x, y, racer.source_scale)
            };
            draw_texture_ex(
                texture,
                x,
                y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(texture.width() * scale, texture.height() * scale)),
                    ..Default::default()
                },
            );
        }
        let (terrain_x, terrain_y) = if race.course() == RaceCourse::ShallowLake {
            (
                RACE_TERRAIN_ORIGIN_WORLD.0 as f32,
                RACE_TERRAIN_ORIGIN_WORLD.1 as f32,
            )
        } else {
            view.camera
                .world_to_stage(RACE_TERRAIN_ORIGIN_WORLD.0, RACE_TERRAIN_ORIGIN_WORLD.1)
        };
        draw_texture_ex(
            &self.race_terrain_texture,
            terrain_x,
            terrain_y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(
                    self.race_terrain_texture.width(),
                    self.race_terrain_texture.height(),
                )),
                ..Default::default()
            },
        );
        if race.course() == RaceCourse::RockyCliff {
            let (water_x, water_y) = view
                .camera
                .world_to_stage(ROCKY_WATER_ORIGIN_WORLD.0, ROCKY_WATER_ORIGIN_WORLD.1);
            draw_texture_ex(
                &self.race_water_texture,
                water_x,
                water_y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(
                        self.race_water_texture.width(),
                        self.race_water_texture.height(),
                    )),
                    ..Default::default()
                },
            );
        } else if race.course() == RaceCourse::ShallowLake {
            draw_texture_ex(
                &self.race_water_texture,
                ROCKY_WATER_ORIGIN_WORLD.0 as f32,
                ROCKY_WATER_ORIGIN_WORLD.1 as f32,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(
                        self.race_water_texture.width(),
                        self.race_water_texture.height(),
                    )),
                    ..Default::default()
                },
            );
        }
        if let Some(frame) = race.countdown_asset_frame()
            && let Some(texture) = self.race_countdown_frames.get(frame as usize - 1)
        {
            let (countdown_x, countdown_y) = lake_state
                .and_then(|state| state.countdown_top_left)
                .map(|(x, y)| (x as f32, y as f32))
                .unwrap_or((240.0, 160.0));
            draw_texture_ex(
                texture,
                countdown_x,
                countdown_y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(160.0, 160.0)),
                    ..Default::default()
                },
            );
        }

        if race.course() == RaceCourse::ShallowLake {
            if let Some(state) = lake_state {
                let marker_x = 410.0
                    + ((state.energy_marker_x as f32 - 210.0) / 740.0).clamp(0.0, 1.0) * 100.0;
                draw_rectangle(marker_x, 32.0, 3.0, 11.0, Color::from_rgba(35, 55, 94, 255));
            }
        } else {
            draw_rectangle(510.0, 10.0, 120.0, 40.0, Color::from_rgba(35, 55, 94, 220));
            self.draw_ui_text("Energy", 546.0, 28.0, 12, WHITE);
            draw_rectangle(520.0, 34.0, 100.0, 7.0, YELLOW);
            draw_rectangle(510.0, 430.0, 120.0, 40.0, Color::from_rgba(0, 128, 0, 255));
            self.draw_centered_info("Menu", 510.0, 430.0, 120.0, 40.0, 16);
        }
    }

    pub(crate) fn draw_natural_world_scene(&self, race: &NaturalWorldRace) {
        self.draw_timeline(29);
        let camera = race.camera();
        let (camera_scale_x, camera_scale_y) = camera.scale();
        for racer in race.racers() {
            let palette_index = match racer.palette {
                RacerPalette::Green => 0,
                RacerPalette::Pink => 1,
                RacerPalette::Orange => 2,
                RacerPalette::Yellow => 3,
            };
            let frames = &self.race_racer_frames[palette_index];
            let frame_index = usize::from(racer.animation_frame.saturating_sub(1));
            let Some(texture) = frames.get(frame_index) else {
                continue;
            };
            let (x, y) = racer.screen_position(camera);
            draw_texture_ex(
                texture,
                x,
                y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(
                        texture.width() * racer.source_scale * camera_scale_x as f32,
                        texture.height() * racer.source_scale * camera_scale_y as f32,
                    )),
                    ..Default::default()
                },
            );
        }

        let (terrain_x, terrain_y) = camera.world_to_stage(
            NATURAL_WORLD_TERRAIN_ORIGIN_WORLD.0,
            NATURAL_WORLD_TERRAIN_ORIGIN_WORLD.1,
        );
        draw_texture_ex(
            &self.race_terrain_texture,
            terrain_x,
            terrain_y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(
                    self.race_terrain_texture.width() * camera_scale_x as f32,
                    self.race_terrain_texture.height() * camera_scale_y as f32,
                )),
                ..Default::default()
            },
        );
        let (water_x, water_y) = camera.world_to_stage(
            NATURAL_WORLD_WATER_RASTER_ORIGIN_WORLD.0,
            NATURAL_WORLD_WATER_RASTER_ORIGIN_WORLD.1,
        );
        draw_texture_ex(
            &self.race_water_texture,
            water_x,
            water_y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(
                    self.race_water_texture.width() * camera_scale_x as f32,
                    self.race_water_texture.height() * camera_scale_y as f32,
                )),
                ..Default::default()
            },
        );

        if let Some(frame) = race.countdown_asset_frame()
            && let Some(texture) = self.race_countdown_frames.get(frame as usize - 1)
        {
            draw_texture_ex(
                texture,
                240.0,
                160.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(160.0, 160.0)),
                    ..Default::default()
                },
            );
        }
        draw_rectangle(510.0, 10.0, 120.0, 40.0, Color::from_rgba(35, 55, 94, 220));
        self.draw_ui_text("Energy", 546.0, 28.0, 12, WHITE);
        draw_rectangle(520.0, 34.0, 100.0, 7.0, YELLOW);
        draw_rectangle(510.0, 430.0, 120.0, 40.0, Color::from_rgba(0, 128, 0, 255));
        self.draw_centered_info("Menu", 510.0, 430.0, 120.0, 40.0, 16);
    }

    pub(crate) fn draw_rooftop_static_background(&self, race: &AmateurRace) {
        draw_rectangle(
            0.0,
            0.0,
            STAGE_W,
            STAGE_H,
            Color::from_rgba(
                ROOFTOP_BACKGROUND_RGBA[0],
                ROOFTOP_BACKGROUND_RGBA[1],
                ROOFTOP_BACKGROUND_RGBA[2],
                ROOFTOP_BACKGROUND_RGBA[3],
            ),
        );
        for layer in rooftop_static_rasters() {
            let texture = match layer.asset {
                RooftopRasterAsset::Cloud => &self.world_championship_cloud_texture,
                RooftopRasterAsset::GreenHill => &self.rooftop_hill_textures[0],
                RooftopRasterAsset::LowerHill => &self.rooftop_hill_textures[1],
                RooftopRasterAsset::CourseFloor => &self.rooftop_course_texture,
                RooftopRasterAsset::SceneOverlay => &self.rooftop_scene_texture,
            };
            let (x, y) = layer.screen_origin(race.camera().x(), 240.0);
            draw_texture_ex(
                texture,
                x,
                y,
                Color::new(1.0, 1.0, 1.0, layer.alpha_multiplier as f32),
                DrawTextureParams {
                    dest_size: Some(vec2(layer.size.0 as f32, layer.size.1 as f32)),
                    ..Default::default()
                },
            );
        }
    }

    pub(crate) fn draw_amateur_water_sensors(&self, race: &AmateurRace) {
        for sensor in race.event().spec().swim_sensors {
            if sensor.symbol_id != 707 {
                continue;
            }
            let (x, y) = race.camera().world_to_stage(sensor.x, sensor.y);
            draw_texture_ex(
                &self.amateur_water_texture,
                x,
                y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(
                        self.amateur_water_texture.width() * sensor.scale_x,
                        self.amateur_water_texture.height() * sensor.scale_y,
                    )),
                    ..Default::default()
                },
            );
        }
    }

    pub(crate) fn draw_amateur_scene(&self, race: &AmateurRace) {
        let event = race.event();
        if event == AmateurEvent::RooftopJumping {
            self.draw_rooftop_static_background(race);
        } else {
            // The frame-32 export includes a baked first countdown glyph; use the
            // clean equivalent frame-34 backdrop and draw the actual clip below.
            let background_frame = if event == AmateurEvent::BanisterClimb {
                34
            } else {
                event.event_frame()
            };
            let background = self
                .timeline
                .get(&background_frame)
                .unwrap_or_else(|| panic!("missing Amateur backdrop frame {background_frame}"));
            let background_x = (event.spec().camera_start_x - race.camera().x()) as f32;
            draw_texture_ex(
                background,
                background_x,
                0.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(STAGE_W, STAGE_H)),
                    ..Default::default()
                },
            );
        }

        // Rooftop's Sprite707 water layer is depth95, above every racer (max83).
        // Other Amateur scenes keep their existing order until their mixed-depth
        // water list is ported as individual source rasters.
        if event != AmateurEvent::RooftopJumping {
            self.draw_amateur_water_sensors(race);
        }

        for racer in race.racers() {
            let palette_index = match racer.palette {
                duck_life_desktop::race_amateur::AmateurPalette::Green => 0,
                duck_life_desktop::race_amateur::AmateurPalette::Orange => 2,
                duck_life_desktop::race_amateur::AmateurPalette::Pink => 1,
                duck_life_desktop::race_amateur::AmateurPalette::Yellow => 3,
            };
            let frames = &self.race_racer_frames[palette_index];
            let frame_index = usize::from(racer.animation_frame.saturating_sub(1));
            let Some(texture) = frames.get(frame_index) else {
                continue;
            };
            let (x, y) = racer.screen_position(race.camera());
            draw_texture_ex(
                texture,
                x,
                y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(
                        texture.width() * racer.scale,
                        texture.height() * racer.scale,
                    )),
                    ..Default::default()
                },
            );
        }

        if event == AmateurEvent::RooftopJumping {
            self.draw_amateur_water_sensors(race);
        }
        if let Some(frame) = race.countdown_asset_frame()
            && let Some(texture) = self.race_countdown_frames.get(frame as usize - 1)
        {
            draw_texture_ex(
                texture,
                240.0,
                160.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(160.0, 160.0)),
                    ..Default::default()
                },
            );
        }
        draw_rectangle(510.0, 430.0, 120.0, 40.0, Color::from_rgba(0, 128, 0, 255));
        self.draw_centered_info("Menu", 510.0, 430.0, 120.0, 40.0, 16);
    }

    pub(crate) fn draw_expert_terrain_layer(&self, race: &ExpertRace, index: usize) {
        let placement = race.layout().terrain[index];
        let (raster_x, raster_y) = placement.raster_origin();
        let (x, y) = race.camera().world_to_stage(raster_x, raster_y);
        let texture = &self.expert_terrain_textures[index];
        draw_texture_ex(
            texture,
            x,
            y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(texture.width(), texture.height())),
                ..Default::default()
            },
        );
    }

    pub(crate) fn draw_expert_scene(&self, race: &ExpertRace) {
        let course = race.course();
        let frame = course.event_frame() as u8;
        let background = self
            .timeline
            .get(&frame)
            .unwrap_or_else(|| panic!("missing Expert backdrop frame {frame}"));
        let background_x = (race.layout().camera.start_x - race.camera().x()) as f32;
        draw_texture_ex(
            background,
            background_x,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(STAGE_W, STAGE_H)),
                ..Default::default()
            },
        );

        // Sprite 626 is below every racer in all four source display lists.
        self.draw_expert_terrain_layer(race, 0);
        if course == ExpertCourse::OverTheVolcano {
            // Frame 43 places support Sprite 742 below the four racer clips.
            self.draw_expert_terrain_layer(race, 1);
        }

        for racer in race.racers() {
            let palette_index = match racer.id {
                ExpertRacerId::RivalOne => 0,
                ExpertRacerId::RivalTwo => 2,
                ExpertRacerId::RivalThree => 1,
                ExpertRacerId::Player => 3,
            };
            let Some(texture) = self.race_racer_frames[palette_index]
                .get(usize::from(racer.animation_frame.saturating_sub(1)))
            else {
                continue;
            };
            let (world_x, world_y) = race.camera().world_to_stage(racer.world_x, racer.world_y);
            let scale = racer.source_scale as f32;
            draw_texture_ex(
                texture,
                world_x - 34.35 * scale,
                world_y - 52.65 * scale,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(texture.width() * scale, texture.height() * scale)),
                    ..Default::default()
                },
            );
        }

        if course == ExpertCourse::VolcanoChallenge {
            // Frame 47 places Sprite 742 above Sprite 746 in the source list.
            self.draw_expert_terrain_layer(race, 2);
            self.draw_expert_terrain_layer(race, 1);
        } else {
            if course != ExpertCourse::OverTheVolcano {
                // Frames 41 and 45 place Sprite 742 above every racer clip.
                self.draw_expert_terrain_layer(race, 1);
            }
            self.draw_expert_terrain_layer(race, 2);
        }

        if let Some(frame) = race.countdown_asset_frame()
            && let Some(texture) = self.race_countdown_frames.get(frame as usize - 1)
        {
            draw_texture_ex(
                texture,
                240.0,
                160.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(160.0, 160.0)),
                    ..Default::default()
                },
            );
        }
        draw_rectangle(510.0, 10.0, 120.0, 40.0, Color::from_rgba(35, 55, 94, 220));
        self.draw_ui_text("Energy", 546.0, 28.0, 12, WHITE);
        draw_rectangle(520.0, 34.0, 100.0, 7.0, YELLOW);
        draw_rectangle(510.0, 430.0, 120.0, 40.0, Color::from_rgba(0, 128, 0, 255));
        self.draw_centered_info("Menu", 510.0, 430.0, 120.0, 40.0, 16);
    }

    pub(crate) fn draw_world_championship_scene(
        &self,
        race: &WorldChampionshipRace,
        camera_x: f64,
    ) {
        let source_placements = world_championship_source_raster_placements(camera_x);
        self.draw_world_championship_source_background(&source_placements);

        // Root frame 52 places chick2 at depth 66 and chick at depth 73.
        for entrant in [ChampionshipEntrant::Rival, ChampionshipEntrant::Player] {
            let Some(racer) = race.racer(entrant) else {
                continue;
            };
            let frames = match entrant {
                ChampionshipEntrant::Rival => &self.world_championship_rival_frames,
                ChampionshipEntrant::Player => &self.race_racer_frames[3],
            };
            let Some(texture) = frames.get(usize::from(racer.animation_frame().saturating_sub(1)))
            else {
                continue;
            };
            let (world_x, world_y) = racer.world_position();
            let (screen_center_x, screen_center_y) =
                world_championship_point_to_stage(world_x, world_y, camera_x);
            let screen_scale_x =
                duck_life_desktop::world_championship_scene::WORLD_CHAMPIONSHIP_PARENT_SCALE_X;
            let screen_scale_y =
                duck_life_desktop::world_championship_scene::WORLD_CHAMPIONSHIP_PARENT_SCALE_Y;
            let dest_size = vec2(
                texture.width() * screen_scale_x as f32,
                texture.height() * screen_scale_y as f32,
            );
            draw_texture_ex(
                texture,
                screen_center_x as f32 - dest_size.x * 0.5,
                screen_center_y as f32 - dest_size.y * 0.5,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(dest_size),
                    ..Default::default()
                },
            );
        }

        // Sprite632 is fixed to the 640x480 stage, centered by its source matrix.
        if let Some(frame) = race.countdown_asset_frame()
            && let Some(texture) = self.race_countdown_frames.get(frame as usize - 1)
        {
            draw_texture_ex(
                texture,
                240.0,
                160.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(160.0, 160.0)),
                    ..Default::default()
                },
            );
        }

        // Root depth 89/91 is deliberately after the racers and countdown.
        self.draw_world_championship_source_foreground(&source_placements);

        // Sprite639's live energy value is camera-synchronized by cam604 in the
        // source. Native renders the same HUD in stage coordinates, not over a
        // flattened frame-52 snapshot.
        draw_rectangle(510.0, 10.0, 120.0, 40.0, Color::from_rgba(35, 55, 94, 220));
        self.draw_ui_text("Energy", 546.0, 28.0, 12, WHITE);
        let energy_width = (100.0 * race.energy_remaining() / (1.0 + race.stamina_level()))
            .clamp(0.0, 100.0) as f32;
        draw_rectangle(520.0, 34.0, energy_width, 7.0, YELLOW);
        draw_rectangle(
            510.0,
            430.0,
            120.0,
            40.0,
            Color::from_rgba(112, 112, 112, 255),
        );
        self.draw_centered_info("Menu", 510.0, 430.0, 120.0, 40.0, 16);
    }

    pub(crate) fn draw_world_championship_source_background(
        &self,
        placements: &[WorldChampionshipRasterPlacement],
    ) {
        for placement in placements.iter().filter(|layer| layer.depth <= 64) {
            self.draw_world_championship_source_raster(placement);
        }
    }

    pub(crate) fn draw_world_championship_source_foreground(
        &self,
        placements: &[WorldChampionshipRasterPlacement],
    ) {
        for placement in placements
            .iter()
            .filter(|layer| (89..=91).contains(&layer.depth))
        {
            self.draw_world_championship_source_raster(placement);
        }
    }

    pub(crate) fn draw_world_championship_source_raster(
        &self,
        placement: &WorldChampionshipRasterPlacement,
    ) {
        let texture = match placement.asset {
            SceneRasterAsset::Shape755 => &self.world_championship_gradient_texture,
            SceneRasterAsset::Sprite7Cloud => &self.world_championship_cloud_texture,
            SceneRasterAsset::Sprite3GreenHill => &self.world_championship_hill_textures[0],
            SceneRasterAsset::Sprite5LowerHill => &self.world_championship_hill_textures[1],
            SceneRasterAsset::Sprite628Finish => &self.world_championship_finish_texture,
            SceneRasterAsset::Sprite626Water => &self.race_water_texture,
            SceneRasterAsset::Sprite768Terrain => &self.world_championship_source_terrain_texture,
            SceneRasterAsset::Sprite770Water => &self.world_championship_far_water_texture,
        };
        let tint = Color::new(1.0, 1.0, 1.0, placement.alpha_multiplier as f32);
        draw_texture_ex(
            texture,
            placement.x as f32,
            placement.y as f32,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(
                    texture.width() * placement.scale_x as f32,
                    texture.height() * placement.scale_y as f32,
                )),
                ..Default::default()
            },
        );
    }

    pub(crate) fn draw_world_championship_results(&self, result: WorldChampionshipResult) {
        self.draw_timeline(53);
        // Frame 53's flattened snapshot contains default dynamic text; this
        // opaque panel must cover it before drawing the live result strings.
        draw_rectangle(
            326.0,
            143.0,
            314.0,
            202.0,
            Color::from_rgba(66, 94, 132, 255),
        );
        self.draw_ui_text(result.position(), 340.0, 180.0, 20, WHITE);
        self.draw_wrapped_ui_text(result.details(), 340.0, 224.0, 278.0, 16, WHITE);
    }

    pub(crate) fn draw_amateur_results(&self, result: &AmateurRaceResultView) {
        draw_texture_ex(
            &self.race_results_background,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(STAGE_W, STAGE_H)),
                ..Default::default()
            },
        );
        for (rank, racer) in result.placements.iter().enumerate() {
            let icon_index = match racer {
                AmateurRacerId::Player => 0,
                AmateurRacerId::RivalOne => 1,
                AmateurRacerId::RivalTwo => 2,
                AmateurRacerId::RivalThree => 3,
            };
            let Some(icon) = self.race_result_icons.get(icon_index) else {
                continue;
            };
            let Some((x, y)) = race_result_icon_texture_origin(rank) else {
                continue;
            };
            draw_texture_ex(
                icon,
                x,
                y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(icon.width() * 0.8477, icon.height() * 0.8477)),
                    ..Default::default()
                },
            );
        }
        self.draw_ui_text(&result.result.position, 98.65, 177.0, 20, WHITE);
        self.draw_wrapped_ui_text(&result.result.details, 98.65, 239.0, 211.0, 20, WHITE);
    }

    pub(crate) fn draw_expert_results(&self, result: &ExpertRaceResultView) {
        draw_texture_ex(
            &self.race_results_background,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(STAGE_W, STAGE_H)),
                ..Default::default()
            },
        );
        for (rank, racer) in result.placements.iter().enumerate() {
            let icon_index = match racer {
                ExpertRacerId::Player => 0,
                ExpertRacerId::RivalOne => 1,
                ExpertRacerId::RivalTwo => 2,
                ExpertRacerId::RivalThree => 3,
            };
            let Some(icon) = self.race_result_icons.get(icon_index) else {
                continue;
            };
            let Some((x, y)) = race_result_icon_texture_origin(rank) else {
                continue;
            };
            draw_texture_ex(
                icon,
                x,
                y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(icon.width() * 0.8477, icon.height() * 0.8477)),
                    ..Default::default()
                },
            );
        }
        self.draw_ui_text(&result.result.position, 98.65, 177.0, 20, WHITE);
        self.draw_wrapped_ui_text(&result.result.details, 98.65, 239.0, 211.0, 20, WHITE);
    }

    pub(crate) fn draw_race_results(&self, result: &RaceResultView) {
        draw_texture_ex(
            &self.race_results_background,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(STAGE_W, STAGE_H)),
                ..Default::default()
            },
        );

        for (rank, racer) in result.placements.iter().enumerate() {
            let icon_index = match (result.course, racer) {
                (_, RaceRacerId::Player) => 0,
                (_, RaceRacerId::RivalOne) => 1,
                (RaceCourse::RockyCliff | RaceCourse::NaturalWorld, RaceRacerId::RivalTwo)
                | (RaceCourse::GreenValley, RaceRacerId::RivalThree)
                | (RaceCourse::ShallowLake, RaceRacerId::RivalThree) => 2,
                (RaceCourse::RockyCliff | RaceCourse::NaturalWorld, RaceRacerId::RivalThree)
                | (RaceCourse::GreenValley, RaceRacerId::RivalTwo)
                | (RaceCourse::ShallowLake, RaceRacerId::RivalTwo) => 3,
            };
            let Some(icon) = self.race_result_icons.get(icon_index) else {
                continue;
            };
            let Some((x, y)) = race_result_icon_texture_origin(rank) else {
                continue;
            };
            draw_texture_ex(
                icon,
                x,
                y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(icon.width() * 0.8477, icon.height() * 0.8477)),
                    ..Default::default()
                },
            );
        }

        // Frame-26 DefineEditText source bounds: position at x≈96.65/y≈153.15,
        // results at x≈96.65/y≈215.45; the clean background leaves both fields blank.
        self.draw_ui_text(&result.text.position, 98.65, 177.0, 20, WHITE);
        self.draw_wrapped_ui_text(&result.text.details, 98.65, 239.0, 211.0, 20, WHITE);
    }
}
