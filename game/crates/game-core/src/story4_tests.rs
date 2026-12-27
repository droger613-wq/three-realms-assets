//! Chapter 4, played to its end in all three stories.
use super::tests::play_to;
use super::tests2::{there, Picks};
use super::tests3::third;
use super::*;
use crate::battle::EncounterDef;

/// Finishes three chapters and plays on in the fourth.
fn fourth(side: Side, seed: u64, goal: &str, picks: Picks) -> GameState {
    let mut g = third(side, seed, DONE, picks);
    assert_eq!(g.story.next_chapter(), Some(4));
    assert!(g.begin_chapter() && !g.begin_chapter());
    play_to(&mut g, goal, picks);
    g
}
fn stories() -> [(Side, &'static Chapter); 3] {
    [
        (Side::Human, &HUMAN4),
        (Side::Beast, &BEAST4),
        (Side::God, &GOD4),
    ]
}

#[test]
fn every_road_through_the_fourth_chapter_ends() {
    for (side, chapter) in stories() {
        let forms = if side == Side::Beast { 4 } else { 3 };
        for n in 0..108u32 {
            let pick = |id: &str| match id {
                "pool" | "agent" => (n % forms) as u8,
                "lead" => (n / 3 % 3) as u8,
                "mural" | "chair" => (n / 9 % 3) as u8,
                "guard" => (n / 27 % 3) as u8,
                _ => (n % 3) as u8,
            };
            let g = fourth(side, 7, DONE, &pick);
            assert!(!g.talking() && g.story.goal_key().is_none(), "{n}");
            assert!((-12..=12).contains(&g.story.scale));
            assert_eq!(chapter.prefix, g.story.chapter().prefix);
            assert!(g.story.next_chapter() == Some(5) && g.story.below().is_none());
            assert!(!g.story.winter() && !g.town.snow);
            assert_eq!(g.story.young_dragon(), Some(pick("warm")));
            assert_eq!(g.story.grown(), side == Side::Beast);
        }
    }
}
/// Everything that is said exists, whatever was chosen before.
#[test]
fn nothing_below_is_left_unsaid() {
    for (side, chapter) in stories() {
        let mut said = vec![];
        for n in 0..4u8 {
            for (step, what) in chapter.steps {
                if *what == Step::Say {
                    let g = fourth(side, 5, step, &|_| n);
                    for scene in g.story.scenes4() {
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
            let varies = ["umbrella4.", "deep4.", "melt.", "packed4.", "gate4."]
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
fn the_fourth_chapter_goes_on_from_any_step() {
    for (side, chapter) in stories() {
        for (id, _) in chapter.steps {
            let mut g = fourth(side, 3, id, &|_| 1);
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
fn the_way_leads_down_and_back() {
    for (side, _) in stories() {
        let at = |step| fourth(side, 7, step, &|_| 0);
        let g = at("melt");
        assert!(!g.story.away() && there(&g, "cloak"));
        let g = at("lunch4");
        assert!(!g.story.winter() && g.story.sky() == Sky::Day);
        assert!(there(&at("supply4"), "ichi"));
        let g = at("gate4");
        assert!(g.story.ground() == Ground::Ruins && there(&g, "captain"));
        assert_eq!(at("sign1").story.ground(), Ground::Hall);
        assert_eq!(at("hall4").story.ground(), Ground::Hall);
        assert_eq!(at("room4").story.ground(), Ground::Room);
        let g = at("deep4");
        assert!(g.story.ground() == Ground::Deep && there(&g, "shadow"));
        assert_eq!(g.story.sky(), Sky::Night);
        assert!(!there(&at("close4"), "shadow"));
        let g = at("umbrella4");
        assert!(!g.story.away() && there(&g, "umbrella") && g.story.sky() == Sky::Night);
    }
}
#[test]
fn goals_below_can_be_reached_on_foot() {
    for (side, chapter) in stories() {
        for (id, step) in chapter.steps {
            let Step::Goal(Goal::Near(x, z)) = step else {
                continue;
            };
            let mut g = fourth(side, 7, id, &|_| 0);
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
fn lunch_and_plate_help_in_fights() {
    let battle = |lunch: u8| {
        let g = fourth(Side::Human, 7, "shades", &move |id| match id {
            "lunch4" => lunch,
            _ => 0,
        });
        g.battle.unwrap()
    };
    let [soup, warm, sweet] = [0, 1, 2].map(battle);
    assert!(soup.base_max_hp > warm.base_max_hp);
    assert!(warm.mending > sweet.mending && sweet.drag_seconds > soup.drag_seconds);
    let after = |plate: u8| {
        let mut g = fourth(Side::Human, 7, DONE, &move |id| match id {
            "plate" => plate,
            _ => 0,
        });
        g.start_battle();
        g.battle.unwrap()
    };
    let [shield, bell, lamp] = [0, 1, 2].map(after);
    assert!(shield.base_damage_mult < bell.base_damage_mult);
    assert!(bell.slow_left > 0.0 && lamp.slow_left == 0.0);
    assert!(lamp.drag_seconds > shield.drag_seconds);
}
#[test]
fn chains_slow_the_shadow() {
    let mut g = fourth(Side::Human, 7, "shadow_fight", &|_| 2);
    assert!(g.story.fight() == Some(Fight::Shadow));
    let b = g.battle.as_mut().unwrap();
    assert!(b.lantern);
    crate::state::tests::play(&mut g, 3.0);
    let foe = |n: u8| {
        let g = fourth(Side::God, 7, "shadow_fight", &move |_| n);
        g.battle.unwrap().enemies[0].hp
    };
    assert!(foe(0) < EncounterDef::SHADOW.hp);
    let g = fourth(Side::God, 7, "shadow_fight", &|_| 1);
    assert!(g.story.beside("sephia"));
    let g = fourth(Side::Beast, 7, "shadow_fight", &|_| 0);
    assert!(g.story.beside("captain") && g.story.beside("buddy"));
}
/// A beginner dragging orbs at random gets through all of it.
#[test]
fn fights_of_the_fourth_chapter_are_fair_for_beginners() {
    let mut all = vec![];
    for (side, _) in stories() {
        for step in ["shades", "shadow_fight"] {
            for n in 0..3u8 {
                let mut won = 0;
                for seed in 0..14 {
                    let mut g = fourth(side, seed, step, &|_| n);
                    crate::state::tests::play(&mut g, 3.0);
                    won += (g.story.step != step) as u32;
                }
                all.push((side, step, n, won, fourth(side, 1, step, &|_| n).level()));
            }
        }
    }
    println!("{all:?}");
    assert!(all.iter().all(|a| (9..=14).contains(&a.3)), "{all:?} of 14");
}
