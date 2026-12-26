//! Everything the player can tap, and the single place that carries it out.
use crate::{
    input::Pointer,
    save,
    ui::{Modal, UiState},
    Game, UiLocale,
};
use bevy::{
    prelude::*,
    ui::{CalculatedClip, ComputedStackIndex, UiGlobalTransform},
};
use game_core::{
    orb::OrbColor,
    rune::ReleaseMode,
    state::{GameState, Visit},
};

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Open(Modal),
    Close,
    NextLine,
    AcceptMain,
    Practice,
    ClaimQuests,
    EnterDungeon(u32),
    Advance,
    Treasure,
    Retreat,
    ToggleMode,
    Release,
    ChooseSkill(usize),
    Sell(String),
    Brew(String),
    Deliver(String),
    SkillTab(usize),
    Tree(usize),
    Node(String),
    Evolve(OrbColor),
    EvolveMartial,
    ChooseWeapon(String),
    UpgradeMartial(String),
    Merge(String, String),
    Save,
    Load,
}

/// Carries out an action when tapped.
#[derive(Component, Clone)]
pub struct Tap(pub Act);
/// Swallows taps so they do not reach the world behind it.
#[derive(Component)]
pub struct Solid;

/// What the current press landed on.
#[derive(Resource, Default)]
pub struct Press {
    /// The press started on the interface, not on the world.
    pub on_ui: bool,
    act: Option<Act>,
}

type Hittable<'a> = (
    &'a ComputedNode,
    &'a UiGlobalTransform,
    &'a ComputedStackIndex,
    Option<&'a CalculatedClip>,
    Option<&'a Tap>,
    &'a InheritedVisibility,
);

/// Own hit test: Bevy's picking missed quick phone taps in the web build.
pub fn press_ui(
    pointer: Res<Pointer>,
    windows: Query<&Window>,
    nodes: Query<Hittable, Or<(With<Tap>, With<Solid>)>>,
    mut press: ResMut<Press>,
    mut acts: MessageWriter<DoAct>,
) {
    if !pointer.just_down && !pointer.just_up {
        return;
    }
    let scale = windows.single().map(|w| w.scale_factor()).unwrap_or(1.0);
    let hit = |at: Vec2| {
        nodes
            .iter()
            .filter(|(node, transform, _, clip, _, visible)| {
                visible.get()
                    && node.contains_point(**transform, at * scale)
                    && clip.is_none_or(|c| c.contains_point(at * scale))
            })
            .max_by_key(|(_, _, stack, _, _, _)| stack.0)
            .map(|(_, _, _, _, tap, _)| tap.map(|t| t.0.clone()))
    };
    if pointer.just_down {
        let top = hit(pointer.start);
        press.on_ui = top.is_some();
        press.act = top.flatten();
    }
    if pointer.just_up {
        if let Some(act) = press.act.take() {
            if !pointer.dragged && hit(pointer.pos).flatten().as_ref() == Some(&act) {
                acts.write(DoAct(act));
            }
        }
    }
}

/// Pressed buttons sink a little.
pub fn sink_pressed(
    pointer: Res<Pointer>,
    press: Res<Press>,
    mut buttons: Query<(&Tap, &mut UiTransform)>,
) {
    for (tap, mut transform) in &mut buttons {
        let pressed = pointer.down && !pointer.dragged && press.act.as_ref() == Some(&tap.0);
        let y = if pressed { 3.0 } else { 0.0 };
        let next = UiTransform::from_translation(Val2::px(0.0, y));
        if transform.translation != next.translation {
            *transform = next;
        }
    }
}

#[derive(Message)]
pub struct DoAct(pub Act);

pub fn carry_out(
    mut acts: MessageReader<DoAct>,
    mut game: ResMut<Game>,
    mut ui: ResMut<UiState>,
    locale: Res<UiLocale>,
) {
    for DoAct(act) in acts.read() {
        if let Some(message) = run(&mut game.0, &mut ui, &locale, act) {
            ui.toast(message);
        }
    }
}

