//! Scripted dialogue skeleton (AI flesh comes Phase 2+).
//! Lines reference i18n keys; portrait ids map to 立繪 assets.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Line {
    pub speaker_key: String,
    pub portrait: String,
    pub text_key: String,
}
impl Line {
    /// Nobody speaks: this tells what happens. `picture` "note" has none.
    pub fn tell(picture: &str, text: String) -> Self {
        Self {
            speaker_key: String::new(),
            portrait: picture.into(),
            text_key: text,
        }
    }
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
    pub fn new(id: &str, lines: Vec<Line>) -> Self {
        Self {
            id: id.into(),
            lines,
            index: 0,
            done: false,
        }
    }
    /// Small talk; villagers have something new to say after chapter 1.
    pub fn chat(npc: &str, after_chapter1: bool) -> Self {
        let when = if after_chapter1 { "after" } else { "before" };
        // One text for all slimes.
        let npc = npc.trim_end_matches(char::is_numeric);
        let text = format!("dialogue.chat.{npc}.{when}");
        let said = line(&format!("npc.{npc}"), npc, &text);
        Self::new(&format!("chat_{npc}"), vec![said])
    }
    pub fn hotspring_event() -> Self {
        Self::new(
            "hotspring",
            vec![
                line("npc.baru", "baru", "dialogue.hotspring.baru1"),
                line("npc.lika", "lika", "dialogue.hotspring.lika1"),
            ],
        )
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
