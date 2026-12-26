use super::*;

pub fn loadout(skills: &[(&str, u8)], weapon: WeaponKind) -> Loadout {
    let owned: Vec<Skill> = skills
        .iter()
        .map(|(id, level)| Skill {
            id: id.to_string(),
            level: *level,
            exp: 0,
        })
        .collect();
    Loadout {
        form: None,
        mending: 0.0,
        skills: best_skills(&owned),
        weapon,
        boost: None,
        rested: false,
        weapon_level: 1,
        stats: Stats::at_level(1),
        bonuses: BranchBonus::default(),
    }
}
fn battle(skills: &[(&str, u8)]) -> (Battle, Rng) {
    let mut rng = Rng::new(3);
    let b = Battle::new(
        &mut rng,
        EncounterDef::CHAPTER1,
        &loadout(skills, WeaponKind::Sword),
    );
    (b, rng)
}

#[test]
fn each_effect_kind_does_something_different() {
    let fire = OrbColor::Fire as usize;
    let (mut none, _) = battle(&[]);
    none.cast(fire, 1.0);
    let plain = none.enemies[0].hp;

    let (mut damage, _) = battle(&[("fireball", 1)]);
    damage.cast(fire, 1.0);
    assert!(damage.enemies[0].hp < plain);

    let (mut shield, _) = battle(&[("burn_ward", 1)]);
    shield.cast(fire, 1.0);
    assert!(shield.shield > 0.0);
    shield.enemies[0].x = 0.0;
    shield.tick(0.1);
    assert_eq!(shield.base_hp, shield.base_max_hp, "shield absorbs first");

    let (mut heal, _) = battle(&[("campfire_blessing", 1)]);
    heal.base_hp = 20.0;
    heal.cast(fire, 1.0);
    assert!(heal.base_hp > 20.0 && heal.base_hp <= heal.base_max_hp);

    let (mut control, _) = battle(&[("weakness_sight", 1)]);
    let x = control.enemies[4].x;
    control.cast(fire, 1.0);
    assert!(control.slow_left > 0.0 && control.enemies[4].x > x);

    let (mut buff, _) = battle(&[("forge_heat", 1)]);
    buff.cast(fire, 1.0);
    assert!(buff.buff_mult > 1.3 && buff.buff_left > 0.0);
    buff.tick(6.0);
    assert_eq!(buff.buff_mult, 1.0, "buff expires");
}
#[test]
fn stronger_skill_and_higher_level_hit_harder() {
    let fire = OrbColor::Fire as usize;
    let hp = |id, level| {
        let (mut b, _) = battle(&[(id, level)]);
        b.enemies[0].hp = 1000.0;
        b.cast(fire, 1.0);
        b.enemies[0].hp
    };
    assert!(hp("inferno_wave", 1) < hp("fireball", 1));
    assert!(hp("fireball", 9) < hp("fireball", 1));
}
#[test]
fn player_level_and_weapon_matter() {
    let mut rng = Rng::new(1);
    let mut low = loadout(&[], WeaponKind::Bow);
    let b1 = Battle::new(&mut rng, EncounterDef::CHAPTER1, &low);
    low.stats = Stats::at_level(10);
    let b10 = Battle::new(&mut rng, EncounterDef::CHAPTER1, &low);
    assert!(b10.attack_mult > b1.attack_mult && b10.base_hp > b1.base_hp);
    assert!(b10.base_damage_mult < b1.base_damage_mult);
    assert_eq!(b1.weapon, WeaponKind::Bow);
    assert!((b1.attack_mult - 1.0).abs() < 1e-6 && (b1.base_damage_mult - 1.0).abs() < 1e-6);
}
#[test]
fn both_release_modes_train_equally() {
    let run = |mode| {
        let (mut b, _) = battle(&[("fireball", 1)]);
        let mut rng = Rng::new(5);
        b.set_mode(mode);
        for e in &mut b.enemies {
            e.hp = 1e9;
        }
        for i in 0..40 {
            b.board.drag_towards(i % 30, (i * 7 + 3) % 30);
            b.resolve_board(&mut rng);
            b.release_stored();
        }
        (b.skill_exp, b.martial_exp)
    };
    let instant = run(ReleaseMode::Instant);
    assert!(instant.1 > 0);
    assert_eq!(instant, run(ReleaseMode::Magazine { max_charges: 3 }));
}
#[test]
fn leaving_magazine_mode_casts_what_was_stored() {
    let (mut b, _) = battle(&[]);
    b.set_mode(ReleaseMode::Magazine { max_charges: 3 });
    b.channels[0].feed(10);
    assert_eq!(b.stored_charges(), 2);
    b.set_mode(ReleaseMode::Instant);
    assert_eq!(b.stored_charges(), 0);
    assert!(b.enemies[0].hp < b.enemies[0].max_hp);
}
#[test]
fn branch_bonus_applies_in_battle() {
    let (mut plain, _) = battle(&[]);
    let (mut boosted, _) = battle(&[]);
    boosted.bonuses =
        crate::skill_tree::branch_bonus(&["sword_combo".into(), "sword_mastery".into()]);
    for b in [&mut plain, &mut boosted] {
        b.enemies[0].x = 1.0;
        b.enemies[0].hp = 1000.0;
        b.cast(0, 1.0);
        b.tick(1.0);
    }
    assert!(boosted.enemies[0].hp < plain.enemies[0].hp);
    assert!(boosted.enemies[0].x > plain.enemies[0].x);
}
#[test]
fn best_skill_per_element_is_equipped() {
    let l = loadout(
        &[("temperature_control", 9), ("fireball", 1), ("cooking", 1)],
        WeaponKind::Sword,
    );
    assert_eq!(
        l.skills[OrbColor::Fire as usize].as_ref().unwrap().id,
        "fireball"
    );
    assert_eq!(
        l.skills[OrbColor::Wood as usize].as_ref().unwrap().id,
        "cooking"
    );
    assert!(l.skills[OrbColor::Water as usize].is_none());
}
#[test]
fn a_forged_weapon_strengthens_its_own_element() {
    let hurt = |boost| {
        let (mut b, _) = battle(&[("fireball", 1)]);
        b.boost = boost;
        let before: f32 = b.enemies.iter().map(|e| e.hp).sum();
        b.cast(OrbColor::Fire as usize, 1.0);
        before - b.enemies.iter().map(|e| e.hp).sum::<f32>()
    };
    let plain = hurt(None);
    assert!((hurt(Some((OrbColor::Fire, 1.45))) / plain - 1.45).abs() < 0.01);
    assert_eq!(hurt(Some((OrbColor::Dark, 1.45))), plain);
}

#[test]
fn every_form_has_its_own_strength() {
    use crate::form::Form;
    let fight = |form| {
        let mut rng = Rng::new(3);
        let me = Loadout {
            form,
            ..loadout(&[], WeaponKind::Sword)
        };
        let mut b = Battle::new(&mut rng, EncounterDef::CHAPTER1, &me);
        b.enemies.iter_mut().for_each(|e| (e.x, e.hp) = (0.0, 1e9));
        let mut t = 0.0;
        while !b.finished {
            b.tick(0.05);
            t += 0.05;
        }
        assert!(!b.won);
        t
    };
    let plain = fight(None);
    assert!(fight(Some(Form::Slime)) > plain * 1.1);
    assert!(fight(Some(Form::Skeleton)) > plain * 1.3);
    assert_eq!(Form::Goblin.gathered(1), 1);
    assert_eq!(Form::Goblin.gathered(20), 23);
    assert_eq!(Form::Dragon.gathered(20), 20);
}