/// Returns a message for the player, if there is something to say.
fn run(g: &mut GameState, ui: &mut UiState, loc: &UiLocale, act: &Act) -> Option<String> {
    let t = |key: &str| loc.0.t(key).to_string();
    let done = |ok: bool, key: &str| Some(t(if ok { key } else { "ui.action_failed" }));
    match act {
        Act::Open(m) => ui.open(*m),
        Act::Close => {
            ui.open(Modal::None);
            g.last_outcome = None;
        }
        Act::NextLine => {
            if g.dialogue.as_mut().is_some_and(|d| d.advance()) {
                g.dialogue = None;
            }
        }
        Act::AcceptMain => {
            g.accept_quest("main_ch1_unregistered");
            ui.open(Modal::None);
        }
        Act::Practice => {
            g.start_battle();
            ui.open(Modal::None);
        }
        Act::ClaimQuests => {
            let gold = g.visit_guild();
            return (gold > 0).then(|| format!("{} +{gold}", t("ui.gold")));
        }
        Act::EnterDungeon(floor) => {
            g.enter_dungeon(*floor);
            ui.open(Modal::None);
        }
        Act::Advance => {
            g.dungeon_advance();
        }
        Act::Treasure => {
            return g.open_treasure().map(|(gold, item)| {
                format!(
                    "{} +{gold}　{} +2",
                    t("ui.gold"),
                    t(&format!("item.{item}"))
                )
            })
        }
        Act::Retreat => {
            g.retreat();
            return Some(t("ui.back_home"));
        }
        Act::ToggleMode => {
            let b = g.battle.as_mut()?;
            let next = if b.magazine() {
                ReleaseMode::Instant
            } else {
                ReleaseMode::Magazine { max_charges: 3 }
            };
            b.set_mode(next);
            return Some(t(if b.magazine() {
                "ui.mode.store.hint"
            } else {
                "ui.mode.instant.hint"
            }));
        }
        Act::Release => {
            g.battle.as_mut()?.release_stored();
        }
        Act::ChooseSkill(i) => {
            let id = g.choose_level_skill(*i)?;
            return Some(format!("{} {}", t("ui.learned"), t(&format!("skill.{id}"))));
        }
        Act::Sell(item) => {
            let gold = g.shop.sell(&mut g.inventory, item, 1);
            return done(gold > 0, "ui.sold");
        }
        Act::Brew(item) => {
            let ok = g.shop.enqueue(&mut g.inventory, item);
            return done(ok, "ui.brewing");
        }
        Act::Deliver(order) => {
            let ok = g.shop.fulfill(&mut g.inventory, order);
            return done(ok, "ui.delivered");
        }
        Act::SkillTab(i) => ui.show_tab(*i),
        Act::Tree(i) => ui.show_tree(*i),
        Act::Node(id) => return done(g.unlock_tree_node(id), "ui.node_unlocked"),
        Act::Evolve(e) => return done(g.evolve_element(*e).is_some(), "ui.evolved"),
        Act::EvolveMartial => return done(g.evolve_martial(), "ui.evolved"),
        Act::ChooseWeapon(id) => return done(g.choose_weapon_art(id), "ui.weapon_chosen"),
        Act::UpgradeMartial(id) => return done(g.upgrade_martial(id), "ui.upgraded"),
        Act::Merge(a, b) => {
            let id = g.merge_skills(a, b)?;
            return Some(format!("{} {}", t("ui.learned"), t(&format!("skill.{id}"))));
        }
        Act::Save => {
            ui.open(Modal::None);
            return Some(t(if save::store(g) {
                "ui.saved"
            } else {
                "ui.save_failed"
            }));
        }
        Act::Load => {
            ui.open(Modal::None);
            let Some(state) = save::load() else {
                return Some(t("ui.no_save"));
            };
            *g = state;
            return Some(t("ui.loaded"));
        }
    }
    None
}

/// The player reached a building.
pub fn visit(g: &mut GameState, ui: &mut UiState, loc: &UiLocale, interact: &str) {
    let modal = match g.visit(interact) {
        Visit::Guild => Modal::Guild,
        Visit::Shop => Modal::Shop,
        Visit::Skills => Modal::Skills,
        Visit::Dungeon => Modal::Dungeon,
        Visit::Rested => return ui.toast(loc.0.t("visit.rested").to_string()),
        Visit::NotEnoughGold => return ui.toast(loc.0.t("ui.no_gold").to_string()),
        Visit::Scenery => return ui.toast(loc.0.t(&format!("visit.{interact}")).to_string()),
    };
    ui.open(modal);
}
