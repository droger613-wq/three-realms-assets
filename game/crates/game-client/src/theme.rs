//! Look of the interface: colours sampled from the 3D village (plaster walls,
//! timber frames, roof tiles), chunky toy-like buttons, icons rendered from
//! the game's own models (`tools/icons`) and a rounded font.
use crate::act::{Act, Solid, Tap};
use bevy::{platform::collections::HashMap, prelude::*, text::LineBreak};
use game_core::{
    armor::Slot, metal::Metal, orb::OrbColor, state::GameState, story::Side, weapon::WeaponKind,
};

pub const PLASTER: Color = Color::srgb(0.965, 0.918, 0.827);
pub const PLASTER_DARK: Color = Color::srgb(0.902, 0.827, 0.698);
pub const TIMBER: Color = Color::srgb(0.545, 0.353, 0.231);
pub const TIMBER_DARK: Color = Color::srgb(0.361, 0.227, 0.153);
pub const INK: Color = Color::srgb(0.286, 0.188, 0.133);
pub const INK_SOFT: Color = Color::srgb(0.475, 0.361, 0.278);
pub const ROOF_ORANGE: Color = Color::srgb(0.796, 0.400, 0.196);
pub const ROOF_BLUE: Color = Color::srgb(0.294, 0.408, 0.596);
pub const LEAF: Color = Color::srgb(0.337, 0.569, 0.282);
pub const HONEY: Color = Color::srgb(0.949, 0.710, 0.216);
pub const BERRY: Color = Color::srgb(0.769, 0.271, 0.255);
pub const STONE: Color = Color::srgb(0.647, 0.604, 0.553);
pub const SHIELD: Color = Color::srgb(0.427, 0.678, 0.820);

const FONT: &[u8] = include_bytes!("../assets/fonts/ui.ttf");
const ICONS: &[&str] = &[
    "orb_fire",
    "orb_wood",
    "orb_water",
    "orb_earth",
    "orb_light",
    "orb_dark",
    "orb_wind",
    "gold",
    "guild",
    "dungeon",
    "shop",
    "smithy",
    "forged",
    "armor",
    "weapon_sword",
    "weapon_fist",
    "weapon_whip",
    "weapon_dagger",
    "ore_fire",
    "ore_wood",
    "ore_water",
    "ore_earth",
    "ore_light",
    "ore_dark",
    "ore_wind",
    "ore_copper",
    "ore_iron",
    "ore_mithril",
    "ore_orichalcum",
    "weapon_bow",
    "weapon_staff",
    "weapon_spear",
    "weapon_axe",
    "weapon_hammer",
    "weapon_shield",
    "tavern",
    "hotspring",
    "skill",
    "chest",
    "herb",
    "wood",
    "ore",
    "potion",
    "food",
    "lantern",
    "slime",
    "boss",
    "skeleton",
    "goblin",
    "bat",
    "meat",
    "ingot",
    "pumpkin",
    "bread",
    "harvest",
    "town",
    "house",
    "farm",
    "garden",
    "apothecary",
    "restaurant",
    "smelter",
    "face_hero",
    "face_lika",
    "face_baru",
    "face_villager",
    "face_chief",
    "face_fio",
    "face_sephia",
    "face_ryan",
    "face_taxman",
    "face_slime",
    "face_beast",
    "face_unknown",
    "great_scale",
    "flag_water",
    "flag_paw",
    "flag_scale",
    "sand",
    "stone",
    "charcoal",
    "mushroom",
    "fireberry",
    "bitter_root",
    "face_me_slime",
    "face_me_goblin",
    "face_me_skeleton",
    "face_me_dragon",
    "face_gob",
    "face_buddy",
    "face_shaman",
    "face_hunter",
    "face_envoy",
    "flag_pot",
    "bamboo",
    "flat_stone",
    "water_grass",
    "face_me_lamp",
    "face_koyuki",
    "face_noah",
    "face_guru",
    "face_mira",
    "flag_lamp",
    "face_turtle",
    "face_cloak",
    "face_mochi",
    "face_youth",
    "face_bandit",
    "face_hiel",
    "face_adventurer",
    "face_sisi",
    "face_alicia",
    "face_trader",
    "face_big_slime",
    "face_big_goblin",
    "face_big_skeleton",
    "face_big_dragon",
    "face_young_red",
    "face_young_blue",
    "face_young_violet",
    "big_leaf",
    "beeswax",
    "twine",
    "honey",
    "rush",
    "faith",
    "face_stonefolk",
    "face_sick",
    "face_oldtree",
    "face_oldman",
    "face_grum",
    "face_bat",
    "straw",
    "clay",
    "salt",
    "red_bean",
    "face_captain",
    "face_ichi",
    "face_umbrella",
    "face_shadow",
    "face_noble",
    "face_scholar",
    "face_gladiator",
    "face_king",
    "face_pope",
    "face_armor",
    "face_chef",
    "face_ox",
    "face_serpent",
    "face_owl",
    "face_tiger",
    "face_sentry",
    "face_dad",
    "face_mom",
    "face_granny",
    "face_knight",
    "face_statue",
    "face_soldier",
    "face_guard",
    "face_frost",
    "face_blank",
    "face_fishman",
    "face_grown_red",
    "face_grown_blue",
    "face_grown_violet",
    "orb_blank",
    "face_haru",
    "face_stamp",
    "face_cat",
    "end_a",
    "end_b",
    "end_c",
];
/// Emblems for the flag of the settlement, in the order of the choice.
pub fn emblems(g: &GameState) -> [&'static str; 3] {
    let first = match g.story.side() {
        Side::Human => "flag_water",
        Side::Beast => "flag_pot",
        Side::God => "flag_lamp",
    };
    [first, "flag_paw", "flag_scale"]
}

