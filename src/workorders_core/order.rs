//! One order with its class, its payload, and the compound it survives a save in.
//!
//! Java reference: `core/colony/workorders/AbstractWorkOrder.java` (fields
//! `:88-183`, `read` `:654-702`, `write` `:710-742`,
//! `serializeViewNetworkData` `:750-772`), `WorkOrderBuilding.java` (its three
//! name strings, `:23-45`, `:103-151`, `:213-243`), `WorkOrderMiner.java` (its
//! hut, `:29`, `:123-139`) and `WorkOrderDecoration.java` /
//! `WorkOrderPlantationField.java`, which add no field at all.
//!
//! **Two records, one order.** [`crate::colony::ordre::WorkOrder`] is what the
//! colony *keys on* — the id, the place, what is asked, the priority, who holds it
//! — and it is already written, saved and tested. [`Order`] adds the half the
//! builder and the window read: which schematic, in which pack, at what rotation
//! and mirror, from which level, with which name, and what those three strings are
//! for a hut. Both halves are the same Java object; splitting them is what lets a
//! colony answer "which order is at this hut" without carrying a blueprint path on
//! every order it never builds.
//!
//! **The class decides the payload, and the payload is the class.** Java keeps a
//! class and lets `read`/`write` be overridden; here [`Payload`] *is* the class
//! discriminator, so the two cannot disagree — a `Miner` order without its hut, or
//! a hut order with a mine's `pos`, cannot be built at all.
//!
//! **Three keys Java writes that this module does not.** `amountOfResources`,
//! `iteratorType`, `cleared` and `requested` (`:725-728`) are the builder AI's
//! working memory — its `WorkOrder` fact carries them (`ai::facts::WorkOrder`) —
//! and copying them here would give the port two writers of one fact and no way to
//! tell which is right. `MANQUANT.md` §2 carries the consequence: a compound
//! written by this module loses them, and an order reloaded through it comes back
//! with the builder's counters at zero.
//!
//! **The claim is read twice, and the older key wins.** `read` looks at
//! `claimedBy` — an **int citizen id**, the pre-1.19 form — and only when that key
//! is absent at `claimedByBuilding`, a position (`:662-677`). A save carrying the
//! old key whose citizen has since left reads as **unclaimed**, even when the new
//! key sits beside it holding a perfectly good position: the `if/else if` never
//! reaches the second branch. [`claim_of`] is that, and a test proves the loss.

use mod_api::{Compound, Tag};

use crate::ai::Stage;
use crate::building::Kind;
use crate::colony::ordre::{self, OrderState, WorkOrder, WorkType};
use crate::workorders_view::labels::{display_name, Text};
use crate::workorders_view::{
    stage_from_ordinal, stage_ordinal, Bounds, KindData, Parent, View, ORIGIN,
};

use super::class::OrderClass;
use super::request::{
    building_key, schematic_path, target_level, Draft, HutRequest, RequestRefusal,
};
use super::tags;

/// The class's mapping name, under Java's own key (`AbstractWorkOrder.java:49`,
/// written at `:713`). **Not** to be confused with [`ordre::KEY_TYPE`], whose value
/// is `"workOrderType"` and which holds the build type: Java spells *which class*
/// `type` and *what is asked* `workOrderType`, and the two sit side by side in one
/// compound.
pub const KEY_MAPPING: &str = "type";

/// The pre-1.19 claim: a **citizen id**, read at `:663-664`. Java writes
/// `claimedByBuilding` and never this one (`:715`); the key is here to be read.
pub const KEY_CLAIMED_BY_CITIZEN: &str = "claimedBy";

/// `structurePack` / `structurePath` (`:54-55`, written `:716-717`).
pub const KEY_PACK: &str = "structurePack";
pub const KEY_PATH: &str = "structurePath";

/// `translationKey` (`:56`, written `:718`).
pub const KEY_TRANSLATION: &str = "translationKey";

/// `rotation` / `isMirrored` (`:59-60`, written `:721-722`).
pub const KEY_ROTATION: &str = "rotation";
pub const KEY_MIRRORED: &str = "isMirrored";

/// `currentLevel` (`:61`, written `:723`). The level that **stands**, where the
/// target is the level asked for.
pub const KEY_CURRENT_LEVEL: &str = "currentLevel";

/// `stage`, `NbtTagConstants.TAG_STAGE` (`:38`), written as an ordinal
/// (`:729`).
pub const KEY_STAGE: &str = "stage";

/// `bb`, the bounding box (`:67`, read `:697-701`, written `:731-741`).
pub const KEY_BOUNDS: &str = "bb";

/// `customName` / `customParentName` / `parentTranslationKey`
/// (`WorkOrderBuilding.java:23-25`, read `:217-219`, written `:231-233`).
pub const KEY_CUSTOM_NAME: &str = "customName";
pub const KEY_CUSTOM_PARENT_NAME: &str = "customParentName";
pub const KEY_PARENT_TRANSLATION: &str = "parentTranslationKey";

/// `pos`, the miner's hut (`WorkOrderMiner.java:19`, `NbtTagConstants.TAG_POS`,
/// read `:126`, written `:138`).
pub const KEY_MINER_HUT: &str = "pos";

/// What one class carries that the abstract base does not.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the four payloads of the four classes
pub enum Payload {
    /// `WorkOrderBuilding`: the three name strings (`WorkOrderBuilding.java:103-151`).
    Building(Names),
    /// `WorkOrderDecoration`: nothing of its own (`WorkOrderDecoration.java:22-56`).
    Decoration,
    /// `WorkOrderMiner`: the hut that owns the shaft (`WorkOrderMiner.java:29`).
    Miner { hut: [i32; 3] },
    /// `WorkOrderPlantationField`: nothing of its own (`WorkOrderPlantationField.java:36-62`).
    PlantationField,
}

impl Payload {
    /// Which class this payload belongs to.
    pub fn class(&self) -> OrderClass {
        match self {
            Payload::Building(_) => OrderClass::Building,
            Payload::Decoration => OrderClass::Decoration,
            Payload::Miner { .. } => OrderClass::Miner,
            Payload::PlantationField => OrderClass::PlantationField,
        }
    }
}

