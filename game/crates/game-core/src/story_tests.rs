use super::*;
use crate::{harvest::Area, state::Visit, town::Refusal as TownRefusal};

/// Answers to "door" that lead into the monster story and the god's; any other
/// leads into the human one.
pub(super) const DARK: u8 = 99;
pub(super) const SEAT: u8 = 98;
/// Plays on until the step is reached, answering with `picks` (0-based) and
/// winning every fight at once.
pub(super) fn play_to(g: &mut GameState, goal: &str, picks: &dyn Fn(&str) -> u8) {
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
                "chat" | "stool" | "sniff" | "latch" | "borrower" | "broom" | "talk4" | "chat5"
                | "chat6" | "chat7" | "chat8" | "riddle8" => unasked,
                "door" => match picks("door") {
                    DARK => 1,
                    SEAT => 2,
                    _ => 0,
                },
                id => picks(id).min(last),
            };
            g.answer(i);
        } else if g.naming().is_some() {
            g.give_name("微光");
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
            for i in g.story.errand() {
                g.inventory.add(i, ERRAND_NEED);
            }
            assert!(g.start_harvest(Area::Meadow));
            g.end_harvest();
        }
        Some(Step::Goal(Goal::Visit(what))) => assert_eq!(g.visit(what), Visit::Story),
        Some(Step::Goal(Goal::Raise)) => {
            g.town.wall = false;
            g.inventory.add("wood", 12);
            g.inventory.add("ore", 6);
            g.story.built = g.town.standing();
            g.town.build_wall(&mut g.inventory).unwrap();
            g.tick_town(0.1);
        }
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
    for (door, chapter) in [(0, HUMAN), (DARK, BEAST), (SEAT, SHRINE)] {
        for (id, _) in chapter.steps {
            let mut g = GameState::new_story(3);
            // The test of strength only comes with the first answer.
            let other = (*id != "duel") as u8;
            let pick = |q: &str| match q {
                "door" => door,
                "sure" => 0,
                _ => other,
            };
            play_to(&mut g, id, &pick);
            g.battle = None; // fights are not saved
            let mut back = GameState::from_json(&g.to_json()).unwrap();
            back.resume_story();
            assert_eq!(back.story.step, *id);
            play_to(&mut back, DONE, &|q| if q == "door" { door } else { 0 });
        }
    }
}
#[test]
fn every_scene_is_told() {
    for c in CHAPTERS {
        let steps = c.steps.iter().filter(|s| s.1 == Step::Say).map(|s| s.0);
        let varies = [
            "warning", "packed4", "badge5", "study5", "open5", "badge6", "packed6", "fall7",
            "ending8",
        ];
        for id in steps.filter(|s| !varies.contains(s)) {
            assert!(!c.lines(id).is_empty(), "{id}");
        }
        for (q, n) in c.questions {
            assert!(c.position(q).is_some());
            let answers = match *q {
                "chat" | "sure" => 0,
                // The last one leads on instead of being answered.
                "stool" | "sniff" | "latch" | "borrower" | "broom" | "talk4" | "chat5"
                | "chat6" | "chat7" | "chat8" => n - 1,
                _ => *n,
            };
            for i in 0..answers as usize {
                let reply = c.lines(&format!("{q}.{}", LETTERS[i]));
                assert!(!reply.is_empty(), "{q} {i}");
            }
        }
        for f in Form::ALL.iter().filter(|_| c.prefix == BEAST.prefix) {
            for scene in ["sure", "met"] {
                assert!(!c.lines(&format!("{scene}.{}", f.id())).is_empty());
            }
        }
        for f in Form::AGENTS.iter().filter(|_| c.prefix == SHRINE.prefix) {
            for scene in ["sure", "side", "goddess"] {
                assert!(!c.lines(&format!("{scene}.{}", f.id())).is_empty());
            }
        }
        for (scene, _) in c.lessons {
            assert!(c.position(scene).is_some());
        }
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
    let (mut c, bow) = (c, crate::weapon::WeaponKind::Bow);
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
    assert!(FILTER.iter().all(|i| g.inventory.count(i) == ERRAND_NEED));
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
fn the_seat_makes_a_god_without_a_body() {
    let mut g = GameState::new_story(1);
    assert!(g.story.past_life());
    play_to(&mut g, "temple", &|_| 0);
    assert!(!g.story.past_life());
    assert!(g.story.ground() == Ground::Temple && g.story.sky() == Sky::Temple);
    play_to(&mut g, "door", &|_| 0);
    // Someone who looked at the seat before it could be taken still may.
    g.story.asked.push(2);
    g.answer(2);
    assert_eq!((g.story.side(), g.story.form()), (Side::God, None));
    assert_eq!(g.story.ground(), Ground::Temple);
    play_to(&mut g, "lantern", &|_| 0);
    assert!(g.story.ground() == Ground::Shrine && g.story.in_forest());
    assert_eq!(g.story.form(), Some(Form::Lamp));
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
            // And from there through every chapter there is by now.
            assert!(before.part > 5 || g.story.next_chapter().is_some());
            while g.begin_chapter() {
                play_to(&mut g, DONE, &|_| 0);
            }
            assert_eq!(g.story.part, 8);
        }
    }
    assert!(n >= 18);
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

pub(super) fn beast(seed: u64, goal: &str, picks: &dyn Fn(&str) -> u8) -> GameState {
    let mut g = GameState::new_story(seed);
    play_to(&mut g, goal, &|q| match q {
        "door" => DARK,
        "sure" => 0,
        _ => picks(q),
    });
    g
}
#[test]
fn every_monster_reaches_the_end() {
    let asked = ["stray", "soup", "hunters", "night", "chief"];
    for n in 0..972u32 {
        let pick = |id: &str| match asked.iter().position(|q| *q == id) {
            Some(i) => (n / 4 / 3u32.pow(i as u32) % 3) as u8,
            None if id == "pool" => (n % 4) as u8,
            None => (n % 2) as u8,
        };
        let g = beast(7, DONE, &pick);
        assert!(!g.talking() && g.story.goal_key().is_none());
        assert_eq!(g.story.side(), Side::Beast);
        assert_eq!(g.story.form(), Some(Form::ALL[(n % 4) as usize]));
        assert!(g.story.smithy_open() && g.story.town_open());
        assert_eq!((&*g.story.base, &*g.story.buddy), ("微光", "微光"));
        assert_eq!(g.skills.len(), 8);
        // Nothing of the human story slips in.
        assert!(!g.story.baru_here() && !g.story.beast_brings_gifts());
        assert!(g
            .village
            .places
            .iter()
            .all(|p| p.name_key.contains(".den.")));
    }
}
#[test]
fn a_second_look_into_the_pool() {
    let mut g = beast(7, "sure", &|_| 2);
    assert_eq!(g.story.form(), Some(Form::Skeleton));
    assert_eq!(g.story.ground(), Ground::Pool);
    g.answer(1);
    assert_eq!((g.story.step.as_str(), g.story.form()), ("pool", None));
    g.answer(3);
    while g.dialogue.is_some() {
        g.next_line();
    }
    g.answer(0);
    assert_eq!(g.story.form(), Some(Form::Dragon));
    assert!(g.skills.iter().any(|s| s.id == "temperature_control"));
    play_to(&mut g, "berry", &|_| 0);
    assert_eq!(g.story.ground(), Ground::Den);
}
#[test]
fn choices_change_the_monster_story() {
    let end = |n| beast(7, DONE, &|q| if q == "build" { n % 2 } else { n });
    let (a, b, c) = (end(0), end(1), end(2));
    assert_eq!((a.story.scale, b.story.scale, c.story.scale), (-3, 3, 0));
    assert!(a.town.cart && a.town.workers() == 1 && !a.town.wall);
    assert!(b.town.newcomers == 2 && b.town.wall);
    assert_eq!(c.weapon_price(100), 80);
    let foes = |n| beast(7, "night_fight", &|_| n).battle.unwrap().enemies;
    assert_eq!((foes(0).len(), foes(1).len(), foes(2).len()), (4, 4, 5));
    assert!(foes(2).last().unwrap().hp < foes(0).last().unwrap().hp);
    // Only those who want it are tested by the hunter.
    assert!(beast(7, "duel", &|_| 0).battle.is_some());
}
#[test]
fn monster_fights_are_fair_for_beginners() {
    for form in 0..4 {
        let mut won = [0; 3];
        for seed in 0..20 {
            for (i, step) in ["stray_fight", "duel", "night_fight"].iter().enumerate() {
                let mut g = beast(seed, step, &|q| if q == "pool" { form } else { 0 });
                crate::state::tests::play(&mut g, 3.0);
                won[i] += (g.story.step != *step) as u32;
            }
        }
        assert!(
            won[0] >= 19 && won[1] >= 17 && won[2] >= 14,
            "{form}: {won:?}"
        );
    }
}

pub(super) fn god(seed: u64, goal: &str, picks: &dyn Fn(&str) -> u8) -> GameState {
    let mut g = GameState::new_story(seed);
    play_to(&mut g, goal, &|q| match q {
        "door" => SEAT,
        "sure" => 0,
        _ => picks(q),
    });
    g
}
#[test]
fn every_agent_reaches_the_end() {
    let asked = ["stray", "stream", "wish", "night", "lamps"];
    for n in 0..729u32 {
        let pick = |id: &str| match asked.iter().position(|q| *q == id) {
            Some(i) => (n / 3 / 3u32.pow(i as u32) % 3) as u8,
            None if id == "agent" => (n % 3) as u8,
            None => (n % 2) as u8,
        };
        let g = god(7, DONE, &pick);
        assert!(!g.talking() && g.story.goal_key().is_none());
        assert_eq!(g.story.form(), Some(Form::AGENTS[(n % 3) as usize]));
        assert!(g.story.smithy_open() && g.story.town_open());
        assert_eq!((&*g.story.base, g.skills.len()), ("微光", 8));
        assert!(!g.story.baru_here() && !g.story.raining());
        assert_eq!(g.story.lanterns(), 10);
        let hill = |p: &crate::world::Place| p.name_key.contains(".hill.");
        assert!(g.village.places.iter().all(hill));
    }
}
#[test]
fn the_agent_is_asked_first() {
    let mut g = god(7, "sure", &|_| 1);
    assert_eq!(g.story.agent(), Some(Form::Guru));
    assert_eq!(g.story.form(), Some(Form::Lamp));
    let there = |g: &GameState, id: &str| g.village.npcs.iter().any(|n| n.id == id);
    assert!(there(&g, "guru") && there(&g, "noah") && there(&g, "mira"));
    g.answer(1);
    assert_eq!((g.story.step.as_str(), g.story.agent()), ("agent", None));
    g.answer(2);
    while g.dialogue.is_some() {
        g.next_line();
    }
    g.answer(0);
    assert_eq!(g.story.form(), Some(Form::Mira));
    assert!(g.skills.iter().any(|s| s.id == "temperature_control"));
    // Whoever lends the body does not stand beside it.
    assert!(there(&g, "guru") && there(&g, "noah") && !there(&g, "mira"));
}
#[test]
fn choices_change_the_story_of_the_god() {
    let end = |n| god(7, DONE, &|q| if q == "build" { n % 2 } else { n });
    let (a, b, c) = (end(0), end(1), end(2));
    assert_eq!((a.story.scale, b.story.scale, c.story.scale), (-3, 3, 0));
    assert!(a.town.wall && a.town.cart && a.town.first_crop);
    assert_eq!(a.inventory.count("pumpkin"), 5);
    assert!(b.town.newcomers == 2 && !b.town.wall && b.story.beast_brings_gifts());
    assert!(b.town.residents() > a.town.residents());
    assert_eq!(c.weapon_price(100), 80);
    let foes = |n| god(7, "night_fight", &|_| n).battle.unwrap().enemies;
    assert_eq!((foes(0).len(), foes(1).len(), foes(2).len()), (4, 4, 5));
    assert!(foes(2).last().unwrap().hp < foes(0).last().unwrap().hp);
}
#[test]
fn the_agents_differ_a_little() {
    let load = |n| god(7, "stray", &|_| n).loadout();
    let (noah, guru, mira) = (load(0), load(1), load(2));
    assert!((noah.stats.max_hp - mira.stats.max_hp * 1.2).abs() < 0.01);
    assert!(guru.bonuses.skill_damage_mult > noah.bonuses.skill_damage_mult);
    let mut b = god(7, "night_fight", &|_| 2).battle.unwrap();
    b.base_hp = 50.0;
    b.enemies[0].hp = 0.0;
    b.tick(0.01);
    assert!((b.base_hp - 58.0).abs() < 0.1, "{}", b.base_hp);
    b.tick(0.01);
    assert!((b.base_hp - 58.0).abs() < 0.1);
}
#[test]
fn fights_of_the_god_are_fair_for_beginners() {
    for agent in 0..3 {
        let mut won = [0; 2];
        for seed in 0..20 {
            for (i, step) in ["stray_fight", "night_fight"].iter().enumerate() {
                let mut g = god(seed, step, &|q| if q == "agent" { agent } else { 0 });
                crate::state::tests::play(&mut g, 3.0);
                won[i] += (g.story.step != *step) as u32;
            }
        }
        assert!(won[0] >= 19 && won[1] >= 14, "{agent}: {won:?}");
    }
}
