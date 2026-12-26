//! Look of the interface: colours sampled from the 3D village (plaster walls,
//! timber frames, roof tiles), chunky toy-like buttons, icons rendered from
//! the game's own models (`tools/icons`) and a rounded font.
use crate::act::{Act, Solid, Tap};
use bevy::{platform::collections::HashMap, prelude::*, text::LineBreak};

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
    "face_hero",
    "face_lika",
    "face_baru",
    "face_villager",
];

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
        "medicinal_food" | "meat" => "food",
        other => other,
    }
}

pub fn text(parent: &mut ChildSpawnerCommands, s: impl Into<String>, size: f32, color: Color) {
    parent.spawn(text_bundle(s, size, color));
}
pub fn text_bundle(s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(s),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        TextLayout {
            // Chinese has no spaces: allow a break after any character.
            linebreak: LineBreak::AnyCharacter,
            ..default()
        },
    )
}
pub fn icon(parent: &mut ChildSpawnerCommands, art: &Art, name: &str, size: f32) {
    parent.spawn((
        ImageNode::new(art.icon(name)),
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
