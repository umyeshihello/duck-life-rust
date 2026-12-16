use duck_life_desktop::{
    hub::{EatingDirection, FoodKind, HubChickMotion, HubFeeding, hub_hat_preview_frame},
    save_data::RuntimeData,
};

#[test]
fn hub_food_starts_at_the_root_frame_9_placements() {
    let hub = HubFeeding::new();
    assert_eq!((hub.seed.x, hub.seed.y), (660.0, 390.0));
    assert_eq!((hub.skill_seed.x, hub.skill_seed.y), (-30.0, 404.0));
}

#[test]
fn sprite288_frame12_moves_facing_left_hub_chick_by_minus_50() {
    let mut chick = HubChickMotion::new();
    // The dragged normal seed is in-stage and left of the chick. Sprite301
    // changes to frame2; Sprite57 starts Sprite288, whose frame12 action moves
    // the root chick left by 50px on root frame9.
    for _ in 0..12 {
        chick.tick(480.0, -30.0, 600.0, 9);
    }
    assert_eq!(chick.x, 440.0);
}

#[test]
fn hub_feeding_replays_sprite288_root_shift_when_skill_seed_enters_stage() {
    let mut runtime = RuntimeData::default();
    let mut hub = HubFeeding::new();
    // The left seed has crossed onto stage but remains far enough from the
    // chick not to collide while Sprite57 plays Sprite288 through frame12.
    hub.skill_seed.x = 1.0;
    for _ in 0..12 {
        hub.tick(600.0, 400.0, &mut runtime);
    }
    assert_eq!(hub.chick_motion.x, 440.0);
}

#[test]
fn hub_normal_seed_hit_and_miss_samples_match_ruffle_trace() {
    let mut runtime = RuntimeData::default();
    let mut miss = HubFeeding::new();
    miss.seed.x = 532.5;
    miss.seed.y = 402.75;
    miss.tick(600.0, 400.0, &mut runtime);
    assert!(miss.eating.is_none());

    let mut hit = HubFeeding::new();
    hit.seed.x = 511.25;
    hit.seed.y = 402.75;
    hit.tick(600.0, 400.0, &mut runtime);
    assert_eq!(hit.eating.as_ref().map(|e| e.kind), Some(FoodKind::Seed));
    assert_eq!(hit.chick_motion.x, 490.0);
}

#[test]
fn skill_seed_hit_matches_ruffle_after_frame12_root_shift() {
    let mut runtime = RuntimeData::default();
    let mut hub = HubFeeding::new();
    hub.chick_motion.x = 440.0;
    hub.chick_motion.wrapper_frame = 2;
    hub.skill_seed.x = 405.6;
    hub.skill_seed.y = 401.85;

    hub.tick(430.0, 402.0, &mut runtime);

    assert_eq!(hub.chick_motion.x, 440.0);
    assert_eq!(
        hub.eating.as_ref().map(|e| e.kind),
        Some(FoodKind::SkillSeed)
    );
    assert_eq!(
        hub.eating.as_ref().unwrap().direction,
        EatingDirection::Left
    );
}

#[test]
fn skill_seed_hit_tracks_live_sprite288_bounds_after_root_shift() {
    let mut runtime = RuntimeData::default();
    let mut hub = HubFeeding::new();
    hub.chick_motion.x = 440.0;
    hub.chick_motion.wrapper_frame = 2;
    hub.skill_seed.x = 1.0;
    hub.skill_seed.y = 401.85;
    hub.tick(430.0, 402.0, &mut runtime); // Sprite57 starts Sprite288 playback.

    hub.skill_seed.x = 405.6;
    hub.skill_seed.y = 401.85;
    hub.tick(430.0, 402.0, &mut runtime); // Ruffle's hit occurs on child frame2.

    assert_eq!(hub.chick_motion.x, 440.0);
    assert_eq!(
        hub.eating.as_ref().map(|e| e.kind),
        Some(FoodKind::SkillSeed)
    );
    assert_eq!(
        hub.eating.as_ref().unwrap().direction,
        EatingDirection::Left
    );
}

#[test]
fn skill_seed_enters_after_sprite288_frame12_root_shift() {
    let mut runtime = RuntimeData::default();
    let mut hub = HubFeeding::new();
    assert_eq!(
        hub.press_at(40.0, 400.0, &mut runtime),
        Some(FoodKind::SkillSeed)
    );
    hub.tick(40.0, 400.0, &mut runtime);
    for _ in 0..20 {
        hub.tick(430.0, 402.0, &mut runtime);
        if hub.eating.is_some() {
            break;
        }
    }
    assert_eq!(hub.chick_motion.x, 440.0);
    assert_eq!(
        hub.eating.as_ref().map(|e| e.kind),
        Some(FoodKind::SkillSeed)
    );
    assert_eq!(
        hub.eating.as_ref().unwrap().direction,
        EatingDirection::Left
    );
}

#[test]
fn hub_sprite57_random_gate_matches_root_and_wrapper_source_conditions() {
    let hub = HubFeeding::new();
    assert!(hub.chick_motion.random_gate_open(660.0, -30.0, 160.0));
    assert!(!hub.chick_motion.random_gate_open(660.0, -30.0, 600.0));
    let mut moved = hub.chick_motion;
    moved.x = 440.0;
    assert!(moved.random_gate_open(660.0, -30.0, 600.0));
}

