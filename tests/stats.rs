use duck_life_desktop::{save_data::RuntimeData, stats::StatsSummary};

#[test]
fn fresh_game_stats_match_the_source_default_labels() {
    let stats = StatsSummary::from_runtime(&RuntimeData::default());

    assert_eq!(stats.displayed_levels, [0, 0, 0, 0]);
    assert_eq!(stats.total_level, 0);
    assert_eq!(stats.total_xp, 0);
    assert_eq!(stats.coins, 0);
    assert_eq!(stats.rank, "Baby Duckling");
    assert_eq!(stats.next_rank, "Duckling");
    assert_eq!(stats.duck_type, "Neutral");
}

#[test]
fn stats_use_root_tens_levels_and_round_half_xp_up() {
    let mut runtime = RuntimeData::default();
    runtime.levels = [100.0, 80.0, 40.0, 20.0];
    runtime.money = 125.0;

    let stats = StatsSummary::from_runtime(&runtime);

    assert_eq!(stats.displayed_levels, [10, 8, 4, 2]);
    assert_eq!(stats.total_level, 24);
    assert_eq!(stats.total_xp, 120);
    assert_eq!(stats.coins, 125);
    assert_eq!(stats.rank, "Duckling");
    assert_eq!(stats.next_rank, "Beginner");
    assert_eq!(stats.duck_type, "Energetic");
}

#[test]
fn stats_rank_thresholds_are_strict_and_keep_the_unset_total499_quirk() {
    let mut runtime = RuntimeData::default();
    runtime.levels[0] = 190.0;
    let below = StatsSummary::from_runtime(&runtime);
    assert_eq!(below.total_level, 19);
    assert_eq!(below.rank, "Baby Duckling");

    runtime.levels[0] = 200.0;
    let at_twenty = StatsSummary::from_runtime(&runtime);
    assert_eq!(at_twenty.rank, "Duckling");
    assert_eq!(at_twenty.next_rank, "Beginner");

    runtime.levels[0] = 5_000.0;
    let top = StatsSummary::from_runtime(&runtime);
    assert_eq!(top.total_level, 500);
    assert_eq!(top.rank, "Duck God");
    assert_eq!(top.next_rank, "Duck God");
}

#[test]
fn stats_duck_type_is_neutral_when_highest_skills_tie() {
    let mut runtime = RuntimeData::default();
    runtime.levels = [50.0, 60.0, 60.0, 10.0];

    assert_eq!(StatsSummary::from_runtime(&runtime).duck_type, "Neutral");
}
