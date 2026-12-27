//! Chapter 2, played to its end in all three stories.
use super::tests::{beast, god, play_to};
use super::*;
use crate::{
    battle::Wonder,
    harvest::Area,
    town::{self, Kind},
};

pub(super) type Picks<'a> = &'a dyn Fn(&str) -> u8;
/// Finishes the first chapter and plays on in the second.
pub(super) fn second(side: Side, seed: u64, goal: &str, picks: Picks) -> GameState {
    let mut g = match side {
        Side::Human => {
            let mut g = GameState::new_story(seed);
            play_to(&mut g, DONE, picks);
            g
        }
        Side::Beast => beast(seed, DONE, picks),
        Side::God => god(seed, DONE, picks),
    };
    assert_eq!(g.story.next_chapter(), Some(2));
    assert!(g.begin_chapter() && !g.begin_chapter());
    play_to(&mut g, goal, picks);
    g
}
fn stories() -> [(Side, &'static Chapter); 3] {
    [
        (Side::Human, &HUMAN2),
        (Side::Beast, &BEAST2),
        (Side::God, &GOD2),
    ]
}
pub(super) fn there(g: &GameState, id: &str) -> bool {
    let guests = g.story.town_guests();
    g.village.npcs.iter().chain(&guests).any(|n| n.id == id)
}

#[test]
fn step_names_are_not_used_twice() {
    // Rules ask how far the story is by the name of a step.
    for (i, c) in CHAPTERS.iter().enumerate().skip(3) {
        let before = &CHAPTERS[..i / 3 * 3];
        for (step, _) in c.steps {
            assert!(before.iter().all(|o| o.position(step).is_none()), "{step}");
            assert_eq!(c.steps.iter().filter(|s| s.0 == *step).count(), 1, "{step}");
        }
        for (q, _) in c.questions {
            let old = before.iter().flat_map(|o| o.questions);
            assert!(old.into_iter().all(|o| o.0 != *q), "{q}");
        }
    }
}
#[test]
fn every_road_through_the_second_chapter_ends() {
    for (side, chapter) in stories() {
        let forms = if side == Side::Beast { 4 } else { 3 };
        for n in 0..108u32 {
            let pick = |id: &str| match id {
                "pool" | "agent" => (n % forms) as u8,
                "helpers" | "listen" | "robbers" => (n / 3 % 3) as u8,
                "bring" | "reply" | "order" => (n / 9 % 3) as u8,
                "hiel" | "glow" | "shield" => (n / 27 % 3) as u8,
                _ => (n % 3) as u8,
            };
            let g = second(side, 7, DONE, &pick);
            assert!(!g.talking() && g.story.goal_key().is_none(), "{n}");
            assert!((-6..=6).contains(&g.story.scale));
            assert_eq!(g.story.young_dragon(), Some(pick("warm")));
            assert_eq!((&*g.story.dragon, &*g.story.base), ("微光", "微光"));
            assert!(g.story.ground() != Ground::Fair && g.story.next_chapter() == Some(3));
            assert_eq!(g.story.egg(), None);
            assert_eq!(chapter.prefix, g.story.chapter().prefix);
        }
    }
}
/// Everything that is said exists, whatever was chosen before.
#[test]
fn nothing_is_left_unsaid() {
    for (side, chapter) in stories() {
        for n in 0..4u8 {
            for (step, what) in chapter.steps {
                let g = second(side, 5, step, &|_| n);
                if *what == Step::Say {
                    for scene in g.story.scenes2() {
                        assert!(!chapter.lines(&scene).is_empty(), "{side:?} {scene}");
                    }
                }
            }
        }
    }
    assert!(!GOD2.lines("sign.own").is_empty());
}
#[test]
fn the_second_chapter_goes_on_from_any_step() {
    for (side, chapter) in stories() {
        for (id, _) in chapter.steps {
            let mut g = second(side, 3, id, &|_| 1);
            g.battle = None; // fights are not saved
            let mut back = GameState::from_json(&g.to_json()).unwrap();
            back.resume_story();
            assert_eq!(back.story.step, *id);
            assert_eq!(back.in_town, g.in_town, "{id}");
            play_to(&mut back, DONE, &|_| 0);
        }
    }
}
#[test]
fn it_only_begins_when_asked() {
    let mut g = GameState::new_story(7);
    play_to(&mut g, "sleep", &|_| 0);
    assert!(!g.begin_chapter());
    play_to(&mut g, DONE, &|_| 0);
    // Nothing of the second chapter shows before it.
    assert!(g.story.egg().is_none() && g.story.young_dragon().is_none());
    assert!(!g.story.grown() && !g.story.has_faith() && !g.story.festive());
    g.enter_dungeon(1);
    assert!(!g.begin_chapter());
    // Those who never played the first chapter have no second one.
    assert!(!GameState::new_game(1).begin_chapter());
}
#[test]
fn the_ground_changes_with_the_road() {
    let g = second(Side::Human, 7, "coins", &|_| 0);
    assert!(g.in_town);
    let g = second(Side::Human, 7, "road", &|_| 0);
    assert!(!g.in_town && g.story.ground() == Ground::Fair);
    assert!(there(&g, "fio") && there(&g, "mochi") && !there(&g, "ryan"));
    assert!(g.inventory.count("beeswax") == 0 && g.village.places.is_empty());
    let g = second(Side::Human, 7, "fake", &|_| 0);
    assert!(there(&g, "ryan") && there(&g, "envoy") && there(&g, "cloak"));
    assert!(g.story.egg().unwrap().y > 0.5);
    let g = second(Side::Human, 7, "price", &|_| 0);
    assert!(!there(&g, "cloak") && g.story.egg().is_none());
    let g = second(Side::Human, 7, "north", &|_| 0);
    assert!(g.in_town && !g.village.places.is_empty());
    let g = second(Side::Beast, 7, "hike", &|_| 0);
    assert!(g.story.ground() == Ground::Fair && there(&g, "hiel"));
    let g = second(Side::God, 7, "stage", &|_| 0);
    assert!(g.story.ground() == Ground::Shrine && there(&g, "alicia"));
}
/// A picked place must be reachable: nothing solid stands on it.
#[test]
fn goals_can_be_reached_on_foot() {
    for (side, chapter) in stories() {
        for (id, step) in chapter.steps {
            let Step::Goal(Goal::Near(x, z)) = step else {
                continue;
            };
            let mut g = second(side, 7, id, &|_| 0);
            for _ in 0..600 {
                if g.story.step != *id {
                    break;
                }
                let v = &mut g.village;
                v.move_player(x - v.player_x, z - v.player_z, 0.05);
                g.tick_village(0.05);
            }
            assert_ne!(g.story.step, *id);
        }
    }
}
#[test]
fn the_den_asks_for_a_roof() {
    let mut g = second(Side::Beast, 7, "shelter", &|_| 1);
    assert!(g.town.thrift);
    g.enter_town();
    g.tick_town(0.1);
    assert_eq!(g.story.step, "shelter");
    // What was collected is enough for the first field, or any next level.
    let plot = (0..g.town.open_plots()).find(|i| g.town.plots[*i].is_none());
    let done = match plot {
        Some(i) => g.town.build(&mut g.inventory, i, Kind::Farm),
        None => g.town.upgrade(&mut g.inventory, 0),
    };
    assert_eq!(done, Ok(()));
    g.tick_town(0.1);
    assert_eq!(g.story.step, "asked");
}
#[test]
fn choices_of_the_second_chapter_stay() {
    let end = |side, n| second(side, 7, DONE, &move |_| n);
    let [a, b, c] = [0, 1, 2].map(|n| end(Side::Human, n));
    assert!(a.town.ware == 1 && a.town.busy && a.town.tips);
    assert!(b.town.ware == 2 && b.story.beast_brings_gifts());
    assert!(c.town.ware == 3 && c.town.newcomers == a.town.newcomers + 2);
    assert_eq!((a.story.scale, b.story.scale, c.story.scale), (-6, 6, 0));
    assert!(a.armory.recast);
    let [a, b, c] = [0, 1, 2].map(|n| end(Side::Beast, n));
    assert!(a.weapon_price(100) == 80 && a.town.busy);
    assert!(b.town.thrift && there(&b, "hiel") && b.loadout().mending > 0.0);
    assert!(c.inventory.count("potion") >= 6);
    assert_eq!((a.story.scale, b.story.scale, c.story.scale), (-6, 6, 0));
    let ungrown = |g: &GameState| {
        let mut g = GameState::from_json(&g.to_json()).unwrap();
        g.story.picks.remove("evolve");
        g.loadout().stats
    };
    assert!(a.loadout().stats.max_hp > ungrown(&a).max_hp * 1.14);
    assert!(c.loadout().stats.attack > ungrown(&c).attack * 1.1);
    let [a, b, c] = [0, 1, 2].map(|n| end(Side::God, n));
    assert!(a.town.ware == 1 && a.town.busy);
    assert!(b.town.newcomers >= 2 && b.story.beast_brings_gifts());
    assert!(c.town.tips && c.town.ware == 0);
    assert_eq!((a.story.scale, b.story.scale, c.story.scale), (-6, 6, 0));
}
#[test]
fn friends_make_the_fights_easier() {
    let foes = |side, step, n| {
        let g = second(side, 7, step, &move |_| n);
        let b = g.battle.unwrap();
        (b.enemies.len(), b.enemies[0].hp, b.enemies[0].speed)
    };
    assert_eq!(foes(Side::Human, "horn_fight", 0).0, 5);
    assert_eq!(foes(Side::Human, "horn_fight", 2).0, 6);
    assert_eq!(foes(Side::God, "cloak_fight", 2).0, 5);
    let boar = foes(Side::Beast, "mochi_fight", 1);
    assert_eq!(boar.0, 1);
    assert!(boar.2 < foes(Side::Beast, "mochi_fight", 0).2);
    let g = second(Side::Human, 7, "mochi_fight", &|_| 0);
    assert!(g.story.beside("ryan") && !g.story.beside("envoy"));
    let g = second(Side::Human, 7, DONE, &|_| 0);
    assert!(!g.story.beside("ryan"));
}
#[test]
fn faith_is_spent_and_comes_back() {
    let mut g = second(Side::God, 7, "cloak_fight", &|_| 0);
    assert_eq!(g.story.faith, MAX_FAITH);
    let b = g.battle.as_mut().unwrap();
    b.base_hp = b.base_max_hp * 0.5;
    let (hp, x) = (b.base_hp, b.enemies[0].x);
    assert!(g.work_wonder(Wonder::Warm) && g.work_wonder(Wonder::Calm));
    let b = g.battle.as_mut().unwrap();
    assert!(b.base_hp > hp);
    b.tick(1.0);
    assert_eq!(b.enemies[0].x, x);
    for _ in 0..4 {
        assert!(g.work_wonder(Wonder::Bright));
    }
    assert!(!g.work_wonder(Wonder::Bright));
    let mut g = second(Side::God, 7, "rest2", &|_| 0);
    g.story.faith = 1;
    g.visit("rest");
    assert_eq!((g.story.faith, &*g.story.step), (4, "saint"));
    // The quiet moment takes everything, but the one after it gives more.
    let g = second(Side::God, 7, "mochi_fight", &|_| 2);
    assert_eq!(g.story.faith, 0);
    // Nobody else works wonders.
    let mut g = second(Side::Human, 7, "mochi_fight", &|_| 0);
    assert!(!g.work_wonder(Wonder::Warm));
}
#[test]
fn the_boar_runs_now_and_then() {
    let mut g = second(Side::Human, 7, "mochi_fight", &|_| 2);
    let b = g.battle.as_mut().unwrap();
    let mut fastest: f32 = 0.0;
    let mut slowest: f32 = 9.0;
    for _ in 0..80 {
        let x = b.enemies[0].x;
        b.tick(0.1);
        fastest = fastest.max(x - b.enemies[0].x);
        slowest = slowest.min(x - b.enemies[0].x);
    }
    assert!(fastest > slowest * 3.0, "{fastest} {slowest}");
}
#[test]
fn the_dragon_helps_to_gather() {
    let mut g = second(Side::Human, 7, DONE, &|_| 0);
    assert!(g.start_harvest(Area::Meadow));
    g.harvest.as_mut().unwrap().report.kills = 1;
    g.end_harvest();
    assert!(g.harvest_report.as_ref().unwrap().dragon);
}
#[test]
fn a_known_ware_brings_its_customers() {
    let mut g = second(Side::Human, 7, DONE, &|_| 1);
    let mut n = 0;
    for _ in 0..200 {
        g.town.decline(0);
        g.town.tick(town::MAX_LEVEL as f32 * 60.0, &mut g.rng);
        n += ["ingot", "wood", "ore"].contains(&&*g.town.orders[0].item) as u32;
    }
    assert!(n > 90, "{n}");
}
/// A beginner dragging orbs at random gets through all of it.
#[test]
fn fights_of_the_second_chapter_are_fair_for_beginners() {
    let mut all = vec![];
    for (side, chapter) in stories() {
        for (step, _) in chapter
            .steps
            .iter()
            .filter(|s| matches!(s.1, Step::Fight(_)))
        {
            for n in 0..3u8 {
                let mut won = 0;
                for seed in 0..14 {
                    let mut g = second(side, seed, step, &|_| n);
                    crate::state::tests::play(&mut g, 3.0);
                    won += (g.story.step != *step) as u32;
                }
                all.push((side, *step, n, won, second(side, 1, step, &|_| n).level()));
            }
        }
    }
    println!("{all:?}");
    assert!(all.iter().all(|a| (9..=14).contains(&a.3)), "{all:?} of 14");
}

/// The first chapter ends in the settlement; the way on is open from there.
#[test]
fn the_next_chapter_begins_from_the_settlement() {
    for f in [
        "pr14_human_done",
        "pr7_done",
        "pr11_beast_done",
        "pr11_god_done",
    ] {
        let path = format!("{}/tests/saves/{f}.json", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(path).unwrap();
        let mut g = crate::save::SaveData::from_json(&text)
            .unwrap()
            .resume(0)
            .unwrap();
        g.in_town = true;
        assert!(g.story.next_chapter().is_some() && g.begin_chapter(), "{f}");
        assert!(g.talking(), "{f}");
    }
}
