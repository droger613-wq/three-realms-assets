//! Gameplay systems bridging input -> game-core state -> HUD.
//! Pointer-first (Droger 2026-12-26): phone and desktop both play by
//! tap/click only -- tap ground to move, every function is a menu
//! button (touch_ui). Keyboard bindings remain as a hidden extra and
//! are never shown in the HUD.
use crate::{
    i18n::Locale,
    input::Action,
    scene::{Game, HudText, LastTap, MoveTarget, PlayerMarker},
    skill_ui::SkillUi,
};
use bevy::prelude::*;
use game_core::{rune::ReleaseMode, save::SaveData};

#[derive(Resource)]
pub struct UiLocale(pub Locale);
/// One-line menu feedback shown in the HUD (saved / loaded / no save).
#[derive(Resource, Default)]
pub struct StatusMsg(pub Option<&'static str>);

pub fn gameplay(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window>,
    time: Res<Time>,
    mut game: ResMut<Game>,
    mut target: ResMut<MoveTarget>,
    mut last_tap: ResMut<LastTap>,
    skill_ui: Res<SkillUi>,
    mut status: ResMut<StatusMsg>,
) {
    let dt = time.delta_secs().min(0.25); // cap only tab-switch jumps; 0.05 made slow phones crawl
    let (mut dx, mut dz) = (0.0, 0.0);
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        dx -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        dx += 1.0;
    }
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        dz -= 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        dz += 1.0;
    }
    if dx != 0.0 || dz != 0.0 {
        target.0 = None;
        game.0.village.move_player(dx, dz, dt);
    }
    // Click/tap/hold-to-move: approximate isometric unprojection.
    // Touch takes priority and is read independently of the mouse:
    // Android Chrome synthesizes a MouseButton press for a tap but
    // reports no cursor position, so an if/else on the mouse first
    // swallowed every phone tap and the player never moved.
    // Holding/dragging keeps updating the target (virtual-joystick feel).
    // A short tap can start+end between two frames (slow phones), so
    // also accept just-pressed / just-released positions, not only
    // touches still held this frame.
    let tap = touches
        .iter()
        .next()
        .map(|t| t.position())
        .or_else(|| touches.iter_just_pressed().next().map(|t| t.position()))
        .or_else(|| touches.iter_just_released().next().map(|t| t.position()))
        .or_else(|| {
            if mouse.pressed(MouseButton::Left) || mouse.just_pressed(MouseButton::Left) {
                windows.single().ok().and_then(|w| w.cursor_position())
            } else {
                None
            }
        });
    if let Some(c) = tap {
        last_tap.0 = Some(c);
        if !skill_ui.open {
            if let Ok(w) = windows.single() {
                // Ignore touches on UI: skill button (top-right), HUD
                // (top-left) and the orb board (bottom strip in portrait,
                // bottom-right in landscape) so they don't set move targets.
                let portrait = w.height() >= w.width();
                let on_button = c.x > w.width() - 190.0 && c.y < 90.0;
                let on_hud = false; // HUD is text only; taps through it still move
                                    // Board exclusion only while the board is actually shown
                                    // (battle). Outside battle the stale bottom-360 exclusion
                                    // swallowed every lower-half phone tap: tap recorded in
                                    // HUD but pos never moved (ad5ebf1 screenshot).
                let in_battle = game.0.battle.is_some();
                let on_board = in_battle
                    && if portrait {
                        c.y > w.height() - 470.0
                    } else {
                        c.x > w.width() - 340.0 && c.y > w.height() - 340.0
                    };
                // Touch button bar: portrait bottom strip, landscape left column.
                let on_bar = if portrait {
                    c.y > w.height() - 124.0
                } else {
                    c.x < 224.0 && c.y > w.height() - 300.0
                };
                if !on_button && !on_hud && !on_board && !on_bar {
                    let nx = c.x / w.width() - 0.5;
                    let ny = c.y / w.height() - 0.5;
                    target.0 = Some(Vec3::new((nx + ny) * 22.0, 0.0, (ny - nx) * 22.0));
                }
            }
        }
    }
    if let Some(t) = target.0 {
        let (px, pz) = (game.0.village.player_x, game.0.village.player_z);
        if (t.x - px).abs() + (t.z - pz).abs() < 0.3 {
            target.0 = None;
        } else {
            game.0.village.move_player(t.x - px, t.z - pz, dt);
        }
    }
    game.0.tick_village(dt);
    for (key, action) in [
        (KeyCode::KeyG, Action::GuildQuest),
        (KeyCode::KeyJ, Action::EnterDungeon),
        (KeyCode::KeyN, Action::DungeonAdvance),
        (KeyCode::KeyT, Action::Treasure),
        (KeyCode::KeyB, Action::Retreat),
        (KeyCode::KeyR, Action::ResolveOrbs),
        (KeyCode::Space, Action::ReleaseSkill),
        (KeyCode::KeyM, Action::ToggleMode),
        (KeyCode::KeyF, Action::Shop),
        (KeyCode::Enter, Action::Dialogue),
        (KeyCode::KeyE, Action::Interact),
        (KeyCode::Digit1, Action::ChooseSkill(0)),
        (KeyCode::Digit2, Action::ChooseSkill(1)),
        (KeyCode::Digit3, Action::ChooseSkill(2)),
    ] {
        if keys.just_pressed(key) {
            if let Some(m) = do_action(&mut game.0, action) {
                status.0 = Some(m);
            }
        }
    }
    game.0.tick_battle(dt);
    if keys.just_pressed(KeyCode::F5) {
        status.0 = do_action(&mut game.0, Action::Save);
    }
    if keys.just_pressed(KeyCode::F9) {
        status.0 = do_action(&mut game.0, Action::Load);
    }
}

