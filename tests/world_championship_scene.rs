use duck_life_desktop::world_championship_scene::{
    SceneRasterAsset, world_championship_point_to_stage, world_championship_rival_filter_rgba,
    world_championship_source_raster_placements,
};

const RENDER_RS: &str = include_str!("../src/render/race.rs");

fn championship_scene_renderer() -> &'static str {
    let start = RENDER_RS
        .find("fn draw_world_championship_scene(")
        .expect("World Championship renderer exists");
    let remainder = &RENDER_RS[start..];
    let end = remainder
        .find("\n    pub(crate) fn draw_world_championship_results(")
        .expect("World Championship renderer has a following method");
    &remainder[..end]
}

#[test]
fn world_championship_scene_uses_live_source_layers_instead_of_frame_52_snapshot() {
    let renderer = championship_scene_renderer();

    assert!(
        !renderer.contains("self.draw_timeline(52)"),
        "frame 52 is an opaque reference snapshot and cannot be the live background"
    );
    assert!(
        renderer.contains("draw_world_championship_source_background(&source_placements)"),
        "the live source-layer composition must consume camera-projected placements"
    );
}

#[test]
fn world_championship_layers_are_projected_from_source_depths_through_the_live_camera() {
    let renderer = championship_scene_renderer();

    assert!(
        renderer.contains(
            "let source_placements = world_championship_source_raster_placements(camera_x)"
        ),
        "background art must use source placements projected by the current camera"
    );
    assert!(
        renderer.contains("draw_world_championship_source_background(&source_placements)"),
        "source art must be painted before the higher-depth racers"
    );
    assert!(
        RENDER_RS.contains("placement.depth") || RENDER_RS.contains("layer.depth"),
        "the renderer must retain frame-52 root depth ordering around dynamic actors"
    );
}

#[test]
fn camera_transforms_all_source_rasters_in_frame_52_depth_order() {
    let layers = world_championship_source_raster_placements(-2478.5);

    assert_eq!(layers.len(), 34);
    assert!(layers.windows(2).all(|pair| pair[0].depth < pair[1].depth));
    let at_depth = |depth| layers.iter().find(|layer| layer.depth == depth).unwrap();

    let sky = at_depth(1);
    assert_eq!(sky.asset, SceneRasterAsset::Shape755);
    assert!((sky.raster_origin_x + 2850.5).abs() < 1e-9);
    assert!((sky.x + 52.0014).abs() < 0.01);

    let first_cloud = at_depth(2);
    assert_eq!(first_cloud.asset, SceneRasterAsset::Sprite7Cloud);
    assert!((first_cloud.raster_origin_x + 2803.4).abs() < 1e-9);
    assert!((first_cloud.raster_origin_y - 54.45).abs() < 1e-9);
    assert!((first_cloud.x + 4.9012).abs() < 0.01);
    assert!((first_cloud.y - 54.2387).abs() < 0.01);
    assert!((first_cloud.alpha_multiplier - 189.0 / 256.0).abs() < 1e-9);

    let first_hill = at_depth(28);
    assert_eq!(first_hill.asset, SceneRasterAsset::Sprite3GreenHill);
    assert!((first_hill.raster_origin_x + 2858.4).abs() < 1e-9);
    assert!((first_hill.raster_origin_y - 339.8).abs() < 1e-9);

    let far_water = at_depth(91);
    assert_eq!(far_water.asset, SceneRasterAsset::Sprite770Water);
    assert!((far_water.raster_origin_x - 2430.5).abs() < 1e-9);
    assert!((far_water.raster_origin_y - 420.0).abs() < 1e-9);
}

#[test]
fn shape_764_is_excluded_because_both_source_strokes_are_always_offstage() {
    let layers = world_championship_source_raster_placements(-2478.5);
    assert!(
        layers.iter().all(|layer| layer.depth != 60),
        "offstage Shape764 must not be uploaded or drawn as a live visual layer"
    );

    for camera_x in [-2530.0, 0.0, 4859.0] {
        let upper_stroke = world_championship_point_to_stage(0.0, -418.5, camera_x).1;
        let lower_stroke = world_championship_point_to_stage(0.0, 961.5, camera_x).1;
        assert!(
            upper_stroke < 0.0,
            "upper stroke is offstage at camera {camera_x}"
        );
        assert!(
            lower_stroke > 480.0,
            "lower stroke is offstage at camera {camera_x}"
        );
    }
}

#[test]
fn sprite634_ramp_is_an_alpha_zero_collision_sensor_not_a_visible_layer() {
    // The exported frame-52 load handler sets `_alpha = 0`; native scene layers
    // must therefore omit its visual raster while the collision model remains separate.
    let layers = world_championship_source_raster_placements(0.0);
    assert!(layers.iter().all(|layer| layer.depth != 85));
}

#[test]
fn world_championship_rival_uses_the_exact_depth_66_color_matrix_filter() {
    assert_eq!(
        world_championship_rival_filter_rgba([255, 255, 0, 255]),
        [255, 255, 255, 255]
    );
    assert_eq!(
        world_championship_rival_filter_rgba([255, 0, 255, 255]),
        [106, 106, 106, 255]
    );
    assert_eq!(
        world_championship_rival_filter_rgba([0, 0, 0, 128]),
        [0, 0, 0, 128]
    );
}

#[test]
fn world_championship_rival_renderer_uses_depth_66_filter_raster() {
    let renderer = championship_scene_renderer();
    assert!(
        renderer.contains("world_championship_rival_frames"),
        "World Championship chick2 needs its source depth-66 ColorMatrixFilter"
    );
}
