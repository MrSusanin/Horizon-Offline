//! Who plays: the top bar's chip names the offline profile.
use super::*;

impl Launcher {
    /// The chip's two lines: the name that plays, and how.
    pub(super) fn who_plays(&self) -> (String, &'static str) {
        (self.accounts.name(), tr("Offline profile"))
    }
}