#[test]
fn hub_sprite57_random_roll_starts_sprite288_and_shifts_the_left_facing_root() {
    let mut runtime = RuntimeData::default();
    let mut hub = HubFeeding::new();
    for tick in 0..12 {
        let random_value = if tick == 0 { 5 } else { 0 };
        hub.tick_with_random(160.0, 400.0, &mut runtime, random_value);
    }
    assert_eq!(hub.chick_motion.wrapper_frame, 2);
    assert_eq!(hub.chick_motion.x, 440.0);
}

#[test]
fn pressing_a_seed_pile_consumes_count_immediately_and_starts_drag() {
    let mut runtime = RuntimeData::default();
    let mut hub = HubFeeding::new();

    assert_eq!(
        hub.press_at(600.0, 370.0, &mut runtime),
        Some(FoodKind::Seed)
    );
    assert_eq!(runtime.seed, 4.0);
    assert!(hub.seed.dragging);

    hub.release();
    assert!(!hub.seed.dragging);
}

#[test]
fn pile_button_respects_the_original_food_clip_x_gate() {
    let mut runtime = RuntimeData::default();
    let mut hub = HubFeeding::new();
    hub.seed.x = 1_000.0;

    assert_eq!(hub.press_at(600.0, 370.0, &mut runtime), None);
    assert_eq!(runtime.seed, 5.0);
    assert!(!hub.seed.dragging);
}

#[test]
fn regular_seed_increases_stamina_at_animation_frame_10() {
    let mut runtime = RuntimeData::default();
    let mut hub = HubFeeding::new();
    hub.seed.x = 500.0;
    hub.seed.y = 400.0;

    hub.tick(0.0, 0.0, &mut runtime);
    assert_eq!(runtime.levels, [0.0; 4]);
    assert_eq!(hub.eating.as_ref().map(|e| e.kind), Some(FoodKind::Seed));
    assert_eq!(
        hub.eating.as_ref().unwrap().direction,
        EatingDirection::Right
    );
    assert_eq!(hub.eating.as_ref().unwrap().frame, 1);

    for _ in 0..8 {
        hub.tick(0.0, 0.0, &mut runtime);
    }
    assert_eq!(runtime.levels[0], 0.0);

    hub.tick(0.0, 0.0, &mut runtime);
    assert_eq!(runtime.levels[0], 2.0);
    assert_eq!(runtime.levels[1..], [0.0, 0.0, 0.0]);
}

#[test]
fn skill_seed_gives_three_two_point_pulses_to_all_skills() {
    let mut runtime = RuntimeData::default();
    let mut hub = HubFeeding::new();
    hub.skill_seed.x = 480.0;
    hub.skill_seed.y = 400.0;

    hub.tick(0.0, 0.0, &mut runtime);
    assert_eq!(
        hub.eating.as_ref().map(|e| e.kind),
        Some(FoodKind::SkillSeed)
    );
    assert_eq!(
        hub.eating.as_ref().unwrap().direction,
        EatingDirection::Left
    );
    assert_eq!(hub.eating.as_ref().unwrap().frame, 1);
    for _ in 0..48 {
        hub.tick(0.0, 0.0, &mut runtime);
    }

    assert_eq!(runtime.levels, [6.0; 4]);
}

#[test]
fn skill_seed_matches_normal_seed_stamina_but_trains_all_other_skills() {
    let mut normal_runtime = RuntimeData::default();
    let mut normal_hub = HubFeeding::new();
    normal_hub.seed.x = 500.0;
    normal_hub.seed.y = 400.0;
    normal_hub.tick(0.0, 0.0, &mut normal_runtime);
    for _ in 0..59 {
        normal_hub.tick(0.0, 0.0, &mut normal_runtime);
    }

    let mut skill_runtime = RuntimeData::default();
    let mut skill_hub = HubFeeding::new();
    skill_hub.skill_seed.x = 480.0;
    skill_hub.skill_seed.y = 400.0;
    skill_hub.tick(0.0, 0.0, &mut skill_runtime);
    for _ in 0..59 {
        skill_hub.tick(0.0, 0.0, &mut skill_runtime);
    }

    // Source: reverse-engineering/export/scripts/DefineSprite_300/frame_{10,29,49}/DoAction.as.
    // Each adds +2 stamina unconditionally. Only the skill seed's `_parent.skill == 1`
    // branch adds +2 run/fly/swim at each pulse.
    assert_eq!(normal_runtime.levels, [6.0, 0.0, 0.0, 0.0]);
    assert_eq!(skill_runtime.levels, [6.0, 6.0, 6.0, 6.0]);
}

#[test]
fn food_collision_at_the_duck_center_does_not_select_a_facing_frame() {
    let mut runtime = RuntimeData::default();
    let mut hub = HubFeeding::new();
    hub.seed.x = 490.0;
    hub.seed.y = 400.0;

    hub.tick(0.0, 0.0, &mut runtime);

    assert!(hub.eating.is_none());
    assert_eq!(runtime.levels, [0.0; 4]);
    assert!(hub.seed.x > 1400.0);
}

#[test]
fn hub_hat_frame_selection_matches_the_source_clip_branches() {
    assert_eq!(hub_hat_preview_frame(0.0), 0);
    assert_eq!(hub_hat_preview_frame(1.0), 1);
    assert_eq!(hub_hat_preview_frame(2.0), 2);
    assert_eq!(hub_hat_preview_frame(3.0), 3);
    assert_eq!(hub_hat_preview_frame(4.0), 4);
    // The frame-2 hub clip has no branch for hat==5; it stays on its default frame.
    assert_eq!(hub_hat_preview_frame(5.0), 0);
}