const SAVE_KEY: &str = "three-realms-save";
fn save_game(g: &game_core::state::GameState) -> &'static str {
    let mut save = SaveData::new("player", 7);
    save.state = Some(g.clone());
    #[cfg(target_arch = "wasm32")]
    {
        let ok = web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .map(|s| s.set_item(SAVE_KEY, &save.to_json()).is_ok())
            .unwrap_or(false);
        println!("save to localStorage: {ok}");
        return if ok { "ui.saved" } else { "ui.save_failed" };
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = std::fs::write("save.json", save.to_json());
        "ui.saved"
    }
}
fn load_game(g: &mut game_core::state::GameState) -> &'static str {
    #[cfg(target_arch = "wasm32")]
    let text = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(SAVE_KEY).ok().flatten());
    #[cfg(not(target_arch = "wasm32"))]
    let text = std::fs::read_to_string("save.json").ok();
    if let Some(state) = text
        .and_then(|s| SaveData::from_json(&s).ok())
        .and_then(|save| save.state)
    {
        *g = state;
        "ui.loaded"
    } else {
        "ui.no_save"
    }
}

/// Single action path shared by menu buttons and hidden keyboard.
/// Returns an i18n status key for menu feedback, if any.
pub fn do_action(g: &mut game_core::state::GameState, action: Action) -> Option<&'static str> {
    match action {
        Action::GuildQuest => {
            g.accept_quest("main_ch1_unregistered");
        }
        Action::EnterDungeon => {
            g.leave_village();
            g.enter_dungeon(1);
        }
        Action::DungeonAdvance => {
            g.dungeon_advance();
        }
        Action::Treasure => {
            g.open_treasure();
        }
        Action::Retreat => {
            g.retreat_dungeon();
        }
        Action::ChooseSkill(i) => {
            g.choose_level_skill(i);
        }
        Action::ResolveOrbs => {
            let mut rng = g.rng.clone();
            if let Some(b) = &mut g.battle {
                b.resolve_board(&mut rng);
            }
            g.rng = rng;
        }
        Action::ReleaseSkill => {
            if let Some(b) = &mut g.battle {
                b.release_stored();
            }
        }
        Action::ToggleMode => {
            if let Some(b) = &mut g.battle {
                let next = match b.channels[0].mode {
                    ReleaseMode::Instant => ReleaseMode::Magazine { max_charges: 3 },
                    _ => ReleaseMode::Instant,
                };
                b.set_mode(next);
            }
        }
        Action::Shop => {
            let mut inv = std::mem::take(&mut g.inventory);
            g.shop.fulfill(&mut inv, "order_herb");
            g.shop.enqueue(&mut inv, "potion");
            g.inventory = inv;
        }
        Action::Dialogue => {
            if let Some(d) = &mut g.dialogue {
                if d.advance() {
                    g.dialogue = None;
                }
            }
        }
        Action::Interact => {
            if let Some(p) = g.village.nearest_interact(4.0) {
                println!("interact: {}", p.interact);
            }
        }
        Action::Save => return Some(save_game(g)),
        Action::Load => return Some(load_game(g)),
        _ => {}
    }
    None
}

