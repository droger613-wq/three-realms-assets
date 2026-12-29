//! The last chapter, played to its end in all three stories.
use super::tests::play_to;
use super::tests2::{there, Picks};
use super::tests7::seventh;
use super::*;
use crate::battle::EncounterDef;

/// Finishes seven chapters and plays on in the last one.
fn eighth(side: Side, seed: u64, goal: &str, picks: Picks) -> GameState {
    let mut g = seventh(side, seed, DONE, picks);
    assert!(g.begin_chapter() && !g.begin_chapter());
    play_to(&mut g, goal, picks);
    g
}
fn stories() -> [(Side, &'static Chapter); 3] {
    [
        (Side::Human, &HUMAN8),
        (Side::Beast, &BEAST8),
        (Side::God, &GOD8),
    ]
}

#[test]
fn every_road_leads_to_a_good_ending() {
    for (side, chapter) in stories() {
        let forms = if side == Side::Beast { 4 } else { 3 };
        for n in 0..108u32 {
            let pick = |id: &str| match id {
                "pool" | "agent" => (n % forms) as u8,
                "give8" => (n / 3 % 3) as u8,
                "back8" => (n / 9 % 3) as u8,
                "end8" => (n / 27 % 3) as u8,
                _ => (n % 3) as u8,
            };
            let mut g = eighth(side, 7, DONE, &pick);
            assert!(!g.talking() && g.story.goal_key().is_none(), "{n}");
            assert!((-23..=23).contains(&g.story.scale));
            assert_eq!(chapter.prefix, g.story.chapter().prefix);
            assert!(g.story.all_told() && !g.begin_chapter());
            assert!(!g.story.away() && g.story.cat == "微光");
            // Nothing is closed afterwards.
            assert!(g.enter_town() && g.start_harvest(crate::harvest::Area::Meadow));
        }
    }
}
/// Everything that is said exists, whatever was chosen before.
#[test]
fn nothing_behind_the_door_is_left_unsaid() {
    for (side, chapter) in stories() {
        let mut said = vec![];
        for n in 0..3u8 {
            for (step, what) in chapter.steps {
                if *what == Step::Say {
                    said.extend(eighth(side, 5, step, &|_| n).story.scenes8());
                }
            }
        }
        for (scene, _) in chapter.scenes {
            let answer = chapter
                .questions
                .iter()
                .any(|q| scene.starts_with(&format!("{}.", q.0)));
            assert!(
                answer || said.iter().any(|s| s == scene),
                "{side:?} {scene}"
            );
        }
    }
}
#[test]
fn the_last_chapter_goes_on_from_any_step() {
    for (side, chapter) in stories() {
        for (id, _) in chapter.steps {
            let mut g = eighth(side, 3, id, &|_| 1);
            g.battle = None; // fights are not saved
            let mut back = GameState::from_json(&g.to_json()).unwrap();
            back.resume_story();
            assert_eq!(back.story.step, *id);
            assert_eq!(back.village.npcs.len(), g.village.npcs.len(), "{id}");
            assert_eq!(back.village.places.len(), g.village.places.len(), "{id}");
            play_to(&mut back, DONE, &|_| 0);
        }
    }
}
/// On no step does anyone stand there twice, or on top of someone else.
#[test]
fn everybody_finds_a_place_behind_the_door() {
    for (side, chapter) in stories() {
        for (id, _) in chapter.steps {
            let g = eighth(side, 7, id, &|_| 0);
            if !g.story.away() {
                continue;
            }
            let who = &g.village.npcs;
            assert!(!who.is_empty(), "{side:?} {id}");
            for (i, a) in who.iter().enumerate() {
                for b in &who[..i] {
                    assert_ne!(a.id, b.id, "{side:?} {id}");
                    let far = (a.x - b.x).hypot(a.z - b.z);
                    assert!(far > 1.2, "{side:?} {id} {} {}", a.id, b.id);
                }
                let id = a.id.trim_end_matches(char::is_numeric);
                assert!(g.story.cast8().contains(&id), "{id}");
            }
        }
        let at = |step| eighth(side, 7, step, &|_| 0);
        assert_eq!(at("rain8").story.ground(), Ground::Crossing);
        assert_eq!(at("scale8").story.ground(), Ground::Temple);
        assert_eq!(at("dinner8").story.ground(), Ground::Summit);
        assert!(there(&at("name8"), "umbrella") && !there(&at("name8"), "haru"));
        assert!(!there(&at("clear8"), "umbrella") && there(&at("clear8"), "haru"));
        assert!(there(&at("bye8"), "haru") && !there(&at("gone8"), "haru"));
        assert!(at("dinner8").story.dinner() && !at("bye8").story.dinner());
    }
}
/// Every wrong answer gives a hint, and nothing else happens.
#[test]
fn the_riddle_waits_for_the_right_name() {
    let listen = |g: &mut GameState| {
        while g.dialogue.is_some() {
            g.next_line();
        }
    };
    for side in [Side::Human, Side::God] {
        let mut g = eighth(side, 7, "riddle8", &|_| 0);
        for wrong in [0, 0, 1, 3] {
            g.answer(wrong);
            assert!(g.dialogue.is_some());
            listen(&mut g);
            assert_eq!(g.story.step, "riddle8");
            assert!(g.question().unwrap().options[wrong as usize].1);
        }
        assert!(!g.story.picks.contains_key("riddle8"));
        g.answer(2);
        // Leaving while the right answer is being talked about loses nothing.
        let mut back = GameState::from_json(&g.to_json()).unwrap();
        back.resume_story();
        for g in [&mut g, &mut back] {
            listen(g);
            assert!(g.story.reached("falls8"));
        }
    }
    assert!(BEAST8.position("riddle8").is_none());
}
#[test]
fn rain_waits_for_a_name() {
    for (side, _) in stories() {
        let rain = |step| eighth(side, 7, step, &|_| 0).story.rain_behind_the_door();
        let all = ["rain8", "name8", "falls8", "clear8", "scale8"].map(rain);
        assert_eq!(all, [Some(false), Some(false), Some(true), None, None]);
        let at = |step| eighth(side, 7, step, &|_| 0).story;
        assert!(!at("rain8").nameless() && at("lost8").nameless() && !at("called8").nameless());
        assert!(at("cross8").looks_away("umbrella") && !at("name8").looks_away("umbrella"));
        assert!(at("clear8").one_star() && !at("name8").one_star());
    }
}
#[test]
fn the_god_has_a_body_for_one_evening() {
    let at = |step| eighth(Side::God, 7, step, &|_| 1);
    let g = at("sweet8");
    assert!(g.story.own_body() && g.story.form().is_none() && there(&g, "guru"));
    let g = at("bye8");
    assert!(!g.story.own_body() && g.story.form().is_some() && !there(&g, "guru"));
}
#[test]
fn the_ending_is_the_players_choice() {
    for (side, chapter) in stories() {
        for end in 0..3u8 {
            let pick = move |id: &str| if id == "end8" { end } else { 0 };
            let at = |step| eighth(side, 7, step, &pick);
            assert_eq!(at("scale8").story.great_scale(), Some(Scales::Leaning));
            assert_eq!(at("calm8").story.great_scale(), Some(Scales::Resting));
            assert_eq!(at("door8").story.great_scale(), Some(Scales::Ending(end)));
            let last = format!("{}.ending8.{}.3", chapter.prefix, LETTERS[end as usize]);
            let told = |g: &GameState| g.dialogue.as_ref().unwrap().lines.last().cloned();
            assert_eq!(told(&at("ending8")).unwrap().text_key, last);
        }
        // Afterwards all three can be seen at the little door.
        let mut g = eighth(side, 7, "letter8", &|_| 0);
        assert!(g.visit("endings") == crate::state::Visit::Closed);
        play_to(&mut g, DONE, &|_| 0);
        assert!(g.visit("endings") == crate::state::Visit::Endings);
        let door = g.village.places.iter().find(|p| p.id == "little_door");
        let (x, z) = door.map(|d| (d.x, d.z)).unwrap();
        for p in g.village.places.iter().filter(|p| p.id != "little_door") {
            assert!((p.x - x).hypot(p.z - z) > 4.0, "{side:?} {}", p.id);
        }
        let before = g.story.clone();
        for end in 0..4 {
            g.watch_ending(end);
            assert_eq!(g.dialogue.is_some(), end < 3);
            // Its own tune while it is being told, and only then.
            assert_eq!(g.ending_heard(), Some(end).filter(|e| *e < 3));
            while g.dialogue.is_some() {
                g.next_line();
            }
            assert_eq!(g.ending_heard(), None);
        }
        assert_eq!(g.story, before);
    }
}
#[test]
fn what_is_held_and_the_days_after_help() {
    let battle = |hold: u8| {
        let pick = move |id: &str| if id == "hold8" { hold } else { 0 };
        let g = eighth(Side::Human, 7, "stamp_fight8", &pick);
        g.battle.unwrap()
    };
    let [tail, rice, paper] = [0, 1, 2].map(battle);
    assert!(tail.attack_mult > rice.attack_mult);
    assert!(rice.base_max_hp > paper.base_max_hp);
    assert_eq!(paper.drag_seconds, tail.drag_seconds + 0.5);
    let after = |days: u8| {
        let pick = move |id: &str| if id == "days8" { days } else { 0 };
        let mut g = eighth(Side::Human, 7, DONE, &pick);
        g.start_harvest(crate::harvest::Area::Meadow);
        let run = g.harvest.take().unwrap();
        g.start_battle();
        (
            g.story.home_pace(),
            g.battle.unwrap().attack_mult,
            run.time_left,
        )
    };
    let [home, road, far] = [0, 1, 2].map(after);
    assert!(home.0 > road.0 && road.1 > far.1 && far.2 > home.2);
}
#[test]
fn the_scale_leans_to_the_side_that_is_hit() {
    let fight = |side, n: u8| eighth(side, 7, "scale_fight8", &move |_| n);
    let mut g = fight(Side::Human, 1);
    let b = g.battle.as_mut().unwrap();
    let mut lost = |element: usize| {
        let before = b.enemies[0].hp;
        b.skills = Default::default();
        b.channels[element].charges = 1;
        b.release_stored();
        (before - b.enemies[0].hp, b.tilt.unwrap().side())
    };
    let hits = [0, 0, 0, 0, 1, 1].map(&mut lost);
    let hit = hits.map(|h| h.0);
    assert!(hit[0] > hit[1] && hit[1] > hit[2] && hit[2] > hit[3]);
    assert!(hit[4] > hit[0] && hit[5] < hit[0]);
    assert!(hits[0].1 == 0.0 && hits[3].1 == -1.0 && hits[4].1 == 0.0 && hits[5].1 > 0.0);
    let hp = |side, n| fight(side, n).battle.unwrap().enemies[0].hp;
    assert!(hp(Side::Human, 2) < hp(Side::Human, 1));
    assert!(hp(Side::God, 0) == EncounterDef::SCALE.hp && hp(Side::God, 1) < hp(Side::God, 0));
    let beside = |side, n, who: &str| fight(side, n).story.beside(who);
    assert!(beside(Side::Human, 0, "ryan") && beside(Side::Beast, 0, "grum"));
    for (side, _) in stories() {
        assert!(beside(side, 1, "haru") && !beside(side, 2, "haru"));
        // Whoever stayed on the mountain is not suddenly there.
        assert!(!beside(side, 0, "lika") && !beside(side, 0, "buddy"));
    }
}
/// A beginner dragging orbs at random gets through all of it.
fn fair(side: Side) {
    let mut all = vec![];
    for step in ["stamp_fight8", "scale_fight8"] {
        for n in 0..3u8 {
            let mut won = 0;
            for seed in 0..14 {
                let mut g = eighth(side, seed, step, &|_| n);
                crate::state::tests::play(&mut g, 3.0);
                won += (g.story.step != step) as u32;
            }
            let g = eighth(side, 1, step, &|_| n);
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