/// The payload an order created for `building` at `at` carries.
///
/// Java's `WorkManager.addWorkOrder` is handed the order's **class**; this port's
/// [`crate::manager_08::work::add`] is handed the hut's registry path and nothing
/// else, so the class is read off that path. A hut block's id is
/// `minecolonies:blockhut<name>` (`api/blocks/AbstractColonyBlock.java:288-291`)
/// while [`Kind::path`] spells it `minecolonies:<name>`; both are accepted.
///
/// A miner's hut names a [`Payload::Miner`] whose hut is `at`: in this port an
/// order always stands for a building at its own location
/// ([`crate::manager_08::work::valid`]). Java's shaft order carries the shaft as
/// its location and the hut beside it (`WorkOrderMiner.java:50-61`), a pair this
/// signature cannot express.
///
/// Anything else — an unknown kind, or the empty string the decoration and field
/// factories pass — is a hut order. That is Java's default too: a placed hut is
/// built through `WorkOrderBuilding` whatever its kind.
pub fn payload_for_building(building: &str, at: [i32; 3]) -> Payload {
    let name = building.strip_prefix("minecolonies:").unwrap_or(building);
    let kind = Kind::from_name(name)
        .or_else(|| name.strip_prefix("blockhut").and_then(Kind::from_name));
    match kind {
        Some(Kind::Miner) => Payload::Miner { hut: at },
        _ => Payload::Building(Names::default()),
    }
}

/// Writes the class under `type` and the keys that class owns
/// (`AbstractWorkOrder.write` `:710-742` plus the class's own `write`).
pub fn write_payload(data: &mut Compound, payload: &Payload) {
    data.insert(
        KEY_MAPPING.into(),
        Tag::String(payload.class().mapping_name().into()),
    );
    match payload {
        Payload::Building(names) => {
            data.insert(
                KEY_CUSTOM_NAME.into(),
                Tag::String(names.custom.as_str().into()),
            );
            data.insert(
                KEY_CUSTOM_PARENT_NAME.into(),
                Tag::String(names.parent_custom.as_str().into()),
            );
            data.insert(
                KEY_PARENT_TRANSLATION.into(),
                Tag::String(names.parent_key.as_str().into()),
            );
        }
        Payload::Miner { hut } => {
            data.insert(KEY_MINER_HUT.into(), tags::position(*hut));
        }
        Payload::Decoration | Payload::PlantationField => {}
    }
}

/// The payload a class carries, or `None` for a miner whose hut is not there —
/// `WorkOrderMiner.isValid` drops such an order (`:111-114`).
pub fn read_payload(data: &Compound, class: OrderClass) -> Option<Payload> {
    match class {
        // `getString` answers `""` for a key that is not there, so a hut order
        // saved before custom names existed reads with its translation key as its
        // name — which is what `getDisplayName` falls back to
        // (`WorkOrderBuilding.java:140`).
        OrderClass::Building => Some(Payload::Building(Names {
            custom: tags::text(data, KEY_CUSTOM_NAME).unwrap_or_default(),
            parent_custom: tags::text(data, KEY_CUSTOM_PARENT_NAME).unwrap_or_default(),
            parent_key: tags::text(data, KEY_PARENT_TRANSLATION).unwrap_or_default(),
        })),
        OrderClass::Decoration => Some(Payload::Decoration),
        OrderClass::PlantationField => Some(Payload::PlantationField),
        OrderClass::Miner => Some(Payload::Miner {
            hut: tags::position_in(data, KEY_MINER_HUT)?,
        }),
    }
}

/// The payload a saved record carries: the class under `type` when it names one,
/// else the one its `building` names.
///
/// The fallback is the record this port wrote before it kept the class — an order
/// placed by [`crate::manager_08::work::add`], whose `building` is the only thing
/// that ever named its class.
pub fn saved_payload(data: &Compound, building: &str, at: [i32; 3]) -> Option<Payload> {
    match tags::text(data, KEY_MAPPING) {
        Some(name) => OrderClass::from_saved_name(&name).and_then(|class| read_payload(data, class)),
        None => Some(payload_for_building(building, at)),
    }
}

/// A hut order's three names, as `setCustomName` leaves them
/// (`WorkOrderBuilding.java:118-133`).
///
/// **Both parent fields are empty together.** `setCustomName` starts them at `""`
/// and fills them only when `building.hasParent()` **and** the manager still holds
/// the parent (`:124-132`) — a parent whose record is gone leaves the order with
/// the hut's own name and nothing else, which is what
/// [`Order::hut`] receives as `parent: None`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    /// `customName`: the player's name for the hut, empty when there is none.
    pub custom: String,
    /// `customParentName`: the player's name for the parent hut.
    pub parent_custom: String,
    /// `parentTranslationKey`: the parent's lang key, **empty meaning "no parent"**
    /// (`WorkOrderBuilding.java:142`, and `workorders_view/view.rs:82` reads it the
    /// same way).
    pub parent_key: String,
}

/// One work order, whole.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: this port's own record, not a `mod_api` type
pub struct Order {
    /// The half the colony keys on: id, place, what is asked, who holds it.
    pub base: WorkOrder,
    /// What the class carries beyond that.
    pub payload: Payload,
    /// `packName` (`:108`, written `:716`).
    pub pack: String,
    /// `path` (`:113`, written `:717`).
    pub path: String,
    /// `translationKey` (`:88`, written `:718`).
    pub translation_key: String,
    /// `rotation` (`:128`, written `:721`).
    pub rotation: i32,
    /// `isMirrored` (`:133`, written `:722`).
    pub mirrored: bool,
    /// `currentLevel` (`:138`, written `:723`).
    pub current_level: i32,
    /// `stage` (`:153`), `None` for an order the builder never touched.
    pub stage: Option<Stage>,
    /// `box` (`:178`), the structure's corners once a blueprint was read. `None`
    /// is `Constants.EMPTY_AABB`, which is what a fresh order carries and what
    /// `write` skips (`:731`).
    pub bounds: Option<Bounds>,
}

impl Order {
    /// Which class this order is.
    pub fn class(&self) -> OrderClass {
        self.payload.class()
    }

