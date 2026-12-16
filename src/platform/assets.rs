//! Macroquad-backed loading of exported Duck Life assets.
use std::{fs, path::Path};

use macroquad::{
    prelude::*,
    texture::{FilterMode, Image},
};

use super::super::*;

pub(crate) fn load_png(path: &Path) -> Texture2D {
    let bytes = fs::read(path)
        .unwrap_or_else(|err| panic!("could not read native asset {}: {err}", path.display()));
    let texture = Texture2D::from_file_with_format(&bytes, None);
    texture.set_filter(FilterMode::Nearest);
    texture
}

pub(crate) fn load_sprite_frames(character_id: u16) -> Vec<Texture2D> {
    let dir = asset_path(&format!("sprites/DefineSprite_{character_id}"));
    let mut paths: Vec<_> = fs::read_dir(&dir)
        .unwrap_or_else(|err| panic!("could not read sprite directory {}: {err}", dir.display()))
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "png"))
        .collect();
    paths.sort_by_key(|path| {
        path.file_stem()
            .and_then(|stem| stem.to_str())
            .and_then(|stem| stem.parse::<u16>().ok())
            .unwrap_or(u16::MAX)
    });
    paths.iter().map(|path| load_png(path)).collect()
}

pub(crate) fn load_rooftop_hill_texture(symbol_id: u16) -> Texture2D {
    let path = asset_path(&format!("sprites/DefineSprite_{symbol_id}/1.png"));
    let bytes = fs::read(&path).unwrap_or_else(|err| {
        panic!(
            "could not read rooftop hill raster {}: {err}",
            path.display()
        )
    });
    let mut image = Image::from_file_with_format(&bytes, None).unwrap_or_else(|err| {
        panic!(
            "could not decode rooftop hill raster {}: {err}",
            path.display()
        )
    });
    for pixel in image.get_image_data_mut() {
        *pixel = transform_rooftop_hill_rgba(*pixel);
    }
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);
    texture
}

pub(crate) fn load_race_racer_frames(palette: RacerPalette) -> Vec<Texture2D> {
    let dir = asset_path("sprites/DefineSprite_622");
    let mut paths: Vec<_> = fs::read_dir(&dir)
        .unwrap_or_else(|err| {
            panic!(
                "could not read race-racer directory {}: {err}",
                dir.display()
            )
        })
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "png"))
        .collect();
    paths.sort_by_key(|path| {
        path.file_stem()
            .and_then(|stem| stem.to_str())
            .and_then(|stem| stem.parse::<u16>().ok())
            .unwrap_or(u16::MAX)
    });
    paths
        .iter()
        .map(|path| {
            let bytes = fs::read(path).unwrap_or_else(|err| {
                panic!("could not read race-racer frame {}: {err}", path.display())
            });
            let mut image = Image::from_file_with_format(&bytes, None).unwrap_or_else(|err| {
                panic!(
                    "could not decode race-racer frame {}: {err}",
                    path.display()
                )
            });
            for pixel in image.get_image_data_mut() {
                *pixel = palette.transform_rgba(*pixel);
            }
            let texture = Texture2D::from_image(&image);
            texture.set_filter(FilterMode::Nearest);
            texture
        })
        .collect()
}

pub(crate) fn load_world_championship_rival_frames() -> Vec<Texture2D> {
    let dir = asset_path("sprites/DefineSprite_622");
    let mut paths: Vec<_> = fs::read_dir(&dir)
        .unwrap_or_else(|err| {
            panic!(
                "could not read World Championship rival directory {}: {err}",
                dir.display()
            )
        })
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "png"))
        .collect();
    paths.sort_by_key(|path| {
        path.file_stem()
            .and_then(|stem| stem.to_str())
            .and_then(|stem| stem.parse::<u16>().ok())
            .unwrap_or(u16::MAX)
    });
    paths
        .iter()
        .map(|path| {
            let bytes = fs::read(path).unwrap_or_else(|err| {
                panic!(
                    "could not read World Championship rival frame {}: {err}",
                    path.display()
                )
            });
            let mut image = Image::from_file_with_format(&bytes, None).unwrap_or_else(|err| {
                panic!(
                    "could not decode World Championship rival frame {}: {err}",
                    path.display()
                )
            });
            for pixel in image.get_image_data_mut() {
                *pixel = world_championship_rival_filter_rgba(*pixel);
            }
            let texture = Texture2D::from_image(&image);
            texture.set_filter(FilterMode::Nearest);
            texture
        })
        .collect()
}

