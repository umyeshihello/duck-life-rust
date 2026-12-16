#[cfg(test)]
use crate::platform::assets::load_world_championship_mask;
use duck_life_desktop::{
    game_flow::RaceCourse,
    race::{
        RaceRacerId, RaceResultText, RaceSimulation, RaceTerrainMask, race_colour_prize,
        race_result_text,
    },
    race_amateur::{
        AmateurEvent, AmateurRace, AmateurRacerId, AmateurResult, settle_amateur_result,
    },
    race_expert::{ExpertCourse, ExpertProgress, ExpertRace, ExpertRacerId, ExpertResultText},
    race_world_championship::{
        ChampionshipEntrant, RaceContacts, WORLD_CHAMPIONSHIP_FINISH_X,
        WORLD_CHAMPIONSHIP_JUMP_SENSOR_INSTANCE_ORIGIN,
        WORLD_CHAMPIONSHIP_JUMP_SENSOR_LOCAL_BOUNDS, WORLD_CHAMPIONSHIP_JUMP_SENSOR_SCALE_X,
        WorldChampionshipRace,
    },
    save_data::{RuntimeData, SavedData},
};

#[derive(Debug, Clone)]
pub(crate) struct RaceResultView {
    pub(crate) course: RaceCourse,
    pub(crate) text: RaceResultText,
    pub(crate) placements: [RaceRacerId; 4],
}

#[derive(Debug, Clone)]
pub(crate) struct AmateurRaceResultView {
    pub(crate) event: AmateurEvent,
    pub(crate) result: AmateurResult,
    pub(crate) placements: [AmateurRacerId; 4],
}

#[derive(Debug, Clone)]
pub(crate) struct ExpertRaceResultView {
    pub(crate) course: ExpertCourse,
    pub(crate) result: ExpertResultText,
    pub(crate) placements: [ExpertRacerId; 4],
}

fn world_championship_jump_sensor_overlap(world_position: (f64, f64)) -> bool {
    // Sprite 602 is a bounding-box hitTest in frame 52, using its source
    // PlaceObject transform and Shape601 bounds rather than pixel alpha.
    const RACER_HALF_WIDTH: f64 = 151.0 / 2.0;
    const RACER_HALF_HEIGHT: f64 = 105.0 / 2.0;
    let (instance_x, instance_y) = WORLD_CHAMPIONSHIP_JUMP_SENSOR_INSTANCE_ORIGIN;
    let (local_left, local_top, local_right, local_bottom) =
        WORLD_CHAMPIONSHIP_JUMP_SENSOR_LOCAL_BOUNDS;
    let sensor_left = instance_x + local_left * WORLD_CHAMPIONSHIP_JUMP_SENSOR_SCALE_X;
    let sensor_right = instance_x + local_right * WORLD_CHAMPIONSHIP_JUMP_SENSOR_SCALE_X;
    let sensor_top = instance_y + local_top;
    let sensor_bottom = instance_y + local_bottom;
    let (x, y) = world_position;
    x + RACER_HALF_WIDTH >= sensor_left
        && x - RACER_HALF_WIDTH <= sensor_right
        && y + RACER_HALF_HEIGHT >= sensor_top
        && y - RACER_HALF_HEIGHT <= sensor_bottom
}

