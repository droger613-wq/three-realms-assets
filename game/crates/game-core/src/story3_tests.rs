//! Chapter 3, played to its end in all three stories.
use super::tests::play_to;
use super::tests2::{second, there, Picks};
use super::*;
use crate::{harvest::Area, inventory::Inventory, town::Building};

/// Finishes two chapters and plays on in the third.
pub(super) fn third(side: Side, seed: u64, goal: &str, picks: Picks) -> GameState {
    let mut g = second(side, seed, DONE, picks);
    assert_eq!(g.story.next_chapter(), Some(3));
    assert!(g.begin_chapter() && !g.begin_chapter());
    play_to(&mut g, goal, picks);
    g
}
fn stories() -> [(Side, &'static Chapter); 3] {
    [
        (Side::Human, &HUMAN3),
        (Side::Beast, &BEAST3),
        (Side::God, &GOD3),
    ]
}

#[test]
fn every_road_through_the_third_chapter_ends() {
    for (side, chapter) in stories() {
        let forms = if side == Side::Beast { 4 } else { 3 };
        for n in 0..108u32 {
            let pick = |id: &str| match id {
                "pool" | "agent" => (n % forms) as u8,
                "beds" | "send" | "shine" => (n / 3 % 3) as u8,
                "grain" | "haul" | "shawl" => (n / 9 % 3) as u8,
                "whither" => (n / 27 % 3) as u8,
                _ => (n % 3) as u8,
            };
            let g = third(side, 7, DONE, &pick);
            assert!(!g.talking() && g.story.goal_key().is_none(), "{n}");
            assert!((-9..=9).contains(&g.story.scale));
            assert_eq!(chapter.prefix, g.story.chapter().prefix);
            assert!(g.story.next_chapter() == Some(4) && g.story.north().is_none());
            // The winter is over, and what was won before is still there.
            assert!(!g.story.winter() && !g.town.snow && g.story.feast().is_none());
            assert_eq!(g.story.young_dragon(), Some(pick("warm")));
            assert_eq!(g.story.grown(), side == Side::Beast);
            assert_eq!(g.story.has_faith(), side == Side::God);
            assert_eq!(g.story.egg(), None);
        }
    }
}
/// Everything that is said exists, whatever was chosen before.
#[test]
fn nothing_of_the_winter_is_left_unsaid() {
    for (side, chapter) in stories() {
        let mut said = vec![];
        for n in 0..4u8 {
            for (step, what) in chapter.steps {
                if *what == Step::Say {
                    let g = third(side, 5, step, &|_| n);
                    for scene in g.story.scenes3() {
                        assert!(!chapter.lines(&scene).is_empty(), "{side:?} {scene}");
                        said.push(scene);
                    }
                }
            }
        }
        // And every scene has its place, or is the answer to a question.
        for (scene, _) in chapter.scenes {
            let answer = chapter
                .questions
                .iter()
                .any(|q| scene.starts_with(&format!("{}.", q.0)));
            let leaning = scene.starts_with("below.");
            assert!(
                answer || leaning || said.iter().any(|s| s == scene),
                "{side:?} {scene}"
            );
        }
    }
}
#[test]
fn the_third_chapter_goes_on_from_any_step() {
    for (side, chapter) in stories() {
        for (id, _) in chapter.steps {
            let mut g = third(side, 3, id, &|_| 1);
            g.battle = None; // fights are not saved
            let mut back = GameState::from_json(&g.to_json()).unwrap();
            back.resume_story();
            assert_eq!(back.story.step, *id);
            assert_eq!(back.in_town, g.in_town, "{id}");
            assert_eq!(back.village.npcs.len(), g.village.npcs.len(), "{id}");
            play_to(&mut back, DONE, &|_| 0);
        }
    }
}
#[test]
fn the_ground_changes_in_the_winter() {
    let at = |side, step| third(side, 7, step, &|_| 0);
    let g = at(Side::Human, "snow");
    assert!(g.in_town && g.story.winter() && g.town.snow);
    let g = at(Side::Human, "knock");
    assert!(g.in_town && there(&g, "stonefolk0") && g.story.sky() == Sky::Night);
    let g = at(Side::Human, "asleep");
    assert!(!g.in_town && there(&g, "hiel") && g.story.black_coal());
    assert!(!at(Side::Human, "firewood").story.black_coal());
    for (side, _) in stories() {
        let g = at(side, "approach");
        assert!(g.story.ground() == Ground::Woods && there(&g, "oldtree"));
        assert!(!g.in_town && g.village.places.is_empty());
        let g = at(side, "ruins");
        assert!(g.story.ground() == Ground::Ruins && there(&g, "cloak"));
        assert!(g.story.lies_down("cloak"));
        assert!(!at(side, "whither").story.lies_down("cloak"));
        let g = at(side, "feast");
        assert!(g.story.ground() != Ground::Ruins && !g.village.places.is_empty());
        assert!(g.story.feast().is_none());
        assert_eq!(at(side, "chapter3").story.feast(), Some(Feast::Lanterns));
    }
    let g = at(Side::Beast, "bowl");
    assert!(g.story.ground() == Ground::Ruins && g.village.npcs.is_empty());
    assert!(there(&at(Side::Beast, "throne"), "grum"));
    // She was sent home with the news, and is back for the feast.
    assert!(!there(&at(Side::God, "nofire"), "alicia"));
    assert!(there(&at(Side::God, "halfway"), "alicia"));
    assert!(!there(&at(Side::God, "snow"), "alicia"));
}
/// A picked place must be reachable: nothing solid stands on it, and nobody
/// is there before setting out.
#[test]
fn goals_of_the_winter_can_be_reached_on_foot() {
    for (side, chapter) in stories() {
        for (id, step) in chapter.steps {
            let Step::Goal(Goal::Near(x, z)) = step else {
                continue;
            };
            let mut g = third(side, 7, id, &|_| 0);
            let v = &g.village;
            let away = matches!(g.story.ground(), Ground::Woods | Ground::Ruins);
            assert!(!away || (v.player_x - x).hypot(v.player_z - z) > NEAR);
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
fn choices_of_the_winter_stay() {
    let end = |side, n| third(side, 7, DONE, &move |_| n);
    for (side, _) in stories() {
        let scale = [0, 1, 2].map(|n| end(side, n).story.scale);
        assert_eq!(scale, [-9, 9, 0], "{side:?}");
        // He found a place to stay, wherever that is.
        assert!(there(&end(side, 2), "cloak"));
    }
    let [a, b, c] = [0, 1, 2].map(|n| end(Side::Human, n));
    assert!(there(&a, "stonefolk0") && !there(&c, "stonefolk0"));
    assert!(there(&b, "slime2") && b.town.first_crop && c.town.tips);
    // Whatever came first, all three ideas are known in the end.
    for g in [&a, &b, &c, &end(Side::Beast, 0)] {
        assert!(g.town.greenhouse && g.town.pickles && g.town.stove);
    }
    let [a, b, c] = [0, 1, 2].map(|n| end(Side::God, n));
    assert!(a.town.ware == 2 && b.town.ware == 1 && c.town.busy);
    assert!(b.loadout().mending > 0.0 && a.loadout().mending == 0.0);
    let mut g = end(Side::Beast, 2);
    assert!(g.start_harvest(Area::Meadow));
    g.harvest.as_mut().unwrap().report.kills = 1;
    g.end_harvest();
    assert_eq!(g.harvest_report.as_ref().unwrap().items["stew"], 1);
}
#[test]
fn snow_slows_the_fields_only_without_a_warm_place() {
    let farm = Building::new(Kind::Farm);
    let kitchen = Building::new(Kind::Restaurant);
    let g = third(Side::Human, 7, "stock", &|_| 2);
    assert!(g.town.seconds(&farm) > farm.seconds());
    assert!(g.town.seconds(&kitchen) < kitchen.seconds());
    let mut g = third(Side::Human, 7, "stock", &|_| 0);
    assert_eq!(g.town.seconds(&farm), farm.seconds());
    // Every third stew is made of what was put into salt.
    g.town.pickles = true;
    g.town.plots[1] = Some(kitchen);
    let mut bag = Inventory::default();
    bag.add("meat", 6);
    bag.add("pumpkin", 6);
    assert_eq!(g.town.start(&mut bag, 1, 6), 6);
    assert_eq!((bag.count("meat"), bag.count("pumpkin")), (2, 2));
}
#[test]
fn the_snow_can_stay_if_the_player_likes_it() {
    let mut g = third(Side::Human, 7, DONE, &|_| 2);
    assert!(g.story.owns_weather());
    g.story.keep_snow = true;
    assert!(g.story.winter() && g.story.snowing() && !g.town.snow);
    assert_eq!(g.story.feast(), Some(Feast::Snowmen));
    assert!(!second(Side::Human, 7, DONE, &|_| 0).story.owns_weather());
}
#[test]
fn the_old_tree_nods_off() {
    let mut g = third(Side::Human, 7, "tree_fight", &|_| 0);
    assert!(g.story.beside("ryan") && !g.story.beside("sisi"));
    let b = g.battle.as_mut().unwrap();
    let (mut stood, mut walked) = (0, 0);
    for _ in 0..130 {
        let x = b.enemies[0].x;
        b.tick(0.1);
        if b.dozing() {
            assert!(b.enemies[0].x >= x);
            stood += 1;
        } else {
            walked += 1;
        }
    }
    assert!(stood > 40 && walked > 60, "{stood} {walked}");
    let foe = |side, n: u8| {
        let g = third(side, 7, "tree_fight", &move |_| n);
        let e = g.battle.unwrap().enemies[0].clone();
        (e.hp, e.speed)
    };
    assert!(foe(Side::Human, 2).0 < foe(Side::Human, 0).0);
    assert!(foe(Side::Beast, 1).1 < foe(Side::Beast, 0).1);
}
/// A beginner dragging orbs at random gets through all of it.
#[test]
fn fights_of_the_third_chapter_are_fair_for_beginners() {
    let mut all = vec![];
    for (side, _) in stories() {
        for step in ["wolves", "tree_fight"] {
            for n in 0..3u8 {
                let mut won = 0;
                for seed in 0..14 {
                    let mut g = third(side, seed, step, &|_| n);
                    crate::state::tests::play(&mut g, 3.0);
                    won += (g.story.step != step) as u32;
                }
                all.push((side, step, n, won, third(side, 1, step, &|_| n).level()));
            }
        }
    }
    println!("{all:?}");
    assert!(all.iter().all(|a| (9..=14).contains(&a.3)), "{all:?} of 14");
}
