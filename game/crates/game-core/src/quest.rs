//! Guild quest state machine. Main story lives on the guild board;
/// accepting is always the player's choice, delaying never punishes.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum QuestKind {
    Daily,
    Side,
    Main,
    Emergency,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum QuestState {
    Available,
    Accepted,
    Completed,
    TurnedIn,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Quest {
    pub id: String,
    pub kind: QuestKind,
    pub state: QuestState,
    pub recommended_level: u8,
}
impl Quest {
    pub fn new(id: &str, kind: QuestKind, recommended_level: u8) -> Self {
        Self {
            id: id.into(),
            kind,
            state: QuestState::Available,
            recommended_level,
        }
    }
    pub fn accept(&mut self) -> bool {
        if self.state == QuestState::Available {
            self.state = QuestState::Accepted;
            true
        } else {
            false
        }
    }
    pub fn complete(&mut self) -> bool {
        if self.state == QuestState::Accepted {
            self.state = QuestState::Completed;
            true
        } else {
            false
        }
    }
    /// Put an unfinished quest back on the board.
    pub fn abandon(&mut self) {
        if self.state == QuestState::Accepted {
            self.state = QuestState::Available;
        }
    }
    pub fn turn_in(&mut self) -> bool {
        if self.state == QuestState::Completed {
            self.state = QuestState::TurnedIn;
            true
        } else {
            false
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle() {
        let mut q = Quest::new("main_ch1", QuestKind::Main, 3);
        assert!(!q.complete());
        assert!(q.accept() && q.complete() && q.turn_in());
        assert!(!q.accept());
    }
}
