//! One truth, and the twelve places where the two Java copies disagree about
//! it.
//!
//! Java reference: `core/compatibility/journeymap/v5/` (971 lines) and `v6/`
//! (1 270 lines). Measured with `diff` before anything was written: **four of the
//! six files are identical modulo their package and import lines**
//! (`Journeymap.java`, `JourneymapOptions.java` — `v6/Journeymap.java:1-18`), and
//! the two remaining ones differ in a handful of places that this file names one
//! by one.
//!
//! # Which copy the port follows, and where it does not
//!
//! **v6 is the reference**, because it is the one that ships: it targets the
//! `journeymap.api.v2` pack that current JourneyMap releases carry, and its
//! plugin entry point declares an API version where v5's declares nothing
//! (`v6/JourneymapPlugin.java:35` against `v5/JourneymapPlugin.java:15`).
//!
//! The port departs from v6 in **two** places, each already visible in the files
//! of this module:
//!
//! 1. **the deathpoint gate comes back** — v6 dropped
//!    `playerAccepts(MOD_ID, DisplayType.Waypoint)` (`v5/ColonyDeathpoints.java:173`)
//!    and the border path kept its `playerAccepts(Polygon)`
//!    (`v6/ColonyBorderMapping.java:394`). [`Difference::ALL`] says what that
//!    costs; the port asks before it builds.
//! 2. **a band is a value, not a prefix in an id** — the `"L_"` test is dead in
//!    v6 (`v6/ColonyBorderMapping.java:348`) and
//!    [`crate::compat_journeymap::overlay::Band`] replaces it.
//!
//! On the third behavioural difference — the empty job id — the port **follows
//! v6**, which already guards it (`v6/JourneymapPlugin.java:108`).
//!
//! Nothing else is re-implemented twice: [`crate::compat_journeymap::overlay`],
//! [`crate::compat_journeymap::deathpoints`] and
//! [`crate::compat_journeymap::options`] each hold the single truth, in the v6
//! shape, for the parts where the two copies agree — which is almost all of it.

/// What kind of a difference it is: whether a reader of the two files would
/// change behaviour, or only names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Kind {
    /// The same call under another name or another package.
    Naming,
    /// The same rule in another class, or reached through another event.
    Moved,
    /// A test that one copy makes and the other does not.
    Gate,
    /// The two copies do **not** do the same thing: a bug, fixed or introduced.
    Behaviour,
    /// Code left behind by one of the moves: it compiles and does nothing.
    Leftover,
}

/// One measured divergence, with both lines and what follows from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Difference {
    /// The subject, in a few words.
    pub what: &'static str,
    /// `v5/<file>.java:<line>` — where the old copy says it.
    pub v5: &'static str,
    /// `v6/<file>.java:<line>` — where the new copy says it, or where it says
    /// nothing (a removed gate cites the line that would have held it).
    pub v6: &'static str,
    /// Which kind of difference.
    pub kind: Kind,
    /// What a ported behaviour must do about it.
    pub consequence: &'static str,
}

