//! Everything the player can tap, and the single place that carries it out.
use crate::{
    input::Pointer,
    naming::{self, Naming},
    offline, save, smithy, sound,
    ui::{Modal, UiState},
    Game, UiLocale,
};
use bevy::{
    prelude::*,
    ui::{CalculatedClip, ComputedStackIndex, UiGlobalTransform},
};
use game_core::{
    armor::Slot,
    armory::{self, Make},
    battle::Wonder,
    harvest::Area,
    metal::Metal,
    orb::OrbColor,
    rune::ReleaseMode,
    state::{GameState, Visit},
    story::Goal,
    story::{Naming as Named, Side},
    town::{Kind, Refusal},
    weapon::WeaponKind,
};

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Open(Modal),
    Close,
    NextLine,
    /// Option of the question the story asks.
    Answer(u8),
    /// One of the endings, once more.
    WatchEnding(u8),
    /// Try the story fight again.
    RetryFight,
    /// Go on with the story after a chapter.
    NextChapter,
    /// Go where the story points.
    FollowGoal,
    /// The player wants the snow to stay, or not.
    KeepSnow(bool),
    /// Fetch the whole game, or a new version of it, or start the new one.
    GetAll,
    Update,
    StartAnew,
    /// A small miracle in battle.
    Work(Wonder),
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
    Sell(String, u32),
    Brew(String),
    Deliver(String),
    SkillTab(usize),
    Tree(usize),
    Node(String),
    Evolve(OrbColor),
    EvolveMartial,
    ChooseWeapon(String),
    UpgradeMartial(String),
    BuyWeapon(WeaponKind),
    /// Show what can be forged with this element and metal.
    ForgeTab(OrbColor, Metal),
    Forge(WeaponKind, OrbColor, Metal),
    ForgeArmor(Slot, Metal),
    Equip(Make),
    Strengthen(Make),
    Merge(String, String),
    SellHaul,
    Save,
    /// Index into `sound::LEVELS`.
    Volume(usize),
    Music(usize),
    /// Code of the language to play in.
    Language(&'static str),
    /// Back to the title screen.
    ToTitle,
    /// Continue the saved game.
    Continue,
    AskName(Naming),
    NewGame(String),
    /// To whoever or whatever the story asks about.
    GiveName(String),
    SuggestName,
    Rename(String),
    StartHarvest(Area),
    PickPower(usize),
    EndHarvest,
    EnterTown,
    LeaveTown,
    Build(usize, Kind),
    BuildWall,
    Upgrade(usize),
    /// Start this many batches on a plot.
    Produce(usize, u32),
    CollectAll,
    TownDeliver(usize),
    Decline(usize),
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
    mut locale: ResMut<UiLocale>,
    time: Res<Time>,
    mut asked: Local<f32>,
) {
    // Whoever taps quickly through a talk must not choose by accident.
    if game.0.dialogue.is_some() || !game.0.talking() {
        *asked = time.elapsed_secs();
    }
    let early = time.elapsed_secs() - *asked < 0.5;
    for DoAct(act) in acts.read() {
        let choice = matches!(
            act,
            Act::Answer(_)
                | Act::AskName(Naming::Base | Naming::Buddy | Naming::Dragon | Naming::Cat)
                | Act::SuggestName
        );
        if choice && early {
            continue;
        }
        if let Act::Language(code) = act {
            if locale.0.code != *code {
                locale.0 = crate::i18n::Locale::of(code);
                crate::i18n::keep(code);
            }
            continue;
        }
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
            g.harvest_report = None;
        }
        Act::NextLine => g.next_line(),
        Act::Answer(i) => g.answer(*i),
        Act::RetryFight => g.start_story_fight(),
        Act::NextChapter => {
            ui.open(Modal::None);
            g.begin_chapter();
        }
        Act::FollowGoal => match g.story.goal() {
            Some(Goal::Errand) => ui.open(Modal::Harvest),
            Some(Goal::Town | Goal::Raise) => {
                g.enter_town();
            }
            Some(Goal::Near(..) | Goal::Visit(_)) => {
                g.in_town = false;
                ui.open(Modal::None);
                ui.lead = g.goal_spot();
            }
            None => {}
        },
        Act::KeepSnow(yes) => g.story.keep_snow = *yes,
        Act::GetAll => offline::all(),
        Act::Update => offline::update(),
        Act::StartAnew => {
            offline::start_anew(g, matches!(ui.modal, Modal::Title | Modal::NewGame));
        }
        Act::Work(wonder) => {
            return done(g.work_wonder(*wonder), wonder_text(*wonder));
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
        Act::Sell(item, n) => {
            let gold = g.shop.sell(&mut g.inventory, item, *n);
            return Some(format!("{} +{gold}", t("ui.gold")));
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
        Act::BuyWeapon(kind) => {
            let bought = g.buy_weapon(*kind);
            return Some(match bought {
                Ok(()) => format!("{} {}", t("ui.bought"), t(&kind.name_key())),
                Err(why) => t(weapon_refusal(why)),
            });
        }
        Act::ForgeTab(element, metal) => ui.show_forge(*element, *metal),
        Act::Forge(kind, element, metal) => {
            let forged = g.armory.forge(&mut g.inventory, *kind, *element, *metal);
            return Some(match forged {
                Ok(()) => format!("{} {}", t("ui.forged"), smithy::name(&t, g.armory.in_hand)),
                Err(why) => t(weapon_refusal(why)),
            });
        }
        Act::ForgeArmor(slot, metal) => {
            let forged = g.armory.armor.forge(&mut g.inventory, *slot, *metal);
            return Some(match forged {
                Ok(()) => format!(
                    "{} {}",
                    t("ui.forged"),
                    smithy::armor_name(&t, *slot, *metal)
                ),
                Err(why) => t(weapon_refusal(why)),
            });
        }
        Act::Equip(make) => return done(g.armory.equip(*make), "ui.equipped"),
        Act::Strengthen(make) => {
            let result = g.armory.strengthen(&mut g.inventory, *make);
            return Some(match result {
                Ok(()) => t("ui.strengthened"),
                Err(why) => t(weapon_refusal(why)),
            });
        }
        Act::Merge(a, b) => {
            let id = g.merge_skills(a, b)?;
            return Some(format!("{} {}", t("ui.learned"), t(&format!("skill.{id}"))));
        }
        Act::SellHaul => return Some(format!("{} +{}", t("ui.gold"), g.sell_haul())),
        Act::Save => {
            ui.open(Modal::None);
            return Some(t(if save::store(g) {
                "ui.saved"
            } else {
                "ui.save_failed"
            }));
        }
        Act::Volume(level) => sound::set_level(ui, *level),
        Act::Music(level) => sound::set_music_level(ui, *level),
        Act::Language(_) => {} // see `carry_out`
        Act::ToTitle => {
            save::store(g);
            ui.show_title();
        }
        Act::Continue => {
            let Some(Ok(state)) = save::load() else {
                return Some(t("ui.no_save"));
            };
            *g = state;
            ui.open(Modal::None);
            return Some(loc.with_name("title.welcome", g));
        }
        Act::AskName(purpose) => {
            ui.naming = Some(*purpose);
            let current = match purpose {
                Naming::NewGame => "",
                Naming::Rename => &g.player_name,
                Naming::Base => &g.story.base,
                Naming::Buddy => &g.story.buddy,
                Naming::Dragon => &g.story.dragon,
                Naming::Cat => &g.story.cat,
            };
            naming::ask(loc, *purpose, current, "");
        }
        Act::SuggestName => {
            let (names, purpose) = match (g.naming(), g.story.side()) {
                (Some(Named::Dragon), _) => ("ch2.dragons", Naming::Dragon),
                (Some(Named::Cat), _) => ("ch8.cats", Naming::Cat),
                (Some(Named::Buddy), _) => ("m1.buddies", Naming::Buddy),
                (_, Side::Beast) => ("m1.names", Naming::Base),
                (_, Side::God) => ("g1.names", Naming::Base),
                _ => ("ch1.names", Naming::Base),
            };
            let all: Vec<_> = loc.0.t(names).split(',').collect();
            ui.naming = Some(purpose);
            let name = all[g.rng.below(all.len() as u64) as usize];
            naming::ask(loc, purpose, name, "");
        }
        Act::GiveName(name) => {
            g.give_name(name);
            save::store(g);
        }
        Act::NewGame(name) => {
            *g = GameState::new_story(save::now());
            g.player_name = name.clone();
            ui.open(Modal::None);
            save::store(g);
        }
        Act::Rename(name) => {
            g.player_name = name.clone();
            return Some(loc.with_name("hero.name.set", g));
        }
        Act::WatchEnding(i) => {
            g.watch_ending(*i);
            ui.open(Modal::None);
        }
        Act::StartHarvest(area) => {
            g.start_harvest(*area);
            ui.open(Modal::None);
        }
        Act::PickPower(i) => {
            g.harvest.as_mut()?.choose(*i);
        }
        Act::EndHarvest => g.end_harvest(),
        Act::EnterTown => {
            if !g.enter_town() {
                return Some(t("ui.later"));
            }
            ui.open(Modal::None);
        }
        Act::LeaveTown => {
            g.in_town = false;
            ui.open(Modal::None);
        }
        Act::Build(plot, kind) => {
            let result = g.town.build(&mut g.inventory, *plot, *kind);
            if result.is_ok() {
                ui.open(Modal::None);
            }
            return Some(t(told(result, "town.built")));
        }
        Act::BuildWall => {
            let result = g.town.build_wall(&mut g.inventory);
            if result.is_ok() {
                ui.open(Modal::None);
            }
            return Some(t(told(result, "town.wall.built")));
        }
        Act::Upgrade(plot) => {
            let result = g.town.upgrade(&mut g.inventory, *plot);
            return Some(t(told(result, "ui.upgraded")));
        }
        Act::Produce(plot, n) => {
            let n = g.town.start(&mut g.inventory, *plot, *n);
            return (n > 0).then(|| format!("{} ×{n}", t("town.started")));
        }
        Act::CollectAll => {
            let n = g.town.collect_all(&mut g.inventory);
            return Some(if n > 0 {
                format!("{} ×{n}", t("town.collected"))
            } else {
                t("town.nothing")
            });
        }
        Act::TownDeliver(i) => {
            let (gold, fame) = g.town.deliver(&mut g.inventory, *i)?;
            return Some(format!(
                "{} +{gold}　{} +{fame}",
                t("ui.gold"),
                t("town.fame")
            ));
        }
        Act::Decline(i) => g.town.decline(*i),
    }
    None
}
fn wonder_text(wonder: Wonder) -> &'static str {
    match wonder {
        Wonder::Warm => "wonder.warm.done",
        Wonder::Bright => "wonder.bright.done",
        Wonder::Calm => "wonder.calm.done",
    }
}
fn told(result: Result<(), Refusal>, ok: &'static str) -> &'static str {
    match result {
        Ok(()) => ok,
        Err(Refusal::NoResident) => "town.no_resident",
        Err(Refusal::Material) => "town.material",
        Err(_) => "ui.action_failed",
    }
}

fn weapon_refusal(why: armory::Refusal) -> &'static str {
    match why {
        armory::Refusal::Gold => "ui.no_gold",
        armory::Refusal::Material => "town.material",
        armory::Refusal::Impossible => "ui.action_failed",
    }
}

/// The player reached a building.
pub fn visit(g: &mut GameState, ui: &mut UiState, loc: &UiLocale, interact: &str) {
    let modal = match g.visit(interact) {
        Visit::Guild => Modal::Guild,
        Visit::Shop => Modal::Shop,
        Visit::Smithy => Modal::Smithy,
        Visit::Dungeon => Modal::Dungeon,
        Visit::Harvest => Modal::Harvest,
        Visit::Endings => Modal::Endings,
        Visit::Town => {
            g.enter_town();
            return;
        }
        Visit::Story => return ui.open(Modal::None),
        Visit::Closed if interact == "craft" => {
            return ui.toast(loc.0.t("visit.closed_smithy").to_string())
        }
        Visit::Closed => return ui.toast(loc.0.t("ui.later").to_string()),
        Visit::Rested => return ui.toast(loc.0.t("visit.rested").to_string()),
        Visit::NotEnoughGold => return ui.toast(loc.0.t("ui.no_gold").to_string()),
        Visit::Scenery => return ui.toast(loc.0.t(&format!("visit.{interact}")).to_string()),
    };
    ui.open(modal);
}