fn world_championship_finish_overlap(world_position: (f64, f64)) -> bool {
    // Sprite 628's source local Shape627 bounds are x[-51.5,51.5],
    // y[-720,63.65], placed at (5122,388) with 0.539993 scale.
    const FINISH_SCALE: f64 = 0.5399932861328125;
    const FINISH_LEFT: f64 = WORLD_CHAMPIONSHIP_FINISH_X - 51.5 * FINISH_SCALE;
    const FINISH_TOP: f64 = 388.0 - 720.0 * FINISH_SCALE;
    const FINISH_WIDTH: f64 = 103.0 * FINISH_SCALE;
    const FINISH_HEIGHT: f64 = 783.65 * FINISH_SCALE;
    const RACER_HALF_WIDTH: f64 = 151.0 / 2.0;
    const RACER_HALF_HEIGHT: f64 = 105.0 / 2.0;
    let (x, y) = world_position;
    x + RACER_HALF_WIDTH >= FINISH_LEFT
        && x - RACER_HALF_WIDTH <= FINISH_LEFT + FINISH_WIDTH
        && y + RACER_HALF_HEIGHT >= FINISH_TOP
        && y - RACER_HALF_HEIGHT <= FINISH_TOP + FINISH_HEIGHT
}

fn championship_mask_overlaps_racer(mask: &RaceTerrainMask, x: f64, y: f64) -> bool {
    const HALF_WIDTH: f64 = 151.0 / 2.0;
    const HALF_HEIGHT: f64 = 105.0 / 2.0;
    [-HALF_WIDTH, 0.0, HALF_WIDTH].into_iter().any(|dx| {
        [-HALF_HEIGHT, 0.0, HALF_HEIGHT]
            .into_iter()
            .any(|dy| mask.hit_test(x + dx, y + dy))
    })
}

pub(super) fn world_championship_contacts(
    race: &WorldChampionshipRace,
    ground: &RaceTerrainMask,
    waters: &[RaceTerrainMask; 2],
    ramp: &RaceTerrainMask,
) -> [RaceContacts; 2] {
    [ChampionshipEntrant::Player, ChampionshipEntrant::Rival].map(|entrant| {
        let racer = race
            .racer(entrant)
            .expect("the World Championship always has two racers");
        let (x, y) = racer.world_position();
        let mut ground_correction_pixels = 0_u16;
        while ground_correction_pixels < 1024
            && ground.hit_test(x, y + 25.0 - f64::from(ground_correction_pixels))
        {
            ground_correction_pixels += 1;
        }
        RaceContacts {
            jump_sensor: world_championship_jump_sensor_overlap((x, y)),
            jump_ramp: championship_mask_overlaps_racer(ramp, x, y),
            water_hit: waters.iter().any(|water| water.hit_test(x, y)),
            ground_hit: ground_correction_pixels != 0,
            ground_correction_pixels,
            finish_line: world_championship_finish_overlap((x, y)),
        }
    })
}

pub(super) struct RaceResultSettlement {
    pub(super) view: RaceResultView,
    pub(super) flush_to_file: bool,
}

pub(super) fn settle_race_result(
    race: &mut RaceSimulation,
    runtime: &mut RuntimeData,
    saved: &mut SavedData,
) -> Option<RaceResultSettlement> {
    let course = race.course();
    let player_place = race.finish_order().player_place()?;
    let [Some(first), Some(second), Some(third), Some(fourth)] = race.finish_order().placements()
    else {
        return None;
    };
    let placements = [first, second, third, fourth];

    if course == RaceCourse::NaturalWorld {
        let result = race.natural_world_mut()?.settle_result(runtime, saved)?;
        return Some(RaceResultSettlement {
            view: RaceResultView {
                course,
                text: RaceResultText {
                    position: result.position,
                    details: result.details,
                },
                placements,
            },
            flush_to_file: result.flush_save_now,
        });
    }

    let (prize_colour, prize_name) = race_colour_prize(course)?;
    let already_won = runtime.colour_unlocks[(prize_colour - 2) as usize] == 1.0;
    let text = race_result_text(player_place, already_won, prize_name)?;
    let flush_to_file =
        player_place == 1 && !already_won && saved.award_race_colour(runtime, prize_colour);
    if flush_to_file {
        saved.autosave(runtime);
    }
    Some(RaceResultSettlement {
        view: RaceResultView {
            course,
            text,
            placements,
        },
        flush_to_file,
    })
}

