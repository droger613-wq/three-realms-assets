use super::*;
use crate::{harvest::Area, state::Visit, town::Refusal as TownRefusal};

/// Plays on until the step is reached, answering with `picks` (0-based) and
/// winning every fight at once.
fn play_to(g: &mut GameState, goal: &str, picks: &dyn Fn(&str) -> u8) {
    for _ in 0..2000 {
        if g.story.step == goal {
            return;
        }
        if g.dialogue.is_some() {
            g.next_line();
        } else if let Some(q) = g.question() {
            let last = q.options.len() as u8 - 1;
            let unasked = q.options.iter().position(|o| !o.1).unwrap_or(0) as u8;
            let i = match g.story.step.as_str() {
                "chat" => unasked,
                "door" => [1, 2, 0][q.options.iter().filter(|o| o.1).count()],
                id => picks(id).min(last),
            };
            g.answer(i);
        } else if g.naming_base() {
            g.name_base("微光");
        } else if let Some(b) = &mut g.battle {
            b.enemies.iter_mut().for_each(|e| e.hp = 0.0);
            g.tick_battle(0.1);
        } else {
            reach_goal(g);
        }
    }
    panic!("stuck at {} on the way to {goal}", g.story.step);
}
fn reach_goal(g: &mut GameState) {
    match g.story.now() {
        Some(Step::Goal(Goal::Near(x, z))) => {
            let v = &mut g.village;
            v.move_player(x - v.player_x, z - v.player_z, 0.1);
            g.tick_village(0.01);
        }
        Some(Step::Goal(Goal::Errand)) => {
            for i in ERRAND {
                g.inventory.add(i, ERRAND_NEED);
            }
            assert!(g.start_harvest(Area::Meadow));
            g.end_harvest();
        }
        Some(Step::Goal(Goal::Visit(what))) => assert_eq!(g.visit(what), Visit::Story),
        Some(Step::Goal(Goal::Town)) => assert!(g.enter_town()),
        Some(Step::Fight(_)) => g.start_story_fight(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn every_choice_leads_to_the_end() {
    // Three options for the five questions with several outcomes.
    for n in 0..243u32 {
        let pick = |id: &str| {
            let at = ["wolf", "water", "beast", "kingdom", "flag"];
            let digit = at.iter().position(|q| *q == id).unwrap_or(4) as u32;
            (n / 3u32.pow(digit) % 3) as u8
        };
        let mut g = GameState::new_story(7);
        play_to(&mut g, DONE, &pick);
        assert!(!g.talking() && g.story.goal_key().is_none());
        assert!(g.story.smithy_open() && g.story.town_open());
        assert_eq!(g.story.base, "微光");
        assert!((-3..=3).contains(&g.story.scale));
        let sum: i32 = ["water", "beast", "kingdom"]
            .map(|q| [-1, 1, 0][pick(q) as usize])
            .iter()
            .sum();
        if !["water", "beast", "kingdom"].iter().any(|q| pick(q) == 2) {
            assert_eq!(g.story.scale as i32, sum);
        }
        // Water, earth, wood and then the four that were learned.
        assert_eq!(g.skills.len(), 8);
    }
}
#[test]
fn a_save_at_any_step_goes_on() {
    for (id, _) in STEPS {
        let mut g = GameState::new_story(3);
        play_to(&mut g, id, &|_| 1);
        g.battle = None; // fights are not saved
        let mut back = GameState::from_json(&g.to_json()).unwrap();
        back.resume_story();
        play_to(&mut back, DONE, &|_| 0);
    }
}
#[test]
fn every_scene_is_told() {
    let steps = STEPS.iter().filter(|s| s.1 == Step::Say).map(|s| s.0);
    for id in steps.filter(|s| *s != "warning") {
        assert!(!lines(id).is_empty(), "{id}");
    }
    for (q, n) in QUESTIONS {
        assert!(position(q).is_some());
        let answers = if q == "chat" { n - 1 } else { n };
        for i in 0..answers as usize {
            assert!(!lines(&format!("{q}.{}", LETTERS[i])).is_empty(), "{q} {i}");
        }
    }
    for (scene, _) in LESSONS {
        assert!(position(scene).is_some());
    }
}
#[test]
fn games_from_before_the_story_stay_open() {
    let g = GameState::new_game(7);
    assert!(g.story.smithy_open() && g.story.town_open() && g.story.baru_here());
    assert!(!g.story.in_forest() && !g.story.active() && !g.story.pole_stands());
    assert_eq!(g.village.npcs.len(), 3);
    let json = g.to_json();
    let old = json.replace(
        &format!(",\"story\":{}", serde_json::to_string(&g.story).unwrap()),
        "",
    );
    assert!(old.len() < json.len());
    let back = GameState::from_json(&old).unwrap();
    assert!(back.story.smithy_open() && !back.talking());
}
#[test]
fn places_open_with_the_story() {
    let mut g = GameState::new_story(7);
    play_to(&mut g, "sleep", &|_| 0);
    assert_eq!(g.visit("craft"), Visit::Closed);
    assert_eq!(g.visit("farm"), Visit::Closed);
    assert!(!g.enter_town() && !g.in_town);
    assert!(!g.accept_quest(MAIN_QUEST));
    assert!(g.question().is_none());
    // Small talk does not move the story.
    g.talk_to("villager");
    g.next_line();
    assert_eq!(g.story.step, "sleep");
    assert!(!g.village.npcs.iter().any(|n| n.id == "baru"));
    play_to(&mut g, "chat", &|_| 0);
    g.answer(1);
    g.next_line();
    g.next_line();
    let asked = |g: &GameState| g.question().unwrap().options.iter().filter(|o| o.1).count();
    assert_eq!(asked(&g), 1);
    play_to(&mut g, "base", &|_| 0);
    assert_eq!(g.visit("craft"), Visit::Smithy);
    assert!(g.village.npcs.iter().any(|n| n.id == "baru"));
    play_to(&mut g, "kingdom", &|_| 0);
    assert_eq!(asked(&g), 0);
}
#[test]
fn a_lost_fight_can_be_tried_again_and_gets_easier() {
    let mut g = GameState::new_story(7);
    play_to(&mut g, "wolf_fight", &|_| 0);
    let full = g.battle.as_ref().unwrap().enemies[0].hp;
    g.battle.as_mut().unwrap().base_hp = 0.0;
    g.tick_battle(0.1);
    assert!(g.battle.is_none() && g.story.fight_waits() && g.story.in_forest());
    g.start_story_fight();
    let again = g.battle.as_ref().unwrap().enemies[0].hp;
    assert!(again < full * 0.9);
    // Walking away is fine as well.
    g.retreat();
    assert!(g.story.fight_waits());
}
#[test]
fn choices_change_what_the_script_says() {
    let hp = |n| {
        let mut g = GameState::new_story(7);
        play_to(&mut g, "wolf_fight", &|_| n);
        g.battle.unwrap().enemies[0].hp
    };
    assert!((hp(1) - hp(0) * 0.7).abs() < 0.01);
    let foes = |n| {
        let mut g = GameState::new_story(7);
        play_to(&mut g, "beast_fight", &|q| if q == "water" { n } else { 0 });
        g.battle.unwrap().enemies.len()
    };
    assert_eq!((foes(0), foes(1), foes(2)), (5, 4, 5));
    let end = |n| {
        let mut g = GameState::new_story(7);
        play_to(&mut g, DONE, &|_| n);
        g
    };
    let (a, b, c) = (end(0), end(1), end(2));
    assert_eq!((a.story.scale, b.story.scale, c.story.scale), (-3, 3, 0));
    assert!(a.town.wall && a.town.cart && a.town.first_crop);
    assert!(b.town.workers() == 1 && b.town.newcomers == 2 && !b.town.wall);
    assert!(b.story.beast_brings_gifts() && !a.story.beast_brings_gifts());
    assert!(c.village.npcs.iter().any(|n| n.id == "beast"));
    let (mut c, bow) = (c, WeaponKind::Bow);
    c.inventory.gold = 1000;
    assert_eq!(c.buy_weapon(bow), Ok(()));
    assert_eq!(c.inventory.gold, 1000 - 128);
    assert_eq!(c.weapon_price(100), 100);
}
#[test]
fn the_filter_materials_turn_up_on_any_run() {
    let mut g = GameState::new_story(7);
    play_to(&mut g, "gather", &|_| 0);
    let mut trips = 0;
    while g.story.on_errand() {
        trips += 1;
        assert!(trips < 6, "{:?}", g.inventory.items);
        assert!(g.start_harvest(Area::Meadow));
        assert!(!g.harvest.as_ref().unwrap().errand_done());
        // Leaves after half a minute without ever walking.
        for _ in 0..300 {
            if g.harvest.as_ref().is_some_and(|h| !h.offer.is_empty()) {
                g.harvest.as_mut().unwrap().choose(0);
            }
            g.tick_harvest(0.1, 0.0, 0.0);
        }
        g.end_harvest();
        g.sell_haul();
    }
    assert_eq!(g.story.step, "well");
    assert!(ERRAND.iter().all(|i| g.inventory.count(i) == ERRAND_NEED));
}
#[test]
fn the_wall_can_be_built_later() {
    let mut g = GameState::new_game(7);
    assert_eq!(
        g.town.build_wall(&mut g.inventory),
        Err(TownRefusal::Material)
    );
    g.inventory.add("wood", 12);
    g.inventory.add("ore", 6);
    assert_eq!(g.town.build_wall(&mut g.inventory), Ok(()));
    assert_eq!(g.town.build_wall(&mut g.inventory), Err(TownRefusal::Full));
}
/// A beginner dragging orbs at random gets through both fights.
#[test]
fn story_fights_are_fair_for_beginners() {
    let mut won = [0, 0];
    for seed in 0..40 {
        for (i, step) in ["wolf_fight", "beast_fight"].iter().enumerate() {
            let mut g = GameState::new_story(seed);
            play_to(&mut g, step, &|_| 0);
            crate::state::tests::play(&mut g, 3.0);
            won[i] += (g.story.step != *step) as u32;
        }
    }
    assert!(won[0] >= 38 && won[1] >= 30, "{won:?} of 40");
}

#[test]
fn only_the_door_of_light_opens() {
    let mut g = GameState::new_story(1);
    assert!(g.story.in_temple() && g.story.sky() == Sky::Temple);
    play_to(&mut g, "door", &|_| 0);
    for closed in [1, 2] {
        g.answer(closed);
        while g.dialogue.is_some() {
            g.next_line();
        }
        assert_eq!(g.story.step, "door");
        assert!(g.question().unwrap().options[closed as usize].1);
    }
    play_to(&mut g, "voice", &|_| 0);
    assert!(!g.story.in_temple() && g.story.in_forest());
}
#[test]
fn old_saves_play_on_to_the_end() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/saves");
    let mut n = 0;
    for f in std::fs::read_dir(dir).unwrap() {
        let text = std::fs::read_to_string(f.unwrap().path()).unwrap();
        let data = crate::save::SaveData::from_json(&text).unwrap();
        let before = data.state.as_ref().unwrap().story.clone();
        let mut g = data.resume(0).unwrap();
        assert_eq!(g.story.picks, before.picks);
        if before.step.is_empty() {
            assert!(!g.talking() && g.enter_town());
        } else {
            n += 1;
            assert_eq!(g.story.step, before.step);
            play_to(&mut g, DONE, &|_| 0);
        }
    }
    assert!(n >= 10);
}
#[test]
fn a_step_that_is_gone_leads_back_into_the_chapter() {
    let mut g = GameState::new_story(1);
    play_to(&mut g, "dawn", &|_| 1);
    g.story.step = "renamed".into();
    g.dialogue = None;
    g.resume_story();
    assert_eq!(g.story.step, "dawn");
    assert!(g.dialogue.is_some());

    // An answer whose scene is gone is not asked for a second time.
    let mut g = GameState::new_story(1);
    play_to(&mut g, "water", &|_| 0);
    g.answer(0);
    let scale = g.story.scale;
    g.dialogue.as_mut().unwrap().lines[0].text_key = "ch1.water.gone".into();
    g.resume_story();
    assert_eq!((g.story.step.as_str(), g.story.scale), ("evening", scale));
}
