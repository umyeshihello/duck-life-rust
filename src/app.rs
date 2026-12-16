//! Desktop application lifecycle and per-frame coordination.
mod hub_session;
mod input;
mod interactive_session;
mod race_session;
pub(super) mod race_settlement;
pub(crate) mod training_session;

use self::hub_session::FarmHubSession;
use self::interactive_session::InteractiveSession;
use self::race_session::{ChampionshipSession, RaceSession};
use self::race_settlement::{
    settle_amateur_race_result, settle_expert_race_result, settle_race_result,
    world_championship_contacts,
};
use self::training_session::{
    ActiveTraining, FlyingOutcome, RunningOutcome, SwimmingOutcome, TrainingPhysics,
    TrainingResult, TrainingSession,
};
use super::*;
use crate::platform::save_store::{FileSaveRepository, SaveRepository};

pub(super) async fn run() {
    let trace_world_championship = env::var_os("DUCK_LIFE_TRACE_WCHAMP").is_some();
    let art = NativeArt::load();
    let mut music = NativeAudio::load().await;
    let save_path = save_file_path();
    let save_repository = FileSaveRepository::new(save_path.clone());
    let mut saved = save_repository.load().unwrap_or_else(|err| {
        eprintln!(
            "Could not load save {}: {err}; starting with defaults",
            save_repository.path().display()
        );
        SavedData::default()
    });
    let mut runtime = saved.load_hub();
    let mut autosave_timer = AutosaveTimer::new();
    let mut options = RuntimeOptions::default();
    art.set_quality(options.quality);
    let mut flow = GameFlow::new();
    let mut info_screen = GameScreen::Title;
    let mut shop_info = DEFAULT_SHOP_INFO.to_owned();
    let mut settings_info = DEFAULT_SETTINGS_INFO.to_owned();
    let mut interactive_session: Option<InteractiveSession> = None;
    let mut championship: Option<ChampionshipSession> = None;
    let mut farm_hub = FarmHubSession::new();
    let mut fixed_accumulator = 0.0_f32;

    loop {
        input::handle_input(
            &mut flow,
            &mut interactive_session,
            &mut championship,
            &mut farm_hub,
            &mut runtime,
            &mut saved,
            &save_repository,
            &mut options,
            &art,
        );
        let current_screen = flow.screen();
        match current_screen {
            GameScreen::RaceTierSelection(RaceTier::WorldChampionship) => {
                if championship
                    .as_ref()
                    .is_none_or(|session| session.flow.screen() != ChampionshipScreen::Gate)
                {
                    let mut flow = WorldChampionshipFlow::new(
                        WorldChampionshipSave {
                            money: runtime.money,
                            hat5_unlock: saved.get("hat5").unwrap_or(0.0),
                            equipped_hat: runtime.hat,
                        },
                        runtime.hat_unlocks[3],
                    );
                    let unlocks = ChampionshipUnlocks {
                        colour_unlocks: runtime.colour_unlocks,
                        hat_unlocks: runtime.hat_unlocks,
                    };
                    championship = flow
                        .select_world_championship_gate(&unlocks)
                        .then_some(ChampionshipSession::new(flow));
                }
            }
            GameScreen::WorldChampionshipRace => {
                if let Some(session) = championship.as_mut()
                    && session.flow.screen() == ChampionshipScreen::Gate
                {
                    session.enter_with_skills(
                        [runtime.levels[1], runtime.levels[2], runtime.levels[3]],
                        runtime.levels[0],
                    );
                }
            }
            GameScreen::FarmHub if championship.is_some() => {
                championship = None;
            }
            _ => {}
        }
        match current_screen {
            GameScreen::RaceEvent(course)
                if matches!(
                    course,
                    RaceCourse::GreenValley
                        | RaceCourse::RockyCliff
                        | RaceCourse::ShallowLake
                        | RaceCourse::NaturalWorld
                ) =>
            {
                if interactive_session
                    .as_ref()
                    .is_none_or(|session| !session.matches_screen(current_screen))
                {
                    let random_units = [
                        macroquad::rand::gen_range(0.0_f32, 1.0_f32) as f64,
                        macroquad::rand::gen_range(0.0_f32, 1.0_f32) as f64,
                        macroquad::rand::gen_range(0.0_f32, 1.0_f32) as f64,
                    ];
                    interactive_session = RaceSimulation::for_course(
                        course,
                        [runtime.levels[1], runtime.levels[2], runtime.levels[3]],
                        random_units,
                    )
                    .map(|race| InteractiveSession::Race(RaceSession::CourseActive(race)));
                }
            }
            GameScreen::RaceEvent(_) => interactive_session = None,
            GameScreen::AmateurRaceEvent(event) => {
                if interactive_session
                    .as_ref()
                    .is_none_or(|session| !session.matches_screen(current_screen))
                {
                    let random_units = [
                        macroquad::rand::gen_range(0.0_f32, 1.0_f32) as f64,
                        macroquad::rand::gen_range(0.0_f32, 1.0_f32) as f64,
                        macroquad::rand::gen_range(0.0_f32, 1.0_f32) as f64,
                    ];
                    interactive_session = Some(InteractiveSession::Race(
                        RaceSession::AmateurActive(AmateurRace::new(
                            event,
                            [runtime.levels[1], runtime.levels[2], runtime.levels[3]],
                            random_units,
                        )),
                    ));
                }
            }
            GameScreen::ExpertRaceEvent(course) => {
                if interactive_session
                    .as_ref()
                    .is_none_or(|session| !session.matches_screen(current_screen))
                {
                    let random_units = [
                        macroquad::rand::gen_range(0.0_f32, 1.0_f32) as f64,
                        macroquad::rand::gen_range(0.0_f32, 1.0_f32) as f64,
                        macroquad::rand::gen_range(0.0_f32, 1.0_f32) as f64,
                    ];
                    interactive_session = Some(InteractiveSession::Race(
                        RaceSession::ExpertActive(ExpertRace::new(
                            course,
                            [runtime.levels[1], runtime.levels[2], runtime.levels[3]],
                            random_units,
                        )),
                    ));
                }
            }
            GameScreen::RaceResults(_)
            | GameScreen::AmateurRaceResults(_)
            | GameScreen::ExpertRaceResults(_) => {
                if interactive_session
                    .as_ref()
                    .is_none_or(|session| !session.matches_screen(current_screen))
                {
                    interactive_session = None;
                }
            }
            GameScreen::TrainingInstructions(_)
            | GameScreen::TrainingActive(_)
            | GameScreen::TrainingResults(_) => {
                if interactive_session
                    .as_ref()
                    .is_some_and(|session| !session.matches_screen(current_screen))
                {
                    interactive_session = None;
                }
            }
            _ => interactive_session = None,
        }
        if current_screen != info_screen {
            match current_screen {
                GameScreen::Shop => shop_info = DEFAULT_SHOP_INFO.to_owned(),
                GameScreen::Settings => settings_info = DEFAULT_SETTINGS_INFO.to_owned(),
                _ => {}
            }
            if current_screen == GameScreen::FarmHub {
                farm_hub.reset_for_timeline_entry();
            }
            info_screen = current_screen;
        }
        let (hover_x, hover_y) = mouse_position();
        match current_screen {
            GameScreen::Shop => {
                if let Some(info) = shop_hover_info_at(hover_x, hover_y, &runtime) {
                    shop_info = info.to_owned();
                }
            }
            GameScreen::Settings => {
                if let Some(info) = settings_hover_info_at(hover_x, hover_y) {
                    settings_info = info.to_owned();
                }
            }
            _ => {}
        }
        music.update(current_screen, options.music_enabled);
        fixed_accumulator += get_frame_time().min(0.25);
        while fixed_accumulator >= TICK_SECONDS {
            fixed_accumulator -= TICK_SECONDS;
            let start_flight = interactive_session
                .as_mut()
                .and_then(InteractiveSession::training_mut)
                .is_some_and(TrainingSession::tick_start_transition);
            if start_flight {
                if flow.apply(Action::Begin) {
                    interactive_session =
                        Some(InteractiveSession::Training(TrainingSession::Active(
                            ActiveTraining::new(TrainingKind::Flying, &runtime),
                        )));
                } else {
                    interactive_session = None;
                }
            }
            let championship_event = if flow.screen() == GameScreen::WorldChampionshipRace {
                if let Some(session) = championship.as_mut() {
                    let contacts = session.flow.race().map(|race| {
                        world_championship_contacts(
                            race,
                            &art.world_championship_ground_mask,
                            &art.world_championship_water_masks,
                            &art.world_championship_ramp_mask,
                        )
                    });
                    let event = contacts.map_or(RaceTickEvent::Stopped, |contacts| {
                        session.flow.tick_race(contacts)
                    });
                    if let Some(player_x) = session
                        .flow
                        .race()
                        .and_then(|race| race.racer(ChampionshipEntrant::Player))
                        .map(|racer| racer.world_position().0)
                    {
                        session.follow_player(player_x);
                    }
                    if trace_world_championship
                        && let Some(race) = session.flow.race()
                        && let Some(player) = race.racer(ChampionshipEntrant::Player)
                    {
                        let unix_time = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_secs_f64();
                        eprintln!(
                            "WCHAMP_TRACE time={unix_time:.6} countdown={} go={} camera={:.4} player={:.4}",
                            race.countdown_frame(),
                            race.go(),
                            session.camera_x,
                            player.world_position().0,
                        );
                    }
                    event
                } else {
                    RaceTickEvent::Stopped
                }
            } else {
                RaceTickEvent::Stopped
            };
            match championship_event {
                RaceTickEvent::ResultsReady => {
                    flow.apply(Action::FinishWorldChampionship);
                }
                RaceTickEvent::RaceOver => {
                    flow.apply(Action::TimeoutWorldChampionship);
                }
                RaceTickEvent::Countdown
                | RaceTickEvent::Go
                | RaceTickEvent::Racing
                | RaceTickEvent::Stopped => {}
            }
            let race_completion = if let Some(RaceSession::CourseActive(race)) = interactive_session
                .as_mut()
                .and_then(InteractiveSession::race_mut)
            {
                race.tick_with_terrain_and_water(&art.race_terrain_mask, &art.race_water_mask);
                race.finished().then_some(race.course())
            } else {
                None
            };
            if let Some(course) = race_completion {
                let settlement = interactive_session
                    .as_mut()
                    .and_then(InteractiveSession::race_mut)
                    .and_then(|session| match session {
                        RaceSession::CourseActive(race) => {
                            settle_race_result(race, &mut runtime, &mut saved)
                        }
                        _ => None,
                    });
                if let Some(settlement) = settlement {
                    if settlement.flush_to_file
                        && let Err(err) = save_repository.flush(&saved)
                    {
                        eprintln!(
                            "Could not flush race prize save {}: {err}",
                            save_repository.path().display()
                        );
                    }
                    interactive_session = Some(InteractiveSession::Race(
                        RaceSession::CourseResults(settlement.view),
                    ));
                    flow.apply(Action::FinishRace(course));
                } else {
                    eprintln!("Could not settle race result for {course:?}");
                }
            }

            let amateur_completion = interactive_session
                .as_mut()
                .and_then(InteractiveSession::race_mut)
                .and_then(|session| match session {
                    RaceSession::AmateurActive(race) => {
                        let event = race.event();
                        let poses = std::array::from_fn(|index| {
                            let racer = &race.racers()[index];
                            AmateurContactPose {
                                x: racer.world_x,
                                y: racer.world_y,
                                scale: racer.scale,
                                animation_frame: racer.animation_frame,
                                mode: racer.mode,
                            }
                        });
                        let contacts = amateur_scene_contacts(event, poses);
                        race.tick_with_contacts(contacts.frame);
                        let finish_poses = std::array::from_fn(|index| {
                            let racer = &race.racers()[index];
                            AmateurContactPose {
                                x: racer.world_x,
                                y: racer.world_y,
                                scale: racer.scale,
                                animation_frame: racer.animation_frame,
                                mode: racer.mode,
                            }
                        });
                        let finish_contacts = amateur_scene_contacts(event, finish_poses);
                        race.observe_finish_frame(finish_contacts.finish_overlaps_by_roster);
                        race.finished().then_some(event)
                    }
                    _ => None,
                });
            if let Some(event) = amateur_completion {
                let settlement = interactive_session
                    .as_mut()
                    .and_then(InteractiveSession::race_mut)
                    .and_then(|session| match session {
                        RaceSession::AmateurActive(race) => {
                            settle_amateur_race_result(race, &mut runtime, &mut saved)
                        }
                        _ => None,
                    });
                if let Some(settlement) = settlement {
                    if settlement.flush_to_file
                        && let Err(err) = save_repository.flush(&saved)
                    {
                        eprintln!(
                            "Could not flush Amateur race unlock save {}: {err}",
                            save_repository.path().display()
                        );
                    }
                    interactive_session = Some(InteractiveSession::Race(
                        RaceSession::AmateurResults(settlement.view),
                    ));
                    flow.apply(Action::FinishAmateurRace(event));
                } else {
                    eprintln!("Could not settle Amateur race result for {event:?}");
                }
            }

            if let Some(RaceSession::ExpertActive(race)) = interactive_session
                .as_mut()
                .and_then(InteractiveSession::race_mut)
            {
                race.tick_with_terrain(&art.expert_terrain_masks);
            }
            if interactive_session
                .as_mut()
                .and_then(InteractiveSession::race_mut)
                .is_some_and(|session| {
                    matches!(session, RaceSession::ExpertActive(race) if race.root_transition() == Some(9))
                })
            {
                flow.apply(Action::ExitRace);
                interactive_session = None;
            }
            let expert_completion = interactive_session
                .as_ref()
                .and_then(InteractiveSession::race)
                .and_then(|session| match session {
                    RaceSession::ExpertActive(race) => race.finished().then_some(race.course()),
                    _ => None,
                });
            if let Some(course) = expert_completion {
                let settlement = interactive_session
                    .as_mut()
                    .and_then(InteractiveSession::race_mut)
                    .and_then(|session| match session {
                        RaceSession::ExpertActive(race) => {
                            settle_expert_race_result(race, &mut runtime, &mut saved)
                        }
                        _ => None,
                    });
                if let Some(settlement) = settlement {
                    if settlement.flush_to_file
                        && let Err(err) = save_repository.flush(&saved)
                    {
                        eprintln!(
                            "Could not flush Expert race unlock save {}: {err}",
                            save_repository.path().display()
                        );
                    }
                    interactive_session = Some(InteractiveSession::Race(
                        RaceSession::ExpertResults(settlement.view),
                    ));
                    flow.apply(Action::FinishExpertRace(course));
                } else {
                    eprintln!("Could not settle Expert race result for {course:?}");
                }
            }

            let finished_training = if matches!(flow.screen(), GameScreen::TrainingActive(_)) {
                match interactive_session
                    .as_mut()
                    .and_then(InteractiveSession::training_mut)
                {
                    Some(TrainingSession::Active(session)) => {
                        if session.tick(&music, &runtime) {
                            Some(match &session.physics {
                                TrainingPhysics::Flying(state) => {
                                    let distance = state.dist;
                                    let collected_coins = session.collected_coins();
                                    runtime.settle_flying(distance, collected_coins);
                                    TrainingResult::Flying(FlyingOutcome {
                                        distance: distance.round().max(0.0) as u64,
                                        experience: flying_xp(distance),
                                        collected_coins,
                                        total_coins: runtime.money.round().max(0.0) as u64,
                                        fly_level: runtime.levels[2],
                                    })
                                }
                                TrainingPhysics::Running(scene) => {
                                    let distance = scene.chick.dist;
                                    let collected_coins = scene.collected_coins;
                                    runtime.settle_running(distance, collected_coins);
                                    TrainingResult::Running(RunningOutcome {
                                        distance: distance.round().max(0.0) as u64,
                                        experience: running_xp(distance),
                                        collected_coins,
                                        total_coins: runtime.money.round().max(0.0) as u64,
                                        run_level: runtime.levels[1],
                                    })
                                }
                                TrainingPhysics::Swimming(scene) => {
                                    let distance = scene.distance;
                                    let collected_coins = scene.collected_coins;
                                    runtime.settle_swimming(distance, collected_coins);
                                    TrainingResult::Swimming(SwimmingOutcome {
                                        distance: distance.round().max(0.0) as u64,
                                        experience: swimming_xp(distance),
                                        collected_coins,
                                        total_coins: runtime.money.round().max(0.0) as u64,
                                        swim_level: runtime.levels[3],
                                    })
                                }
                            })
                        } else {
                            None
                        }
                    }
                    _ => None,
                }
            } else {
                None
            };
            if let Some(result) = finished_training {
                interactive_session = Some(InteractiveSession::Training(TrainingSession::Results(
                    result,
                )));
                flow.apply(Action::FinishTraining);
            }

            if flow.screen() == GameScreen::FarmHub {
                let (mouse_x, mouse_y) = mouse_position();
                let mouse_x = f64::from(mouse_x);
                let mouse_y = f64::from(mouse_y);
                let random_value = if farm_hub.random_gate_open(mouse_x) {
                    (macroquad::rand::gen_range(0.0_f32, 1.0_f32) * 40.0).round() as u8
                } else {
                    0
                };
                farm_hub.tick_with_random(mouse_x, mouse_y, &mut runtime, random_value);
            }

            if !matches!(flow.screen(), GameScreen::Title | GameScreen::Story { .. }) {
                runtime.clamp_hub_levels();
                if autosave_timer.tick() {
                    saved.autosave(&runtime);
                    if let Err(err) = save_repository.flush(&saved) {
                        eprintln!(
                            "Could not flush save {}: {err}",
                            save_repository.path().display()
                        );
                    }
                }
            }
        }

        clear_background(BLACK);
        match (flow.screen(), interactive_session.as_ref()) {
            (GameScreen::FarmHub, _) => art.draw_hub(&runtime, farm_hub.feeding()),
            (GameScreen::Shop, _) => art.draw_shop(&runtime, &shop_info),
            (GameScreen::Settings, _) => art.draw_settings(options, &settings_info),
            (GameScreen::Stats, _) => art.draw_stats(&runtime),
            (GameScreen::RaceSelection, _) => art.draw_race_progress_screen(21, &runtime),
            (GameScreen::RaceTierSelection(tier), _) => art.draw_race_progress_screen(
                GameScreen::RaceTierSelection(tier).timeline_frame(),
                &runtime,
            ),
            (GameScreen::TrainingInstructions(TrainingKind::Flying), _) => {
                if let Some(frame) = interactive_session
                    .as_ref()
                    .and_then(InteractiveSession::training)
                    .and_then(TrainingSession::flying_start_frame)
                {
                    art.draw_flying_start_transition(frame);
                } else {
                    art.draw_timeline(12);
                }
            }
            (
                GameScreen::TrainingActive(_),
                Some(InteractiveSession::Training(TrainingSession::Active(session))),
            ) => art.draw_training(session, &runtime),
            (
                GameScreen::TrainingResults(TrainingKind::Flying),
                Some(InteractiveSession::Training(TrainingSession::Results(
                    TrainingResult::Flying(outcome),
                ))),
            ) => art.draw_flying_result(*outcome),
            (GameScreen::TrainingResults(TrainingKind::Flying), _) => art.draw_timeline(14),
            (
                GameScreen::TrainingResults(TrainingKind::Running),
                Some(InteractiveSession::Training(TrainingSession::Results(
                    TrainingResult::Running(outcome),
                ))),
            ) => art.draw_running_result(*outcome),
            (GameScreen::TrainingResults(TrainingKind::Running), _) => art.draw_timeline(17),
            (
                GameScreen::TrainingResults(TrainingKind::Swimming),
                Some(InteractiveSession::Training(TrainingSession::Results(
                    TrainingResult::Swimming(outcome),
                ))),
            ) => art.draw_swimming_result(*outcome),
            (GameScreen::TrainingResults(TrainingKind::Swimming), _) => art.draw_timeline(20),
            (GameScreen::RaceEvent(course), _) => {
                if let Some(RaceSession::CourseActive(race)) = interactive_session
                    .as_ref()
                    .and_then(InteractiveSession::race)
                    && race.course() == course
                {
                    art.draw_race_scene(race);
                } else {
                    art.draw_timeline(current_screen.timeline_frame());
                }
            }
            (GameScreen::AmateurRaceEvent(event), _) => {
                if let Some(RaceSession::AmateurActive(race)) = interactive_session
                    .as_ref()
                    .and_then(InteractiveSession::race)
                    && race.event() == event
                {
                    art.draw_amateur_scene(race);
                } else {
                    art.draw_timeline(current_screen.timeline_frame());
                }
            }
            (GameScreen::ExpertRaceEvent(course), _) => {
                if let Some(RaceSession::ExpertActive(race)) = interactive_session
                    .as_ref()
                    .and_then(InteractiveSession::race)
                    && race.course() == course
                {
                    art.draw_expert_scene(race);
                } else {
                    art.draw_timeline(current_screen.timeline_frame());
                }
            }
            (GameScreen::WorldChampionshipRace, _) => {
                if let Some(session) = championship.as_ref()
                    && let Some(race) = session.flow.race()
                {
                    art.draw_world_championship_scene(race, session.camera_x);
                } else {
                    art.draw_timeline(52);
                }
            }
            (GameScreen::WorldChampionshipResults, _) => {
                if let Some(result) = championship
                    .as_ref()
                    .and_then(|session| session.flow.result())
                {
                    art.draw_world_championship_results(result);
                } else {
                    art.draw_timeline(53);
                }
            }
            (GameScreen::RaceResults(course), _) => {
                if let Some(RaceSession::CourseResults(result)) = interactive_session
                    .as_ref()
                    .and_then(InteractiveSession::race)
                    && result.course == course
                {
                    art.draw_race_results(result);
                } else {
                    art.draw_timeline(flow.screen().timeline_frame());
                }
            }
            (GameScreen::AmateurRaceResults(event), _) => {
                if let Some(RaceSession::AmateurResults(result)) = interactive_session
                    .as_ref()
                    .and_then(InteractiveSession::race)
                    && result.event == event
                {
                    art.draw_amateur_results(result);
                } else {
                    art.draw_timeline(flow.screen().timeline_frame());
                }
            }
            (GameScreen::ExpertRaceResults(course), _) => {
                if let Some(RaceSession::ExpertResults(result)) = interactive_session
                    .as_ref()
                    .and_then(InteractiveSession::race)
                    && result.course == course
                {
                    art.draw_expert_results(result);
                } else {
                    art.draw_timeline(flow.screen().timeline_frame());
                }
            }
            (screen, _) => art.draw_timeline(screen.timeline_frame()),
        }
        next_frame().await;
    }
}