pub(super) struct AmateurRaceResultSettlement {
    pub(super) view: AmateurRaceResultView,
    pub(super) flush_to_file: bool,
}

pub(super) fn settle_amateur_race_result(
    race: &mut AmateurRace,
    runtime: &mut RuntimeData,
    saved: &mut SavedData,
) -> Option<AmateurRaceResultSettlement> {
    let player_place = race.finish_order().player_place()?;
    let [Some(first), Some(second), Some(third), Some(fourth)] = race.finish_order().placements()
    else {
        return None;
    };
    let event = race.event();
    let result = settle_amateur_result(event, player_place, runtime, saved)?;
    let flush_to_file = result.flush_unlock_immediately;
    Some(AmateurRaceResultSettlement {
        view: AmateurRaceResultView {
            event,
            result,
            placements: [first, second, third, fourth],
        },
        flush_to_file,
    })
}

pub(super) struct ExpertRaceResultSettlement {
    pub(super) view: ExpertRaceResultView,
    pub(super) flush_to_file: bool,
}

pub(super) fn settle_expert_race_result(
    race: &mut ExpertRace,
    runtime: &mut RuntimeData,
    saved: &mut SavedData,
) -> Option<ExpertRaceResultSettlement> {
    let [Some(first), Some(second), Some(third), Some(fourth)] = race.finish_order().placements()
    else {
        return None;
    };
    let course = race.course();
    let mut progress = ExpertProgress {
        money: runtime.money,
        colour8: runtime.colour_unlocks[6] == 1.0,
        colour9: runtime.colour_unlocks[7] == 1.0,
        colour10: runtime.colour_unlocks[8] == 1.0,
        hat4: runtime.hat_unlocks[2] == 1.0,
    };
    let result = race.settle_result(&mut progress)?;
    runtime.money = progress.money;
    runtime.colour_unlocks[6] = if progress.colour8 { 1.0 } else { 0.0 };
    runtime.colour_unlocks[7] = if progress.colour9 { 1.0 } else { 0.0 };
    runtime.colour_unlocks[8] = if progress.colour10 { 1.0 } else { 0.0 };
    runtime.hat_unlocks[2] = if progress.hat4 { 1.0 } else { 0.0 };
    if let Some(award) = result.award {
        saved.set(award.unlock_key, 1.0);
    }
    let flush_to_file = result.award.is_some();
    Some(ExpertRaceResultSettlement {
        view: ExpertRaceResultView {
            course,
            result,
            placements: [first, second, third, fourth],
        },
        flush_to_file,
    })
}

#[cfg(test)]
mod tests {
    use super::{
        SavedData, load_world_championship_mask, settle_amateur_race_result,
        settle_expert_race_result, settle_race_result, world_championship_contacts,
        world_championship_finish_overlap, world_championship_jump_sensor_overlap,
    };
    use duck_life_desktop::{
        game_flow::RaceCourse,
        race::{RaceSimulation, RaceTerrainMask},
        race_amateur::{
            AmateurContactPose, AmateurEvent, AmateurRace, AmateurRacerId, amateur_scene_contacts,
        },
        race_expert::{ExpertCourse, ExpertRace, ExpertRacerId},
        race_natural_world::{NaturalWorldCollisionMap, NaturalWorldRect},
        race_world_championship::{
            ChampionshipEntrant, ChampionshipScreen, ChampionshipUnlocks, RaceTickEvent,
            WORLD_CHAMPIONSHIP_FINISH_X, WorldChampionshipFlow, WorldChampionshipRace,
            WorldChampionshipSave,
        },
        save_data::RuntimeData,
    };

