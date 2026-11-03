// SPDX-License-Identifier: GPL-3.0-only

//! How far apart the icons on the panel are. The smallest is the distance
//! between two applets next to each other, so the icons read like the
//! neighbours'; the others leave more air on a big desktop screen.

use crate::i18n::strings;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BarSpacing {
    #[default]
    Small,
    Medium,
    Large,
}

impl BarSpacing {
    pub const ALL: [BarSpacing; 3] = [BarSpacing::Small, BarSpacing::Medium, BarSpacing::Large];

    /// How it's saved in the configuration.
    pub fn id(self) -> &'static str {
        match self {
            BarSpacing::Small => "small",
            BarSpacing::Medium => "medium",
            BarSpacing::Large => "large",
        }
    }

    pub fn from_id(id: &str) -> Option<BarSpacing> {
        Self::ALL.into_iter().find(|s| s.id() == id)
    }

    pub fn name(self) -> &'static str {
        let t = strings();
        match self {
            BarSpacing::Small => t.spacing_small,
            BarSpacing::Medium => t.spacing_medium,
            BarSpacing::Large => t.spacing_large,
        }
    }

    /// Between the icons, from the padding the panel gives each applet:
    /// two applets side by side are that padding twice apart.
    pub fn gap(self, padding: u16) -> u16 {
        match self {
            BarSpacing::Small => padding.saturating_mul(2),
            BarSpacing::Medium => padding.saturating_mul(3),
            BarSpacing::Large => padding.saturating_mul(4),
        }
    }

    /// The one picked, from the configuration.
    pub fn load() -> BarSpacing {
        crate::ajustes::get::<String>("bar_spacing")
            .and_then(|id| BarSpacing::from_id(&id))
            .unwrap_or_default()
    }

    pub fn save(self) {
        crate::ajustes::set("bar_spacing", self.id());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_smallest_gap_is_the_one_between_two_applets() {
        assert_eq!(BarSpacing::Small.gap(8), 16);
        assert!(BarSpacing::Small.gap(8) < BarSpacing::Medium.gap(8));
        assert!(BarSpacing::Medium.gap(8) < BarSpacing::Large.gap(8));
        assert_eq!(BarSpacing::default(), BarSpacing::Small);
    }
}