/// Can the interface font draw this character?
pub fn can_show(c: char) -> bool {
    static KNOWN: std::sync::OnceLock<std::collections::HashSet<u32>> = std::sync::OnceLock::new();
    KNOWN.get_or_init(|| glyphs(FONT)).contains(&(c as u32))
}
/// Characters in a font's own character map.
pub fn glyphs(f: &[u8]) -> std::collections::HashSet<u32> {
    let u16at = |i: usize| u16::from_be_bytes([f[i], f[i + 1]]) as usize;
    let u32at = |i: usize| (u16at(i) << 16) | u16at(i + 2);
    let cmap = (0..u16at(4))
        .map(|i| 12 + i * 16)
        .find(|t| &f[*t..*t + 4] == b"cmap")
        .map(|t| u32at(t + 8))
        .expect("cmap table");
    let mut out = std::collections::HashSet::new();
    for i in 0..u16at(cmap + 2) {
        let t = cmap + u32at(cmap + 4 + i * 8 + 4);
        match u16at(t) {
            4 => {
                let n = u16at(t + 6) / 2;
                for s in 0..n {
                    let (end, start) = (u16at(t + 14 + s * 2), u16at(t + 16 + (n + s) * 2));
                    out.extend((start..=end).filter(|c| *c != 0xFFFF).map(|c| c as u32));
                }
            }
            12 => {
                for g in 0..u32at(t + 12) {
                    let at = t + 16 + g * 12;
                    out.extend((u32at(at)..=u32at(at + 4)).map(|c| c as u32));
                }
            }
            _ => {}
        }
    }
    out
}

