use duck_life_desktop::{
    game_flow::{
        shop_colour_preview_frame, shop_hat_preview_frame, shop_hover_info_at, shop_item_at,
    },
    save_data::{RuntimeData, ShopItem, ShopOutcome},
};

#[test]
fn shop_hitboxes_map_original_icons_to_item_ids() {
    assert_eq!(shop_item_at(50.0, 210.0), Some(ShopItem::Hat(1)));
    assert_eq!(shop_item_at(100.0, 210.0), Some(ShopItem::Hat(2)));
    assert_eq!(shop_item_at(250.0, 210.0), Some(ShopItem::Hat(5)));
    assert_eq!(shop_item_at(50.0, 337.0), Some(ShopItem::Paint(1)));
    assert_eq!(shop_item_at(250.0, 337.0), Some(ShopItem::Paint(5)));
    assert_eq!(shop_item_at(50.0, 378.0), Some(ShopItem::Paint(6)));
    assert_eq!(shop_item_at(250.0, 378.0), Some(ShopItem::Paint(10)));
    assert_eq!(shop_item_at(350.0, 185.0), Some(ShopItem::Seed));
    assert_eq!(shop_item_at(350.0, 225.0), Some(ShopItem::SkillSeed));
}

#[test]
fn seed_costs_one_coin_and_skill_seed_costs_ten() {
    let mut game = RuntimeData::default();
    game.money = 11.0;

    assert_eq!(game.shop_action(ShopItem::Seed), ShopOutcome::Purchased);
    assert_eq!(game.seed, 6.0);
    assert_eq!(game.money, 10.0);
    assert_eq!(
        game.shop_action(ShopItem::SkillSeed),
        ShopOutcome::Purchased
    );
    assert_eq!(game.skill, 1.0);
    assert_eq!(game.money, 0.0);
}

#[test]
fn seed_and_skill_seed_reject_insufficient_funds_without_mutation() {
    let mut game = RuntimeData::default();
    game.money = 9.0;

    assert_eq!(game.shop_action(ShopItem::Seed), ShopOutcome::Purchased);
    assert_eq!(
        game.shop_action(ShopItem::SkillSeed),
        ShopOutcome::InsufficientFunds
    );
    assert_eq!(game.money, 8.0);
    assert_eq!(game.skill, 0.0);
}

#[test]
fn base_paint_costs_fifty_and_must_allow_exact_balance() {
    let mut game = RuntimeData::default();
    game.money = 50.0;

    assert_eq!(game.shop_action(ShopItem::Paint(1)), ShopOutcome::Purchased);
    assert_eq!(game.colour, 1.0);
    assert_eq!(game.money, 0.0);
}

#[test]
fn locked_paint_cannot_be_bought_even_with_enough_coins() {
    let mut game = RuntimeData::default();
    game.money = 100.0;

    assert_eq!(game.shop_action(ShopItem::Paint(2)), ShopOutcome::Locked);
    assert_eq!(game.money, 100.0);
    assert_eq!(game.colour, 0.0);
}

#[test]
fn unlocked_paint_costs_fifty_and_activates_the_selected_colour() {
    let mut game = RuntimeData::default();
    game.money = 50.0;
    game.colour_unlocks[0] = 1.0;

    assert_eq!(game.shop_action(ShopItem::Paint(2)), ShopOutcome::Purchased);
    assert_eq!(game.colour, 2.0);
    assert_eq!(game.money, 0.0);
}

#[test]
fn hats_cost_one_hundred_and_locked_hats_remain_unavailable() {
    let mut game = RuntimeData::default();
    game.money = 100.0;

    assert_eq!(game.shop_action(ShopItem::Hat(1)), ShopOutcome::Purchased);
    assert_eq!(game.hat, 1.0);
    assert_eq!(game.money, 0.0);

    game.money = 200.0;
    assert_eq!(game.shop_action(ShopItem::Hat(2)), ShopOutcome::Locked);
    assert_eq!(game.money, 200.0);
}

#[test]
fn unlocked_hat_purchase_and_free_resets_match_the_shop_rules() {
    let mut game = RuntimeData::default();
    game.money = 100.0;
    game.hat_unlocks[0] = 1.0;
    game.colour = 4.0;
    game.hat = 2.0;

    assert_eq!(game.shop_action(ShopItem::Hat(2)), ShopOutcome::Purchased);
    assert_eq!(game.hat, 2.0);
    assert_eq!(game.money, 0.0);
    assert_eq!(
        game.shop_action(ShopItem::ResetHat),
        ShopOutcome::SelectedFree
    );
    assert_eq!(game.hat, 0.0);
    assert_eq!(
        game.shop_action(ShopItem::ResetColour),
        ShopOutcome::SelectedFree
    );
    assert_eq!(game.colour, 0.0);
}

#[test]
fn hat_purchase_uses_the_source_greater_than_99_check_not_an_integer_100_floor() {
    let mut game = RuntimeData::default();
    game.money = 99.5;

    assert_eq!(game.shop_action(ShopItem::Hat(1)), ShopOutcome::Purchased);
    assert_eq!(game.hat, 1.0);
    assert_eq!(game.money, -0.5);
}

#[test]
fn shop_hover_text_matches_source_purchase_unlock_and_reset_messages() {
    let mut game = RuntimeData::default();
    assert_eq!(
        shop_hover_info_at(350.0, 185.0, &game),
        Some("Seed - 1 coin. This only trains energy but is super cheap. Click to buy")
    );
    assert_eq!(
        shop_hover_info_at(50.0, 337.0, &game),
        Some("Hazel Brown Paint - 50 coins. This will change your duck's colour. Click to buy")
    );
    assert_eq!(
        shop_hover_info_at(100.0, 337.0, &game),
        Some("Locked. Win races to unlock colours")
    );
    game.colour_unlocks[0] = 1.0;
    assert_eq!(
        shop_hover_info_at(100.0, 337.0, &game),
        Some("Juicy Orange Paint - 50 coins. This will change your duck's colour. Click to buy")
    );
    assert_eq!(
        shop_hover_info_at(400.0, 440.0, &game),
        Some("This button will remove any hat (for free)")
    );
}

#[test]
fn shop_preview_frames_follow_the_source_colour_and_hat_timelines() {
    assert_eq!(shop_colour_preview_frame(0.0), 0);
    assert_eq!(shop_colour_preview_frame(1.0), 1);
    assert_eq!(shop_colour_preview_frame(10.0), 10);
    assert_eq!(shop_hat_preview_frame(0.0), 0);
    assert_eq!(shop_hat_preview_frame(1.0), 2);
    assert_eq!(shop_hat_preview_frame(2.0), 4);
    assert_eq!(shop_hat_preview_frame(5.0), 10);
}