    /// `WorkOrderBuilding.create(type, building)` (`:47-79`).
    ///
    /// The two level fields are decided here and nowhere else: the target from
    /// [`target_level`], the schematic from the *current* level when the order is a
    /// removal (`:63-65`).
    ///
    /// The order comes back **id-less** (`0`); the colony hands it the next id when
    /// it is added (`WorkManager.java:308-312`), which is `Colony::place_order`'s
    /// job.
    pub fn hut(work: WorkType, request: HutRequest<'_>) -> Result<Order, RequestRefusal> {
        let current = request.draft.current_level;
        let target = target_level(OrderClass::Building, work, current);
        // `final int targetSchematicLevel = type == REMOVE ? getBuildingLevel() : targetLevel;`
        // (`:63`).
        let schematic_level = match work {
            WorkType::Remove => current,
            _ => target,
        };
        let path = schematic_path(request.draft.path, schematic_level)?;
        let names = match request.parent {
            Some(parent) => Names {
                custom: request.custom_name.to_owned(),
                parent_custom: parent.custom_name.to_owned(),
                parent_key: building_key(parent.kind),
            },
            // `this.customParentName = ""; this.parentTranslationKey = "";` (`:121-122`).
            None => Names {
                custom: request.custom_name.to_owned(),
                ..Names::default()
            },
        };
        let payload = Payload::Building(names);
        let mut base = WorkOrder::new(0, request.kind.name(), request.draft.at, work, target);
        // The colony record and the builder's record are the same Java object: the
        // payload lives on both, and here is where they are made to agree.
        base.payload = payload.clone();
        Ok(Order {
            base,
            payload,
            pack: request.draft.pack.to_owned(),
            path,
            translation_key: building_key(request.kind),
            rotation: request.draft.rotation,
            mirrored: request.draft.mirrored,
            current_level: current,
            stage: None,
            bounds: None,
        })
    }

    /// `WorkOrderDecoration.create` (`:22-56`): no payload, no parent, the same
    /// level table as a hut.
    pub fn decoration(work: WorkType, draft: Draft<'_>, translation_key: &str) -> Order {
        Order::placed(
            Payload::Decoration,
            work,
            target_level(OrderClass::Decoration, work, draft.current_level),
            draft,
            translation_key,
        )
    }

    /// `WorkOrderPlantationField.create` (`:36-62`): the target is 1 for
    /// everything but a removal, whatever the field stood at.
    pub fn field(work: WorkType, draft: Draft<'_>, translation_key: &str) -> Order {
        Order::placed(
            Payload::PlantationField,
            work,
            target_level(OrderClass::PlantationField, work, draft.current_level),
            draft,
            translation_key,
        )
    }

    /// One level of a mineshaft: `new WorkOrderMiner(pack, path, name, rotation,
    /// location, mirror, minerBuilding)` (`WorkOrderMiner.java:50-61`).
    ///
    /// **A mine is always a build from 0 to 1**, and its `currentLevel` is fixed at
    /// 0 by the constructor (`:59`) rather than read off the draft: a level of a
    /// shaft is new ground, not the level of the hut that digs it.
    pub fn mine(draft: Draft<'_>, translation_key: &str, hut: [i32; 3]) -> Order {
        let mut order = Order::placed(
            Payload::Miner { hut },
            WorkType::Build,
            target_level(OrderClass::Miner, WorkType::Build, 0),
            draft,
            translation_key,
        );
        // `super(…, 0, 1)` (`:59`): the 0 is the current level, not the draft's.
        order.current_level = 0;
        order
    }

    /// An order whose colony half is known and whose schematic half is not.
    ///
    /// [`crate::manager_08::work::add`] is handed a hut kind and a position, not a
    /// blueprint, so the record it places carries no pack, path, translation key,
    /// rotation or mirror. This is the bridge that lets that record be saved and
    /// read back as an [`Order`] without inventing any of them: they stay empty,
    /// and `current_level` is 0 because a fresh order is a build from nothing.
    pub fn from_base(base: WorkOrder) -> Order {
        Order {
            payload: base.payload.clone(),
            base,
            pack: String::new(),
            path: String::new(),
            translation_key: String::new(),
            rotation: 0,
            mirrored: false,
            current_level: 0,
            stage: None,
            bounds: None,
        }
    }

    /// The three factories that take a [`Draft`] and nothing else, in one place.
    fn placed(
        payload: Payload,
        work: WorkType,
        target: i32,
        draft: Draft<'_>,
        translation_key: &str,
    ) -> Order {
        // Java carries no "building kind" on these orders at all — it finds the
        // hut by position (`WorkManager.java:319`). The port's `WorkOrder` has
        // the field for a hut order, so a decoration, a field and a mine leave
        // it empty rather than borrow the nearest hut's name.
        let mut base = WorkOrder::new(0, "", draft.at, work, target);
        base.payload = payload.clone();
        Order {
            base,
            payload,
            pack: draft.pack.to_owned(),
            path: draft.path.to_owned(),
            translation_key: translation_key.to_owned(),
            rotation: draft.rotation,
            mirrored: draft.mirrored,
            current_level: draft.current_level,
            stage: None,
            bounds: None,
        }
    }

    /// The order as Java saves it (`AbstractWorkOrder.write` `:710-742` plus the
    /// class's own `write`), or `None` for an order that is over.
    ///
    /// The base half comes from [`crate::colony::ordre::WorkOrder::to_compound`],
    /// which already refuses a finished order for the reason Java has removed it by
    /// then (`WorkManager.java:80-95`). What this adds is everything the builder
    /// reads back: the class under `type`, the schematic, the placement, the level,
    /// the stage, the box and the payload.
    ///
    /// **`stage` is written even when there is none**, as `stage == null ? 0 : …`
    /// (`:729`). That is why a reloaded order never comes back stage-less — the
    /// reader cannot tell "no stage yet" from `CLEAR` (`:765`, and
    /// `workorders_view/view.rs:305-311`).
    pub fn to_compound(&self) -> Option<Compound> {
        let mut data = self.base.to_compound()?;
        data.insert(KEY_PACK.into(), Tag::String(self.pack.as_str().into()));
        data.insert(KEY_PATH.into(), Tag::String(self.path.as_str().into()));
        data.insert(
            KEY_TRANSLATION.into(),
            Tag::String(self.translation_key.as_str().into()),
        );
        data.insert(KEY_ROTATION.into(), Tag::Int(self.rotation));
        data.insert(KEY_MIRRORED.into(), tags::boolean_tag(self.mirrored));
        data.insert(KEY_CURRENT_LEVEL.into(), Tag::Int(self.current_level));
        data.insert(KEY_STAGE.into(), Tag::Int(stage_ordinal(self.stage)));
        if let Some(bounds) = self.bounds {
            // Six ints under one compound, truncated from the box's doubles
            // (`:733-741` writes `(int) box.minX`).
            data.insert(
                KEY_BOUNDS.into(),
                Tag::compound([
                    ("minx", Tag::Int(bounds.min[0] as i32)),
                    ("miny", Tag::Int(bounds.min[1] as i32)),
                    ("minz", Tag::Int(bounds.min[2] as i32)),
                    ("maxx", Tag::Int(bounds.max[0] as i32)),
                    ("maxy", Tag::Int(bounds.max[1] as i32)),
                    ("maxz", Tag::Int(bounds.max[2] as i32)),
                ]),
            );
        }
        // The class and the keys it owns. The base record already wrote them from
        // the same payload; this keeps the builder's record authoritative if the
        // two were ever changed apart.
        write_payload(&mut data, &self.payload);
        Some(data)
    }

