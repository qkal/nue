//! Compatibility layer for future Anki porting and behavior verification.
//!
//! No Anki source has been copied yet. This crate holds fixtures and notes
//! for scheduler/renderer parity tests against upstream Anki.

use serde::{Deserialize, Serialize};

/// A scheduler transition fixture for regression testing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchedulerFixture {
    pub name: String,
    pub description: String,
    pub source: String,
}

pub fn builtin_fixtures() -> Vec<SchedulerFixture> {
    vec![
        SchedulerFixture {
            name: "new_good_learning".into(),
            description: "New card rated Good enters learning queue".into(),
            source: "nue v1 behavior spec".into(),
        },
        SchedulerFixture {
            name: "review_again_lapse".into(),
            description: "Review card rated Again enters relearning".into(),
            source: "nue v1 behavior spec".into(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixtures_load() {
        assert!(!builtin_fixtures().is_empty());
    }
}
