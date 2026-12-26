use super::*;
use crate::state::GameState;

/// Someone who circles the field and picks the first skill offered.
fn beginner(run: &mut Harvest, rng: &mut Rng, moving: bool) {
    let mut t = 0.0f32;
    while !run.finished {
        run.choose(0);
        let steer = if moving {
            let a = t * 0.45;
            // Spiral out and back so new ground keeps coming up.
            let r = 5.0 + 11.0 * (t * 0.12).sin().abs();
            (a.cos() * r - run.x, a.sin() * r - run.z)
        } else {
            (0.0, 0.0)
        };
        run.tick(0.05, steer.0, steer.1, rng);
        run.strikes.clear();
        t += 0.05;
    }
}
fn start(area: Area, level: u32, seed: u64) -> (Harvest, Rng) {
    let mut g = GameState::new_game(seed);
    g.progression.level = level;
    let mut rng = Rng::new(seed);
    (Harvest::new(area, &g.loadout(), &mut rng), rng)
}

#[test]
fn beginner_finishes_first_area_with_a_full_bag() {
    for seed in 1..=8 {
        let (mut run, mut rng) = start(Area::Meadow, 1, seed);
        beginner(&mut run, &mut rng, true);
        let r = &run.report;
        println!("{seed}: hp {:.0} lv {} {r:?}", run.hp, run.level);
        assert!(r.full_time, "seed {seed} went down");
        assert!(r.kills >= 30 && r.grass >= 150, "{r:?}");
        assert!(r.items["herb"] >= 15, "{r:?}");
        assert!((6..=16).contains(&run.level), "level {}", run.level);
    }
}
#[test]
fn each_area_is_rich_in_its_specialty() {
    for area in Area::ALL {
        let (mut run, mut rng) = start(area, area.level(), 3);
        beginner(&mut run, &mut rng, true);
        let items = &run.report.items;
        println!("{area:?} hp {:.0} {:?}", run.hp, run.report);
        let best = ["herb", "wood", "ore"]
            .into_iter()
            .max_by_key(|i| items.get(*i).copied().unwrap_or(0));
        assert_eq!(best, Some(area.specialty()), "{items:?}");
    }
}
#[test]
fn standing_still_gathers_far_less() {
    let bag = |moving| {
        let (mut run, mut rng) = start(Area::Meadow, 1, 5);
        beginner(&mut run, &mut rng, moving);
        run.report.items.values().sum::<u32>() - run.report.items.get("meat").unwrap_or(&0)
    };
    assert!(bag(true) > bag(false) * 2);
}
#[test]
fn waits_for_a_choice_and_wakes_that_skill() {
    let (mut run, mut rng) = start(Area::Meadow, 1, 2);
    assert_eq!(run.offer.len(), 3);
    run.tick(1.0, 1.0, 0.0, &mut rng);
    assert_eq!(run.time_left, RUN_SECONDS);
    let e = run.offer[1];
    assert!(run.choose(1));
    assert_eq!(run.power[e as usize], 1);
    assert!(!run.choose(0));
}
#[test]
fn stronger_learned_skill_mows_harder() {
    let kills = |id: &str| {
        let (mut run, mut rng) = start(Area::Quarry, 1, 4);
        run.skills = [const { None }; OrbColor::COUNT];
        run.skills[0] = Some(EquippedSkill {
            id: id.into(),
            level: 1,
        });
        run.offer = vec![OrbColor::Fire];
        beginner(&mut run, &mut rng, true);
        run.report.kills
    };
    assert!(kills("inferno_wave") > kills("temperature_control"));
}
#[test]
fn leaving_early_keeps_the_bag() {
    let (mut run, _) = start(Area::Meadow, 1, 2);
    run.drops.push(Drop {
        id: 1,
        item: "ore".into(),
        x: 9.0,
        z: 9.0,
    });
    run.finish();
    assert_eq!(run.report.items["ore"], 1);
    assert!(!run.report.full_time);
}
#[test]
fn ignoring_a_hard_area_ends_in_being_carried_home() {
    let (mut run, mut rng) = start(Area::Quarry, 1, 3);
    run.power = [0; OrbColor::COUNT];
    run.offer.clear();
    while !run.finished {
        run.offer.clear(); // never wakes a skill
        run.tick(0.05, 0.0, 0.0, &mut rng);
    }
    println!("left {:.0}s", run.time_left);
    assert!(run.report.down && !run.report.full_time);
}
#[test]
fn a_few_runs_bring_enough_ore_to_forge() {
    for area in Area::ALL {
        let mut found = 0;
        for seed in 1..=8 {
            let (mut run, mut rng) = start(area, area.level(), seed);
            beginner(&mut run, &mut rng, true);
            let ore = |e: &OrbColor| run.report.items.get(e.ore()).copied().unwrap_or(0);
            found += area.elements().iter().map(ore).sum::<u32>();
        }
        let each = found as f32 / 8.0 / area.elements().len() as f32;
        println!("{area:?} {each:.1} of each ore a run");
        assert!((1.0..4.5).contains(&each), "{area:?} {each}");
    }
}
#[test]
fn better_metals_take_more_runs() {
    let mut found = [0u32; 4];
    for seed in 1..=40 {
        let (mut run, mut rng) = start(Area::Quarry, 5, seed);
        beginner(&mut run, &mut rng, true);
        for m in Metal::ALL {
            found[m as usize] += run.report.items.get(m.ore()).copied().unwrap_or(0);
        }
    }
    println!("metal ore in 40 quarry runs {found:?}");
    assert!(found.windows(2).all(|w| w[0] > w[1]), "{found:?}");
    assert!(found[3] >= 8, "{found:?}");
}