    /// Reads an order back, or names why it will not (`AbstractWorkOrder.read`
    /// `:654-702`, `createFromNBT` `:232-281`).
    ///
    /// Order of the three questions, as in Java: **which class** (a name outside
    /// the four plus the one alias drops the order), **whether the base reads**
    /// (id, place, type, target), then the payload, the stage and the box.
    ///
    /// `huts` answers the one question this port cannot: which hut a citizen works
    /// in, which is what the old `claimedBy` citizen id resolves to
    /// (see [`claim_of`]).
    pub fn from_compound(data: &Compound, huts: &dyn WorkHuts) -> Result<Order, ReadRefusal> {
        // `nameToClassBiMap.get(type).getA()` (`:247`), with the `removal` alias
        // (`:241-244`). A missing key reads as `""` (`getString`'s default) and is
        // unknown, as it is in Java.
        let name = tags::text(data, KEY_MAPPING).unwrap_or_default();
        let class = OrderClass::from_saved_name(&name).ok_or(ReadRefusal::UnknownClass { name })?;

        let mut base = WorkOrder::from_compound(data).ok_or(ReadRefusal::Incomplete)?;
        base.state = claim_of(data, huts);

        // `if (compound.contains(TAG_STAGE)) { stage = BuildingProgressStage.values()[…]; }`
        // (`:692-695`). The key's absence is `None`; a value outside the ten is
        // Java's index throw, whose caller drops the order (`:273-278`).
        let stage = match data.get(&KEY_STAGE.into()) {
            None => None,
            Some(_) => {
                let ordinal = tags::int(data, KEY_STAGE).unwrap_or(0);
                let stage = usize::try_from(ordinal)
                    .ok()
                    .and_then(stage_from_ordinal)
                    .ok_or(ReadRefusal::UnknownStage { ordinal })?;
                Some(stage)
            }
        };

        let bounds = match data.get(&KEY_BOUNDS.into()) {
            None => None,
            Some(tag) => {
                let Tag::Compound(bb) = tag else {
                    return Err(ReadRefusal::NotACompound { key: KEY_BOUNDS });
                };
                Some(Bounds {
                    min: [
                        corner(bb, "minx")?,
                        corner(bb, "miny")?,
                        corner(bb, "minz")?,
                    ],
                    max: [
                        corner(bb, "maxx")?,
                        corner(bb, "maxy")?,
                        corner(bb, "maxz")?,
                    ],
                })
            }
        };

        // `minerBuilding = BlockPosUtil.read(compound, TAG_POS)` (`:126`), which
        // is the origin for a key that is not there. A mine with no hut builds
        // nothing and `isValid` drops it (`:111-114`), so `read_payload` answers
        // `None` and the order is not read.
        let payload = read_payload(data, class).ok_or(ReadRefusal::MissingMinerHut)?;
        // One Java object, two records: the colony's copy carries the payload too.
        base.payload = payload.clone();

        Ok(Order {
            base,
            payload,
            pack: tags::text(data, KEY_PACK).unwrap_or_default(),
            path: tags::text(data, KEY_PATH).unwrap_or_default(),
            translation_key: tags::text(data, KEY_TRANSLATION).unwrap_or_default(),
            rotation: tags::int(data, KEY_ROTATION).unwrap_or(0),
            mirrored: tags::boolean(data, KEY_MIRRORED).unwrap_or(false),
            current_level: tags::int(data, KEY_CURRENT_LEVEL).unwrap_or(0),
            stage,
            bounds,
        })
    }

    /// The order as the client is sent it (`serializeViewNetworkData` `:750-772`,
    /// plus the class's own three strings at `WorkOrderBuilding.java:236-243`).
    ///
    /// The record itself is `workorders_view`'s [`View`], whose fields are in the
    /// order the packet carries them and whose `KindData` is the class axis — so
    /// this method is the whole of the server-side serialisation, and the client
    /// half stays where it is.
    ///
    /// **An order that nobody holds claims the origin**, which is how
    /// `isClaimed` reads it back (`:755`, `:413-417`).
    pub fn view(&self) -> View {
        let kind = match &self.payload {
            Payload::Building(names) => KindData::Building {
                custom_name: names.custom.clone(),
                // An empty parent key is "no parent" — the reader's rule, not this
                // port's invention (`workorders_view/view.rs:82`).
                parent: if names.parent_key.is_empty() {
                    None
                } else {
                    Some(Parent {
                        custom_name: names.parent_custom.clone(),
                        translation_key: names.parent_key.clone(),
                    })
                },
            },
            Payload::Decoration => KindData::Decoration,
            Payload::Miner { .. } => KindData::Miner,
            Payload::PlantationField => KindData::PlantationField,
        };
        View {
            id: self.base.id,
            priority: self.base.priority,
            claimed_by: self.base.claimed_by().unwrap_or(ORIGIN),
            pack_name: self.pack.clone(),
            structure_path: self.path.clone(),
            translation_key: self.translation_key.clone(),
            work_order: self.base.work,
            location: self.base.at,
            rotation: self.rotation,
            mirrored: self.mirrored,
            current_level: self.current_level,
            target_level: self.base.target_level,
            stage: self.stage,
            bounds: self.bounds,
            kind,
        }
    }

    /// The order's name as the player reads it — `getDisplayName`, which
    /// `WorkOrderBuilding` overrides (`:136-151`) and the other three inherit
    /// (`AbstractWorkOrder.java:564-568`).
    ///
    /// **Not ported here**: the label is `workorders_view`'s, and an order's name
    /// and a window row's name are the same sentence
    /// (`workorders_view/labels.rs:215-243`). Building the view and asking for its
    /// name is the whole of it, and it keeps the two from drifting.
    pub fn name(&self) -> Text {
        display_name(&self.view())
    }
}

