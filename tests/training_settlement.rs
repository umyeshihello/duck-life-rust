use duck_life_desktop::{
    save_data::RuntimeData,
    training::{flying_xp, running_xp, swimming_xp},
};

#[test]
fn flying_settlement_adds_distance_training_and_collected_coins() {
    let mut runtime = RuntimeData::default();
    runtime.levels[2] = 12.5;
    runtime.money = 4.0;

    runtime.settle_flying(1_250.0, 3);

    assert_eq!(runtime.levels[2], 15.0);
    assert_eq!(runtime.money, 7.0);
}

#[test]
fn flying_experience_uses_actionscript_rounding_at_half_thousands() {
    assert_eq!(flying_xp(499.0), 0);
    assert_eq!(flying_xp(500.0), 1);
    assert_eq!(flying_xp(1_499.0), 1);
    assert_eq!(flying_xp(1_500.0), 2);
}

#[test]
fn swimming_settlement_adds_distance_training_and_collected_coins() {
    let mut runtime = RuntimeData::default();
    runtime.levels[3] = 8.0;
    runtime.money = 5.0;

    runtime.settle_swimming(250.0, 2);

    assert_eq!(runtime.levels[3], 13.0);
    assert_eq!(runtime.money, 7.0);
}

#[test]
fn swimming_experience_uses_frame_20_actionscript_rounding() {
    assert_eq!(swimming_xp(49.0), 0);
    assert_eq!(swimming_xp(50.0), 1);
    assert_eq!(swimming_xp(149.0), 1);
    assert_eq!(swimming_xp(150.0), 2);
}

#[test]
fn running_experience_uses_frame_17_actionscript_rounding() {
    assert_eq!(running_xp(49.0), 0);
    assert_eq!(running_xp(50.0), 1);
    assert_eq!(running_xp(149.0), 1);
    assert_eq!(running_xp(150.0), 2);
}

#[test]
fn running_settlement_adds_distance_training_and_collected_coins() {
    let mut runtime = RuntimeData::default();
    runtime.levels[1] = 8.0;
    runtime.money = 5.0;

    runtime.settle_running(250.0, 2);

    assert_eq!(runtime.levels[1], 13.0);
    assert_eq!(runtime.money, 7.0);
}
