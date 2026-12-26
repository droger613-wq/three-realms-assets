use super::*;
/// Plays like a beginner: every few seconds, make the first single-step
/// drag that lines up three. No planning, no long combos.
fn beginner_drag(b: &mut Battle, rng: &mut Rng) {
    for from in 0..b.board.cells.len() {
        for to in [from + 1, from + b.board.width] {
            if !b.board.drag_step(from, to) {
                continue;
            }
            if !b.board.find_matches().is_empty() {
                b.resolve_board(rng);
                return;
            }
            b.board.drag_step(from, to);
        }
    }
    // Nothing one step away: drag some orb further and see.
    let far = |rng: &mut Rng| rng.below(30) as usize;
    let (from, to) = (far(rng), far(rng));
    b.board.drag_towards(from, to);
    b.resolve_board(rng);
}
pub(crate) fn play(g: &mut GameState, seconds_per_drag: f32) {
    let mut rng = Rng::new(99);
    let mut wait = 0.0;
    for _ in 0..20_000 {
        g.tick_battle(0.05);
        let Some(b) = &mut g.battle else { return };
        wait += 0.05;
        if wait >= seconds_per_drag {
            wait = 0.0;
            beginner_drag(b, &mut rng);
        }
    }
    panic!("battle never ended");
}
#[test]
fn chapter1_is_won_by_playing() {
    for seed in 0..100 {
        let mut g = GameState::new_game(seed);
        assert!(g.accept_quest("main_ch1_unregistered"));
        play(&mut g, 3.0);
        assert_eq!(g.last_outcome, Some(Outcome::Won), "seed {seed}");
        assert_eq!(g.dialogue.as_ref().unwrap().id, "hotspring");
        assert!(g.martial_exp > 0);
        assert!(g.skills.iter().any(|s| s.level > 1), "orbs train skills");
    }
}
#[test]
fn doing_nothing_loses_but_can_retry() {
    let mut g = GameState::new_game(7);
    g.accept_quest("main_ch1_unregistered");
    play(&mut g, f32::MAX);
    assert_eq!(g.last_outcome, Some(Outcome::CarriedHome));
    assert!(g.battle.is_none() && !g.departed);
    assert!(
        g.accept_quest("main_ch1_unregistered"),
        "quest is offered again"
    );
}
#[test]
fn dungeon_floor1_is_clearable_after_chapter1() {
    let mut cleared = 0;
    for seed in 0..100 {
        let mut g = GameState::new_game(seed);
        g.accept_quest("main_ch1_unregistered");
        play(&mut g, 3.0);
        g.enter_dungeon(1);
        for _ in 0..40 {
            if g.dungeon.as_ref().is_none_or(|d| d.boss_cleared) {
                break;
            }
            g.dungeon_advance();
            play(&mut g, 3.0);
        }
        cleared += g.dungeon.is_some() as u32;
    }
    assert!(cleared >= 80, "beginner cleared {cleared}/100");
}
#[test]
fn retreat_keeps_orb_exp_and_reopens_quest() {
    let mut g = GameState::new_game(7);
    g.accept_quest("main_ch1_unregistered");
    g.battle.as_mut().unwrap().martial_exp = 12;
    g.retreat();
    assert!(g.battle.is_none());
    assert_eq!(g.martial_exp, 12);
    assert!(g.accept_quest("main_ch1_unregistered"));
}
#[test]
fn chosen_weapon_is_used_in_battle() {
    let mut g = GameState::new_game(7);
    g.chosen_weapon_art = Some("bow_art".into());
    g.receive_specialty();
    g.start_battle();
    assert_eq!(g.battle.as_ref().unwrap().weapon, WeaponKind::Bow);
}
#[test]
fn merge_offers_follow_owned_skills() {
    let mut g = GameState::new_game(7);
    assert!(g.merge_offers().is_empty());
    g.skills.push(Skill::new("tidy_room"));
    let offers = g.merge_offers();
    assert_eq!(offers.len(), 1);
    assert!(!offers[0].3);
    for s in &mut g.skills {
        s.gain(50);
    }
    let (a, b, result, ready) = g.merge_offers()[0].clone();
    assert!(ready);
    assert_eq!(g.merge_skills(&a, &b), Some(result));
}
#[test]
fn resting_shields_the_next_battle_only() {
    let mut g = GameState::new_game(7);
    assert_eq!(g.visit("hotspring"), Visit::Rested);
    g.start_battle();
    assert!(g.battle.as_ref().unwrap().shield > 0.0);
    g.start_battle();
    assert_eq!(g.battle.as_ref().unwrap().shield, 0.0);
    g.inventory.gold = 0;
    assert_eq!(g.visit("eat"), Visit::NotEnoughGold);
}
#[test]
fn every_village_place_leads_somewhere() {
    let mut g = GameState::new_game(7);
    for p in g.village.places.clone() {
        let v = g.visit(&p.interact);
        assert_eq!(v == Visit::Scenery, p.interact == "pray");
    }
}
#[test]
fn guild_pays_once() {
    let mut g = GameState::new_game(7);
    assert_eq!(g.visit_guild(), 0);
    g.inventory.add("herb", 3);
    g.tick_village(0.1);
    assert_eq!(g.visit_guild(), 30);
    assert_eq!(g.visit_guild(), 0);
}
#[test]
fn starter_fixed_initials() {
    let g = GameState::new_game(7);
    let ids: Vec<_> = g.skills.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "temperature_control",
            "water_storage",
            "packing_knot",
            "pottery",
            "swift_walk",
            "keen_senses",
            "puppet_play",
            "gymnastics"
        ]
    );
    assert!(g.progression.pending_choices.is_empty());
    assert!(g.chosen_weapon_art.is_none());
}
#[test]
fn evolution_keeps_initial() {
    let mut g = GameState::new_game(7);
    use crate::orb::OrbColor;
    assert!(g.evolve_element(OrbColor::Fire).is_none()); // Lv1 too low
    g.skills
        .iter_mut()
        .find(|s| s.id == "temperature_control")
        .unwrap()
        .gain(50);
    assert_eq!(
        g.evolve_element(OrbColor::Fire).as_deref(),
        Some("fireball")
    );
    // Initial ability retained alongside the evolved skill.
    assert!(g.skills.iter().any(|s| s.id == "temperature_control"));
    assert!(g.skills.iter().any(|s| s.id == "fireball"));
}
#[test]
fn merge_needs_level() {
    let mut g = GameState::new_game(7);
    g.skills.push(Skill::new("lukewarm_touch"));
    g.skills.push(Skill::new("weight_feel"));
    assert!(g.merge_skills("lukewarm_touch", "weight_feel").is_none());
    for s in &mut g.skills {
        s.gain(50);
    } // weak threshold Lv2
    assert_eq!(
        g.merge_skills("lukewarm_touch", "weight_feel").as_deref(),
        Some("forge_heat")
    );
}
/// Skipping chapter 1 is allowed, so the first dungeon fight must be fair too.
#[test]
fn first_dungeon_fight_is_fair_at_level_one() {
    let won = (0..100)
        .filter(|seed| {
            let mut g = GameState::new_game(*seed);
            g.enter_dungeon(1);
            g.dungeon_advance();
            play(&mut g, 3.0);
            g.last_outcome == Some(Outcome::Won)
        })
        .count();
    assert!(won >= 90, "beginner won {won}/100");
}
#[test]
fn dungeon_flow_and_retreat() {
    let mut g = GameState::new_game(7);
    g.enter_dungeon(1);
    assert!(g.dungeon.is_some());
    let ev = g.dungeon_advance().unwrap();
    assert!(matches!(ev, DungeonEvent::Encounter { boss: false }));
    assert!(g.battle.is_some() && g.battle_from_dungeon);
    play(&mut g, 3.0);
    assert!(g.level() >= 2, "dungeon exp levels the player");
    assert!(!g.progression.pending_choices.is_empty());
    let before = g.skills.len();
    assert!(g.choose_level_skill(0).is_some());
    assert_eq!(g.skills.len(), before + 1);
    g.retreat();
    assert!(g.dungeon.is_none() && !g.departed);
}
#[test]
fn leave_village_anytime() {
    let mut g = GameState::new_game(7);
    g.leave_village();
    assert!(g.departed);
    g.return_village();
    assert!(!g.departed);
}
#[test]
fn martial_gymnastics_body_one_weapon() {
    let mut g = GameState::new_game(7);
    // Only gymnastics at start; no weapon art yet.
    assert!(!g.skills.iter().any(|s| s.id == "sword_art"));
    assert!(!g.evolve_martial()); // gymnastics Lv1
    assert!(!g.choose_weapon_art("sword_art")); // no body art
    g.martial_exp = 500;
    assert!(g.upgrade_martial("gymnastics"));
    assert!(g.upgrade_martial("gymnastics")); // Lv3
    assert!(!g.upgrade_martial("sword_art")); // not chosen/owned
    assert!(g.evolve_martial()); // -> body art, gymnastics kept
    assert!(g.skills.iter().any(|s| s.id == "gymnastics"));
    assert!(!g.choose_weapon_art("sword_art")); // body Lv1 < 3
    assert!(g.upgrade_martial("body_art"));
    assert!(g.upgrade_martial("body_art")); // body Lv3
    assert!(g.choose_weapon_art("sword_art")); // specialize sword
    assert!(!g.choose_weapon_art("bow_art")); // locked, one only
    assert!(g.upgrade_martial("sword_art"));
    assert!(!g.upgrade_martial("bow_art"));
    assert!(!g.upgrade_martial("fireball"));
}
#[test]
fn skill_tree_unlocks() {
    let mut g = GameState::new_game(7);
    g.martial_exp = 500;
    assert!(!g.unlock_tree_node("sword_combo")); // not specialized
                                                 // Element tree root is the fixed initial, owned from start.
    assert!(g.unlock_tree_node("temperature_control"));
    assert!(!g.unlock_tree_node("fireball")); // root Lv1 < 2
    g.skills
        .iter_mut()
        .find(|s| s.id == "temperature_control")
        .unwrap()
        .gain(50);
    assert!(g.unlock_tree_node("fireball"));
    assert!(g.skills.iter().any(|s| s.id == "temperature_control")); // kept
                                                                     // Martial path: gymnastics -> body -> one weapon tree.
    for _ in 0..2 {
        assert!(g.upgrade_martial("gymnastics"));
    }
    assert!(g.evolve_martial());
    for _ in 0..2 {
        assert!(g.upgrade_martial("body_art"));
    }
    assert!(g.choose_weapon_art("sword_art"));
    assert!(g.unlock_tree_node("sword_combo"));
    assert!(!g.unlock_tree_node("sword_combo")); // already
    assert!(g.unlock_tree_node("sword_mastery"));
    assert!(!g.unlock_tree_node("bow_rapid"));
} // other weapon locked
#[test]
fn ui_queries_evolution_and_nodes() {
    let mut g = GameState::new_game(7);
    let offers = g.evolution_offers();
    assert_eq!(offers.len(), 7);
    assert!(offers.iter().all(|o| !o.4 && o.3 == 2)); // Lv1 initials
    g.skills
        .iter_mut()
        .find(|s| s.id == "temperature_control")
        .unwrap()
        .gain(50);
    let fire = g
        .evolution_offers()
        .into_iter()
        .find(|o| o.0 == crate::orb::OrbColor::Fire)
        .unwrap();
    assert_eq!(
        (fire.1, fire.2, fire.4),
        ("temperature_control", "fireball", true)
    );
    assert_eq!(g.node_status("temperature_control"), NodeStatus::Available);
    assert_eq!(g.node_status("fireball"), NodeStatus::Available);
    assert_eq!(g.node_status("flame_arrow"), NodeStatus::Locked);
    assert_eq!(g.node_status("sword_combo"), NodeStatus::Locked);
    assert!(g.unlock_tree_node("temperature_control"));
    assert_eq!(g.node_status("temperature_control"), NodeStatus::Unlocked);
    assert!(!g.can_evolve_martial() && !g.can_choose_weapon());
    // Battle snapshot carries branch bonuses.
    g.martial_exp = 500;
    for _ in 0..2 {
        assert!(g.upgrade_martial("gymnastics"));
    }
    assert!(g.can_evolve_martial() && g.evolve_martial());
    for _ in 0..2 {
        assert!(g.upgrade_martial("body_art"));
    }
    assert!(g.can_choose_weapon() && g.choose_weapon_art("sword_art"));
    assert!(g.unlock_tree_node("sword_combo"));
    g.start_battle();
    assert!(g.battle.as_ref().unwrap().bonuses.skill_damage_mult > 1.0);
}
#[test]
fn save_roundtrip() {
    let g = GameState::new_game(7);
    let back = GameState::from_json(&g.to_json()).unwrap();
    assert_eq!(back.quests.len(), 3);
    assert_eq!(back.inventory.gold, 100);
}