/// Which hut a citizen works in, by position — the one fact the old claim needs
/// and this port does not keep.
///
/// Java asks the citizen manager and then the citizen's job
/// (`AbstractWorkOrder.java:665-671`): `getCivilian(id).getWorkBuilding().getPosition()`.
/// The colony record here holds `Citizen { id, name }` and no posting
/// (`colony/colonie.rs:106-120`), and `citizens::employment::Posting` holds a hut
/// **kind**, not a position (`citizens/employment.rs:127-135`). So the rule is
/// ported and its data source is declared: a caller with a citizen→hut table hands
/// it in, and one without passes [`NoHuts`].
pub trait WorkHuts {
    /// The hut the citizen works in, or `None` when no such citizen exists.
    fn work_hut(&self, citizen: i32) -> Option<[i32; 3]>;
}

/// A citizen→hut table, owned: the colony keeps one, and a caller hands it in.
///
/// **Owned, not a slice.** Rust cannot turn `&[(i32, [i32; 3])]` into
/// `&dyn WorkHuts` — the unsized coercion `&T → &dyn Trait` needs `T: Sized`, and
/// a slice is not. Implementing on `[T]` therefore produced two `E0277`
/// (« the size … cannot be known at compilation time ») at the two call sites
/// that wrote `&huts[..]`. `Vec` is the type that holds the data here: the table
/// is the port's own invention, since Java reads no list at all — it asks the
/// citizen for `getWorkBuilding().getPosition()` (`AbstractWorkOrder.java:665-671`).
impl WorkHuts for Vec<(i32, [i32; 3])> {
    fn work_hut(&self, citizen: i32) -> Option<[i32; 3]> {
        self.iter()
            .find(|(id, _)| *id == citizen)
            .map(|(_, at)| *at)
    }
}

/// Nobody works anywhere: the answer of a caller with no citizen records, which
/// drops every old claim rather than inventing a hut for one.
pub struct NoHuts;

impl WorkHuts for NoHuts {
    fn work_hut(&self, _citizen: i32) -> Option<[i32; 3]> {
        None
    }
}

/// Who holds an order, read the way `read` reads it (`AbstractWorkOrder.java:662-677`).
///
/// ```java
/// if (compound.contains(TAG_CLAIMED_BY)) {            // an int citizen id
///     final int citizenId = compound.getInt(TAG_CLAIMED_BY);
///     if (manager.getColony() != null) { … data.getWorkBuilding().getPosition() … }
/// } else if (compound.contains(TAG_CLAIMED_BY_BUILDING)) {
///     claimedBy = BlockPosUtil.read(compound, TAG_CLAIMED_BY_BUILDING);
/// }
/// ```
///
/// **The old key is a trap and the port keeps it.** When `claimedBy` is present the
/// `else if` never runs, so a save with both keys and a citizen who has left reads
/// as **unclaimed**: the position beside it is ignored. Java loses the claim there;
/// so does this. A `claimedBy` that is not an int reads as `getInt`'s 0 — no
/// citizen — and is dropped the same way.
pub fn claim_of(data: &Compound, huts: &dyn WorkHuts) -> OrderState {
    if data.contains_key(&KEY_CLAIMED_BY_CITIZEN.into()) {
        let citizen = tags::int(data, KEY_CLAIMED_BY_CITIZEN).unwrap_or(0);
        return match huts.work_hut(citizen) {
            // The origin is "nobody" on this side too (`:407-416`).
            Some(at) if at != ORIGIN => OrderState::Claimed { by: at },
            _ => OrderState::Open,
        };
    }
    match tags::position_in(data, ordre::KEY_CLAIMED_BY) {
        Some(at) if at != ORIGIN => OrderState::Claimed { by: at },
        _ => OrderState::Open,
    }
}

/// One axis of a saved box, truncated back from the int Java wrote
/// (`AbstractWorkOrder.java:733-739`).
fn corner(bb: &Compound, axis: &'static str) -> Result<f64, ReadRefusal> {
    tags::int(bb, axis)
        .map(f64::from)
        .ok_or(ReadRefusal::MissingBound { axis })
}

/// Why an order was not read. Every variant is the order being **dropped** —
/// Java's `createFromNBT` answers `null` in each of these cases — and each names
/// the one thing a player or a log can act on.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the ways `createFromNBT` drops an order
pub enum ReadRefusal {
    /// `type` names no class: an unknown string, an empty one, or a class this port
    /// does not have. Java throws an NPE out of the lookup (`:247`).
    UnknownClass { name: String },
    /// The base record would not read: no place, no work type the port knows, or no
    /// target level. [`crate::colony::ordre::WorkOrder::from_compound`] answers this
    /// as `None` without naming the key — it decided, at `ordre.rs:241-255`, that a
    /// half-read order is not put in the colony, and this module does not re-read
    /// its keys to say it a second time.
    Incomplete,
    /// `stage` holds an ordinal outside the ten (`:694`).
    UnknownStage { ordinal: i32 },
    /// A key that must be a compound is not one — `bb`, in practice.
    NotACompound { key: &'static str },
    /// `bb` is a compound but one of its six axes is missing or not a number.
    MissingBound { axis: &'static str },
    /// A mine level with no `pos`: Java reads the origin and drops the order on
    /// the next tick (`WorkOrderMiner.java:126`, `:111-114`); the port says so
    /// once, at the read.
    MissingMinerHut,
}

impl ReadRefusal {
    /// A name a caller can switch on.
    pub fn name(&self) -> &'static str {
        match self {
            Self::UnknownClass { .. } => "workorder.refusal.unknown_class",
            Self::Incomplete => "workorder.refusal.incomplete",
            Self::UnknownStage { .. } => "workorder.refusal.unknown_stage",
            Self::NotACompound { .. } => "workorder.refusal.not_a_compound",
            Self::MissingBound { .. } => "workorder.refusal.missing_bound",
            Self::MissingMinerHut => "workorder.refusal.missing_miner_hut",
        }
    }
}

impl std::fmt::Display for ReadRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownClass { name } => {
                write!(f, "{}: {name:?} is not a work order class", self.name())
            }
            Self::Incomplete => write!(f, "{}: the base record refused", self.name()),
            Self::UnknownStage { ordinal } => {
                write!(f, "{}: stage ordinal {ordinal}", self.name())
            }
            Self::NotACompound { key } => {
                write!(f, "{}: {key:?} is not a compound", self.name())
            }
            Self::MissingBound { axis } => {
                write!(f, "{}: {axis:?}", self.name())
            }
            Self::MissingMinerHut => {
                write!(f, "{}: no pos for a mine level", self.name())
            }
        }
    }
}