/// Icon handles, kept alive so screens never flicker while rebuilding.
#[derive(Resource)]
pub struct Art(HashMap<&'static str, Handle<Image>>);
impl Art {
    pub fn icon(&self, name: &str) -> Handle<Image> {
        self.0.get(name).cloned().unwrap_or_default()
    }
}

/// The font is compiled in: it can never be older than the text it shows.
pub fn setup_theme(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut fonts: ResMut<Assets<Font>>,
) {
    let _ = fonts.insert(AssetId::default(), Font::from_bytes(FONT.to_vec()));
    let load = |n: &&'static str| (*n, assets.load(format!("ui/{n}.png")));
    commands.insert_resource(Art(ICONS.iter().map(load).collect()));
}

/// Icon of an inventory item.
pub fn item_icon(id: &str) -> &str {
    match id {
        "medicinal_food" | "stew" => "food",
        other => other,
    }
}

pub fn text(parent: &mut ChildSpawnerCommands, s: impl Into<String>, size: f32, color: Color) {
    parent.spawn(text_bundle(s, size, color));
}
/// About how wide a text is, in Latin letters; a Chinese character counts for two.
pub fn letters(s: &str) -> usize {
    s.chars().map(|c| 1 + usize::from(!c.is_ascii())).sum()
}
pub fn text_bundle(s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    let s: String = s.into();
    // Chinese has no spaces: allow a break after any character. Words of other
    // languages stay whole.
    let linebreak = if s
        .chars()
        .any(|c| ('\u{3000}'..'\u{a000}').contains(&c) && c != '\u{3000}')
    {
        LineBreak::AnyCharacter
    } else {
        LineBreak::WordOrCharacter
    };
    (
        Text::new(s),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        TextLayout {
            linebreak,
            ..default()
        },
    )
}
/// Side of one picture on a sheet. `forged.png` has: a row for each element, a column for
/// each kind of weapon.
const SHEET_CELL: f32 = 96.0;
/// Name for `icon` of a forged weapon's picture.
pub fn forged_icon(kind: WeaponKind, element: OrbColor) -> String {
    format!("forged {} {}", kind as usize, element as usize)
}
/// Name for `icon` of a piece in `armor.png`: a row for each metal.
pub fn armor_icon(slot: Slot, metal: Metal) -> String {
    format!("armor {} {}", slot as usize, metal as usize)
}
pub fn icon(parent: &mut ChildSpawnerCommands, art: &Art, name: &str, size: f32) {
    let mut cell = name.split(' ');
    let mut image = ImageNode::new(art.icon(cell.next().unwrap_or(name)));
    let mut number = || cell.next()?.parse::<f32>().ok();
    if let (Some(x), Some(y)) = (number(), number()) {
        let at = Vec2::new(x, y) * SHEET_CELL;
        image.rect = Some(Rect::from_corners(at, at + SHEET_CELL));
    }
    parent.spawn((
        image,
        Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.0,
            ..default()
        },
    ));
}

pub fn row(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(gap),
        ..default()
    }
}
pub fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        ..default()
    }
}

/// Plaster wall in a timber frame. Blocks taps from reaching the world.
pub fn panel(node: Node) -> impl Bundle {
    (
        Node {
            border: UiRect::all(px(4)),
            border_radius: BorderRadius::all(px(18)),
            ..node
        },
        BackgroundColor(PLASTER),
        BorderColor::all(TIMBER),
        shadow(),
        Solid,
    )
}
/// Inner card on a panel.
pub fn card(node: Node) -> impl Bundle {
    (
        Node {
            border_radius: BorderRadius::all(px(12)),
            padding: UiRect::all(px(10)),
            ..node
        },
        BackgroundColor(PLASTER_DARK),
    )
}
/// Timber plank (navigation bar, orb tray).
pub fn plank(node: Node) -> impl Bundle {
    (
        Node {
            border: UiRect::all(px(4)),
            border_radius: BorderRadius::all(px(18)),
            ..node
        },
        BackgroundColor(TIMBER),
        BorderColor::all(TIMBER_DARK),
        shadow(),
        Solid,
    )
}
fn shadow() -> BoxShadow {
    BoxShadow::new(
        Color::srgba(0.2, 0.12, 0.06, 0.35),
        px(0),
        px(4),
        px(0),
        px(6),
    )
}

/// Chunky button: flat colour with a darker lip underneath.
pub fn button_bundle(act: Act, color: Color, node: Node) -> impl Bundle {
    (
        Node {
            min_height: px(46),
            padding: UiRect::axes(px(14), px(6)),
            border: UiRect::bottom(px(5)),
            border_radius: BorderRadius::all(px(14)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: px(8),
            flex_shrink: 0.0,
            ..node
        },
        BackgroundColor(color),
        BorderColor::all(color.darker(0.12)),
        UiTransform::default(),
        Tap(act),
    )
}
pub fn button(parent: &mut ChildSpawnerCommands, label: &str, act: Act, color: Color) {
    parent
        .spawn(button_bundle(act, color, Node::default()))
        .with_children(|b| text(b, label, 17.0, Color::WHITE));
}
/// Same shape, no action: shows why it is not available yet.
pub fn disabled(parent: &mut ChildSpawnerCommands, label: &str) {
    parent
        .spawn((
            Node {
                min_height: px(46),
                padding: UiRect::axes(px(14), px(6)),
                border_radius: BorderRadius::all(px(14)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::srgb(0.80, 0.73, 0.62)),
        ))
        .with_children(|b| text(b, label, 15.0, INK_SOFT));
}
