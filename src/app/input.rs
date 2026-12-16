use super::*;

pub(super) fn handle_input(
    flow: &mut GameFlow,
    interactive_session: &mut Option<InteractiveSession>,
    championship: &mut Option<ChampionshipSession>,
    farm_hub: &mut FarmHubSession,
    runtime: &mut RuntimeData,
    saved: &mut SavedData,
    save_repository: &impl SaveRepository,
    options: &mut RuntimeOptions,
    art: &NativeArt,
) {
    if is_key_pressed(KeyCode::Escape) {
        match flow.screen() {
            GameScreen::Shop
            | GameScreen::Settings
            | GameScreen::Stats
            | GameScreen::RaceSelection
            | GameScreen::RaceTierSelection(_)
            | GameScreen::RaceEvent(_)
            | GameScreen::AmateurRaceEvent(_)
            | GameScreen::ExpertRaceEvent(_)
            | GameScreen::WorldChampionshipRace
            | GameScreen::WorldChampionshipRaceOver => {
                flow.apply(Action::ExitRace);
            }
            GameScreen::RaceResults(_)
            | GameScreen::AmateurRaceResults(_)
            | GameScreen::ExpertRaceResults(_)
            | GameScreen::WorldChampionshipResults => {
                flow.apply(Action::ExitRace);
            }
            GameScreen::TrainingInstructions(_) => {
                flow.apply(Action::Back);
            }
            _ => {}
        }
    }

    let (mouse_x, mouse_y) = mouse_position();
    let click = is_mouse_button_pressed(MouseButton::Left);
    let space = is_key_pressed(KeyCode::Space);
    let screen = flow.screen();
    if screen == GameScreen::FarmHub {
        if is_mouse_button_released(MouseButton::Left) {
            farm_hub.release();
        }
        if click
            && farm_hub
                .press_at(f64::from(mouse_x), f64::from(mouse_y), runtime)
                .is_some()
        {
            return;
        }
    }
    if screen == GameScreen::Settings && click {
        match settings_action_at(mouse_x, mouse_y) {
            Some(SettingsAction::QualityHigh) => options.quality = Quality::High,
            Some(SettingsAction::QualityMedium) => options.quality = Quality::Medium,
            Some(SettingsAction::QualityLow) => options.quality = Quality::Low,
            Some(SettingsAction::MusicOn) => options.music_enabled = true,
            Some(SettingsAction::MusicOff) => options.music_enabled = false,
            Some(SettingsAction::ClearData) => {
                saved.reset();
                *runtime = RuntimeData::default();
                if let Err(err) = save_repository.flush(saved) {
                    eprintln!(
                        "Could not clear save {}: {err}",
                        save_repository.path().display()
                    );
                }
            }
            Some(SettingsAction::Back) => {
                flow.apply(Action::Back);
                *interactive_session = None;
            }
            None => {}
        }
        art.set_quality(options.quality);
        return;
    }
    if screen == GameScreen::Shop && click {
        if mouse_x >= 10.0 && mouse_x <= 195.0 && mouse_y >= 420.0 && mouse_y <= 470.0 {
            flow.apply(Action::Back);
            *interactive_session = None;
        } else if mouse_x >= 320.0 && mouse_x <= 470.0 && mouse_y >= 420.0 && mouse_y <= 470.0 {
            runtime.shop_action(duck_life_desktop::save_data::ShopItem::ResetHat);
        } else if mouse_x >= 480.0 && mouse_x <= 630.0 && mouse_y >= 420.0 && mouse_y <= 470.0 {
            runtime.shop_action(duck_life_desktop::save_data::ShopItem::ResetColour);
        } else if let Some(item) = shop_item_at(mouse_x, mouse_y) {
            runtime.shop_action(item);
        }
        return;
    }
    let action = match screen {
        GameScreen::Title if space || (click && mouse_x > 280.0 && mouse_y > 220.0) => {
            Some(Action::Play)
        }
        GameScreen::Story { .. } if space => Some(Action::NextStory),
        GameScreen::Story { .. } if click && mouse_y > 435.0 && mouse_x < 180.0 => {
            Some(Action::SkipStory)
        }
        GameScreen::Story { .. } if click => Some(Action::NextStory),
        GameScreen::FarmHub if click => hub_action_at(mouse_x, mouse_y),
        GameScreen::TrainingInstructions(TrainingKind::Flying) => {
            let starting = interactive_session
                .as_ref()
                .and_then(InteractiveSession::training)
                .is_some_and(|session| matches!(session, TrainingSession::StartingFlying(_)));
            if space && !starting {
                *interactive_session = Some(InteractiveSession::Training(
                    TrainingSession::starting_flying(),
                ));
            }
            None
        }
        GameScreen::TrainingInstructions(_) => training_instruction_action(space),
        GameScreen::TrainingResults(_) if space => Some(Action::RetryTraining),
        GameScreen::TrainingResults(_) if click => training_result_action_at(mouse_x, mouse_y),
        GameScreen::Shop | GameScreen::Settings | GameScreen::Stats if click && mouse_x < 80.0 => {
            Some(Action::Back)
        }
        GameScreen::RaceSelection if click => race_selection_action_at(mouse_x, mouse_y, runtime),
        GameScreen::RaceTierSelection(RaceTier::WorldChampionship) if click => {
            world_championship_gate_action_at(mouse_x, mouse_y)
        }
        GameScreen::RaceTierSelection(tier) if click => {
            race_tier_selection_action_at(tier, mouse_x, mouse_y)
        }
        GameScreen::RaceEvent(course) if click => {
            race_event_action_at_for_course(course, mouse_x, mouse_y)
        }
        GameScreen::AmateurRaceEvent(_) if click => race_event_action_at(mouse_x, mouse_y),
        GameScreen::ExpertRaceEvent(_) if click => race_event_action_at(mouse_x, mouse_y),
        GameScreen::WorldChampionshipRace if click => {
            world_championship_event_action_at(mouse_x, mouse_y)
        }
        GameScreen::WorldChampionshipResults if click => {
            world_championship_results_action_at(mouse_x, mouse_y)
        }
        GameScreen::WorldChampionshipGameFinished if click => {
            world_championship_finished_action_at(mouse_x, mouse_y)
        }
        GameScreen::WorldChampionshipCrownUnlocked if click => {
            world_championship_crown_action_at(mouse_x, mouse_y)
        }
        GameScreen::WorldChampionshipRaceOver if click => {
            world_championship_timeout_action_at(mouse_x, mouse_y)
        }
        GameScreen::RaceResults(_)
        | GameScreen::AmateurRaceResults(_)
        | GameScreen::ExpertRaceResults(_)
            if click =>
        {
            race_results_action_at(mouse_x, mouse_y)
        }
        _ => None,
    };

    if let Some(action) = action {
        match action {
            Action::StartWorldChampionship => {
                if flow.apply(action) {
                    let started = championship.as_mut().is_some_and(|session| {
                        session.enter_with_skills(
                            [runtime.levels[1], runtime.levels[2], runtime.levels[3]],
                            runtime.levels[0],
                        )
                    });
                    if !started {
                        flow.apply(Action::ExitRace);
                    }
                }
            }
            Action::ContinueWorldChampionship => {
                let pressed = championship
                    .as_mut()
                    .is_some_and(|session| session.flow.press_result_button());
                if pressed {
                    match championship.as_ref().map(|session| session.flow.screen()) {
                        Some(ChampionshipScreen::GameFinished) => {
                            flow.apply(Action::ContinueWorldChampionship);
                        }
                        Some(ChampionshipScreen::FarmHub) => {
                            flow.apply(Action::ExitRace);
                        }
                        _ => {}
                    }
                }
            }
            Action::AdvanceWorldChampionship => {
                let advanced = championship
                    .as_mut()
                    .is_some_and(|session| session.flow.advance_game_finished());
                if advanced {
                    saved.unlock_world_championship_crown(runtime);
                    if let Err(err) = save_repository.flush(saved) {
                        eprintln!(
                            "Could not flush World Championship crown save {}: {err}",
                            save_repository.path().display()
                        );
                    }
                    flow.apply(Action::AdvanceWorldChampionship);
                }
            }
            Action::LeaveWorldChampionship { equip_crown } => {
                let left = championship
                    .as_mut()
                    .is_some_and(|session| session.flow.leave_crown_unlocked(equip_crown));
                if left {
                    if equip_crown {
                        runtime.hat = 5.0;
                    }
                    flow.apply(action);
                }
            }
            Action::Back => {
                if screen == GameScreen::RaceTierSelection(RaceTier::WorldChampionship) {
                    if let Some(session) = championship.as_mut() {
                        session.flow.exit_to_farm_hub();
                    }
                }
                if flow.apply(action) && flow.screen() == GameScreen::FarmHub {
                    *interactive_session = None;
                }
            }
            Action::ExitRace => {
                if let Some(session) = championship.as_mut() {
                    session.flow.exit_to_farm_hub();
                }
                if flow.apply(action) && flow.screen() == GameScreen::FarmHub {
                    *interactive_session = None;
                }
            }
            _ => {
                if flow.apply(action) {
                    match flow.screen() {
                        GameScreen::TrainingActive(kind) => {
                            *interactive_session = Some(InteractiveSession::Training(
                                TrainingSession::Active(ActiveTraining::new(kind, runtime)),
                            ));
                        }
                        GameScreen::FarmHub => *interactive_session = None,
                        _ => {}
                    }
                }
            }
        }
    }
}
