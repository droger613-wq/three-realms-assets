//! Nobody gets stuck: at every step of every chapter the screen offers a way
//! on, and what it points at can be reached.
use super::tests::{play_to, DARK, SEAT};
use super::*;

/// Calls `check` at every step of all chapters, as the player finds it.
fn every_step(option: u8, mut check: impl FnMut(&str, &GameState)) {
    for side in [0, DARK, SEAT] {
        let pick = |id: &str| match id {
            "door" => side,
            "sure" => 0,
            _ => option,
        };
        let mut g = GameState::new_story(5);
        loop {
            let chapter = g.story.chapter();
            for (id, _) in chapter.steps {
                // Some steps are only there after certain answers.
                let mut there = GameState::from_json(&g.to_json()).unwrap();
                there.resume_story();
                let here = chapter.position(&there.story.step);
                if here > chapter.position(id) {
                    continue;
                }
                if g.story.step == *id || !skipped(id, option) {
                    play_to(&mut g, id, &pick);
                    check(&format!("{}.{id}", g.story.chapter().prefix), &g);
                }
                if g.story.chapter().prefix != chapter.prefix {
                    break; // through another door
                }
            }
            if g.story.chapter().prefix != chapter.prefix {
                continue;
            }
            play_to(&mut g, DONE, &pick);
            check(&format!("{}.done", g.story.chapter().prefix), &g);
            if !g.begin_chapter() {
                break;
            }
        }
        assert_eq!(g.story.part, 8);
        let door = [(0, Side::Human), (DARK, Side::Beast), (SEAT, Side::God)];
        assert!(door.contains(&(side, g.story.side())));
    }
}
fn skipped(id: &str, option: u8) -> bool {
    id == "duel" && option != 0
}
#[test]
fn every_step_shows_a_way_on() {
    let mut bad = vec![];
    for option in 0..3 {
        every_step(option, |id, g| {
            let s = &g.story;
            let mut say = |what: &str| bad.push(format!("{id}: {what}"));
            if s.step == DONE && s.next_chapter().is_none() && s.part != 8 {
                say("no next chapter");
            }
            let menu = !s.away() && !s.in_forest();
            match s.now() {
                // The button to try again is not in the settlement.
                Some(Step::Fight(_)) if g.in_town => say("fight in the settlement"),
                Some(Step::Goal(goal)) => {
                    if g.goal_spot().is_none() {
                        say("points nowhere");
                    }
                    let needs_menu = !matches!(goal, Goal::Near(..));
                    if needs_menu && !menu && !g.in_town {
                        say("no menu to get there");
                    }
                    if matches!(goal, Goal::Town | Goal::Raise) && !s.town_open() {
                        say("settlement closed");
                    }
                }
                Some(Step::Say) if g.dialogue.is_none() => say("nobody speaks"),
                Some(Step::Pick | Step::Ask | Step::Riddle(_)) if g.question().is_none() => {
                    say("no question")
                }
                Some(Step::Name | Step::NameBuddy | Step::NameDragon | Step::NameCat)
                    if g.naming().is_none() =>
                {
                    say("nothing to name")
                }
                _ => {}
            }
        });
    }
    bad.sort();
    bad.dedup();
    assert!(bad.is_empty(), "{bad:#?}");
}
/// Every spot that can be walked to from where the player is.
fn spots(v: &Village) -> Vec<(f32, f32)> {
    let n = (v.bounds * 2.0) as i32;
    let at = |i: i32| i as f32 * 0.5;
    let solid = |x: f32, z: f32| {
        let mut round = v.places.iter().map(|p| (p.x, p.z, 2.4));
        let hit = |(a, b, r): (f32, f32, f32)| (a - x).hypot(b - z) < r;
        round.any(hit) || hit(v.round)
    };
    let start = |p: f32| (p * 2.0).round() as i32;
    let mut seen = vec![(start(v.player_x), start(v.player_z))];
    let mut next = 0;
    while next < seen.len() {
        let (i, j) = seen[next];
        next += 1;
        for (i, j) in [(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)] {
            let inside = i.abs() <= n && j.abs() <= n && !solid(at(i), at(j));
            if inside && !seen.contains(&(i, j)) {
                seen.push((i, j));
            }
        }
    }
    let far = seen.into_iter().filter(|(i, j)| i % 3 == 0 && j % 3 == 0);
    far.map(|(i, j)| (at(i), at(j))).collect()
}
/// Tapping the goal once is enough, wherever the player happens to stand.
#[test]
fn every_goal_can_be_walked_to() {
    let mut bad = vec![];
    every_step(0, |id, g| {
        let Some(Step::Goal(Goal::Near(x, z))) = g.story.now() else {
            return;
        };
        let near = |v: &Village| (v.player_x - x).hypot(v.player_z - z) <= NEAR;
        for from in spots(&g.village) {
            let mut v = g.village.clone();
            (v.player_x, v.player_z) = from;
            for _ in 0..500 {
                v.move_player(x - v.player_x, z - v.player_z, 0.05);
                if near(&v) {
                    break;
                }
            }
            if !near(&v) {
                let end = (v.player_x, v.player_z);
                bad.push(format!("{id} ({x},{z}) from {from:?} ends at {end:.1?}"));
            }
        }
    });
    assert!(
        bad.is_empty(),
        "{} {:#?}",
        bad.len(),
        &bad[..bad.len().min(60)]
    );
}