impl Difference {
    /// Every measured divergence between the two copies.
    pub const ALL: [Difference; 12] = [
        Difference {
            what: "the API package the two copies compile against",
            v5: "v5/Journeymap.java:10-11",
            v6: "v6/Journeymap.java:10-11",
            kind: Kind::Naming,
            consequence: "`journeymap.client.api.*` against `journeymap.api.v2.*`: \
                          the same classes, moved. A port keys on the v2 names and on nothing else.",
        },
        Difference {
            what: "how the plugin is registered with JourneyMap",
            v5: "v5/JourneymapPlugin.java:15",
            v6: "v6/JourneymapPlugin.java:35",
            kind: Kind::Naming,
            consequence: "`@ClientPlugin` with no version against \
                          `@JourneyMapPlugin(apiVersion = IClientAPI.API_VERSION)`.",
        },
        Difference {
            what: "how the four hooks are subscribed",
            v5: "v5/JourneymapPlugin.java:29-32",
            v6: "v6/JourneymapPlugin.java:48-51",
            kind: Kind::Moved,
            consequence: "one `api.subscribe(MOD_ID, EnumSet.of(...))` and a `switch` on \
                          `event.type` against four `ClientEventRegistry.X.subscribe` lambdas. \
                          The port has one entry point per hook, like v6.",
        },
        Difference {
            what: "the registry event the options and the info slot arrive on",
            v5: "v5/JourneymapPlugin.java:55-68",
            v6: "v6/JourneymapPlugin.java:75-83",
            kind: Kind::Moved,
            consequence: "one `REGISTRY` event with a `RegistryType` switch against two named \
                          events. In v5 an unknown registry type fell through the `if` chain and \
                          did nothing; in v6 there is nothing to fall through.",
        },
        Difference {
            what: "where the entity-radar rule lives",
            v5: "v5/EventListener.java:95",
            v6: "v6/JourneymapPlugin.java:85",
            kind: Kind::Moved,
            consequence: "`EventListener.onUpdateEntityRadar` with `@SubscribeEvent` against \
                          `JourneymapPlugin.onEntityRadarUpdateEvent`; that move is why \
                          `JOB_TOOLTIP` had to go from `private` to `public` \
                          (`v5/EventListener.java:44`, `v6/EventListener.java:41`).",
        },
        Difference {
            what: "the entity the radar wrapper hands over",
            v5: "v5/EventListener.java:98",
            v6: "v6/JourneymapPlugin.java:88",
            kind: Kind::Naming,
            consequence: "`getEntityLivingRef()` returning a `LivingEntity` against \
                          `getEntityRef()` returning an `Entity`: v6 can wrap a non-living entity, \
                          so the `instanceof` chain is the only filter.",
        },
        Difference {
            what: "a citizen with no job",
            v5: "v5/EventListener.java:118",
            v6: "v6/JourneymapPlugin.java:108",
            kind: Kind::Behaviour,
            consequence: "v5 builds `new ResourceLocation(jobId)` from the raw data string, which \
                          throws on an empty id — and an unemployed citizen's `DATA_JOB` is empty. \
                          v6 guards it with `jobId.isEmpty() ? null : …`. A port that followed v5 \
                          would crash the radar event on every unemployed citizen, every frame; \
                          the port follows v6 and refuses the empty id.",
        },
        Difference {
            what: "the deathpoint waypoint gate",
            v5: "v5/ColonyDeathpoints.java:173",
            v6: "v6/ColonyDeathpoints.java:165",
            kind: Kind::Gate,
            consequence: "`if (!playerAccepts(MOD_ID, DisplayType.Waypoint)) return null` exists in \
                          v5 and is gone in v6, while the border path keeps its \
                          `playerAccepts(Polygon)` (`v6/ColonyBorderMapping.java:394`). Without the \
                          gate a player who turned waypoints off gets a waypoint object built for \
                          every grave and cached as if the map were showing it. The port asks \
                          first — see `crate::compat_journeymap::deathpoints`.",
        },
        Difference {
            what: "how a waypoint is removed",
            v5: "v5/ColonyDeathpoints.java:65",
            v6: "v6/ColonyDeathpoints.java:65",
            kind: Kind::Naming,
            consequence: "`getApi().remove(waypoint)` against `getApi().removeWaypoint(MOD_ID, \
                          waypoint)` (the same change at `:98` and `:136`): the v2 API is \
                          mod-scoped, so one mod cannot remove another's waypoint.",
        },
        Difference {
            what: "how a waypoint is created, and whether it is editable",
            v5: "v5/ColonyDeathpoints.java:184-188",
            v6: "v6/ColonyDeathpoints.java:179-182",
            kind: Kind::Behaviour,
            consequence: "`new Waypoint(...)` with `setEditable(true).setPersistent(false)` against \
                          `WaypointFactory.createWaypoint(..., false)` and no `setEditable` call: \
                          **a deathpoint is no longer editable in v6**, the player cannot move or \
                          rename it. The icon changes too — a `MapImage` held in a `Lazy` \
                          (`v5/ColonyDeathpoints.java:37`, `:198-200`) becomes an icon identifier \
                          plus an explicit 16 × 16 size (`v6/ColonyDeathpoints.java:180-181`).",
        },
        Difference {
            what: "how the loaded band is told apart from the claim",
            v5: "v5/ColonyBorderMapping.java:349",
            v6: "v6/ColonyBorderMapping.java:348",
            kind: Kind::Behaviour,
            consequence: "v5 gives every polygon an id — `\"%s_%s\"` for the claim \
                          (`:410`, `:425`) and `\"L_%s_%s\"` for the loaded band (`:450`) — and \
                          `updateInfo` re-labels by `getId().startsWith(\"L_\")`. v6's \
                          `PolygonOverlay` constructor dropped the id argument \
                          (`v6/ColonyBorderMapping.java:409`, `:424`, `:449`), so `getId()` is \
                          generated, no live overlay can ever start with `L_`, and the refresh \
                          loop always takes the claim's branch: the loaded band's label from \
                          `:455` is overwritten on the next colony update. The port does not \
                          carry an id at all — `crate::compat_journeymap::overlay::Overlay::band` is the band.",
        },
        Difference {
            what: "the `activeUIs` arguments, `noText`, and an unused counter",
            v5: "v5/ColonyBorderMapping.java:412",
            v6: "v6/ColonyBorderMapping.java:411",
            kind: Kind::Leftover,
            consequence: "`setActiveUIs(EnumSet.of(...))` becomes varargs `setActiveUIs(...)` and \
                          `EnumSet.noneOf(Context.UI.class)` becomes `setActiveUIs()` \
                          (`v5/:285-286`, `v6/:285`): the same two sets, written twice. \
                          `int index` survives the id it was counting \
                          (`v6/ColonyBorderMapping.java:400`, `:440`) and is now dead.",
        },
    ];

