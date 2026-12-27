//! Chapter 6, played to its end in all three stories.
use super::tests::play_to;
use super::tests2::{there, Picks};
use super::tests5::fifth;
use super::*;
use crate::battle::{EncounterDef, ICE};

/// Finishes five chapters and plays on in the sixth.
pub(super) fn sixth(side: Side, seed: u64, goal: &str, picks: Picks) -> GameState {
    let mut g = fifth(side, seed, DONE, picks);
    assert!(g.begin_chapter() && !g.begin_chapter());
    play_to(&mut g, goal, picks);
    g
}
fn stories() -> [(Side, &'static Chapter); 3] {
    [
        (Side::Human, &HUMAN6),
        (Side::Beast, &BEAST6),
        (Side::God, &GOD6),
    ]
}

#[test]
fn every_road_through_the_sixth_chapter_ends() {
    for (side, chapter) in stories() {
        let forms = if side == Side::Beast { 4 } else { 3 };
        for n in 0..108u32 {
            let pick = |id: &str| match id {
                "pool" | "agent" => (n % forms) as u8,
                "pot6" => (n / 3 % 3) as u8,
                "heart6" => (n / 9 % 3) as u8,
                "road6" => (n / 27 % 3) as u8,
                _ => (n % 3) as u8,
            };
            let g = sixth(side, 7, DONE, &pick);
            assert!(!g.talking() && g.story.goal_key().is_none(), "{n}");
            assert!((-18..=18).contains(&g.story.scale));
            assert_eq!(chapter.prefix, g.story.chapter().prefix);
            assert!(g.story.next_chapter() == Some(7) && g.story.between_cities().is_none());
            assert!(!g.story.away() && g.story.young_dragon() == Some(pick("warm")));
        }
    }
}
/// Everything that is said exists, whatever was chosen before.
#[test]
fn nothing_between_the_cities_is_left_unsaid() {
    for (side, chapter) in stories() {
        let mut said = vec![];
        for n in 0..4u8 {
            for (step, what) in chapter.steps {
                if *what == Step::Say {
                    let g = sixth(side, 5, step, &|_| n);
                    for scene in g.story.scenes6() {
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
            let varies = ["badge6.", "after6.", "packed6.", "back6.", "gate6."]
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
fn the_sixth_chapter_goes_on_from_any_step() {
    for (side, chapter) in stories() {
        for (id, _) in chapter.steps {
            let mut g = sixth(side, 3, id, &|_| 1);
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
fn goals_between_the_cities_can_be_reached_on_foot() {
    for (side, chapter) in stories() {
        for (id, step) in chapter.steps {
            let Step::Goal(Goal::Near(x, z)) = step else {
                continue;
            };
            let mut g = sixth(side, 7, id, &|_| 0);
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
fn the_soup_goes_to_both_cities_and_everybody_has_a_place() {
    for (side, chapter) in stories() {
        for (id, _) in chapter.steps {
            let g = sixth(side, 7, id, &|_| 0);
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
                assert!(g
                    .story
                    .cast6()
                    .contains(&a.id.trim_end_matches(char::is_numeric)));
            }
        }
        let at = |step| sixth(side, 7, step, &|_| 0);
        let ground = |step| at(step).story.ground();
        assert!(!at("leave6").story.away() && !at("set6").story.away());
        assert_eq!(ground("pot6"), Ground::Bridge);
        assert_eq!(ground("gate6"), Ground::Gate);
        assert!(there(&at("gate6"), "umbrella") && there(&at("tail6"), "umbrella"));
        let inside = match side {
            Side::Beast => Ground::Castle,
            _ => Ground::City,
        };
        assert_eq!(ground("desk62"), inside);
        assert_eq!(ground("frost_fight6"), inside);
        // Both kings are up for breakfast on the bridge.
        let g = at("road6");
        assert!(g.story.bridge_joined() && g.story.sky() == Sky::Day);
        for king in ["king", "grum"] {
            assert!(there(&g, king) && !g.story.lies_down(king), "{side:?}");
        }
        assert!(!at("speak6").story.bridge_joined());
        assert_eq!(at("tail6").story.sky(), Sky::Dusk);
        let g = at("sleep6");
        assert!(g.story.sky() == Sky::Night && g.story.sky_cracks());
        assert!(g.village.npcs.iter().any(|n| g.story.lies_down(&n.id)));
        assert!(!at(DONE).story.sky_cracks());
    }
}
#[test]
fn the_kings_sleep_until_the_gate_is_shut() {
    let g = sixth(Side::Human, 7, "throne6", &|_| 0);
    assert!(there(&g, "king") && g.story.lies_down("king"));
    let g = sixth(Side::Human, 7, "wake6", &|_| 0);
    assert!(there(&g, "king") && !g.story.lies_down("king"));
    let g = sixth(Side::Beast, 7, "wake6", &|_| 0);
    assert!(there(&g, "grum") && g.story.lies_down("grum"));
}
#[test]
fn soup_and_presents_help_in_fights() {
    let battle = |soup: u8| {
        let g = sixth(Side::Human, 7, "guard_fight6", &move |id| match id {
            "soup6" => soup,
            _ => 0,
        });
        g.battle.unwrap()
    };
    let [spicy, sweet, slow] = [0, 1, 2].map(battle);
    assert!(spicy.attack_mult > sweet.attack_mult);
    assert!(sweet.base_max_hp > slow.base_max_hp);
    assert!(slow.enemies[0].speed < sweet.enemies[0].speed);
    let after = |gift: u8| {
        let mut g = sixth(Side::Human, 7, DONE, &move |id| match id {
            "gift6" => gift,
            _ => 0,
        });
        let seconds = {
            g.start_harvest(crate::harvest::Area::Meadow);
            g.harvest.take().unwrap().time_left
        };
        g.start_battle();
        (g.battle.unwrap().base_max_hp, seconds, g.story.sweeten(80))
    };
    let [scarf, map, sugar] = [0, 1, 2].map(after);
    assert!(scarf.0 > map.0 && map.1 > scarf.1 && sugar.2 > map.2);
}
/// Long chains crack the ice sooner, and then everything hurts more.
#[test]
fn the_ice_of_the_frost_king_cracks_and_grows_back() {
    let fight = |n: u8| {
        let g = sixth(Side::God, 7, "frost_fight6", &move |_| n);
        (g.battle.unwrap(), g.story)
    };
    let (mut b, story) = fight(1);
    assert!(b.ice == Some(ICE) && !b.bare() && story.beside("sephia"));
    b.ice = Some(0.0);
    assert!(b.bare());
    b.ice = Some(-0.1);
    b.tick(0.2);
    assert!(b.ice == Some(ICE) && !b.bare());
    assert!(fight(2).0.enemies[0].hp < EncounterDef::FROST.hp);
    assert!(fight(0).0.attack_mult > b.attack_mult);
    let beside = |side, n, who: &str| {
        let g = sixth(side, 7, "frost_fight6", &move |_| n);
        g.story.beside(who)
    };
    assert!(beside(Side::Human, 0, "ryan") && beside(Side::Human, 1, "fio"));
    assert!(beside(Side::Beast, 0, "tiger") && beside(Side::Beast, 1, "buddy"));
}
/// A beginner dragging orbs at random gets through all of it.
fn fair(side: Side, first: &str) {
    let mut all = vec![];
    for step in [first, "frost_fight6"] {
        for n in 0..3u8 {
            let mut won = 0;
            for seed in 0..14 {
                let mut g = sixth(side, seed, step, &|_| n);
                crate::state::tests::play(&mut g, 3.0);
                won += (g.story.step != step) as u32;
            }
            let g = sixth(side, 1, step, &|_| n);
            all.push((step, n, won, g.level()));
        }
    }
    println!("{side:?} {all:?}");
    assert!(all.iter().all(|a| (9..=14).contains(&a.2)), "{all:?} of 14");
}
#[test]
fn fights_of_the_human_story_are_fair() {
    fair(Side::Human, "guard_fight6");
}
#[test]
fn fights_of_the_monster_story_are_fair() {
    fair(Side::Beast, "chill_fight6");
}
#[test]
fn fights_of_the_gods_story_are_fair() {
    fair(Side::God, "chill_fight6");
}
