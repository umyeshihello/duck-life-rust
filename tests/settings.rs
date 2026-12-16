use duck_life_desktop::game_flow::{SettingsAction, settings_action_at, settings_hover_info_at};

#[test]
fn settings_hitboxes_match_quality_music_clear_and_menu_controls() {
    assert_eq!(
        settings_action_at(70.0, 215.0),
        Some(SettingsAction::QualityHigh)
    );
    assert_eq!(
        settings_action_at(175.0, 215.0),
        Some(SettingsAction::QualityMedium)
    );
    assert_eq!(
        settings_action_at(265.0, 215.0),
        Some(SettingsAction::QualityLow)
    );
    assert_eq!(
        settings_action_at(390.0, 215.0),
        Some(SettingsAction::MusicOn)
    );
    assert_eq!(
        settings_action_at(550.0, 215.0),
        Some(SettingsAction::MusicOff)
    );
    assert_eq!(
        settings_action_at(160.0, 355.0),
        Some(SettingsAction::ClearData)
    );
    assert_eq!(settings_action_at(100.0, 445.0), Some(SettingsAction::Back));
    assert_eq!(settings_action_at(400.0, 300.0), None);
}

#[test]
fn settings_hover_text_matches_source_quality_audio_reset_and_menu_messages() {
    assert_eq!(
        settings_hover_info_at(70.0, 215.0),
        Some(
            "If you have a fairly new computer, keep it on high quality. It should be able to handle it"
        )
    );
    assert_eq!(
        settings_hover_info_at(175.0, 215.0),
        Some(
            "Medium quality has slightly worse graphics than high quality, but is a lot faster on older or slower computers"
        )
    );
    assert_eq!(
        settings_hover_info_at(550.0, 215.0),
        Some("Turns game music off")
    );
    assert_eq!(
        settings_hover_info_at(160.0, 355.0),
        Some(
            "WARNING - If you press this button, you will lose ALL data. Everything in the shop will be locked again, you will lose all of your money, and your duck will go back to level 0 in all skills"
        )
    );
    assert_eq!(
        settings_hover_info_at(100.0, 445.0),
        Some("Back to the main menu")
    );
}
