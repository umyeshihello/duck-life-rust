use duck_life_desktop::{
    game_flow::GameScreen,
    music::{MusicTrack, music_track_for_screen},
};
use macroquad::audio::{self, PlaySoundParams, Sound};

/// Macroquad-backed sound adapter. Music selection remains a pure domain policy
/// in `music`; this type owns only loaded platform resources and playback state.
pub(crate) struct NativeAudio {
    hub: Sound,
    training_menu: Sound,
    training: Sound,
    coin: Sound,
    active_track: Option<MusicTrack>,
}

impl NativeAudio {
    pub(crate) async fn load() -> Self {
        let hub_bytes = crate::platform::paths::read_asset(&crate::platform::paths::asset_path("sounds/79.ogg"))
            .expect("missing converted hub music sound 79");
        let menu_bytes = crate::platform::paths::read_asset(&crate::platform::paths::asset_path("sounds/76.ogg"))
            .expect("missing converted training setup sound 76");
        let training_bytes = crate::platform::paths::read_asset(&crate::platform::paths::asset_path("sounds/77.ogg"))
            .expect("missing converted training music sound 77");
        let coin_bytes = crate::platform::paths::read_asset(&crate::platform::paths::asset_path("sounds/473.ogg"))
            .expect("missing converted coin sound 473");
        let hub = audio::load_sound_from_bytes(&hub_bytes)
            .await
            .expect("could not decode hub music sound 79");
        let training_menu = audio::load_sound_from_bytes(&menu_bytes)
            .await
            .expect("could not decode training setup sound 76");
        let training = audio::load_sound_from_bytes(&training_bytes)
            .await
            .expect("could not decode training music sound 77");
        let coin = audio::load_sound_from_bytes(&coin_bytes)
            .await
            .expect("could not decode coin sound 473");
        Self {
            hub,
            training_menu,
            training,
            coin,
            active_track: None,
        }
    }

    fn sound(&self, track: MusicTrack) -> &Sound {
        match track {
            MusicTrack::Hub => &self.hub,
            MusicTrack::TrainingMenu => &self.training_menu,
            MusicTrack::Training => &self.training,
        }
    }

    pub(crate) fn play_coin(&self) {
        if self.active_track.is_some() {
            audio::play_sound_once(&self.coin);
        }
    }

    pub(crate) fn update(&mut self, screen: GameScreen, enabled: bool) {
        let requested = music_track_for_screen(screen, enabled);
        if requested == self.active_track {
            return;
        }
        if let Some(previous) = self.active_track {
            audio::stop_sound(self.sound(previous));
        }
        self.active_track = requested;
        if let Some(track) = requested {
            audio::play_sound(
                self.sound(track),
                PlaySoundParams {
                    looped: true,
                    volume: 0.35,
                },
            );
        }
    }
}