impl std::error::Error for ReadRefusal {}

#[cfg(test)]
mod tests {
    use super::super::class::LEGACY_REMOVAL;
    use super::super::request::ParentHut;
    use super::*;
    use crate::building::Kind;
    use crate::workorders_view::ViewKind;

    fn draft() -> Draft<'static> {
        Draft {
            pack: "minecolonies".into(),
            path: "minecolonies:builder1.blueprint".into(),
            at: [10, 64, 10],
            rotation: 1,
            mirrored: false,
            current_level: 1,
        }
    }

    fn hut_request() -> HutRequest<'static> {
        HutRequest {
            kind: Kind::Builder,
            draft: draft(),
            custom_name: "",
            parent: None,
        }
    }

    fn hut_order() -> Order {
        Order::hut(WorkType::Upgrade, hut_request()).expect("a well-formed hut request")
    }

    #[test]
    fn a_hut_order_carries_its_levels_its_schematic_and_its_name() {
        let order = hut_order();
        assert_eq!(order.class(), OrderClass::Building);
        assert_eq!(order.base.target_level, 2, "one above the level that stands");
        assert_eq!(order.current_level, 1);
        assert_eq!(order.path, "minecolonies:builder2.blueprint");
        assert_eq!(order.translation_key, "com.minecolonies.building.builder");
        assert_eq!(order.base.at, [10, 64, 10]);
        assert_eq!(order.rotation, 1);
        assert_eq!(order.base.building, "builder", "the hut's kind, for the colony");
        assert_eq!(order.base.id, 0, "the colony hands out the id (WorkManager.java:308-312)");
        assert_eq!(order.base.state, OrderState::Open);
        assert_eq!(order.stage, None, "a fresh order has no stage yet");
        assert_eq!(order.bounds, None, "and no box until a blueprint is read");
    }

    #[test]
    fn a_removal_keeps_the_schematic_of_the_level_it_tears_down() {
        let mut request = hut_request();
        request.draft.current_level = 3;
        request.draft.path = "minecolonies:builder3.blueprint";
        let order = Order::hut(WorkType::Remove, request).expect("a well-formed removal");
        assert_eq!(order.base.target_level, 0, "a deconstruction asks for 0");
        assert_eq!(
            order.path, "minecolonies:builder3.blueprint",
            "the blueprint is the hut that stands there (WorkOrderBuilding.java:63)"
        );
    }

    #[test]
    fn a_named_hut_inside_a_named_parent_keeps_both_names() {
        let request = HutRequest {
            kind: Kind::BarracksTower,
            draft: draft(),
            custom_name: "Tower of the North",
            parent: Some(ParentHut {
                kind: Kind::Barracks,
                custom_name: "Barracks",
            }),
        };
        let order = Order::hut(WorkType::Build, request).expect("a well-formed build");
        match &order.payload {
            Payload::Building(names) => {
                assert_eq!(names.custom, "Tower of the North");
                assert_eq!(names.parent_custom, "Barracks");
                assert_eq!(names.parent_key, "com.minecolonies.building.barracks");
            }
            other => panic!("a hut order, not {other:?}"),
        }
    }

    #[test]
    fn a_parent_the_colony_no_longer_holds_leaves_both_parent_fields_empty() {
        // `if (building.hasParent()) { parent = manager.getBuilding(...); if (parent != null) … }`
        // (`:124-132`): a hut that *has* a parent whose record is gone gets nothing,
        // which is `parent: None` here.
        let order = Order::hut(WorkType::Build, hut_request()).expect("a well-formed build");
        match &order.payload {
            Payload::Building(names) => {
                assert_eq!(names.parent_custom, "");
                assert_eq!(names.parent_key, "", "an empty key is 'no parent'");
                assert_eq!(names.custom, "", "and an unnamed hut keeps its key as its name");
            }
            other => panic!("a hut order, not {other:?}"),
        }
    }

    #[test]
    fn a_decoration_order_asks_for_the_level_the_tool_named() {
        let mut draft = draft();
        draft.path = "minecolonies:decorations/well.blueprint";
        let order = Order::decoration(WorkType::Build, draft, "com.minecolonies.deco.well");
        assert_eq!(order.class(), OrderClass::Decoration);
        assert_eq!(order.base.target_level, 1);
        assert_eq!(
            order.path, "minecolonies:decorations/well.blueprint",
            "the path is taken as given: only a hut order derives one"
        );
        assert_eq!(order.base.building, "", "a decoration is not a hut");
        assert_eq!(order.translation_key, "com.minecolonies.deco.well");
    }

    #[test]
    fn a_field_order_is_level_one_whatever_was_asked() {
        let mut draft = draft();
        draft.current_level = 4;
        let order = Order::field(WorkType::Upgrade, draft, "com.minecolonies.field.wheat");
        assert_eq!(order.class(), OrderClass::PlantationField);
        assert_eq!(order.base.target_level, 1, "a field is laid out, not upgraded");
        assert_eq!(order.current_level, 4, "the field that stands is still level 4");
        assert_eq!(order.base.work, WorkType::Upgrade, "the type is kept even so");
    }

    #[test]
    fn a_mine_order_is_a_build_from_nothing_to_one_in_its_own_hut() {
        let order = Order::mine(draft(), "com.minecolonies.mine", [20, 64, 20]);
        assert_eq!(order.class(), OrderClass::Miner);
        assert_eq!(order.base.work, WorkType::Build, "fixed by the constructor (:59)");
        assert_eq!(order.base.target_level, 1);
        assert_eq!(order.current_level, 0, "`super(…, 0, 1)`: new ground, not the hut's level");
        assert_eq!(order.payload, Payload::Miner { hut: [20, 64, 20] });
    }

    #[test]
    fn a_hut_order_round_trips_through_its_compound() {
        let mut order = hut_order();
        order.base.priority = 7;
        order.stage = Some(Stage::BuildSolid);
        order.bounds = Some(Bounds {
            min: [10.0, 64.0, 10.0],
            max: [16.0, 70.0, 16.0],
        });
        order.mirrored = true;
        order.base.claim([10, 64, 10]).expect("the hut that owns it");

        let saved = order.to_compound().expect("a live order is saved");
        let read = Order::from_compound(&saved, &NoHuts).expect("and reads back");

        assert_eq!(read.base.id, order.base.id);
        assert_eq!(read.base.priority, 7);
        assert_eq!(read.base.state, OrderState::Claimed { by: [10, 64, 10] });
        assert_eq!(read.path, order.path);
        assert_eq!(read.pack, "minecolonies");
        assert_eq!(read.rotation, 1);
        assert!(read.mirrored, "a boolean travels as a Byte (putBoolean)");
        assert_eq!(read.stage, Some(Stage::BuildSolid));
        assert_eq!(read.bounds, order.bounds);
        assert_eq!(read.payload, order.payload);
        assert_eq!(read, order, "nothing invented, nothing lost");
    }

    #[test]
    fn a_mine_order_round_trips_and_keeps_its_hut() {
        let mut order = Order::mine(draft(), "com.minecolonies.mine", [20, 64, 20]);
        order.base.id = 3;
        // A live stage, because the writer has no null: a stage-less order comes
        // back as `CLEAR` and would not be `==` (see the test below).
        order.stage = Some(Stage::Spawn);
        let saved = order.to_compound().expect("a live order is saved");
        let read = Order::from_compound(&saved, &NoHuts).expect("and reads back");
        assert_eq!(read.payload, Payload::Miner { hut: [20, 64, 20] });
        assert_eq!(read, order);
    }

    #[test]
    fn a_decoration_order_writes_no_payload_key() {
        let order = Order::decoration(WorkType::Build, draft(), "com.minecolonies.deco.well");
        let saved = order.to_compound().expect("a live order is saved");
        for key in [KEY_CUSTOM_NAME, KEY_CUSTOM_PARENT_NAME, KEY_PARENT_TRANSLATION, KEY_MINER_HUT] {
            assert!(!saved.contains_key(&key.into()), "{key} is not a decoration's");
        }
        assert_eq!(
            tags::text(&saved, KEY_MAPPING).as_deref(),
            Some("decoration"),
            "the class is saved under `type` (AbstractWorkOrder.java:713)"
        );
    }

    #[test]
    fn a_finished_order_is_not_saved() {
        let mut order = hut_order();
        order.base.claim([10, 64, 10]).expect("claim");
        order.base.cancel().expect("called off");
        assert_eq!(
            order.to_compound(),
            None,
            "Java has removed it from the manager by then (WorkManager.java:80-95)"
        );
    }

    #[test]
    fn an_unknown_class_is_refused_by_name() {
        let mut saved = hut_order().to_compound().expect("live");
        saved.insert(KEY_MAPPING.into(), Tag::String("barn".into()));
        assert_eq!(
            Order::from_compound(&saved, &NoHuts),
            Err(ReadRefusal::UnknownClass { name: "barn".into() })
        );
        saved.remove(&KEY_MAPPING.into());
        assert_eq!(
            Order::from_compound(&saved, &NoHuts),
            Err(ReadRefusal::UnknownClass { name: String::new() }),
            "a missing key reads as an empty name, which names no class either"
        );
    }

    #[test]
    fn an_order_of_the_old_removal_class_is_read_as_a_hut() {
        let mut saved = hut_order().to_compound().expect("live");
        saved.insert(KEY_MAPPING.into(), Tag::String(LEGACY_REMOVAL.into()));
        let order = Order::from_compound(&saved, &NoHuts).expect("the alias reads");
        assert_eq!(order.class(), OrderClass::Building);
        assert_eq!(
            tags::text(&order.to_compound().expect("live"), KEY_MAPPING).as_deref(),
            Some("building"),
            "and it is written back under the class's own name"
        );
    }

    #[test]
    fn an_incomplete_base_is_refused_rather_than_half_read() {
        let mut saved = hut_order().to_compound().expect("live");
        saved.remove(&ordre::KEY_LOCATION.into());
        assert_eq!(Order::from_compound(&saved, &NoHuts), Err(ReadRefusal::Incomplete));

        let mut saved = hut_order().to_compound().expect("live");
        saved.remove(&ordre::KEY_TYPE.into());
        assert_eq!(Order::from_compound(&saved, &NoHuts), Err(ReadRefusal::Incomplete));

        let mut saved = hut_order().to_compound().expect("live");
        saved.insert(ordre::KEY_TYPE.into(), Tag::Int(9));
        assert_eq!(
            Order::from_compound(&saved, &NoHuts),
            Err(ReadRefusal::Incomplete),
            "an ordinal outside the four is refused, never read as Build"
        );
    }

    #[test]
    fn a_stage_absent_from_the_compound_reads_back_as_none() {
        let mut saved = Order::mine(draft(), "com.minecolonies.mine", [20, 64, 20])
            .to_compound()
            .expect("live");
        saved.remove(&KEY_STAGE.into());
        let read = Order::from_compound(&saved, &NoHuts).expect("reads");
        assert_eq!(read.stage, None, "`if (compound.contains(TAG_STAGE))` (:692-695)");
    }

    #[test]
    fn a_stage_less_order_comes_back_as_clear_because_the_writer_collapsed_it() {
        // The writer has no null: `stage == null ? 0 : stage.ordinal()` (:729), and
        // 0 is CLEAR. A round trip cannot tell the two apart — Java cannot either.
        let order = hut_order();
        assert_eq!(order.stage, None);
        let read = Order::from_compound(&order.to_compound().expect("live"), &NoHuts)
            .expect("reads");
        assert_eq!(read.stage, Some(Stage::Clear), "the null is gone, not preserved");
        assert_ne!(read, order, "which is why a reloaded order is not `==` a fresh one");
    }

    #[test]
    fn a_stage_the_port_does_not_know_drops_the_order() {
        let mut saved = hut_order().to_compound().expect("live");
        saved.insert(KEY_STAGE.into(), Tag::Int(10));
        assert_eq!(
            Order::from_compound(&saved, &NoHuts),
            Err(ReadRefusal::UnknownStage { ordinal: 10 })
        );
        saved.insert(KEY_STAGE.into(), Tag::Int(-1));
        assert_eq!(
            Order::from_compound(&saved, &NoHuts),
            Err(ReadRefusal::UnknownStage { ordinal: -1 })
        );
    }

    #[test]
    fn a_bounding_box_round_trips_and_a_cut_one_is_refused() {
        let mut order = hut_order();
        order.bounds = Some(Bounds {
            min: [-3.0, 64.0, 8.0],
            max: [4.0, 70.0, 15.0],
        });
        let saved = order.to_compound().expect("live");
        assert_eq!(Order::from_compound(&saved, &NoHuts).expect("reads").bounds, order.bounds);

        let mut cut = saved.clone();
        let Some(Tag::Compound(mut bb)) = cut.remove(&KEY_BOUNDS.into()) else {
            panic!("a compound of six ints");
        };
        bb.remove(&"maxy".into());
        cut.insert(KEY_BOUNDS.into(), Tag::Compound(bb));
        assert_eq!(
            Order::from_compound(&cut, &NoHuts),
            Err(ReadRefusal::MissingBound { axis: "maxy" })
        );
    }

    #[test]
    fn a_claim_by_citizen_id_reads_as_the_hut_that_citizen_works_in() {
        let mut saved = hut_order().to_compound().expect("live");
        // The old form: an int citizen id, and no position at all.
        saved.remove(&ordre::KEY_CLAIMED_BY.into());
        saved.insert(KEY_CLAIMED_BY_CITIZEN.into(), Tag::Int(4));
        let huts: Vec<(i32, [i32; 3])> = vec![(3, [1, 2, 3]), (4, [10, 64, 10])];
        let order = Order::from_compound(&saved, &huts).expect("reads");
        assert_eq!(order.base.state, OrderState::Claimed { by: [10, 64, 10] });
    }

    #[test]
    fn a_claim_by_a_citizen_who_left_is_dropped_even_though_a_position_is_saved() {
        // Both keys present, the citizen gone: Java's `if/else if` never reads the
        // position, so the order comes back unclaimed (:662-677).
        //
        // The order is claimed **before** it is saved, because `write` puts the
        // claim in the compound either way (:715) and writes the origin when
        // nobody holds it (:407-417). A fresh order saved as-is therefore carries
        // `[0, 0, 0]`, which is no claim at all — nothing to keep below.
        let mut order = hut_order();
        order.base.claim([10, 64, 10]).expect("an open order takes a claim");
        let mut saved = order.to_compound().expect("live");
        saved.insert(KEY_CLAIMED_BY_CITIZEN.into(), Tag::Int(4));
        assert_eq!(
            Order::from_compound(&saved, &NoHuts).expect("reads").base.state,
            OrderState::Open,
            "the modern key holds a position and is ignored"
        );
        // The same save without the old key keeps the claim.
        saved.remove(&KEY_CLAIMED_BY_CITIZEN.into());
        assert_eq!(
            Order::from_compound(&saved, &NoHuts).expect("reads").base.state,
            OrderState::Claimed { by: [10, 64, 10] }
        );
    }

    #[test]
    fn a_claim_at_the_origin_is_no_claim() {
        let mut saved = hut_order().to_compound().expect("live");
        saved.insert(ordre::KEY_CLAIMED_BY.into(), tags::position(ORIGIN));
        assert_eq!(
            Order::from_compound(&saved, &NoHuts).expect("reads").base.state,
            OrderState::Open,
            "`claimedBy` at the origin is `isClaimed() == false` (:413-417)"
        );
        // And a citizen whose hut is at the origin holds nothing either.
        saved.remove(&ordre::KEY_CLAIMED_BY.into());
        saved.insert(KEY_CLAIMED_BY_CITIZEN.into(), Tag::Int(1));
        let huts = vec![(1, ORIGIN)];
        assert_eq!(claim_of(&saved, &huts), OrderState::Open);
    }

    #[test]
    fn a_view_carries_what_the_order_carries_and_its_own_mapping_name() {
        let mut order = hut_order();
        order.base.id = 12;
        order.base.priority = -3;
        order.bounds = Some(Bounds { min: [0.0; 3], max: [1.0, 2.0, 3.0] });
        order.stage = Some(Stage::Decorate);
        order.base.claim([10, 64, 10]).expect("claim");
        let view = order.view();
        assert_eq!(view.id, 12);
        assert_eq!(view.priority, -3);
        assert_eq!(view.claimed_by, [10, 64, 10]);
        assert_eq!(view.location, [10, 64, 10]);
        assert_eq!(view.structure_path, "minecolonies:builder2.blueprint");
        assert_eq!(view.pack_name, "minecolonies");
        assert_eq!(view.current_level, 1);
        assert_eq!(view.target_level, 2);
        assert_eq!(view.stage, Some(Stage::Decorate));
        assert_eq!(view.bounds, order.bounds);
        assert_eq!(view.kind(), ViewKind::Building);
        assert_eq!(
            view.kind().mapping_name(),
            order.class().mapping_name(),
            "the packet's first string and the saved `type` are the same name (:752, :713)"
        );
        assert!(view.is_claimed());
    }

    #[test]
    fn an_open_order_claims_the_origin_on_the_wire() {
        let view = hut_order().view();
        assert_eq!(view.claimed_by, ORIGIN);
        assert!(!view.is_claimed());
    }

    #[test]
    fn the_orders_name_goes_through_the_views_label() {
        let mut order = hut_order();
        order.payload = Payload::Building(Names {
            custom: "My Farm".into(),
            ..Names::default()
        });
        let text = order.name();
        assert_eq!(
            text,
            display_name(&order.view()),
            "one sentence for the server message and the window row"
        );
        assert_eq!(
            text.key_of(),
            Some(crate::workorders_view::UPGRADING_KEY),
            "an upgrade of a named hut reads 'Upgrading My Farm'"
        );
    }

    #[test]
    fn a_refusal_names_itself() {
        assert_eq!(
            ReadRefusal::UnknownClass { name: "barn".into() }.name(),
            "workorder.refusal.unknown_class"
        );
        assert!(ReadRefusal::UnknownStage { ordinal: 10 }
            .to_string()
            .contains("stage ordinal 10"));
        assert_eq!(ReadRefusal::MissingMinerHut.name(), "workorder.refusal.missing_miner_hut");
    }
}
