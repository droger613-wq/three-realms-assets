//! Sound effects. The page plays them (browsers only allow sound after a tap,
//! which `web/index.html` handles); this file decides what is heard by
//! comparing the game with how it was one frame earlier.
use crate::{
    act::{Act, DoAct},
    board::BoardPlay,
    ui::{Modal, UiState},
    Game, UiLocale,
};
use bevy::prelude::*;
use game_core::{
    gather::NodeKind,
    harvest::Growth,
    orb::OrbColor,
    skill_catalog::skill_def,
    state::{GameState, Outcome},
    story::Sky,
};

/// File in `assets/sounds` (made by `tools/build_sounds.py`) and its loudness.
const SOUNDS: [(&str, f32); 32] = [
    ("click", 0.5),
    ("error", 0.5),
    ("ok", 0.5),
    ("open", 0.8),
    ("close", 0.6),
    ("page", 0.8),
    ("coins", 0.9),
    ("door", 0.6),
    ("pot", 0.6),
    ("build", 0.9),
    ("step", 0.18),
    ("win", 0.9),
    ("lose", 0.8),
    ("level", 0.7),
    ("swap", 0.35),
    ("pop", 0.6),
    ("draw", 0.6),
    ("swing", 0.22),
    ("hit", 0.35),
    ("hurt", 0.7),
    ("calm", 0.45),
    ("pickup", 0.4),
    ("grass", 0.3),
    ("chop", 0.55),
    ("mine", 0.5),
    ("fire", 0.6),
    ("wood", 0.4),
    ("water", 0.4),
    ("earth", 0.7),
    ("light", 0.5),
    ("dark", 0.45),
    ("wind", 0.6),
];
/// Off, quiet, medium, loud.
pub const LEVELS: [f32; 4] = [0.0, 0.3, 0.6, 1.0];
const STEP_LENGTH: f32 = 1.5;
/// Messages that mean "that did not work".
const REFUSED: [&str; 6] = [
    "ui.action_failed",
    "ui.no_gold",
    "ui.no_save",
    "ui.save_failed",
    "town.no_resident",
    "town.material",
];

#[cfg(target_arch = "wasm32")]
mod page {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = loadSounds)]
        pub fn load(names: &str);
        #[wasm_bindgen(js_name = playSound)]
        pub fn play(name: &str, gain: f32, rate: f32, delay: f32);
        /// Chosen level, remembered by the browser.
        #[wasm_bindgen(js_name = soundLevel)]
        pub fn level() -> usize;
        #[wasm_bindgen(js_name = keepSoundLevel)]
        pub fn keep_level(level: usize);
        /// Scenes in order of preference, separated by commas.
        #[wasm_bindgen(js_name = playMusic)]
        pub fn music(scenes: &str, gain: f32);
        #[wasm_bindgen(js_name = musicLevel)]
        pub fn music_level() -> usize;
        #[wasm_bindgen(js_name = keepMusicLevel)]
        pub fn keep_music_level(level: usize);
    }
}
/// The desktop development build is silent.
#[cfg(not(target_arch = "wasm32"))]
mod page {
    pub fn load(_: &str) {}
    pub fn play(_: &str, _: f32, _: f32, _: f32) {}
    pub fn level() -> usize {
        2
    }
    pub fn keep_level(_: usize) {}
    pub fn music(_: &str, _: f32) {}
    pub fn music_level() -> usize {
        2
    }
    pub fn keep_music_level(_: usize) {}
}

pub fn setup(mut ui: ResMut<UiState>) {
    ui.sound = page::level().min(LEVELS.len() - 1);
    ui.music = page::music_level().min(LEVELS.len() - 1);
    page::load(&SOUNDS.map(|s| s.0).join(","));
}
pub fn set_level(ui: &mut UiState, level: usize) {
    ui.sound = level.min(LEVELS.len() - 1);
    page::keep_level(ui.sound);
}

