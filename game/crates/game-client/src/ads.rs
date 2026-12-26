//! AdProvider abstraction. Phase 0 ships a mock only;
//! web/PWA will use Google H5 Games Ads, offline disables ads gracefully.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AdKind {
    Rewarded,
    Interstitial,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AdResult {
    Viewed,
    Dismissed,
    Unavailable,
}

pub trait AdProvider {
    fn is_available(&self) -> bool;
    fn show(&mut self, kind: AdKind) -> AdResult;
}
pub struct MockAdProvider {
    pub available: bool,
}
impl AdProvider for MockAdProvider {
    fn is_available(&self) -> bool {
        self.available
    }
    fn show(&mut self, _kind: AdKind) -> AdResult {
        if self.available {
            AdResult::Viewed
        } else {
            AdResult::Unavailable
        }
    }
}