    /// The divergences a reader must act on: everything that is not a rename.
    pub fn behavioural() -> impl Iterator<Item = &'static Difference> {
        Difference::ALL
            .iter()
            .filter(|difference| difference.kind == Kind::Behaviour)
    }

    /// The divergences of one kind.
    pub fn of_kind(kind: Kind) -> impl Iterator<Item = &'static Difference> {
        Difference::ALL
            .iter()
            .filter(move |difference| difference.kind == kind)
    }

    /// The entry that moved the radar rule, by name, because it is the one a
    /// reader looks for first (`v5`'s `EventListener` has 183 lines, `v6`'s 102).
    pub const RADAR_MOVE: &'static str = "where the entity-radar rule lives";

    /// The entry that is a bug and not a rename.
    pub const BAND_LABEL_BUG: &'static str = "how the loaded band is told apart from the claim";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twelve_divergences_and_every_one_cites_both_copies() {
        assert_eq!(Difference::ALL.len(), 12);
        for difference in Difference::ALL {
            assert!(
                difference.v5.starts_with("v5/") && difference.v5.contains(".java:"),
                "{} has no v5 line: {}",
                difference.what,
                difference.v5
            );
            assert!(
                difference.v6.starts_with("v6/") && difference.v6.contains(".java:"),
                "{} has no v6 line: {}",
                difference.what,
                difference.v6
            );
            assert!(
                !difference.consequence.is_empty(),
                "{} says nothing about what follows",
                difference.what
            );
        }
    }

    #[test]
    fn no_subject_is_listed_twice() {
        for (index, difference) in Difference::ALL.iter().enumerate() {
            for other in &Difference::ALL[index + 1..] {
                assert_ne!(difference.what, other.what, "a subject was measured twice");
            }
        }
    }

    #[test]
    fn four_of_the_six_files_are_identical_so_most_of_the_model_is_one_rule() {
        // Measured by `diff` before writing: `Journeymap.java` and
        // `JourneymapOptions.java` differ in their first lines only, and the two
        // `package-info` are identical. Twelve differences over 2 241 lines is the
        // whole of it.
        assert_eq!(Difference::ALL.len(), 12);
        let moved = Difference::of_kind(Kind::Moved).count();
        let naming = Difference::of_kind(Kind::Naming).count();
        assert!(moved >= 3, "the radar, the subscribers and the registry event moved");
        assert!(naming >= 3, "the package, the plugin and the waypoint removal are renames");
    }

    #[test]
    fn three_divergences_change_behaviour_and_nine_only_move_things() {
        let behavioural: Vec<&Difference> = Difference::behavioural().collect();
        assert_eq!(behavioural.len(), 3);
        let subjects: Vec<&str> = behavioural.iter().map(|difference| difference.what).collect();
        assert!(subjects.contains(&Difference::BAND_LABEL_BUG));
        assert!(subjects.iter().any(|what| what.contains("waypoint is created")));
        assert!(subjects.iter().any(|what| what.contains("no job")));
        // 12 measured, 3 that a reader of both files would have to act on.
        assert_eq!(
            Difference::ALL.len() - behavioural.len(),
            9,
            "the rest are renames, moves and one leftover"
        );
    }

    #[test]
    fn the_band_label_bug_says_what_the_dead_test_costs() {
        // `getId().startsWith("L_")` (`v6/ColonyBorderMapping.java:348`) against an
        // id the v6 constructor does not accept any more (`:409`).
        let bug = Difference::ALL
            .iter()
            .find(|difference| difference.what == Difference::BAND_LABEL_BUG)
            .expect("the band bug is measured");
        assert_eq!(bug.kind, Kind::Behaviour);
        assert!(bug.v5.contains("v5/ColonyBorderMapping.java:349"));
        assert!(bug.v6.contains("v6/ColonyBorderMapping.java:348"));
        assert!(
            bug.consequence.contains("always takes the claim's branch"),
            "the consequence must say what actually happens: {}",
            bug.consequence
        );
    }

    #[test]
    fn the_empty_job_id_is_the_crash_v6_fixed() {
        let crash = Difference::ALL
            .iter()
            .find(|difference| difference.what == "a citizen with no job")
            .expect("the empty job id is measured");
        assert_eq!(crash.kind, Kind::Behaviour);
        assert!(crash.v5.contains("v5/EventListener.java:118"));
        assert!(crash.v6.contains("v6/JourneymapPlugin.java:108"));
        assert!(crash.consequence.contains("throws on an empty id"));
    }

    #[test]
    fn the_radar_move_is_one_entry_and_it_explains_the_visibility_change() {
        let moved = Difference::ALL
            .iter()
            .find(|difference| difference.what == Difference::RADAR_MOVE)
            .expect("the radar move is measured");
        assert_eq!(moved.kind, Kind::Moved);
        assert!(
            moved.consequence.contains("JOB_TOOLTIP"),
            "the move is the reason a field changed visibility: {}",
            moved.consequence
        );
    }

    #[test]
    fn the_one_leftover_is_the_counter_nothing_counts() {
        let leftovers: Vec<&Difference> = Difference::of_kind(Kind::Leftover).collect();
        assert_eq!(leftovers.len(), 1);
        assert!(leftovers[0].consequence.contains("int index"));
    }

    #[test]
    fn the_removed_gate_is_the_one_the_port_puts_back() {
        let gates: Vec<&Difference> = Difference::of_kind(Kind::Gate).collect();
        assert_eq!(gates.len(), 1);
        assert_eq!(gates[0].what, "the deathpoint waypoint gate");
        assert!(gates[0].v5.contains("v5/ColonyDeathpoints.java:173"));
    }
}