pub(crate) fn load_race_racer_animations() -> [Vec<Texture2D>; 4] {
    [
        RacerPalette::Green,
        RacerPalette::Pink,
        RacerPalette::Orange,
        RacerPalette::Yellow,
    ]
    .map(load_race_racer_frames)
}

pub(crate) fn load_race_terrain() -> (Texture2D, RaceTerrainMask) {
    let path = asset_path("sprites/DefineSprite_624/1.png");
    let bytes = fs::read(&path)
        .unwrap_or_else(|err| panic!("could not read race terrain {}: {err}", path.display()));
    let image = Image::from_file_with_format(&bytes, None)
        .unwrap_or_else(|err| panic!("could not decode race terrain {}: {err}", path.display()));
    let alpha = image
        .get_image_data()
        .iter()
        .map(|pixel| pixel[3])
        .collect();
    let mask = RaceTerrainMask::new(
        image.width(),
        image.height(),
        alpha,
        RACE_TERRAIN_ORIGIN_WORLD.0,
        RACE_TERRAIN_ORIGIN_WORLD.1,
    );
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);
    (texture, mask)
}

pub(crate) fn load_race_water() -> (Texture2D, RaceTerrainMask) {
    let path = asset_path("sprites/DefineSprite_626/1.png");
    let bytes = fs::read(&path)
        .unwrap_or_else(|err| panic!("could not read Rocky Cliff water {}: {err}", path.display()));
    let image = Image::from_file_with_format(&bytes, None).unwrap_or_else(|err| {
        panic!(
            "could not decode Rocky Cliff water {}: {err}",
            path.display()
        )
    });
    let alpha = image
        .get_image_data()
        .iter()
        .map(|pixel| pixel[3])
        .collect();
    let mask = RaceTerrainMask::new(
        image.width(),
        image.height(),
        alpha,
        ROCKY_WATER_ORIGIN_WORLD.0,
        ROCKY_WATER_ORIGIN_WORLD.1,
    );
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);
    (texture, mask)
}

pub(crate) fn load_world_championship_mask(
    relative: &str,
    world_origin: (f64, f64),
) -> RaceTerrainMask {
    let path = asset_path(relative);
    let bytes = fs::read(&path)
        .unwrap_or_else(|err| panic!("could not read championship mask {}: {err}", path.display()));
    let image = Image::from_file_with_format(&bytes, None).unwrap_or_else(|err| {
        panic!(
            "could not decode championship mask {}: {err}",
            path.display()
        )
    });
    let alpha = image
        .get_image_data()
        .iter()
        .map(|pixel| pixel[3])
        .collect();
    RaceTerrainMask::new(
        image.width(),
        image.height(),
        alpha,
        world_origin.0,
        world_origin.1,
    )
}

pub(crate) fn load_expert_terrain_assets() -> (Vec<Texture2D>, Vec<ExpertAlphaMask>) {
    let placements = ExpertCourse::UpTheVolcano.layout().terrain;
    let mut textures = Vec::with_capacity(placements.len());
    let mut masks = Vec::with_capacity(placements.len());
    for placement in placements {
        let path = asset_path(&format!(
            "sprites/DefineSprite_{}/1.png",
            placement.symbol_id
        ));
        let bytes = fs::read(&path).unwrap_or_else(|err| {
            panic!("could not read Expert terrain {}: {err}", path.display())
        });
        let image = Image::from_file_with_format(&bytes, None).unwrap_or_else(|err| {
            panic!("could not decode Expert terrain {}: {err}", path.display())
        });
        assert_eq!(
            (image.width(), image.height()),
            (placement.width, placement.height),
            "Expert terrain Symbol{} export bounds changed",
            placement.symbol_id
        );
        let alpha = image
            .get_image_data()
            .iter()
            .map(|pixel| pixel[3])
            .collect();
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Nearest);
        let (raster_x, raster_y) = placement.raster_origin();
        masks.push(ExpertAlphaMask::new(
            placement.symbol_id,
            image.width(),
            image.height(),
            alpha,
            raster_x,
            raster_y,
            1.0,
            1.0,
        ));
        textures.push(texture);
    }
    (textures, masks)
}
