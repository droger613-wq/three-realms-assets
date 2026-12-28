//! How a fight of the story begins, and what the choices before it change.
use super::{Fight, Side, Step, Story, MAIN_QUEST};
use crate::{
    battle::{EncounterDef, DOZE_AFTER},
    state::GameState,
};

const SHADOW_HASTE: f32 = 1.8;

impl Story {
    /// Everyone who helps in the second chapter makes the fight shorter.
    fn ease(&self, fight: Fight, def: &mut EncounterDef, rest: &mut f32) {
        match fight {
            // A guard, a neighbour, or robbers who cannot stop laughing.
            Fight::Horns if self.human() && self.picked("kingdom", 2) => *rest *= 0.85,
            Fight::Horns if self.human() => def.count -= 1,
            // Both sides know how many there are.
            Fight::Cloaks if self.picked("listen", 2) => def.count -= 1,
            Fight::Mochi => {
                if self.comes_along("ryan") || self.comes_along("envoy") {
                    *rest *= 0.85;
                }
                let calmer = [("order", 2), ("rescue", 2), ("glow", 2)];
                if calmer.iter().any(|(q, o)| self.picked(q, *o)) {
                    *rest *= 0.8;
                }
                if self.picked("shield", 2) {
                    *rest *= 0.92;
                }
                if self.picked("bring", 1) {
                    *rest *= 0.92;
                }
            }
            Fight::Eyes if self.comes_along3("ryan") => *rest *= 0.9,
            Fight::Tree => {
                // The hands are free, or the splinters are loose already.
                let steady = self.comes_along3("ryan") || self.comes_along3("envoy");
                if steady || self.human() && self.picked("approach", 1) {
                    *rest *= 0.85;
                }
                if self.picked("approach", 2) {
                    *rest *= 0.8;
                }
            }
            // The lunch box was opened first.
            Fight::Shadow if self.picked("shadow", 2) => *rest *= 0.8,
            // Somebody hits harder than usual, or keeps very close.
            Fight::Shadow if self.picked("shadow", 0) => *rest *= 0.85,
            Fight::Shadow if self.picked("shadow", 1) => *rest *= 0.88,
            // A soup, or a kind word that it has no answer for.
            Fight::Armor if self.picked("armor5", 2) => *rest *= 0.8,
            // She, or the little one, was there all along.
            Fight::Armor if !matches!(self.side(), Side::God) && self.picked("armor5", 1) => {
                *rest *= 0.88
            }
            // Hot soup, a cushion, or a word it has waited for.
            Fight::Frost if self.picked("frost6", 2) => *rest *= 0.8,
            Fight::Frost if self.side() == Side::Beast && self.picked("frost6", 1) => *rest *= 0.88,
            // A thousand names at once, or somebody who knows it by heart.
            Fight::Blank if self.picked("face7", 2) => *rest *= 0.8,
            Fight::Blank if self.side() != Side::God || self.picked("face7", 1) => *rest *= 0.88,
            // A thousand voices, or somebody who holds the umbrella.
            Fight::Scale if self.picked("face8", 2) => *rest *= 0.8,
            Fight::Scale if self.side() != Side::God || self.picked("face8", 1) => *rest *= 0.88,
            _ => {}
        }
    }
}
impl GameState {
    /// Start (again) the fight the story is waiting for.
    pub fn start_story_fight(&mut self) {
        let Some(Step::Fight(fight)) = self.story.now() else {
            return;
        };
        if self.battle.is_some() || self.dungeon.is_some() || self.harvest.is_some() {
            return;
        }
        let mut def = match fight {
            Fight::Wolf => EncounterDef::WOLF,
            Fight::Duel => EncounterDef::DUEL,
            Fight::Night => EncounterDef::CHAPTER1,
            Fight::Cloaks => EncounterDef::CLOAKS,
            Fight::Horns => EncounterDef::HORNS,
            Fight::Mochi => EncounterDef::MOCHI,
            Fight::Eyes => EncounterDef::EYES,
            Fight::Tree => EncounterDef::TREE,
            Fight::Shades => EncounterDef::SHADES,
            Fight::Shadow => EncounterDef::SHADOW,
            Fight::Tourney => EncounterDef::TOURNEY,
            Fight::Statues => EncounterDef::STATUES,
            Fight::Armor => EncounterDef::ARMOR,
            Fight::Guards => EncounterDef::GUARDS,
            Fight::Chills => EncounterDef::CHILLS,
            Fight::Frost => EncounterDef::FROST,
            Fight::Forgotten => EncounterDef::FORGOTTEN,
            Fight::Blank => EncounterDef::BLANK,
            Fight::Stamps => EncounterDef::STAMPS,
            Fight::Scale => EncounterDef::SCALE,
        };
        let mut rest = 0.8f32.powi(self.story.tries as i32);
        match fight {
            Fight::Wolf if self.story.picked("wolf", 1) => rest *= 0.7,
            Fight::Wolf if self.story.picked("stray", 1) => rest *= 0.7,
            Fight::Night if self.story.picked("water", 1) => def.count -= 1,
            Fight::Night if !self.story.human() => {
                // Lika's arrows, or those who come to their senses; else the
                // leader is found first.
                if self.story.picked("night", 0) || self.story.picked("night", 1) {
                    def.count -= 1;
                } else {
                    def.leader_hp = def.leader_hp.map(|hp| hp * 0.75);
                }
                // The lantern at the gate, or one more on watch.
                rest *= 0.9;
            }
            _ => self.story.ease(fight, &mut def, &mut rest),
        }
        def.hp *= rest;
        def.leader_hp = def.leader_hp.map(|hp| hp * rest);
        if fight == Fight::Night {
            for q in self.quests.iter_mut().filter(|q| q.id == MAIN_QUEST) {
                q.accept();
            }
        }
        self.start_encounter(def);
        if let Some(b) = self.battle.as_mut() {
            self.story.feed(b);
            self.story.pack(b);
            self.story.ready_armor(fight, b);
            self.story.ladle(b);
            self.story.ready_frost(fight, b);
            self.story.unwrap_rice(b);
            self.story.ready_blank(fight, b, &mut self.rng);
            self.story.hold_on(b);
            self.story.ready_scale(fight, b);
            // The longer the chain, the brighter the lamp.
            b.lantern = fight == Fight::Shadow;
            if b.lantern {
                // It is in a hurry to get home.
                b.enemies.iter_mut().for_each(|e| e.speed *= SHADOW_HASTE);
            }
        }
        if let Some(b) = self.battle.as_mut().filter(|_| fight == Fight::Mochi) {
            Self::boar_charges(b);
        }
        if let Some(b) = self.battle.as_mut().filter(|_| fight == Fight::Armor) {
            b.doze = Some(DOZE_AFTER);
        }
        if let Some(b) = self.battle.as_mut().filter(|_| fight == Fight::Tree) {
            b.doze = Some(DOZE_AFTER);
        }
        if self.story.picked("stray", 0) && fight == Fight::Wolf {
            // Little room to run between the rocks.
            for e in self.battle.iter_mut().flat_map(|b| &mut b.enemies) {
                e.speed *= 0.7;
            }
        }
        let thread = match fight {
            Fight::Mochi => self.story.picked("rescue", 1),
            Fight::Tree => self.story.comes_along3("sisi"),
            _ => false,
        };
        if thread {
            // A soft thread around its feet.
            for e in self.battle.iter_mut().flat_map(|b| &mut b.enemies) {
                e.speed *= 0.65;
            }
        }
        self.story.fighting = true;
    }
}
