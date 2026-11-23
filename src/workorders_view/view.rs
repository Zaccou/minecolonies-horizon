//! One work order as the client sees it: the fields of `AbstractWorkOrderView` and the
//! four concrete classes that fill them.
//!
//! Java reference: `core/colony/workorders/view/` — `AbstractWorkOrderView.java` (312
//! lines: fields `:31-96`, empty constructor `:113-115`, `setID` `:123-127`,
//! `isClaimed` `:266-270`, `getStructurePack` `:203-207`, `canBuildIgnoringDistance`
//! `:303-311`) and the four views (81, 42, 36 and 22 lines).
//!
//! **A view is not the order.** `crate::colony::WorkOrder` is what the colony saves;
//! this is the shape the server *sends* so a client can draw a row without the colony:
//! a pack and a path instead of a building, a lang key instead of a class, a box
//! instead of a position. They share the id, priority, claim, kind and two levels — and
//! nothing else, which is why the two are separate types.
//!
//! **The four classes differ in two ways**: which hut lists the order
//! ([`View::shows_in`], the same answer for three of the four) and how its name reads
//! ([`super::labels::display_name`], where they genuinely disagree). [`KindData`] is the
//! third difference — the three strings only a building order carries.

use crate::ai::{OrderKind, Stage};
use crate::building::{Kind, MAX_BUILDING_LEVEL};
use crate::colony::ordre::WorkType;

/// `BlockPos.ZERO`: the claim that means "nobody holds it"
/// (`AbstractWorkOrder.java:407-416`).
pub const ORIGIN: [i32; 3] = [0, 0, 0];

/// One abstract base and **four** concrete views in Java.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: the four view classes of Java's `workorders/view/`
pub enum ViewKind {
    /// A hut being built, upgraded, repaired or removed.
    Building,
    /// A decoration placed through the build tool.
    Decoration,
    /// A mineshaft level the miner digs.
    Miner,
    /// A field laid out for a plantation.
    PlantationField,
}

impl ViewKind {
    /// Every view, in the order `AbstractWorkOrder` registers them (`:75-82`).
    pub const ALL: [ViewKind; 4] =
        [ViewKind::Building, ViewKind::Decoration, ViewKind::PlantationField, ViewKind::Miner];

    /// The packet's first string, the key of `nameToClassBiMap` (`AbstractWorkOrder.java:73`,
    /// `:79-82`). **`plantation_field` has an underscore its class name does not**: the
    /// registry name is not derived from the class.
    pub fn mapping_name(self) -> &'static str {
        match self {
            ViewKind::Building => "building",
            ViewKind::Decoration => "decoration",
            ViewKind::PlantationField => "plantation_field",
            ViewKind::Miner => "miner",
        }
    }

    /// The view a mapping name names, or `None`: Java warns and drops the order
    /// (`AbstractWorkOrder.java:310-314`).
    pub fn from_mapping_name(name: &str) -> Option<ViewKind> {
        ViewKind::ALL.into_iter().find(|kind| kind.mapping_name() == name)
    }

    /// The Java class name, for a report.
    pub fn java_class(self) -> &'static str {
        match self {
            ViewKind::Building => "WorkOrderBuildingView",
            ViewKind::Decoration => "WorkOrderDecorationView",
            ViewKind::PlantationField => "WorkOrderPlantationFieldView",
            ViewKind::Miner => "WorkOrderMinerView",
        }
    }
}

/// A parent building's custom name and the key it falls back to
/// (`WorkOrderBuildingView.java:26-29`, `:44`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parent {
    /// `customParentBuildingName` (`:72`).
    pub custom_name: String,
    /// `parentTranslationKey` (`:73`). **Empty is the flag that there is no parent**
    /// (`:37`): the key decides, not the custom name.
    pub translation_key: String,
}

