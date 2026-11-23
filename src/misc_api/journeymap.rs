//! The JourneyMap bridge, written as the named refusal it is here.
//!
//! Java reference: `core/compatibility/journeymap/` — 13 files, 2 552 lines
//! (`package-info` 12, `v5/` 971 and `v6/` 1 270 for two API generations of the same
//! six classes). The brief's "1 classe, 12 lignes" is
//! `journeymap/package-info.java`, which is a comment that says nothing is to call
//! this package from outside it.
//!
//! **The content is already ported, and this file does not port it again.** The four
//! things the integration publishes — a colony-border polygon, a deathpoint waypoint,
//! an entity-radar entry and an info slot on the map's HUD — are
//! `compatibility::markers` (`markers.rs:1-1248`, 31 tests: `BorderOverlay`, `Deathpoint`,
//! `Deathpoints`, `radar`, `MarkerOptions`), and the *missing Horizon primitives* are
//! `compatibility/MANQUANT.md` §2 to §5, each with the three search passes that
//! established it (`polygon`, `marker`, `radar`, `hud`, `info slot`, `waypoint`).
//! `compatibility/mod.rs:11-13` states the reason once: there is no
//! `journeymap.api.v2` in a Horizon game to call.
//!
//! **What is new here is the answer, not the data.** A caller that has a
//! [`Published`] surface in hand asks [`bridge`] whether this port can draw it, and
//! gets the **section of the measurement** rather than an `Option` that says "no"
//! with nowhere to look. That is the whole content of the bridge: the four surfaces,
//! their Java line, and the section that explains each one's absence.

use super::Refusal;

/// The four marker families the JourneyMap integration publishes, as
/// `compatibility/mod.rs:22-31` counts them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: the four published families, and nothing else
pub enum Published {
    /// The colony's land, as a polygon overlay — `ColonyBorderMapping.java:1-476`
    /// in both API generations.
    Border,
    /// A waypoint per grave, named after the citizen —
    /// `ColonyDeathpoints.java:164-189`.
    Deathpoint,
    /// A colonist's dot on the entity radar, with a name, a job, a colour or a hide
    /// — `JourneymapPlugin.java:85-160`.
    Radar,
    /// The colony the player stands in, in an info slot —
    /// `JourneymapPlugin.java:82`.
    InfoSlot,
}

impl Published {
    /// The four, in the order `compatibility/mod.rs` lists them.
    pub const ALL: &'static [Published] = &[
        Published::Border,
        Published::Deathpoint,
        Published::Radar,
        Published::InfoSlot,
    ];

    /// The section of `compatibility/MANQUANT.md` that measures this surface's
    /// absence.
    pub fn section(self) -> u8 {
        match self {
            Published::Border => 2,
            Published::Deathpoint => 3,
            Published::Radar => 4,
            Published::InfoSlot => 5,
        }
    }

    /// The Java that publishes it, as `fichier.java:ligne`.
    pub fn source(self) -> &'static str {
        match self {
            Published::Border => "ColonyBorderMapping.java:1-476",
            Published::Deathpoint => "ColonyDeathpoints.java:164-189",
            Published::Radar => "JourneymapPlugin.java:85-160",
            Published::InfoSlot => "JourneymapPlugin.java:82",
        }
    }

    /// A stable name for a log line, namespaced like a registry entry.
    pub fn name(self) -> &'static str {
        match self {
            Published::Border => "journeymap.published.border",
            Published::Deathpoint => "journeymap.published.deathpoint",
            Published::Radar => "journeymap.published.radar",
            Published::InfoSlot => "journeymap.published.info_slot",
        }
    }
}

/// Whether this port can put `published` on a map. It cannot, and the refusal says
/// where the measurement is.
///
/// The return type is `Infallible` on the success side on purpose: there is no
/// Horizon primitive a correct implementation could use today, so a caller that
/// unwraps this gets a compile-time reminder rather than a plan.
pub fn bridge(published: Published) -> Result<std::convert::Infallible, Refusal> {
    Err(Refusal::MapSurface {
        section: published.section(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_published_surfaces_point_at_the_four_measured_sections() {
        assert_eq!(Published::ALL.len(), 4);
        let sections: Vec<u8> = Published::ALL.iter().map(|one| one.section()).collect();
        assert_eq!(sections, vec![2, 3, 4, 5], "MANQUANT.md §2-§5");
        // No two surfaces share a section, so a refusal names exactly one place.
        for (index, one) in Published::ALL.iter().enumerate() {
            for other in &Published::ALL[index + 1..] {
                assert_ne!(one.section(), other.section());
                assert_ne!(one.source(), other.source(), "one Java file each");
            }
            assert!(one.source().ends_with(".java:82") || one.source().contains(".java:"));
        }
    }

    #[test]
    fn the_bridge_refuses_by_naming_the_section_that_explains_why() {
        for published in Published::ALL {
            assert_eq!(
                bridge(*published),
                Err(Refusal::MapSurface {
                    section: published.section()
                })
            );
            assert_eq!(
                Refusal::MapSurface {
                    section: published.section()
                }
                .name(),
                "misc_api.refusal.map"
            );
        }
        // The two v5/v6 generations collapse into one surface: the port does not
        // care which API a player has installed, because it has neither.
        assert_eq!(Published::Border.section(), 2);
        assert!(Published::Border.name().starts_with("journeymap.published."));
    }
}