pub fn set_music_level(ui: &mut UiState, level: usize) {
    ui.music = level.min(LEVELS.len() - 1);
    page::keep_music_level(ui.music);
}

/// Music stays behind the sound effects.
const MUSIC_GAIN: f32 = 0.6;
/// What should be playing, best match first; the page takes the first scene
/// that has a file. Every new fight takes the next battle tune.
fn scene(g: &GameState, ui: &UiState) -> &'static str {
    let night = g.story.sky() != Sky::Day;
    let opening = matches!(ui.modal, Modal::Title | Modal::NewGame);
    if let Some(tune) = last_chapter(g).filter(|_| !opening) {
        return tune;
    }
    match (&g.battle, &g.dungeon, &g.harvest) {
        _ if opening => "title,village",
        (Some(b), _, _) if b.boss => "boss,battle",
        (Some(_), _, _) => "battle",
        (None, Some(_), _) => "dungeon,gather",
        (None, None, Some(_)) => "gather",
        _ if g.in_town && night => "night,base",
        _ if g.in_town => "base",
        _ if night => "night,village",
        _ => "village",
    }
}
/// Tunes of the last chapter: one for each ending, then the farewell on the
/// mountain, the days after it and the last morning.
fn last_chapter(g: &GameState) -> Option<&'static str> {
    let away = g.in_town || g.battle.is_some() || g.harvest.is_some() || g.dungeon.is_some();
    if g.story.part != 8 || away {
        return None;
    }
    if let Some(ending) = g.ending_heard() {
        let tunes = [
            "ending_a,night,village",
            "ending_b,night,village",
            "ending_c,night,village",
        ];
        return tunes.get(ending as usize).copied();
    }
    match g.story.step.as_str() {
        "bye8" | "gone8" => Some("goodbye,night,village"),
        "days8" | "letter8" => Some("letter,village"),
        "cat8" | "named8" => Some("morning,village"),
        _ => None,
    }
}
pub fn play_music(
    game: Res<Game>,
    ui: Res<UiState>,
    mut last: Local<Option<(&'static str, usize)>>,
) {
    let now = (scene(&game.0, &ui), ui.music);
    if *last != Some(now) {
        *last = Some(now);
        page::music(now.0, LEVELS[ui.music] * MUSIC_GAIN);
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Sound {
    name: &'static str,
    /// Playback speed; higher is also higher in pitch.
    rate: f32,
    /// Seconds from now.
    delay: f32,
}
fn plain(name: &'static str) -> Sound {
    Sound {
        name,
        rate: 1.0,
        delay: 0.0,
    }
}

/// Everything about a moment that can be heard changing.
#[derive(Clone, Default)]
pub struct Moment {
    modal: Modal,
    gold: u32,
    items: u32,
    in_town: bool,
    choices: usize,
    outcome: Option<Outcome>,
    /// Some(carried home) while the harvest summary is open.
    report: Option<bool>,
    nodes: Vec<f32>,
    fight: Option<Fight>,
    run: Option<Run>,
    refused: bool,
}
#[derive(Clone, Default)]
struct Fight {
    held: Option<usize>,
    popping: bool,
    combo: u32,
    casts: usize,
    foes: f32,
    calmed: usize,
    base: f32,
}
#[derive(Clone, Default)]
struct Run {
    swings: u32,
    grass: u32,
    kills: u32,
    items: u32,
    hp: f32,
    choosing: bool,
    plants: Vec<f32>,
}
impl Moment {
    fn of(g: &GameState, ui: &UiState, play: &BoardPlay, loc: &UiLocale) -> Self {
        let refused = |m: &str| REFUSED.iter().any(|k| loc.0.t(k) == m);
        Self {
            modal: ui.modal,
            gold: g.inventory.gold,
            items: g.inventory.items.values().sum(),
            in_town: g.in_town,
            choices: g.progression.pending_choices.len(),
            outcome: g.last_outcome,
            report: g.harvest_report.as_ref().map(|r| r.down),
            nodes: g.gather.nodes.iter().map(|n| n.hp).collect(),
            fight: g.battle.as_ref().map(|b| Fight {
                held: play.held(),
                popping: play.popping(),
                combo: b.last_combo,
                casts: b.cast_count,
                foes: b.enemies.iter().map(|e| e.hp.max(0.0)).sum(),
                calmed: b.enemies.iter().filter(|e| e.hp <= 0.0).count(),
                base: b.base_hp,
            }),
            run: g.harvest.as_ref().map(|r| Run {
                swings: r.swings,
                grass: r.report.grass,
                kills: r.report.kills,
                items: r.report.items.values().sum(),
                hp: r.hp,
                choosing: !r.offer.is_empty(),
                plants: r.plants.iter().map(|p| p.hp).collect(),
            }),
            refused: ui.message().is_some_and(refused),
        }
    }
}

fn element(c: OrbColor) -> &'static str {
    match c {
        OrbColor::Fire => "fire",
        OrbColor::Wood => "wood",
        OrbColor::Water => "water",
        OrbColor::Earth => "earth",
        OrbColor::Light => "light",
        OrbColor::Dark => "dark",
        OrbColor::Wind => "wind",
    }
}
/// Indexes whose value went down.
fn dropped<'a>(was: &'a [f32], now: &'a [f32]) -> impl Iterator<Item = usize> + 'a {
    let pairs = was.iter().zip(now).enumerate();
    pairs.filter(|(_, (was, now))| now < was).map(|(i, _)| i)
}

/// What the change from one moment to the next sounds like.
fn heard(was: &Moment, now: &Moment, g: &GameState, tapped: Option<&Act>) -> Vec<Sound> {
    let mut out = vec![];
    let mut add = |yes: bool, name| {
        if yes {
            out.push(plain(name));
        }
    };
    // The end of a fight or run drowns out everything else.
    if was.outcome != now.outcome {
        if let Some(end) = now.outcome {
            let won = end == Outcome::Won;
            return vec![plain(if won { "win" } else { "lose" })];
        }
    }
    if let (None, Some(down)) = (was.report, now.report) {
        return vec![plain(if down { "lose" } else { "win" })];
    }
    add(now.refused && (!was.refused || tapped.is_some()), "error");
    add(now.gold > was.gold, "coins");
    add(now.items > was.items, "pickup");
    add(now.choices > was.choices, "level");
    add(now.in_town != was.in_town, "door");
    for i in dropped(&was.nodes, &now.nodes) {
        add(
            true,
            match g.gather.nodes[i].kind {
                NodeKind::Tree => "chop",
                NodeKind::Rock => "mine",
                NodeKind::Herb => "grass",
                NodeKind::Beast => "hit",
            },
        );
    }
    match (&was.run, &now.run, &g.harvest) {
        (None, Some(_), _) => add(true, "draw"),
        (Some(was), Some(now), Some(run)) => {
            add(now.swings != was.swings, "swing");
            add(now.grass > was.grass, "grass");
            add(now.kills > was.kills, "calm");
            add(now.items > was.items, "pickup");
            add(now.hp < was.hp - 0.5, "hurt");
            add(now.choosing && !was.choosing, "level");
            for i in dropped(&was.plants, &now.plants) {
                match run.plants[i].growth {
                    Growth::Tree => add(true, "chop"),
                    Growth::Rock => add(true, "mine"),
                    Growth::Herb => {}
                }
            }
            for s in &run.strikes {
                if let Some(c) = s.element {
                    add(true, element(c));
                }
            }
        }
        _ => {}
    }
    match (&was.fight, &now.fight, &g.battle) {
        (None, Some(_), _) => add(true, "draw"),
        (Some(was), Some(now), Some(b)) => {
            let slid = now.held.is_some() && was.held.is_some() && was.held != now.held;
            add(slid, "swap");
            add(now.calmed > was.calmed, "calm");
            add(now.foes < was.foes - 0.5, "hit");
            add(now.base < was.base, "hurt");
            if now.popping && !was.popping {
                // Every further link of a chain sounds higher.
                out.push(Sound {
                    rate: 1.0 + 0.09 * now.combo.min(9) as f32,
                    ..plain("pop")
                });
            }
            let fresh = now.casts.saturating_sub(was.casts).min(b.last_casts.len());
            let casts = &b.last_casts[b.last_casts.len() - fresh..];
            for (n, id) in casts.iter().enumerate() {
                if let Some(c) = skill_def(id).and_then(|d| d.element) {
                    out.push(Sound {
                        delay: 0.12 * n as f32,
                        ..plain(element(c))
                    });
                }
            }
        }
        _ => {}
    }
    // Taps are only heard on their own when nothing else answers them.
    if out.is_empty() {
        let answer = match tapped {
            Some(Act::Build(..) | Act::Upgrade(_)) => Some("build"),
            Some(Act::Work(..) | Act::Brew(_)) => Some("pot"),
            Some(Act::NextLine) => Some("page"),
            Some(
                Act::Evolve(_)
                | Act::EvolveMartial
                | Act::Node(_)
                | Act::Merge(..)
                | Act::UpgradeMartial(_)
                | Act::ChooseSkill(_)
                | Act::Volume(_)
                | Act::Save,
            ) => Some("ok"),
            Some(Act::EnterDungeon(_) | Act::Advance) => Some("door"),
            _ if was.modal != now.modal && now.modal == Modal::None => Some("close"),
            _ if was.modal != now.modal => Some("open"),
            Some(_) => Some("click"),
            None => None,
        };
        out.extend(answer.map(plain));
    }
    out
}

/// Runs right after the rules, before the strikes of this frame are drawn.
pub fn listen(
    mut acts: MessageReader<DoAct>,
    game: Res<Game>,
    ui: Res<UiState>,
    play: Res<BoardPlay>,
    locale: Res<UiLocale>,
    mut before: Local<Option<Moment>>,
    mut walked: Local<(Vec2, f32)>,
) {
    let g = &game.0;
    let now = Moment::of(g, &ui, &play, &locale);
    let tapped = acts.read().last().map(|a| a.0.clone());
    let was = before.replace(now.clone());
    let volume = LEVELS[ui.sound];
    let at = Vec2::new(g.village.player_x, g.village.player_z);
    let step = at.distance(walked.0);
    walked.0 = at;
    let (Some(was), true) = (was, volume > 0.0) else {
        return;
    };
    // Another game was loaded: nothing in it has just happened.
    let mut sounds = if matches!(tapped, Some(Act::Continue | Act::NewGame(_))) {
        walked.1 = 0.0;
        vec![plain("ok")]
    } else {
        walked.1 += step;
        heard(&was, &now, g, tapped.as_ref())
    };
    if walked.1 > STEP_LENGTH {
        walked.1 = 0.0;
        sounds.push(plain("step"));
    }
    for s in sounds {
        let gain = SOUNDS.iter().find(|k| k.0 == s.name).map_or(0.0, |k| k.1);
        page::play(s.name, gain * volume, s.rate, s.delay);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_core::harvest::Area;

    fn moment(g: &GameState) -> Moment {
        let loc = UiLocale(crate::i18n::Locale::zh_tw());
        Moment::of(g, &UiState::default(), &BoardPlay::default(), &loc)
    }
    fn names(was: &Moment, g: &GameState, tapped: Option<Act>) -> Vec<&'static str> {
        let all = heard(was, &moment(g), g, tapped.as_ref());
        all.into_iter().map(|s| s.name).collect()
    }

    #[test]
    fn every_sound_has_a_file() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/sounds");
        for (name, _) in SOUNDS {
            let file = format!("{dir}/{name}.mp3");
            assert!(std::path::Path::new(&file).exists(), "{file}");
        }
        for c in OrbColor::ALL {
            assert!(SOUNDS.iter().any(|s| s.0 == element(c)));
        }
    }
    #[test]
    fn every_place_has_its_music() {
        let mut ui = UiState::default();
        ui.open(Modal::None);
        let mut g = GameState::new_game(1);
        assert_eq!(scene(&g, &ui), "village");
        assert!(g.start_harvest(Area::Meadow));
        assert_eq!(scene(&g, &ui), "gather");
        g.harvest = None;
        g.in_town = true;
        assert_eq!(scene(&g, &ui), "base");
        g.in_town = false;
        g.story.part = 8;
        for (step, tune) in [
            ("dinner8", ""),
            ("bye8", "goodbye"),
            ("letter8", "letter"),
            ("named8", "morning"),
        ] {
            g.story.step = step.into();
            assert_eq!(last_chapter(&g).is_some(), !tune.is_empty(), "{step}");
            assert!(scene(&g, &ui).starts_with(tune), "{step}");
        }
        ui.open(Modal::Title);
        assert_eq!(scene(&g, &ui), "title,village");
        let list = include_str!("../assets/music/list.json");
        for name in [
            "village", "night", "base", "gather", "battle", "boss", "ending_a", "ending_b",
            "ending_c", "goodbye", "letter", "morning",
        ] {
            assert!(list.contains(&format!("\"{name}\"")));
        }
    }
    #[test]
    fn refusals_are_real_messages() {
        let loc = crate::i18n::Locale::zh_tw();
        assert!(REFUSED.iter().all(|k| loc.t(k) != *k));
    }
    #[test]
    fn selling_rings_and_quiet_frames_are_silent() {
        let mut g = GameState::new_game(1);
        let was = moment(&g);
        assert!(names(&was, &g, None).is_empty());
        assert_eq!(names(&was, &g, Some(Act::SkillTab(1))), ["click"]);
        g.inventory.gold += 5;
        assert_eq!(names(&was, &g, Some(Act::SellHaul)), ["coins"]);
    }
    #[test]
    fn a_harvest_run_is_heard_from_start_to_end() {
        let mut g = GameState::new_game(1);
        let was = moment(&g);
        assert!(g.start_harvest(Area::Meadow));
        assert_eq!(
            names(&was, &g, Some(Act::StartHarvest(Area::Meadow))),
            ["draw"]
        );
        let mut all = std::collections::BTreeSet::new();
        for i in 0..60 * 60 {
            let was = moment(&g);
            let run = g.harvest.as_mut().unwrap();
            run.strikes.clear();
            if !run.offer.is_empty() {
                run.choose(0);
            }
            let a = i as f32 * 0.02;
            g.tick_harvest(a.cos(), a.sin(), 1.0 / 60.0);
            if g.harvest.is_none() {
                break;
            }
            all.extend(names(&was, &g, None));
        }
        for name in ["swing", "grass", "calm", "pickup", "level"] {
            assert!(all.contains(name), "{name} missing from {all:?}");
        }
        let was = moment(&g);
        g.end_harvest();
        assert_eq!(names(&was, &g, Some(Act::EndHarvest)), ["win"]);
    }
    #[test]
    fn fights_play_the_skills_that_were_cast() {
        let mut g = GameState::new_game(1);
        g.start_battle();
        let was = moment(&g);
        let id = g
            .skills
            .iter()
            .find(|s| skill_def(&s.id).and_then(|d| d.element) == Some(OrbColor::Water));
        let id = id.unwrap().id.clone();
        let b = g.battle.as_mut().unwrap();
        b.last_casts.push(id);
        b.cast_count += 1;
        assert_eq!(names(&was, &g, None), ["water"]);
    }
}