/// What only one view kind carries beyond the base's fields.
///
/// Java puts these three strings in `WorkOrderBuildingView` (`:19-29`) and nothing in
/// the other three; one field carries the kind so a view cannot be a miner *and* hold a
/// parent name.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: one variant per concrete view class
pub enum KindData {
    /// `WorkOrderBuildingView`: `customBuildingName` (`:71`) and an optional parent.
    Building {
        /// Empty means "use the translation key" (`:34`).
        custom_name: String,
        /// `Some` when `parentTranslationKey` is not empty (`:37`).
        parent: Option<Parent>,
    },
    /// `WorkOrderDecorationView`, no field of its own.
    Decoration,
    /// `WorkOrderMinerView`, no field of its own.
    Miner,
    /// `WorkOrderPlantationFieldView`, no field of its own.
    PlantationField,
}

impl KindData {
    /// Which of the four classes this is.
    pub fn kind(&self) -> ViewKind {
        match self {
            KindData::Building { .. } => ViewKind::Building,
            KindData::Decoration => ViewKind::Decoration,
            KindData::Miner => ViewKind::Miner,
            KindData::PlantationField => ViewKind::PlantationField,
        }
    }
}

/// `getBoundingBox()` (`:174-178`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// One work order on the client, field for field with `:31-96`, in the order
/// `deserialize` reads them (`:285-301`) — which is the order the server writes them
/// (`AbstractWorkOrder.java:752-771`, mapping name first).
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    /// `id` (`:31`). Never set through [`View::set_id`], which Java leaves empty.
    pub id: i32,
    /// `priority` (`:36`): higher is served first.
    pub priority: i32,
    /// `claimedBy` (`:41`): the hut that holds it, [`ORIGIN`] when nobody does.
    pub claimed_by: [i32; 3],
    /// `packName` (`:46`).
    pub pack_name: String,
    /// `structurePath` (`:51`).
    pub structure_path: String,
    /// `translationKey` (`:91`): the order's name, as a lang key.
    pub translation_key: String,
    /// `workOrderType` (`:56`).
    pub work_order: WorkType,
    /// `location` (`:61`).
    pub location: [i32; 3],
    /// `rotation` (`:66`).
    pub rotation: i32,
    /// `isMirrored` (`:71`).
    pub mirrored: bool,
    /// `currentLevel` (`:76`).
    pub current_level: i32,
    /// `targetLevel` (`:81`).
    pub target_level: i32,
    /// `stage` (`:86`). `None` is Java's `null`, the field's initial value, which the
    /// wire collapses to `CLEAR` (`AbstractWorkOrder.java:765`).
    pub stage: Option<Stage>,
    /// `box` (`:96`). `None` says "never decoded", which is what a caller has before
    /// the packet lands; Java starts at `Constants.EMPTY_AABB` (`Constants.java:194`).
    pub bounds: Option<Bounds>,
    /// What only this kind carries.
    pub kind: KindData,
}

impl View {
    /// The empty view Java's no-arg constructor leaves (`:113-115`); `deserialize`
    /// fills the rest.
    pub fn empty(id: i32, kind: KindData) -> View {
        View {
            id,
            priority: 0,
            claimed_by: ORIGIN,
            pack_name: String::new(),
            structure_path: String::new(),
            translation_key: String::new(),
            work_order: WorkType::Build,
            location: ORIGIN,
            rotation: 0,
            mirrored: false,
            current_level: 0,
            target_level: 0,
            stage: None,
            bounds: None,
            kind,
        }
    }

    /// Which of the four classes this view is.
    pub fn kind(&self) -> ViewKind {
        self.kind.kind()
    }

    /// `isClaimed()` (`:266-270`): **the origin is the absence of a claim**, so a hut at
    /// `0,0,0` cannot hold an order it can be told apart from nobody holding
    /// (`AbstractWorkOrder.java:407-416` reads the same).
    pub fn is_claimed(&self) -> bool {
        self.claimed_by != ORIGIN
    }

    /// `setPriority` (`:135-139`).
    pub fn set_priority(&mut self, priority: i32) {
        self.priority = priority;
    }

    /// `setClaimedBy` (`:146-149`).
    pub fn set_claimed_by(&mut self, hut: [i32; 3]) {
        self.claimed_by = hut;
    }

    /// `setID` (`:123-127`) — **an empty method in Java.** The id is the server's; a
    /// client that renumbered an order would send the wrong one back.
    pub fn set_id(&mut self, _id: i32) {}