    #[test]
    fn championship_contacts_sample_the_source_ground_probe_and_preserve_correction_count() {
        let race = WorldChampionshipRace::new([1500.0; 3], 500.0);
        let ground = RaceTerrainMask::new(1, 2, vec![255, 0], -2804.0, 438.0);
        let waters = [
            RaceTerrainMask::new(1, 1, vec![0], 0.0, 0.0),
            RaceTerrainMask::new(1, 1, vec![0], 0.0, 0.0),
        ];
        let ramp = RaceTerrainMask::new(1, 1, vec![0], 0.0, 0.0);

        let contacts = world_championship_contacts(&race, &ground, &waters, &ramp);
        assert!(contacts[0].ground_hit);
        assert_eq!(contacts[0].ground_correction_pixels, 1);
        assert!(!contacts[0].water_hit);
        assert!(!contacts[1].ground_hit);
    }

    #[test]
    fn live_world_championship_contacts_reach_winning_results_before_stamina_expires() {
        let unlocks = ChampionshipUnlocks {
            colour_unlocks: [1.0; 9],
            hat_unlocks: [1.0, 1.0, 1.0, 0.0],
        };
        let mut championship = WorldChampionshipFlow::new(WorldChampionshipSave::default(), 0.0);
        assert!(championship.select_world_championship_gate(&unlocks));
        assert!(championship.enter_championship_with_skills([1500.0; 3], 500.0));

        let width = 9_000;
        let ground = RaceTerrainMask::new(width, 220, vec![255; width * 220], -3000.0, 400.0);
        let waters = [
            RaceTerrainMask::new(1, 1, vec![0], 0.0, 0.0),
            RaceTerrainMask::new(1, 1, vec![0], 0.0, 0.0),
        ];
        let ramp = RaceTerrainMask::new(1, 1, vec![0], 0.0, 0.0);
        let mut completed = false;
        for _ in 0..10_000 {
            let race = championship.race().unwrap();
            let contacts = world_championship_contacts(race, &ground, &waters, &ramp);
            let event = championship.tick_race(contacts);
            if event == RaceTickEvent::ResultsReady {
                completed = true;
                break;
            }
            assert_ne!(event, RaceTickEvent::RaceOver);
        }

        assert!(
            completed,
            "the high-skill World Championship did not finish"
        );
        assert_eq!(championship.screen(), ChampionshipScreen::Results);
        assert!(championship.result().unwrap().is_champion());
        assert_eq!(
            championship.race().unwrap().finish_order().first(),
            Some(ChampionshipEntrant::Player)
        );
    }

