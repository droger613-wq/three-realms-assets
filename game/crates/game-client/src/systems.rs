//! Gameplay systems bridging input -> game-core state -> HUD.
//! Keys: WASD/arrows move, click/tap move-to, E interact, G guild board
//! (accept main quest -> battle), Space release stored skills,
//! R resolve orb board, M toggle ReleaseMode, F shop order/produce,
//! Enter advance dialogue, F5 save, F9 load.
use crate::{i18n::Locale, scene::{Game, HudText, MoveTarget, PlayerMarker},
    skill_ui::SkillUi};
use bevy::prelude::*;
use game_core::{rune::ReleaseMode, save::SaveData};

#[derive(Resource)] pub struct UiLocale(pub Locale);

pub fn gameplay(keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window>, time: Res<Time>, mut game: ResMut<Game>,
    mut target: ResMut<MoveTarget>, skill_ui: Res<SkillUi>) {
    let dt = time.delta_secs().min(0.05);
    let (mut dx, mut dz) = (0.0, 0.0);
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) { dx -= 1.0; }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) { dx += 1.0; }
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) { dz -= 1.0; }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) { dz += 1.0; }
    if dx != 0.0 || dz != 0.0 { target.0 = None; game.0.village.move_player(dx, dz, dt); }
    // Click/tap-to-move: approximate isometric unprojection to ground plane.
    // Mouse click and touch tap share tap-to-move (mobile browsers do
    // not synthesize MouseButton events for Bevy/winit touches).
    let tap = if mouse.just_pressed(MouseButton::Left) {
        windows.single().ok().and_then(|w| w.cursor_position())
    } else { touches.iter_just_pressed().next().map(|t| t.position()) };
    if let Some(c) = tap { if !skill_ui.open {
        if let Ok(w) = windows.single() {
            let nx = c.x / w.width() - 0.5; let ny = c.y / w.height() - 0.5;
            target.0 = Some(Vec3::new((nx + ny) * 22.0, 0.0, (ny - nx) * 22.0)); } } }
    if let Some(t) = target.0 {
        let (px, pz) = (game.0.village.player_x, game.0.village.player_z);
        if (t.x - px).abs() + (t.z - pz).abs() < 0.3 { target.0 = None; }
        else { game.0.village.move_player(t.x - px, t.z - pz, dt); } }
    game.0.tick_village(dt);
    if keys.just_pressed(KeyCode::KeyG) { game.0.accept_quest("main_ch1_unregistered"); }
    if keys.just_pressed(KeyCode::KeyJ) {
        game.0.leave_village(); game.0.enter_dungeon(1); }
    if keys.just_pressed(KeyCode::KeyN) { game.0.dungeon_advance(); }
    if keys.just_pressed(KeyCode::KeyT) { game.0.open_treasure(); }
    if keys.just_pressed(KeyCode::KeyB) { game.0.retreat_dungeon(); }
    for (key, idx) in [(KeyCode::Digit1, 0), (KeyCode::Digit2, 1), (KeyCode::Digit3, 2)] {
        if keys.just_pressed(key) { game.0.choose_level_skill(idx); } }
    if keys.just_pressed(KeyCode::KeyR) {
        let mut rng = game.0.rng.clone();
        if let Some(b) = &mut game.0.battle { b.resolve_board(&mut rng); }
        game.0.rng = rng; }
    if keys.just_pressed(KeyCode::Space) {
        if let Some(b) = &mut game.0.battle { b.release_stored(); } }
    if keys.just_pressed(KeyCode::KeyM) {
        if let Some(b) = &mut game.0.battle {
            let next = match b.channels[0].mode { ReleaseMode::Instant =>
                ReleaseMode::Magazine { max_charges: 3 }, _ => ReleaseMode::Instant };
            b.set_mode(next); } }
    if keys.just_pressed(KeyCode::KeyF) {
        let mut inv = std::mem::take(&mut game.0.inventory);
        game.0.shop.fulfill(&mut inv, "order_herb");
        game.0.shop.enqueue(&mut inv, "potion");
        game.0.inventory = inv; }
    if keys.just_pressed(KeyCode::Enter) {
        if let Some(d) = &mut game.0.dialogue { if d.advance() { game.0.dialogue = None; } } }
    if keys.just_pressed(KeyCode::KeyE) {
        if let Some(p) = game.0.village.nearest_interact(4.0) {
            println!("interact: {}", p.interact); } }
    game.0.tick_battle(dt);
    if keys.just_pressed(KeyCode::F5) {
        let mut save = SaveData::new("player", 7); save.state = Some(game.0.clone());
        #[cfg(not(target_arch = "wasm32"))] { let _ = std::fs::write("save.json", save.to_json()); } println!("saved"); }
    if keys.just_pressed(KeyCode::F9) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Ok(s) = std::fs::read_to_string("save.json") {
            if let Ok(save) = SaveData::from_json(&s) {
                if let Some(state) = save.state { game.0 = state; println!("loaded"); } } } }
}

pub fn sync_player(game: Res<Game>, mut q: Query<&mut Transform, With<PlayerMarker>>) {
    for mut t in &mut q { t.translation.x = game.0.village.player_x;
        t.translation.z = game.0.village.player_z; }
}

pub fn hud(game: Res<Game>, locale: Res<UiLocale>,
    mut q: Query<&mut Text, With<HudText>>) {
    let g = &game.0; let inv = &g.inventory;
    let mut s = format!("{} Lv{}  {}:{}  {}:{} {}:{} {}:{}\n",
        locale.0.t("game.title"), g.level(), locale.0.t("ui.gold"), inv.gold,
        locale.0.t("item.herb"), inv.count("herb"),
        locale.0.t("item.wood"), inv.count("wood"),
        locale.0.t("item.ore"), inv.count("ore"));
    if let Some(d) = &g.dialogue { if let Some(l) = d.current() {
        s += &format!("[{}] {}\n", locale.0.t(&l.speaker_key), locale.0.t(&l.text_key)); } }
    if let Some(b) = &g.battle {
        let alive = b.enemies.iter().filter(|e| e.hp > 0.0).count();
        s += &format!("{} {}  base {:.0}  charges {:?}\n", locale.0.t("ui.battle"),
            alive, b.base_hp, b.channels.iter().map(|c| c.charges).collect::<Vec<_>>()); }
    s += &format!("{} {}/{}  ", locale.0.t("ui.exp"), g.progression.exp,
        game_core::level::exp_for_next(g.level()));
    if let Some(d) = &g.dungeon {
        s += &format!("{} {}F {} {}/{}{}\n", locale.0.t("ui.dungeon"), d.floor,
            locale.0.t("ui.room"), d.current + 1, d.rooms.len(),
            if d.boss_cleared { " Boss✓" } else { "" }); }
    if let Some(offer) = g.progression.pending_choices.first() {
        s += &format!("{}: 1.{} 2.{} 3.{}\n", locale.0.t("ui.level_up_choice"),
            locale.0.t(&format!("skill.{}", offer[0])),
            locale.0.t(&format!("skill.{}", offer[1])),
            locale.0.t(&format!("skill.{}", offer[2]))); }
    s += locale.0.t("ui.controls");
    for mut t in &mut q { t.0 = s.clone(); }
}