    /// `getStructurePack()` (`:203-207`): `packName.replaceAll("schematics/(?:decorations/)?", "")`.
    pub fn structure_pack(&self) -> String {
        strip_pack_prefix(&self.pack_name)
    }

    /// `IWorkOrder.getFileName()` (`api/colony/workorders/IWorkOrder.java:158-162`): the
    /// last path segment minus every `.blueprint`. Java's `split` drops trailing empty
    /// segments, so a path ending in `/` answers its last real segment.
    pub fn file_name(&self) -> String {
        let path = &self.structure_path;
        let mut parts: Vec<&str> =
            if path.contains('\\') { path.split('\\').collect() } else { path.split('/').collect() };
        while matches!(parts.last(), Some(&"")) {
            parts.pop();
        }
        parts.last().copied().unwrap_or("").replace(".blueprint", "")
    }

    /// `canBuildIgnoringDistance` (`:303-311`): a builder reaches an order above its own
    /// level only at the top level, or when the order is for its own hut. The same rule
    /// as `manager_08::work::can_build_ignoring_distance` (`WorkOrderBuilding.java:175-182`)
    /// over the server model; the test walks both so the two cannot drift.
    pub fn can_build_ignoring_distance(&self, hut_at: [i32; 3], hut_level: i32) -> bool {
        hut_level >= self.target_level || hut_level == MAX_BUILDING_LEVEL || hut_at == self.location
    }

    /// `shouldShowIn(IBuildingView)`: the hut the list belongs to.
    ///
    /// Three views answer `ITownHallView || BuildingBuilder.View`
    /// (`WorkOrderBuildingView.java:76-80`, `WorkOrderDecorationView.java:37-41`,
    /// `WorkOrderPlantationFieldView.java:31-35`); `WorkOrderMinerView` answers
    /// **`false`, always** (`:17-21`). The only two callers are the hut list
    /// (`WorkOrderModuleWindow.java:117`) and the town hall's page
    /// (`WindowInfoPage.java:174`), so **a miner order is listed in neither** — the
    /// miner's AI takes it. Java's behaviour, not a gap here.
    pub fn shows_in(&self, hut: Kind) -> bool {
        match self.kind() {
            ViewKind::Miner => false,
            _ => hut == Kind::TownHall || hut == Kind::Builder,
        }
    }
}

/// `schematics/(?:decorations/)?` removed **everywhere**, as `replaceAll` does
/// (`:206`), the longer alternative first: `schematics/decorations/x` is `x`, not
/// `decorations/x`.
pub fn strip_pack_prefix(pack: &str) -> String {
    const FULL: &str = "schematics/decorations/";
    const SHORT: &str = "schematics/";
    let mut out = String::with_capacity(pack.len());
    let mut rest = pack;
    while !rest.is_empty() {
        if let Some(tail) = rest.strip_prefix(FULL).or_else(|| rest.strip_prefix(SHORT)) {
            rest = tail;
            continue;
        }
        // One character, not one byte: a byte would split a UTF-8 sequence.
        let step = rest.chars().next().map_or(1, char::len_utf8);
        out.push_str(&rest[..step]);
        rest = &rest[step..];
    }
    out
}

/// `BuildingProgressStage.values()` in **Java's** declaration order
/// (`core/entity/ai/workers/util/BuildingProgressStage.java:6-17`), which is what the
/// packet's ordinal counts (`AbstractWorkOrder.java:765`).
///
/// `crate::ai::Stage` holds the same ten values in a **different** order — it groups
/// `WeakSolid` next to `BuildSolid`, the order a placer walks them — so this table is the
/// only translation between the two.
pub const STAGE_ORDINALS: [Stage; 10] = [
    Stage::Clear,
    Stage::BuildFrame,
    Stage::BuildSolid,
    Stage::ClearWater,
    Stage::ClearNonSolids,
    Stage::Decorate,
    Stage::Spawn,
    Stage::Remove,
    Stage::RemoveWater,
    Stage::WeakSolid,
];

