//! Scripted dialogue skeleton (AI flesh comes Phase 2+).
//! Lines reference i18n keys; portrait ids map to 立繪 assets.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Line {
    pub speaker_key: String,
    pub portrait: String,
    pub text_key: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Dialogue {
    pub id: String,
    pub lines: Vec<Line>,
    pub index: usize,
    pub done: bool,
}
impl Dialogue {
    pub fn current(&self) -> Option<&Line> {
        self.lines.get(self.index)
    }
    pub fn advance(&mut self) -> bool {
        self.index += 1;
        if self.index >= self.lines.len() {
            self.done = true;
        }
        self.done
    }
    pub fn lika_baru_intro() -> Self {
        Self {
            id: "lika_baru_intro".into(),
            index: 0,
            done: false,
            lines: vec![
                line("npc.lika", "lika", "dialogue.intro.lika1"),
                line("npc.baru", "baru", "dialogue.intro.baru1"),
                line("npc.lika", "lika", "dialogue.intro.lika2"),
            ],
        }
    }
    /// Small talk; villagers have something new to say after chapter 1.
    pub fn chat(npc: &str, after_chapter1: bool) -> Self {
        let when = if after_chapter1 { "after" } else { "before" };
        Self {
            id: format!("chat_{npc}"),
            index: 0,
            done: false,
            lines: vec![line(
                &format!("npc.{npc}"),
                npc,
                &format!("dialogue.chat.{npc}.{when}"),
            )],
        }
    }
    pub fn hotspring_event() -> Self {
        Self {
            id: "hotspring".into(),
            index: 0,
            done: false,
            lines: vec![
                line("npc.baru", "baru", "dialogue.hotspring.baru1"),
                line("npc.lika", "lika", "dialogue.hotspring.lika1"),
            ],
        }
    }
}
fn line(s: &str, p: &str, t: &str) -> Line {
    Line {
        speaker_key: s.into(),
        portrait: p.into(),
        text_key: t.into(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn advances_to_done() {
        let mut d = Dialogue::hotspring_event();
        assert_eq!(d.current().unwrap().portrait, "baru");
        while !d.advance() {}
        assert!(d.done && d.current().is_none());
    }
}