pub fn sync_player(game: Res<Game>, mut q: Query<&mut Transform, With<PlayerMarker>>) {
    for mut t in &mut q {
        t.translation.x = game.0.village.player_x;
        t.translation.z = game.0.village.player_z;
    }
}

pub fn hud(
    game: Res<Game>,
    locale: Res<UiLocale>,
    status: Res<StatusMsg>,
    mut q: Query<&mut Text, With<HudText>>,
) {
    let g = &game.0;
    let inv = &g.inventory;
    let mut s = format!(
        "{} Lv{}  {}:{}  {}:{} {}:{} {}:{}\n",
        locale.0.t("game.title"),
        g.level(),
        locale.0.t("ui.gold"),
        inv.gold,
        locale.0.t("item.herb"),
        inv.count("herb"),
        locale.0.t("item.wood"),
        inv.count("wood"),
        locale.0.t("item.ore"),
        inv.count("ore")
    );
    if let Some(d) = &g.dialogue {
        if let Some(l) = d.current() {
            s += &format!(
                "[{}] {}\n",
                locale.0.t(&l.speaker_key),
                locale.0.t(&l.text_key)
            );
        }
    }
    if let Some(b) = &g.battle {
        let alive = b.enemies.iter().filter(|e| e.hp > 0.0).count();
        s += &format!(
            "{} {}  {} {:.0}  {} {:?}\n",
            locale.0.t("ui.battle"),
            alive,
            locale.0.t("ui.base"),
            b.base_hp,
            locale.0.t("ui.charges"),
            b.channels.iter().map(|c| c.charges).collect::<Vec<_>>()
        );
    }
    s += &format!(
        "{} {}/{}  ",
        locale.0.t("ui.exp"),
        g.progression.exp,
        game_core::level::exp_for_next(g.level())
    );
    if let Some(d) = &g.dungeon {
        s += &format!(
            "{} {}F {} {}/{}{}\n",
            locale.0.t("ui.dungeon"),
            d.floor,
            locale.0.t("ui.room"),
            d.current + 1,
            d.rooms.len(),
            if d.boss_cleared { " Boss✓" } else { "" }
        );
    }
    if let Some(offer) = g.progression.pending_choices.first() {
        s += &format!(
            "{}: 1.{} 2.{} 3.{}\n",
            locale.0.t("ui.level_up_choice"),
            locale.0.t(&format!("skill.{}", offer[0])),
            locale.0.t(&format!("skill.{}", offer[1])),
            locale.0.t(&format!("skill.{}", offer[2]))
        );
    }
    if let Some(m) = status.0 {
        s += locale.0.t(m);
        s += "\n";
    }
    s += locale.0.t("ui.controls");
    for mut t in &mut q {
        t.0 = s.clone();
    }
}