/// The stage an ordinal names, or `None` outside the ten. Java indexes `values()[n]` and
/// throws, which `createWorkOrderView` catches to **drop the order**
/// (`AbstractWorkOrder.java:315-324`); `None` is that drop, named.
pub fn stage_from_ordinal(ordinal: usize) -> Option<Stage> {
    STAGE_ORDINALS.get(ordinal).copied()
}

/// The ordinal a stage travels as. `None` writes `0` — Java's `stage == null ? 0`
/// (`AbstractWorkOrder.java:765`), so a stage-less order reads back as `CLEAR` and the
/// reader cannot tell it from a real one.
pub fn stage_ordinal(stage: Option<Stage>) -> i32 {
    match stage {
        None => 0,
        Some(stage) => {
            STAGE_ORDINALS.iter().position(|known| *known == stage).map_or(0, |index| index as i32)
        }
    }
}

/// `ai::OrderKind` to the model's `WorkType`.
///
/// The port holds Java's single `WorkOrderType` as three enums — `colony::ordre::WorkType`
/// (saved), `ai::OrderKind` (the builder's) and `network::work::WorkOrderType` (the
/// wire) — so this is the bridge the view needs. `MANQUANT.md` §5.
pub fn work_type_of(kind: OrderKind) -> WorkType {
    match kind {
        OrderKind::Build => WorkType::Build,
        OrderKind::Upgrade => WorkType::Upgrade,
        OrderKind::Repair => WorkType::Repair,
        OrderKind::Remove => WorkType::Remove,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::ordre::WorkOrder;
    use crate::manager_08::work::{Hut, can_build_ignoring_distance};

    fn building(id: i32) -> View {
        View::empty(id, KindData::Building { custom_name: String::new(), parent: None })
    }

    #[test]
    fn the_four_mapping_names_come_from_the_registry_not_the_class() {
        let names: Vec<&str> = ViewKind::ALL.iter().map(|kind| kind.mapping_name()).collect();
        // AbstractWorkOrder.java:79-82, in registration order.
        assert_eq!(names, ["building", "decoration", "plantation_field", "miner"]);
        for kind in ViewKind::ALL {
            assert_eq!(ViewKind::from_mapping_name(kind.mapping_name()), Some(kind));
        }
        // The field view's registry name is not its class name.
        assert_eq!(ViewKind::PlantationField.mapping_name(), "plantation_field");
        assert_eq!(ViewKind::PlantationField.java_class(), "WorkOrderPlantationFieldView");
        assert_eq!(ViewKind::from_mapping_name("plantationfield"), None);
        assert_eq!(ViewKind::from_mapping_name(""), None);
    }

    #[test]
    fn a_claim_at_the_origin_is_no_claim_and_set_id_is_a_no_op() {
        let mut view = building(1);
        assert!(!view.is_claimed());
        view.set_claimed_by([10, 64, 10]);
        assert!(view.is_claimed());
        view.set_claimed_by(ORIGIN);
        assert!(!view.is_claimed(), "AbstractWorkOrderView.java:266-270");
        view.set_id(99);
        assert_eq!(view.id, 1, "setID's body is empty (:123-127)");
        view.set_priority(7);
        assert_eq!(view.priority, 7);
    }

    #[test]
    fn the_pack_name_loses_its_prefix_everywhere_as_replace_all_does() {
        assert_eq!(strip_pack_prefix("schematics/Builder/Builder1"), "Builder/Builder1");
        assert_eq!(
            strip_pack_prefix("schematics/decorations/Decor/Well"),
            "Decor/Well",
            "the longer alternative wins (:206)"
        );
        assert_eq!(strip_pack_prefix("Decor/Well"), "Decor/Well");
        // Global, not a strip: three occurrences all go.
        assert_eq!(strip_pack_prefix("schematics/decorations/a/schematics/b"), "a/b");
        assert_eq!(strip_pack_prefix(""), "");
        // A byte-wise scan would split this; a char-wise one keeps it whole.
        assert_eq!(strip_pack_prefix("séchematics/é"), "séchematics/é");
    }

    #[test]
    fn the_file_name_is_the_last_segment_without_blueprint() {
        let mut view = building(1);
        view.structure_path = "schematics/Builder/Builder1.blueprint".into();
        assert_eq!(view.file_name(), "Builder1");
        view.structure_path = "schematics\\Builder\\Builder1.blueprint".into();
        assert_eq!(view.file_name(), "Builder1", "Java splits on \\ when the path has one");
        view.structure_path = "schematics/Builder/Builder1/".into();
        assert_eq!(view.file_name(), "Builder1", "split drops the trailing empty");
        view.structure_path = "a.blueprint.blueprint".into();
        assert_eq!(view.file_name(), "a", "replace, not stripSuffix (IWorkOrder.java:161)");
        view.structure_path = String::new();
        assert_eq!(view.file_name(), "");
    }

    #[test]
    fn the_level_gate_is_the_servers_rule_word_for_word() {
        let mut view = building(1);
        view.target_level = 3;
        view.location = [100, 64, 100];
        assert!(view.can_build_ignoring_distance([10, 64, 10], 3));
        assert!(view.can_build_ignoring_distance([10, 64, 10], 4));
        assert!(!view.can_build_ignoring_distance([10, 64, 10], 2));
        assert!(view.can_build_ignoring_distance([100, 64, 100], 1), "the order is for this hut");
        assert!(view.can_build_ignoring_distance([10, 64, 10], MAX_BUILDING_LEVEL));

        // The cross-check: the same matrix through the server model's own function.
        for level in 0..=6 {
            for hut_at in [[10, 64, 10], [100, 64, 100]] {
                let order =
                    WorkOrder::new(1, "minecolonies:builder", view.location, WorkType::Build, 3);
                let hut =
                    Hut { at: hut_at, level, builder: true, staffed: true, busy: false, manual: false };
                assert_eq!(
                    view.can_build_ignoring_distance(hut_at, level),
                    can_build_ignoring_distance(&order, &hut),
                    "at {hut_at:?} level {level}"
                );
            }
        }
    }

    #[test]
    fn only_the_town_hall_and_the_builder_list_an_order_and_a_miner_lists_nowhere() {
        let kinds = [
            KindData::Building { custom_name: String::new(), parent: None },
            KindData::Decoration,
            KindData::PlantationField,
            KindData::Miner,
        ];
        let mut listed_somewhere = 0;
        for data in kinds {
            let view = View::empty(1, data);
            let listed: Vec<&str> = Kind::ALL
                .iter()
                .filter(|hut| view.shows_in(**hut))
                .map(|hut| hut.name())
                .collect();
            if view.kind() == ViewKind::Miner {
                assert!(listed.is_empty(), "WorkOrderMinerView.java:17-21 answers false");
            } else {
                assert_eq!(listed, ["builder", "townhall"]);
                listed_somewhere += 1;
            }
        }
        assert_eq!(listed_somewhere, 3);
    }

    #[test]
    fn java_stage_ordinals_are_not_the_ports_enum_order() {
        // Java declares WEAK_SOLID last; the port's `Stage` puts it fourth.
        assert_eq!(STAGE_ORDINALS[3], Stage::ClearWater);
        assert_eq!(STAGE_ORDINALS[9], Stage::WeakSolid);
        assert_eq!(stage_from_ordinal(3), Some(Stage::ClearWater));
        assert_eq!(stage_from_ordinal(10), None, "an out-of-range ordinal drops the order");
        assert_eq!(stage_ordinal(Some(Stage::WeakSolid)), 9);
        assert_eq!(stage_ordinal(None), 0, "Java writes 0 for a null stage");
    }

    #[test]
    fn the_four_ai_order_kinds_land_on_the_four_model_types() {
        for (ai, model) in [
            (OrderKind::Build, WorkType::Build),
            (OrderKind::Upgrade, WorkType::Upgrade),
            (OrderKind::Repair, WorkType::Repair),
            (OrderKind::Remove, WorkType::Remove),
        ] {
            assert_eq!(work_type_of(ai), model);
        }
        assert_eq!(work_type_of(OrderKind::Repair), WorkType::Repair);
    }
}
