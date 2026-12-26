//! Animated characters: loads a rigged model, plays its own clips by name and
//! puts a weapon in its hand.
use bevy::{gltf::Gltf, platform::collections::HashMap, prelude::*};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Clip {
    Idle,
    Walk,
    March,
    Waddle,
    Slice,
    Shoot,
    Cast,
    Cheer,
}
impl Clip {
    const ALL: [Self; 8] = [
        Self::Idle,
        Self::Walk,
        Self::March,
        Self::Waddle,
        Self::Slice,
        Self::Shoot,
        Self::Cast,
        Self::Cheer,
    ];
    /// Clip names inside the models, first match wins (creatures have their own
    /// names); `web/copy_models.py` keeps exactly these.
    fn names(self) -> &'static [&'static str] {
        match self {
            Self::Idle => &["Idle", "Idle_Bounce", "Idle_Rig"],
            Self::Walk => &["Running_A", "Walking_A_Rig"],
            Self::March => &["Walking_D_Skeletons", "Walking_A", "Walking_A_Rig"],
            Self::Waddle => &["Walk", "Hop_Move", "Walking_A_Rig"],
            Self::Slice => &[
                "1H_Melee_Attack_Slice_Horizontal",
                "1H_Melee_Attack_Chop_Rig",
            ],
            Self::Shoot => &["2H_Ranged_Shoot"],
            Self::Cast => &["Spellcast_Shoot"],
            Self::Cheer => &["Cheer", "Cheer_Squish", "1H_Melee_Attack_Chop_Rig"],
        }
    }
}

#[derive(Component)]
pub struct Actor {
    gltf: Handle<Gltf>,
    pub weapon: Option<&'static str>,
    /// Colour a forged weapon shines in.
    pub glow: Option<Color>,
    hand: Option<Entity>,
    held: Option<(&'static str, Option<Color>, Entity)>,
    /// Looping clip to return to.
    pub base: Clip,
    /// Speed of the looping clip.
    pub pace: f32,
    once: Option<Clip>,
    playing: Option<Clip>,
    rig: Option<(Entity, HashMap<Clip, AnimationNodeIndex>)>,
    spawned: bool,
}
impl Actor {
    pub fn new(assets: &AssetServer, path: &str) -> Self {
        Self {
            gltf: assets.load(path.to_string()),
            weapon: None,
            glow: None,
            hand: None,
            held: None,
            base: Clip::Idle,
            pace: 1.0,
            once: None,
            playing: None,
            rig: None,
            spawned: false,
        }
    }
    /// Play a clip once, then go back to `base`.
    pub fn play_once(&mut self, clip: Clip) {
        self.once = Some(clip);
        self.playing = None;
    }
    pub fn busy(&self) -> bool {
        self.once.is_some()
    }
}

pub fn spawn_actor_models(
    mut commands: Commands,
    gltfs: Res<Assets<Gltf>>,
    mut actors: Query<(Entity, &mut Actor)>,
) {
    for (e, mut actor) in &mut actors {
        if actor.spawned {
            continue;
        }
        if let Some(scene) = gltfs.get(&actor.gltf).and_then(|g| g.default_scene.clone()) {
            commands.entity(e).insert(WorldAssetRoot(scene));
            actor.spawned = true;
        }
    }
}

/// Once the model exists: hook up its clips and the hand slot.
pub fn rig_actors(
    mut commands: Commands,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    players: Query<Entity, Added<AnimationPlayer>>,
    names: Query<(Entity, &Name), Added<Name>>,
    parents: Query<&ChildOf>,
    mut actors: Query<&mut Actor>,
) {
    for player in &players {
        let Some(root) = parents.iter_ancestors(player).find(|e| actors.contains(*e)) else {
            continue;
        };
        let Ok(mut actor) = actors.get_mut(root) else {
            continue;
        };
        let Some(gltf) = gltfs.get(&actor.gltf) else {
            continue;
        };
        let mut graph = AnimationGraph::new();
        let nodes = Clip::ALL
            .into_iter()
            .filter_map(|c| {
                let find = |n: &&str| gltf.named_animations.get(*n);
                let clip = c.names().iter().find_map(find)?.clone();
                Some((c, graph.add_clip(clip, 1.0, graph.root)))
            })
            .collect();
        commands.entity(player).insert((
            AnimationGraphHandle(graphs.add(graph)),
            AnimationTransitions::new(),
        ));
        actor.rig = Some((player, nodes));
        actor.playing = None;
    }
    for (hand, name) in &names {
        if name.as_str() != "handslot.r" {
            continue;
        }
        let root = parents.iter_ancestors(hand).find(|e| actors.contains(*e));
        if let Some(mut actor) = root.and_then(|e| actors.get_mut(e).ok()) {
            actor.hand = Some(hand);
        }
    }
}

/// Swap the model in the hand when `Actor::weapon` changes.
pub fn hold_weapons(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut actors: Query<&mut Actor, Changed<Actor>>,
) {
    for mut actor in &mut actors {
        let Some(hand) = actor.hand else { continue };
        let want = actor.weapon.map(|w| (w, actor.glow));
        if actor.held.map(|h| (h.0, h.1)) == want {
            continue;
        }
        if let Some((_, _, old)) = actor.held.take() {
            commands.entity(old).despawn();
        }
        if let Some((path, glow)) = want {
            let model = WorldAssetRoot(assets.load(format!("{path}#Scene0")));
            let e = commands.spawn((model, ChildOf(hand))).id();
            if let Some(color) = glow {
                commands.entity(e).insert(Glow(color));
            }
            actor.held = Some((path, glow, e));
        }
    }
}

/// Everything below this entity shines in this colour.
#[derive(Component)]
pub struct Glow(Color);

/// Give the parts of a forged weapon materials of their own once they load.
pub fn tint_weapons(
    glows: Query<&Glow>,
    parents: Query<&ChildOf>,
    mut parts: Query<
        (Entity, &mut MeshMaterial3d<StandardMaterial>),
        Added<MeshMaterial3d<StandardMaterial>>,
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if glows.is_empty() {
        return;
    }
    for (part, mut material) in &mut parts {
        let Some(glow) = parents.iter_ancestors(part).find_map(|e| glows.get(e).ok()) else {
            continue;
        };
        let Some(mut own) = materials.get(&material.0).cloned() else {
            continue;
        };
        own.base_color = own.base_color.mix(&glow.0, 0.45);
        own.emissive = glow.0.to_linear() * 0.45;
        material.0 = materials.add(own);
    }
}

pub fn animate_actors(
    mut actors: Query<&mut Actor>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    for mut actor in &mut actors {
        let Some((entity, nodes)) = actor.rig.clone() else {
            continue;
        };
        let Ok((mut player, mut transitions)) = players.get_mut(entity) else {
            continue;
        };
        if let (Some(clip), true) = (actor.once, actor.once == actor.playing) {
            let done = nodes
                .get(&clip)
                .and_then(|n| player.animation(*n))
                .is_none_or(|a| a.is_finished());
            if done {
                actor.once = None;
            }
        }
        let want = actor.once.unwrap_or(actor.base);
        if actor.playing == Some(want) {
            continue;
        }
        actor.playing = Some(want);
        if let Some(node) = nodes.get(&want) {
            let active = transitions.play(&mut player, *node, Duration::from_millis(150));
            if actor.once.is_none() {
                active.repeat().set_speed(actor.pace);
            } else {
                active.set_speed(1.4);
            }
        }
    }
}
