pub(crate) mod app;
use app::race_settlement::{AmateurRaceResultView, ExpertRaceResultView, RaceResultView};
#[path = "flying_renderer.rs"]
mod flying_renderer;
mod platform;
mod render;

use platform::{
    audio::NativeAudio,
    paths::{asset_path, save_file_path},
};
use render::NativeArt;
use std::{
    env, fs,
    time::{SystemTime, UNIX_EPOCH},
};

use duck_life_desktop::{
    flying_composition,
    game_flow::{
        Action, DEFAULT_SETTINGS_INFO, DEFAULT_SHOP_INFO, GameFlow, GameScreen,
        RUNNING_RESULT_LAYOUT, RaceCourse, RaceTier, SettingsAction, TrainingKind, hub_action_at,
        race_event_action_at, race_event_action_at_for_course, race_result_icon_texture_origin,
        race_results_action_at, race_selection_action_at, race_tier_selection_action_at,
        settings_action_at, settings_hover_info_at, shop_colour_preview_frame,
        shop_hat_preview_frame, shop_hover_info_at, shop_item_at, training_instruction_action,
        training_result_action_at, training_result_y_offset, world_championship_crown_action_at,
        world_championship_event_action_at, world_championship_finished_action_at,
        world_championship_gate_action_at, world_championship_results_action_at,
        world_championship_timeout_action_at, wrap_text_by_measure,
    },
    hub::{FoodKind, HubFeeding, hub_hat_preview_frame},
    hub_composition::{HubLayerSource, hub_eating_layers},
    race::{
        RACE_TERRAIN_ORIGIN_WORLD, ROCKY_WATER_ORIGIN_WORLD, RaceRacerId, RaceSimulation,
        RaceTerrainMask, RacerPalette,
    },
    race_amateur::{
        AmateurContactPose, AmateurEvent, AmateurRace, AmateurRacerId, amateur_scene_contacts,
    },
    race_expert::{ExpertAlphaMask, ExpertCourse, ExpertRace, ExpertRacerId},
    race_natural_world::{
        NATURAL_WORLD_TERRAIN_ORIGIN_WORLD, NATURAL_WORLD_WATER_RASTER_ORIGIN_WORLD,
        NaturalWorldRace,
    },
    race_progress::{RaceProgressMarkers, race_progress_marker_draw_origin},
    race_world_championship::{
        ChampionshipEntrant, ChampionshipScreen, ChampionshipUnlocks, RaceTickEvent,
        WORLD_CHAMPIONSHIP_RAMP_RASTER_ORIGIN, WORLD_CHAMPIONSHIP_SECOND_WATER_RASTER_ORIGIN,
        WORLD_CHAMPIONSHIP_TERRAIN_RASTER_ORIGIN, WORLD_CHAMPIONSHIP_WATER_RASTER_ORIGIN,
        WorldChampionshipFlow, WorldChampionshipRace, WorldChampionshipResult,
        WorldChampionshipSave,
    },
    rooftop_scene::{
        ROOFTOP_BACKGROUND_RGBA, RooftopRasterAsset, rooftop_static_rasters,
        transform_rooftop_hill_rgba,
    },
    save_data::{AutosaveTimer, RuntimeData, SavedData, displayed_skill_level},
    stats::StatsSummary,
    training::{flying_xp, running_xp, swimming_xp},
    world_championship_scene::{
        SceneRasterAsset, WorldChampionshipRasterPlacement, world_championship_point_to_stage,
        world_championship_rival_filter_rgba, world_championship_source_raster_placements,
    },
};
use macroquad::prelude::*;

const STAGE_W: f32 = 640.0;
const STAGE_H: f32 = 480.0;
const TICK_SECONDS: f32 = 1.0 / 50.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Quality {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Copy)]
struct RuntimeOptions {
    quality: Quality,
    music_enabled: bool,
}

impl Default for RuntimeOptions {
    fn default() -> Self {
        Self {
            quality: Quality::High,
            music_enabled: true,
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Duck Life 1 — Native Rust Port".to_owned(),
        window_width: STAGE_W as i32,
        window_height: STAGE_H as i32,
        high_dpi: false,
        window_resizable: false,
        sample_count: 1,
        ..Default::default()
    }
}

#[cfg(test)]
mod running_renderer_tests {
    use crate::app::training_session::running_cosmetic_frame_indices;

    #[test]
    fn running_renderer_uses_saved_colour_and_hat_selections_for_every_pose() {
        assert_eq!(running_cosmetic_frame_indices(7.0, 5.0), (7, Some(5)));
        assert_eq!(running_cosmetic_frame_indices(0.0, 0.0), (0, Some(0)));
        assert_eq!(running_cosmetic_frame_indices(7.5, 8.0), (0, None));
    }
}

#[cfg(test)]
mod flying_renderer_tests {
    use crate::app::training_session::{TrainingPhysics, training_sprite_frame_index};
    use duck_life_desktop::training::FlyingState;

    #[test]
    fn flying_renderer_uses_the_live_sprite486_frame() {
        let mut chick = FlyingState::new(0.0, 220.0);
        for _ in 0..9 {
            chick.tick(false, false);
        }

        assert_eq!(
            training_sprite_frame_index(&TrainingPhysics::Flying(chick)),
            9
        );
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    app::run().await;
}
