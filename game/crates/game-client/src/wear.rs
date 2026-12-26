//! Forged armour on the hero: every piece hangs on a bone and moves with it.
use crate::{actors::Actor, scene::PlayerMarker, Game};
use bevy::prelude::*;
use game_core::{armor::Slot, metal::Metal};

/// Colour roles of the parts of a piece, in the order of its model file.
#[derive(Clone, Copy)]
enum Part {
    Plate,
    Trim,
    Leather,
}
use Part::*;

struct Piece {
    slot: Slot,
    model: &'static str,
    bone: &'static str,
    parts: &'static [Part],
    /// Where the model sits seen from the bone, in the resting pose.
    at: Vec3,
    fit: Vec3,
}
const PLAIN: &[Part] = &[Plate, Trim];
/// The hero's hair and coat stand out further than the KayKit body.
const PIECES: [Piece; 6] = [
    Piece {
        slot: Slot::Helm,
        model: "models/armor_wearable/wear_helm.glb",
        bone: "head",
        parts: PLAIN,
        at: Vec3::new(0.0, 0.75, -0.045),
        fit: Vec3::new(1.03, 1.16, 1.06),
    },
    Piece {
        slot: Slot::Chest,
        model: "models/armor_wearable/wear_chest.glb",
        bone: "spine",
        parts: &[Plate, Leather, Trim],
        at: Vec3::new(0.0, 0.3, 0.26),
        fit: Vec3::ONE,
    },
    Piece {
        slot: Slot::Shoulders,
        model: "models/armor_wearable/wear_pauldron_l.glb",
        bone: "upperarm.l",
        parts: PLAIN,
        at: Vec3::new(0.22, 0.06, 0.0),
        fit: Vec3::ONE,
    },
    Piece {
        slot: Slot::Shoulders,
        model: "models/armor_wearable/wear_pauldron_r.glb",
        bone: "upperarm.r",
        parts: PLAIN,
        at: Vec3::new(-0.22, 0.06, 0.0),
        fit: Vec3::ONE,
    },
    Piece {
        slot: Slot::Boots,
        model: "models/armor_wearable/wear_boot_l.glb",
        bone: "foot.l",
        parts: PLAIN,
        at: Vec3::new(0.0, 0.04, 0.05),
        fit: Vec3::ONE,
    },
    Piece {
        slot: Slot::Boots,
        model: "models/armor_wearable/wear_boot_r.glb",
        bone: "foot.r",
        parts: PLAIN,
        at: Vec3::new(0.0, 0.04, 0.05),
        fit: Vec3::ONE,
    },
];

/// Undo how a bone is turned in the resting pose.
fn upright(bone: &str) -> Quat {
    match bone {
        "upperarm.l" => Quat::from_mat3(&Mat3::from_cols(Vec3::Y, Vec3::Z, Vec3::X)),
        "upperarm.r" => Quat::from_mat3(&Mat3::from_cols(Vec3::NEG_Y, Vec3::Z, Vec3::NEG_X)),
        "foot.l" | "foot.r" => Quat::from_rotation_x(-2.37),
        _ => Quat::IDENTITY,
    }
}

#[derive(Resource)]
pub struct ArmorArt {
    meshes: Vec<Vec<Handle<Mesh>>>,
    metals: [[Handle<StandardMaterial>; 3]; 4],
}
/// The same colours as the icons in `tools/icons/render.mjs`.
fn metal_color(metal: Metal) -> Color {
    match metal {
        Metal::Copper => Color::srgb_u8(0xc8, 0x74, 0x3f),
        Metal::Iron => Color::srgb_u8(0x8f, 0x99, 0xa5),
        Metal::Mithril => Color::srgb_u8(0x9f, 0xd0, 0xec),
        Metal::Orichalcum => Color::srgb_u8(0xf2, 0xb0, 0x30),
    }
}
pub fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = |p: &Piece, i| assets.load(format!("{}#Mesh0/Primitive{i}", p.model));
    let metals = Metal::ALL.map(|m| {
        let c = metal_color(m);
        [c, c.darker(0.14), Color::srgb(0.36, 0.25, 0.18)].map(|base_color| {
            mats.add(StandardMaterial {
                base_color,
                perceptual_roughness: 0.5,
                metallic: 0.25,
                ..default()
            })
        })
    });
    commands.insert_resource(ArmorArt {
        meshes: PIECES
            .iter()
            .map(|p| (0..p.parts.len()).map(|i| mesh(p, i)).collect())
            .collect(),
        metals,
    });
}

#[derive(Component)]
pub struct Worn;

/// Dress the hero again whenever a piece changes.
pub fn dress_hero(
    mut commands: Commands,
    game: Res<Game>,
    art: Res<ArmorArt>,
    hero: Single<(Entity, &Actor), With<PlayerMarker>>,
    children: Query<&Children>,
    names: Query<&Name>,
    old: Query<Entity, With<Worn>>,
    mut shown: Local<(Option<Entity>, [Option<Metal>; 4])>,
) {
    let want = Slot::ALL.map(|s| game.0.armory.armor.worn(s));
    let now = (Some(hero.0), want);
    if *shown == now || !hero.1.ready() {
        return;
    }
    *shown = now;
    for e in &old {
        commands.entity(e).despawn();
    }
    let bones: Vec<_> = children.iter_descendants(hero.0).collect();
    for (piece, meshes) in PIECES.iter().zip(&art.meshes) {
        let named = |e: &&Entity| names.get(**e).is_ok_and(|n| n.as_str() == piece.bone);
        let (Some(metal), Some(bone)) = (want[piece.slot as usize], bones.iter().find(named))
        else {
            continue;
        };
        let turn = upright(piece.bone);
        for (mesh, part) in meshes.iter().zip(piece.parts) {
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(art.metals[metal as usize][*part as usize].clone()),
                Transform::from_translation(turn * piece.at)
                    .with_rotation(turn)
                    .with_scale(piece.fit),
                ChildOf(*bone),
                Worn,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_core::form::Form;

    #[test]
    fn every_piece_has_its_model_and_bone() {
        let repo = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../");
        let text = |p: &str| {
            let bytes = std::fs::read(format!("{repo}{p}")).expect(p);
            String::from_utf8_lossy(&bytes).into_owned()
        };
        let hands = Form::ALL
            .into_iter()
            .chain(Form::AGENTS)
            .filter(|f| f.has_hands())
            .map(Some);
        let heroes: Vec<_> = hands
            .chain([None])
            .map(|f| text(crate::cast::hero(f).model))
            .collect();
        for p in &PIECES {
            let bone = format!("\"name\":\"{}\"", p.bone);
            assert!(heroes.iter().all(|h| h.contains(&bone)), "{bone}");
            let materials = text(p.model).matches("\"name\":\"wa_").count();
            assert_eq!(materials, p.parts.len(), "{}", p.model);
        }
    }
}
