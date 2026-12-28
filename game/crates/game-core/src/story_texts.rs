//! From steps and scenes to the lines and texts that belong to them.
use super::{Chapter, Step, CHAPTERS, HUMAN, LETTERS};
use crate::dialogue::Line;

impl Chapter {
    pub(super) fn position(&self, step: &str) -> Option<usize> {
        self.steps.iter().position(|s| s.0 == step)
    }
    pub(super) fn lines(&self, scene: &str) -> Vec<Line> {
        // The opening is the same for everyone.
        let find = |c: &Self| Some((c.prefix, c.scenes.iter().find(|s| s.0 == scene)?.1));
        let Some((prefix, speakers)) = find(self).or_else(|| find(&HUMAN)) else {
            return vec![];
        };
        let line = |(i, who): (usize, &&str)| {
            let text = format!("{prefix}.{scene}.{}", i + 1);
            match *who {
                "note" | "scale" | "flag" | "cat" => Line::tell(who, text),
                _ => Line {
                    speaker_key: format!("npc.{who}"),
                    portrait: who.to_string(),
                    text_key: text,
                },
            }
        };
        speakers.iter().enumerate().map(line).collect()
    }
    /// Text key and number of options.
    pub(super) fn question(&self, id: &str) -> Option<(String, u8)> {
        let find = |c: &Self| {
            let q = c.questions.iter().find(|q| q.0 == id)?;
            Some((format!("{}.{id}", c.prefix), q.1))
        };
        find(self).or_else(|| find(&HUMAN))
    }
    fn text_keys(&self) -> Vec<String> {
        let mut keys = vec![];
        let p = self.prefix;
        for (scene, _) in self.scenes {
            for l in self.lines(scene) {
                keys.push(l.text_key);
                keys.push(l.speaker_key);
            }
        }
        for (q, n) in self.questions {
            keys.push(format!("{p}.{q}"));
            keys.extend((0..*n as usize).map(|i| format!("{p}.{q}.{}", LETTERS[i])));
        }
        for (id, step) in self.steps {
            if matches!(step, Step::Goal(_) | Step::Fight(_)) {
                keys.push(format!("{p}.goal.{id}"));
            }
        }
        keys.extend(self.lessons.iter().map(|l| format!("{p}.learn.{}", l.1)));
        keys.extend(self.errand.iter().map(|i| format!("item.{i}")));
        let first = CHAPTERS[..3].iter().any(|c| c.prefix == p);
        for who in self.people {
            keys.push(format!("npc.{who}"));
            let when: &[_] = if first {
                &["before", "after"]
            } else {
                &["after"]
            };
            keys.extend(when.iter().map(|w| format!("dialogue.chat.{who}.{w}")));
        }
        keys.retain(|k| !k.is_empty());
        keys
    }
}
/// Every text the story can show, for the check that none is missing.
pub fn text_keys() -> Vec<String> {
    let mut keys: Vec<_> = CHAPTERS.iter().flat_map(|c| c.text_keys()).collect();
    let more = ["learn.own", "buddy", "buddy.ask", "buddies", "names"];
    keys.extend(more.map(|k| format!("m1.{k}")));
    keys.extend(["learn.own", "names"].map(|k| format!("g1.{k}")));
    keys.extend(["npc.agent", "npc.dragon"].map(String::from));
    keys
}