    #[test]
    fn actual_world_championship_exported_masks_finish_the_native_high_skill_race() {
        let unlocks = ChampionshipUnlocks {
            colour_unlocks: [1.0; 9],
            hat_unlocks: [1.0, 1.0, 1.0, 0.0],
        };
        let mut championship = WorldChampionshipFlow::new(WorldChampionshipSave::default(), 0.0);
        assert!(championship.select_world_championship_gate(&unlocks));
        assert!(championship.enter_championship_with_skills([1500.0; 3], 500.0));

        let ground = load_world_championship_mask(
            "sprites/DefineSprite_768/1.png",
            duck_life_desktop::race_world_championship::WORLD_CHAMPIONSHIP_TERRAIN_RASTER_ORIGIN,
        );
        let ramp = load_world_championship_mask(
            "sprites/DefineSprite_634/1.png",
            duck_life_desktop::race_world_championship::WORLD_CHAMPIONSHIP_RAMP_RASTER_ORIGIN,
        );
        let waters = [
            load_world_championship_mask(
                "sprites/DefineSprite_626/1.png",
                duck_life_desktop::race_world_championship::WORLD_CHAMPIONSHIP_WATER_RASTER_ORIGIN,
            ),
            load_world_championship_mask(
                "sprites/DefineSprite_770/1.png",
                duck_life_desktop::race_world_championship::WORLD_CHAMPIONSHIP_SECOND_WATER_RASTER_ORIGIN,
            ),
        ];
        let mut completed = false;
        let mut milestones = Vec::new();
        let mut seen = [[false; 4]; 2];
        for tick in 0..50_000 {
            let race = championship.race().unwrap();
            let positions = [
                race.racer(ChampionshipEntrant::Player)
                    .unwrap()
                    .world_position(),
                race.racer(ChampionshipEntrant::Rival)
                    .unwrap()
                    .world_position(),
            ];
            let contacts = world_championship_contacts(race, &ground, &waters, &ramp);
            for (index, contact) in contacts.iter().enumerate() {
                for (slot, active) in [
                    contact.ground_hit,
                    contact.jump_ramp,
                    contact.water_hit,
                    contact.finish_line,
                ]
                .into_iter()
                .enumerate()
                {
                    if active && !seen[index][slot] {
                        seen[index][slot] = true;
                        milestones.push((tick, index, slot, positions[index]));
                    }
                }
            }
            let event = championship.tick_race(contacts);
            if event == RaceTickEvent::ResultsReady {
                completed = true;
                break;
            }
            assert_ne!(event, RaceTickEvent::RaceOver);
        }
        assert!(
            completed,
            "exported World Championship masks did not finish: racers={:?}, order={:?}/{:?}, energy={}",
            championship.race().unwrap().racers(),
            championship.race().unwrap().finish_order().first(),
            championship.race().unwrap().finish_order().second(),
            championship.race().unwrap().energy_remaining(),
        );
        assert_eq!(championship.screen(), ChampionshipScreen::Results);
        assert!(
            championship.result().unwrap().is_champion(),
            "result={:?}, order={:?}/{:?}, racers={:?}, contacts={:?}",
            championship.result(),
            championship.race().unwrap().finish_order().first(),
            championship.race().unwrap().finish_order().second(),
            championship.race().unwrap().racers(),
            milestones,
        );
    }

    #[test]
    fn world_championship_jump_sensor_uses_its_source_transformed_clip_bounds() {
        assert!(!world_championship_jump_sensor_overlap((-2804.0, 413.9)));
        assert!(world_championship_jump_sensor_overlap((-269.0, 62.9)));
        assert!(!world_championship_jump_sensor_overlap((-269.0, 200.0)));
    }

    #[test]
    fn world_championship_finish_contact_uses_source_flag_and_racer_bounds() {
        let race = WorldChampionshipRace::new([1500.0; 3], 500.0);
        let player = race
            .racer(duck_life_desktop::race_world_championship::ChampionshipEntrant::Player)
            .unwrap();
        assert!(!world_championship_finish_overlap(player.world_position()));
        assert!(world_championship_finish_overlap((
            WORLD_CHAMPIONSHIP_FINISH_X - 75.0,
            413.9
        )));
        assert!(world_championship_finish_overlap((
            WORLD_CHAMPIONSHIP_FINISH_X - 75.0,
            300.0
        )));
        assert!(!world_championship_finish_overlap((
            WORLD_CHAMPIONSHIP_FINISH_X - 75.0,
            -200.0
        )));
    }

    #[test]
    fn natural_world_result_award_is_wired_to_the_native_settlement_path() {
        let mut race =
            RaceSimulation::for_course(RaceCourse::NaturalWorld, [1500.0; 3], [0.5; 3]).unwrap();
        let mut collisions = NaturalWorldCollisionMap::default();
        collisions.finish_sensor = NaturalWorldRect::new(-5000.0, -5000.0, 10000.0, 10000.0);
        for _ in 0..151 {
            race.tick_with_natural_world_collisions(&collisions);
        }
        assert!(race.finished());

        let mut saved = SavedData::default();
        let mut runtime = saved.load_hub();
        let settlement = settle_race_result(&mut race, &mut runtime, &mut saved).unwrap();

        assert_eq!(settlement.view.course, RaceCourse::NaturalWorld);
        assert_eq!(settlement.view.text.position, "You came first!");
        assert!(settlement.view.text.details.contains("50 coins"));
        assert!(settlement.flush_to_file);
        assert_eq!(runtime.hat_unlocks[0], 1.0);
        assert_eq!(runtime.money, 50.0);
        assert_eq!(saved.get("hat2"), Some(1.0));
        assert_eq!(saved.get("money"), None);
        saved.autosave(&runtime);
        assert_eq!(saved.get("money"), Some(50.0));
    }

