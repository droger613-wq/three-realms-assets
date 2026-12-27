//! Chapter 5, played to its end in all three stories.
use super::tests::play_to;
use super::tests2::{there, Picks};
use super::tests3::third;
use super::*;
use crate::battle::EncounterDef;

/// Finishes four chapters and plays on in the fifth.
pub(super) fn fifth(side: Side, seed: u64, goal: &str, picks: Picks) -> GameState {
    let mut g = third(side, seed, DONE, picks);
    assert!(g.begin_chapter());
    play_to(&mut g, DONE, picks);
    assert_eq!(g.story.next_chapter(), Some(5));
    assert!(g.begin_chapter() && !g.begin_chapter());
    play_to(&mut g, goal, picks);
    g
}
fn stories() -> [(Side, &'static Chapter); 3] {
    [
        (Side::Human, &HUMAN5),
        (Side::Beast, &BEAST5),
        (Side::God, &GOD5),
    ]
}

#[test]
fn every_road_through_the_fifth_chapter_ends() {
    for (side, chapter) in stories() {
        let forms = if side == Side::Beast { 4 } else { 3 };
        for n in 0..108u32 {
            let pick = |id: &str| match id {
                "pool" | "agent" => (n % forms) as u8,
                "gates5" => (n / 3 % 3) as u8,
                "word5" => (n / 9 % 3) as u8,
                "bridge5" => (n / 27 % 3) as u8,
                _ => (n % 3) as u8,
            };
            let g = fifth(side, 7, DONE, &pick);
            assert!(!g.talking() && g.story.goal_key().is_none(), "{n}");
            assert!((-15..=15).contains(&g.story.scale));
            assert_eq!(chapter.prefix, g.story.chapter().prefix);
            assert!(g.story.next_chapter() == Some(6) && g.story.abroad().is_none());
            assert!(!g.story.away() && g.story.young_dragon() == Some(pick("warm")));
        }
    }
}
/// Everything that is said exists, whatever was chosen before.
#[test]
fn nothing_on_the_road_is_left_unsaid() {
    for (side, chapter) in stories() {
        let mut said = vec![];
        for n in 0..4u8 {
            for (step, what) in chapter.steps {
                if *what == Step::Say {
                    let g = fifth(side, 5, step, &|_| n);
                    for scene in g.story.scenes5() {
                        assert!(!chapter.lines(&scene).is_empty(), "{side:?} {scene}");
                        said.push(scene);
                    }
                }
            }
        }
        for (scene, _) in chapter.scenes {
            let answer = chapter
                .questions
                .iter()
                .any(|q| scene.starts_with(&format!("{}.", q.0)));
            let varies = [
                "leave5.", "badge5.", "study5.", "open5.", "city5.", "gate5.", "test52.",
            ]
            .iter()
            .any(|p| scene.starts_with(p));
            assert!(
                answer || varies || said.iter().any(|s| s == scene),
                "{side:?} {scene}"
            );
        }
    }
}
#[test]
fn the_fifth_chapter_goes_on_from_any_step() {
    for (side, chapter) in stories() {
        for (id, _) in chapter.steps {
            let mut g = fifth(side, 3, id, &|_| 1);
            g.battle = None; // fights are not saved
            let mut back = GameState::from_json(&g.to_json()).unwrap();
            back.resume_story();
            assert_eq!(back.story.step, *id);
            assert_eq!(back.village.npcs.len(), g.village.npcs.len(), "{id}");
            play_to(&mut back, DONE, &|_| 0);
        }
    }
}
#[test]
fn the_road_leads_to_two_cities_and_under_them() {
    for (side, _) in stories() {
        let at = |step| fifth(side, 7, step, &|_| 0);
        assert!(!at("leave5").story.away() && there(&at("leave5"), "ichi"));
        let g = at("gates5");
        assert_eq!(g.story.ground(), Ground::Bridge);
        let mut ids: Vec<_> = g.village.npcs.iter().map(|n| &n.id).collect();
        let all = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all, "nobody is there twice");
        let inside = match side {
            Side::Beast => Ground::Castle,
            _ => Ground::City,
        };
        assert_eq!(at("desk52").story.ground(), inside);
        assert_eq!(at("chat5").story.ground(), inside);
        let g = at("armor5");
        assert!(there(&g, "armor"), "{side:?}");
        assert_eq!(at("bridge5").story.ground(), Ground::Gate);
        assert!(at("sleep5").story.sky() == Sky::Night);
    }
}
#[test]
fn goals_abroad_can_be_reached_on_foot() {
    for (side, chapter) in stories() {
        for (id, step) in chapter.steps {
            let Step::Goal(Goal::Near(x, z)) = step else {
                continue;
            };
            let mut g = fifth(side, 7, id, &|_| 0);
            for _ in 0..600 {
                if g.story.step != *id {
                    break;
                }
                let v = &mut g.village;
                v.move_player(x - v.player_x, z - v.player_z, 0.05);
                g.tick_village(0.05);
            }
            assert_ne!(g.story.step, *id, "{side:?}");
        }
    }
}
#[test]
fn what_is_packed_and_taken_home_helps_in_fights() {
    let battle = |bag: u8| {
        let g = fifth(Side::Human, 7, "tourney5", &move |id| match id {
            "bag5" => bag,
            _ => 0,
        });
        g.battle.unwrap()
    };
    let [stone, tea, gloves] = [0, 1, 2].map(battle);
    assert!(stone.attack_mult > tea.attack_mult);
    assert!(tea.mending > gloves.mending && gloves.drag_seconds > stone.drag_seconds);
    let after = |gift: u8| {
        let mut g = fifth(Side::Human, 7, DONE, &move |id| match id {
            "gift5" => gift,
            _ => 0,
        });
        g.start_battle();
        g.battle.unwrap()
    };
    let [bell, lamp, sack] = [0, 1, 2].map(after);
    assert!(bell.opening > 1.0 && lamp.opening == 1.0);
    assert!(lamp.channels[0].energy > sack.channels[0].energy);
}
#[test]
fn the_armour_and_who_stands_beside_the_hero() {
    let foe = |n: u8| {
        let g = fifth(Side::God, 7, "armor_fight5", &move |_| n);
        let b = g.battle.unwrap();
        assert!(b.seeking && b.doze.is_some());
        b.enemies[0].hp
    };
    assert!(foe(2) < EncounterDef::ARMOR.hp);
    let g = fifth(Side::God, 7, "armor_fight5", &|_| 1);
    assert!(g.story.beside("alicia"));
    let g = fifth(Side::Human, 7, "armor_fight5", &|_| 0);
    assert!(g.story.beside("ryan"));
    let g = fifth(Side::Beast, 7, "armor_fight5", &|_| 0);
    assert!(g.story.beside("envoy") && g.story.beside("buddy"));
}
/// A beginner dragging orbs at random gets through all of it.
#[test]
fn fights_of_the_fifth_chapter_are_fair_for_beginners() {
    let mut all = vec![];
    for (side, _) in stories() {
        for step in ["tourney5", "armor_fight5"] {
            for n in 0..3u8 {
                let mut won = 0;
                for seed in 0..14 {
                    let mut g = fifth(side, seed, step, &|_| n);
                    crate::state::tests::play(&mut g, 3.0);
                    won += (g.story.step != step) as u32;
                }
                all.push((side, step, n, won, fifth(side, 1, step, &|_| n).level()));
            }
        }
    }
    println!("{all:?}");
    assert!(all.iter().all(|a| (9..=14).contains(&a.3)), "{all:?} of 14");
}