#[test]
fn harvest_pays_for_the_settlement() {
    use crate::{harvest::Area, town::Kind};
    let mut g = GameState::new_game(11);
    assert!(!g.start_harvest(Area::Woods));
    assert!(g.start_harvest(Area::Meadow));
    let mut t = 0.0f32;
    while let Some(run) = &mut g.harvest {
        run.choose(0);
        let (a, r) = (t * 0.45, 5.0 + 11.0 * (t * 0.12).sin().abs());
        let steer = (a.cos() * r - run.x, a.sin() * r - run.z);
        g.tick_harvest(0.05, steer.0, steer.1);
        t += 0.05;
    }
    let report = g.harvest_report.clone().unwrap();
    assert!(report.full_time && report.opened);
    assert!(g.area_open(Area::Woods) && !g.area_open(Area::Quarry));
    assert_eq!(g.inventory.count("herb"), report.items["herb"]);
    // One run is enough for the first workplace, or a fair pile of gold.
    let value = g.haul_value();
    println!("bag worth {value}: {report:?}");
    assert!((200..900).contains(&value), "worth {value}");
    assert_eq!(g.town.can_build(&g.inventory, 1, Kind::Farm), Ok(()));
    let gold = g.inventory.gold;
    assert_eq!(g.sell_haul(), value);
    assert_eq!(g.inventory.gold, gold + value);
    assert_eq!(g.inventory.count("herb"), 0);
    assert_eq!(g.sell_haul(), 0);
}
#[test]
fn old_save_gets_a_settlement_and_new_goods() {
    let mut save = crate::save::SaveData::new("x", 1);
    save.state.as_mut().unwrap().shop.prices.remove("ingot");
    let mut v: serde_json::Value = serde_json::from_str(&save.to_json()).unwrap();
    let state = v["state"].as_object_mut().unwrap();
    for new in [
        "harvest",
        "harvest_report",
        "areas_opened",
        "town",
        "in_town",
    ] {
        state.remove(new).expect(new);
    }
    let g = crate::save::SaveData::from_json(&v.to_string())
        .unwrap()
        .state
        .unwrap();
    assert_eq!(g.town, crate::town::Town::default());
    assert!(g.shop.prices.contains_key("ingot"));
}
#[test]
fn weapons_change_freely_and_the_specialty_favours_its_own() {
    use crate::{armory::Make, weapon::WeaponKind};
    let axe = Make::plain(WeaponKind::Axe);
    let mut g = GameState::new_game(7);
    assert_eq!(g.visit("craft"), Visit::Smithy);
    g.inventory.gold = 1000;
    g.inventory.add("ore", 4);
    let plain = g.loadout().stats.attack;
    assert!(g.armory.buy(&mut g.inventory, WeaponKind::Axe).is_ok());
    assert!(g.armory.strengthen(&mut g.inventory, axe).is_ok());
    assert_eq!(g.loadout().weapon, WeaponKind::Axe);
    assert!(g.loadout().stats.attack > plain);
    for (id, level) in [("body_art", 3), ("gymnastics", 3)] {
        g.skills.retain(|s| s.id != id);
        g.skills.push(Skill::new(id));
        g.skills.last_mut().unwrap().level = level;
    }
    assert!(g.choose_weapon_art("whip_art"));
    assert_eq!(g.loadout().weapon, WeaponKind::Whip, "comes with the art");
    assert_eq!(g.loadout().weapon_level, 4);
    g.armory.equip(axe);
    assert_eq!(g.loadout().weapon_level, 3);
    // Saves from before the weapon shop get the weapon of their art.
    g.armory = Default::default();
    let mut save = crate::save::SaveData::new("x", 1);
    save.state = Some(g);
    let mut json: serde_json::Value = serde_json::from_str(&save.to_json()).unwrap();
    json["version"] = 2.into();
    json["state"].as_object_mut().unwrap().remove("armory");
    let back = crate::save::SaveData::from_json(&json.to_string()).unwrap();
    let armory = back.state.unwrap().armory;
    assert_eq!(
        (armory.owned.len(), armory.in_hand.kind),
        (2, WeaponKind::Whip)
    );
}
#[test]
fn armor_protects_in_battle_and_survives_saving() {
    use crate::{armor::Slot, metal::Metal};
    let mut g = GameState::new_game(7);
    let bare = g.loadout().stats;
    g.inventory.add("ore_copper", 99);
    g.inventory.add("ingot", 99);
    for s in Slot::ALL {
        let inv = &mut g.inventory;
        assert!(g.armory.armor.forge(inv, s, Metal::Copper).is_ok());
    }
    let clad = g.loadout().stats;
    assert_eq!(
        (clad.max_hp - bare.max_hp, clad.defense - bare.defense),
        (40.0, 8.0)
    );
    assert_eq!(clad.attack, bare.attack);
    g.start_battle();
    let b = g.battle.as_ref().unwrap();
    assert!(b.base_max_hp == clad.max_hp && b.base_damage_mult < 1.0);
    let back = GameState::from_json(&g.to_json()).unwrap();
    assert_eq!(back.armory.armor, g.armory.armor);
    // Saves from before armour existed.
    let mut json: serde_json::Value = serde_json::from_str(&g.to_json()).unwrap();
    json["armory"].as_object_mut().unwrap().remove("armor");
    let old = GameState::from_json(&json.to_string()).unwrap();
    assert_eq!(old.armory.armor.bonus(), (0.0, 0.0));
}