    #[test]
    fn amateur_result_settlement_wires_finish_order_rewards_and_unlock_flush() {
        let mut race = AmateurRace::new(AmateurEvent::BanisterClimb, [0.0; 3], [0.5; 3]);
        assert!(!race.observe_finish_frame([false, false, false, true]));
        assert!(!race.observe_finish_frame([true, false, false, false]));
        assert!(!race.observe_finish_frame([false, true, false, false]));
        assert!(race.observe_finish_frame([false, false, true, false]));
        let mut runtime = RuntimeData::default();
        let mut saved = SavedData::default();

        let settlement = settle_amateur_race_result(&mut race, &mut runtime, &mut saved).unwrap();

        assert_eq!(settlement.view.event, AmateurEvent::BanisterClimb);
        assert_eq!(settlement.view.result.result_frame, 33);
        assert_eq!(settlement.view.result.position, "You came first!");
        assert_eq!(
            settlement.view.placements,
            [
                AmateurRacerId::Player,
                AmateurRacerId::RivalOne,
                AmateurRacerId::RivalTwo,
                AmateurRacerId::RivalThree,
            ]
        );
        assert!(settlement.flush_to_file);
        assert_eq!(runtime.money, 100.0);
        assert_eq!(runtime.colour_unlocks[3], 1.0);
        assert_eq!(saved.get("colour5"), Some(1.0));
        assert_eq!(saved.get("money"), None);
    }

    #[test]
    fn expert_first_place_settlement_updates_runtime_and_flushes_its_unlock_key() {
        let course = ExpertCourse::UpTheVolcano;
        let mut race = ExpertRace::new(course, [1500.0; 3], [0.5; 3]);
        let finish = course.layout().finish_rect;
        for id in [
            ExpertRacerId::RivalOne,
            ExpertRacerId::RivalTwo,
            ExpertRacerId::RivalThree,
            ExpertRacerId::Player,
        ] {
            let racer = race.racer_mut(id);
            racer.world_x = finish.x + 40.0;
            racer.world_y = finish.y + 100.0;
        }
        for _ in 0..150 {
            race.tick();
        }
        assert!(race.finished());
        assert_eq!(race.root_transition(), Some(course.result_frame()));

        let mut saved = SavedData::default();
        let mut runtime = RuntimeData::default();
        let settlement = settle_expert_race_result(&mut race, &mut runtime, &mut saved).unwrap();

        assert_eq!(settlement.view.course, course);
        assert_eq!(settlement.view.result.position, "You came first!");
        assert_eq!(settlement.view.result.award, Some(course.award()));
        assert_eq!(settlement.view.placements[0], ExpertRacerId::Player);
        assert!(settlement.flush_to_file);
        assert_eq!(runtime.money, 200.0);
        assert_eq!(runtime.colour_unlocks[6], 1.0);
        assert_eq!(saved.get("colour8"), Some(1.0));
        assert_eq!(saved.get("money"), None);
    }

    #[test]
    fn every_amateur_event_runs_to_its_result_through_generated_scene_contacts() {
        for event in AmateurEvent::ALL {
            let mut race = AmateurRace::new(event, [1500.0; 3], [0.2, 0.4, 0.6]);
            let mut finish_tick = None;
            for tick in 0..10_000 {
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
                if race.finished() {
                    finish_tick = Some(tick);
                    break;
                }
            }
            assert!(
                finish_tick.is_some() && race.finished(),
                "{event:?} did not finish: {:?}",
                race.racers()
            );
            assert_eq!(race.result_transition_frame(), Some(event.result_frame()));
        }
    }
}
