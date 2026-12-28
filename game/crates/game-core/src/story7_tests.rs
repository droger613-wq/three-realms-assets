//! Chapter 7, played to its end in all three stories.
use super::tests::play_to;
use super::tests2::{there, Picks};
use super::tests6::sixth;
use super::*;
use crate::battle::EncounterDef;

/// Finishes six chapters and plays on in the seventh.
pub(super) fn seventh(side: Side, seed: u64, goal: &str, picks: Picks) -> GameState {
    let mut g = sixth(side, seed, DONE, picks);
    assert!(g.begin_chapter() && !g.begin_chapter());
    play_to(&mut g, goal, picks);
    g
}
fn stories() -> [(Side, &'static Chapter); 3] {
    [
        (Side::Human, &HUMAN7),
        (Side::Beast, &BEAST7),
        (Side::God, &GOD7),
    ]
}

#[test]
fn every_road_through_the_seventh_chapter_ends() {
    for (side, chapter) in stories() {
        let forms = if side == Side::Beast { 4 } else { 3 };
        for n in 0..108u32 {
            let pick = |id: &str| match id {
                "pool" | "agent" => (n % forms) as u8,
                "lamp7" => (n / 3 % 3) as u8,
                "who7" => (n / 9 % 3) as u8,
                "watch7" => (n / 27 % 3) as u8,
                _ => (n % 3) as u8,
            };
            let g = seventh(side, 7, DONE, &pick);
            assert!(!g.talking() && g.story.goal_key().is_none(), "{n}");
            assert!((-21..=21).contains(&g.story.scale));
            assert_eq!(chapter.prefix, g.story.chapter().prefix);
            assert!(g.story.next_chapter() == Some(8) && g.story.on_top().is_none());
            assert!(!g.story.away() && g.story.young_dragon() == Some(pick("warm")));
            assert!(g.story.dragon_grown());
        }
    }
}
/// Everything that is said exists, whatever was chosen before.
#[test]
fn nothing_on_the_mountain_is_left_unsaid() {
    for (side, chapter) in stories() {
        let mut said = vec![];
        for n in 0..4u8 {
            for (step, what) in chapter.steps {
                if *what == Step::Say {
                    let g = seventh(side, 5, step, &|_| n);
                    for scene in g.story.scenes7() {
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
            let varies = scene.starts_with("door7.");
            assert!(
                answer || varies || said.iter().any(|s| s == scene),
                "{side:?} {scene}"
            );
        }
    }
}
#[test]
fn the_seventh_chapter_goes_on_from_any_step() {
    for (side, chapter) in stories() {
        for (id, _) in chapter.steps {
            let mut g = seventh(side, 3, id, &|_| 1);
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
fn goals_on_the_mountain_can_be_reached_on_foot() {
    for (side, chapter) in stories() {
        for (id, step) in chapter.steps {
            let Step::Goal(Goal::Near(x, z)) = step else {
                continue;
            };
            let mut g = seventh(side, 7, id, &|_| 0);
            if !g.story.away() {
                continue; // as in every chapter before
            }
            // There is a way to go: nothing is found where one stands.
            let v = &g.village;
            assert!(
                (v.player_x - x).hypot(v.player_z - z) > NEAR,
                "{side:?} {id}"
            );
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
/// On no step does anyone stand there twice, or on top of someone else.
#[test]
fn everybody_finds_a_place_on_the_mountain() {
    for (side, chapter) in stories() {
        for (id, _) in chapter.steps {
            let g = seventh(side, 7, id, &|_| 0);
            if !g.story.away() {
                continue;
            }
            let who = &g.village.npcs;
            for (i, a) in who.iter().enumerate() {
                for b in &who[..i] {
                    assert_ne!(a.id, b.id, "{side:?} {id}");
                    let far = (a.x - b.x).hypot(a.z - b.z);
                    assert!(far > 1.2, "{side:?} {id} {} {}", a.id, b.id);
                }
                assert!(
                    g.story
                        .cast7()
                        .contains(&a.id.trim_end_matches(char::is_numeric)),
                    "{}",
                    a.id
                );
            }
        }
        let at = |step| seventh(side, 7, step, &|_| 0);
        let g = at("morning7");
        assert!(g.story.ground() == Ground::Bridge && g.story.bridge_joined());
        assert!(there(&g, "king") && there(&g, "grum") && !g.story.sky_cracks());
        assert!(!at("supply7").story.away() && !at("set7").story.away());
        assert_eq!(at("top7").story.ground(), Ground::Summit);
        assert_eq!(at("camp7").story.sky(), Sky::Night);
        // The crack grows, and in the end somebody stands in it.
        let wide = ["top7", "dusk7", "door7"].map(|s| at(s).story.crack());
        assert_eq!(wide, [Some(0), Some(1), Some(2)]);
        assert!(there(&at("door7"), "umbrella") && !there(&at("gone7"), "umbrella"));
        let named = at("find72").story;
        assert!(!named.unnamed(0) && named.unnamed(1) && named.unnamed(2));
    }
}
#[test]
fn the_dragon_grows_when_it_wants_to_shelter_everyone() {
    for (side, _) in stories() {
        let big = |step| seventh(side, 7, step, &|_| 0).story.dragon_grown();
        assert!(!big("morning7") && !big("grow7") && big("grown7") && big("fly7"));
        assert!(!sixth(side, 7, DONE, &|_| 0).story.dragon_grown());
        assert!(seventh(side, 7, "fly7", &|_| 0).story.takes_off());
    }
}
#[test]
fn rice_and_presents_help_in_fights() {
    let battle = |rice: u8| {
        let g = seventh(Side::Human, 7, "shade_fight7", &move |id| match id {
            "rice7" => rice,
            _ => 0,
        });
        g.battle.unwrap()
    };
    let [plum, salmon, salt] = [0, 1, 2].map(battle);
    assert!(plum.attack_mult > salmon.attack_mult);
    assert!(salmon.base_max_hp > salt.base_max_hp);
    assert_eq!(salt.drag_seconds, plum.drag_seconds + 0.5);
    let after = |gift: u8| {
        let mut g = seventh(Side::Human, 7, DONE, &move |id| match id {
            "gift7" => gift,
            _ => 0,
        });
        let area = crate::harvest::Area::Meadow;
        g.start_harvest(area);
        let mut run = g.harvest.take().unwrap();
        run.report.grass = 1;
        g.friends_gather(&mut run);
        g.start_battle();
        let b = g.battle.unwrap();
        (b.basic_mult, run.report.items[area.specialty()], b.chain)
    };
    let [cloth, star, flag] = [0, 1, 2].map(after);
    assert!(cloth.0 > star.0 && star.1 > cloth.1 && flag.2 > star.2);
}
#[test]
fn the_white_shape_makes_orbs_forget() {
    let fight = |side, n: u8| seventh(side, 7, "blank_fight7", &move |_| n);
    let mut g = fight(Side::Human, 1);
    let b = g.battle.as_mut().unwrap();
    assert_eq!(b.board.blanks(), 0);
    b.tick(5.1);
    assert_eq!(b.board.blanks(), 3);
    for _ in 0..20 {
        b.base_hp = 100.0;
        b.tick(9.1);
    }
    // There is always enough left to play with.
    assert_eq!(b.board.blanks(), 8);
    let hp = |side, n| fight(side, n).battle.unwrap().enemies[0].hp;
    assert!(hp(Side::Human, 2) < hp(Side::Human, 1));
    assert!(hp(Side::God, 0) == EncounterDef::BLANK.hp && hp(Side::God, 1) < hp(Side::God, 0));
    let beside = |side, n, who: &str| fight(side, n).story.beside(who);
    assert!(beside(Side::Human, 0, "ryan") && beside(Side::Human, 1, "fio"));
    assert!(beside(Side::Beast, 0, "owl") && beside(Side::Beast, 1, "buddy"));
    assert!(beside(Side::God, 1, "sephia") && !beside(Side::God, 2, "sephia"));
}
/// A beginner dragging orbs at random gets through all of it.
fn fair(side: Side) {
    let mut all = vec![];
    for step in ["shade_fight7", "blank_fight7"] {
        for n in 0..3u8 {
            let mut won = 0;
            for seed in 0..14 {
                let mut g = seventh(side, seed, step, &|_| n);
                crate::state::tests::play(&mut g, 3.0);
                won += (g.story.step != step) as u32;
            }
            let g = seventh(side, 1, step, &|_| n);
            all.push((step, n, won, g.level()));
        }
    }
    println!("{side:?} {all:?}");
    assert!(all.iter().all(|a| (9..=14).contains(&a.2)), "{all:?} of 14");
}
#[test]
fn fights_of_the_human_story_are_fair() {
    fair(Side::Human);
}
#[test]
fn fights_of_the_monster_story_are_fair() {
    fair(Side::Beast);
}
#[test]
fn fights_of_the_gods_story_are_fair() {
    fair(Side::God);
}
