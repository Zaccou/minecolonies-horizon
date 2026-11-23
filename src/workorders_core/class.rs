//! Which of Java's four order classes an order is, and the name it travels under.
//!
//! Java reference: `core/colony/workorders/AbstractWorkOrder.java` — the static
//! block that fills `nameToClassBiMap` (`:73-83`), `createFromNBT`'s lookup with
//! its one legacy alias (`:240-248`), `getMappingName` (`:774-787`) and the `type`
//! key it writes (`:713`).
//!
//! **The name is not derived from the class, and one of them proves it.**
//! `WorkOrderPlantationField` is registered as `"plantation_field"` (`:81`), with
//! an underscore the class name does not carry. `getMappingName` searches the map
//! for a class and returns whatever string was bound to it; no rule of spelling
//! gets you from one to the other.
//!
//! **`"removal"` is the fifth name, and it names the first class.** It is the
//! pre-1.19 spelling of a deconstruction, mapped to `WorkOrderBuilding` on read
//! and never on write (`:241-244`). A save from that era holds an order whose
//! `type` is `removal`; the port reads it as a hut order and writes it back as
//! `building`, which is what Java does too — the alias is one-way.
//!
//! **What this axis is *not*.** [`crate::colony::ordre::WorkType`] is Java's
//! `WorkOrderType` — *what is asked* (build, upgrade, repair, remove) — and every
//! class carries one. This enum is *which class asks it*. The two cross:
//! a `WorkType::Remove` on a plantation field is a real order, and so is
//! a `WorkType::Build` on a mine level.

use std::fmt;

/// The four concrete order classes of `core/colony/workorders/`, in the order
/// the static block registers them (`AbstractWorkOrder.java:77-83`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: the four registered classes, not a `mod_api` type
pub enum OrderClass {
    /// `WorkOrderBuilding` (`:79`) — a hut built, upgraded, repaired or removed.
    Building,
    /// `WorkOrderDecoration` (`:80`) — a structure placed through the build tool.
    Decoration,
    /// `WorkOrderPlantationField` (`:81`) — a field laid out for a plantation.
    PlantationField,
    /// `WorkOrderMiner` (`:82`) — one level of a mineshaft.
    Miner,
}

/// The legacy name of a deconstruction, read as a building order
/// (`AbstractWorkOrder.java:241-244`) and never written.
pub const LEGACY_REMOVAL: &str = "removal";

impl OrderClass {
    /// Every class, in registration order. The order matters nowhere but in this
    /// list: nothing keys on it, and Java's `HashBiMap` has no order at all.
    pub const ALL: [OrderClass; 4] = [
        OrderClass::Building,
        OrderClass::Decoration,
        OrderClass::PlantationField,
        OrderClass::Miner,
    ];

    /// The name `addMapping` binds to this class (`AbstractWorkOrder.java:79-82`),
    /// which is the order's `type` on disk (`:713`) and the first string of the
    /// packet (`:752`). **One is not the class name**: see the module doc.
    pub fn mapping_name(self) -> &'static str {
        match self {
            OrderClass::Building => "building",
            OrderClass::Decoration => "decoration",
            OrderClass::PlantationField => "plantation_field",
            OrderClass::Miner => "miner",
        }
    }

    /// The name a **packet** may carry, or `None`. The legacy `"removal"` is
    /// deliberately absent: `createWorkOrderView` has no alias
    /// (`AbstractWorkOrder.java:290-327`) where `createFromNBT` does, so a client
    /// that sends it is answered with a drop there and here.
    pub fn from_mapping_name(name: &str) -> Option<OrderClass> {
        OrderClass::ALL
            .into_iter()
            .find(|class| class.mapping_name() == name)
    }

    /// The name a **save** may carry: [`from_mapping_name`](Self::from_mapping_name)
    /// plus the one legacy alias (`AbstractWorkOrder.java:241-244`).
    ///
    /// An unknown name is `None`, which is the drop: Java's
    /// `nameToClassBiMap.get(type).getA()` throws an NPE the surrounding `catch`
    /// does not list (`:247`, `:256`), so the order never loads there either.
    pub fn from_saved_name(name: &str) -> Option<OrderClass> {
        if name == LEGACY_REMOVAL {
            return Some(OrderClass::Building);
        }
        OrderClass::from_mapping_name(name)
    }

    /// The Java class this name is bound to, for a message or a report. Not read
    /// by any rule: it is here so a refusal can say *which* class it refused.
    pub fn java_class(self) -> &'static str {
        match self {
            OrderClass::Building => "WorkOrderBuilding",
            OrderClass::Decoration => "WorkOrderDecoration",
            OrderClass::PlantationField => "WorkOrderPlantationField",
            OrderClass::Miner => "WorkOrderMiner",
        }
    }
}

impl fmt::Display for OrderClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.mapping_name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_classes_carry_the_names_java_registers_them_under() {
        let names: Vec<&str> = OrderClass::ALL.iter().map(|class| class.mapping_name()).collect();
        assert_eq!(names, ["building", "decoration", "plantation_field", "miner"]);
        for class in OrderClass::ALL {
            assert_eq!(
                OrderClass::from_mapping_name(class.mapping_name()),
                Some(class),
                "{} reads back as itself",
                class
            );
        }
        assert_eq!(OrderClass::Building.java_class(), "WorkOrderBuilding");
        assert_eq!(OrderClass::PlantationField.java_class(), "WorkOrderPlantationField");
    }

    #[test]
    fn the_field_class_is_the_one_name_the_class_name_does_not_spell() {
        assert_eq!(OrderClass::PlantationField.mapping_name(), "plantation_field");
        assert_ne!(
            OrderClass::PlantationField.java_class().to_lowercase(),
            OrderClass::PlantationField.mapping_name(),
            "the mapping is hand-written, not derived (AbstractWorkOrder.java:81)"
        );
        assert_eq!(
            OrderClass::from_mapping_name("plantationfield"),
            None,
            "the class's own spelling is not a name anything was bound to"
        );
    }

    #[test]
    fn the_old_removal_name_reads_as_a_hut_order_and_is_never_written_back() {
        assert_eq!(OrderClass::from_saved_name(LEGACY_REMOVAL), Some(OrderClass::Building));
        assert_eq!(
            OrderClass::from_mapping_name(LEGACY_REMOVAL),
            None,
            "a packet has no alias: createWorkOrderView has no such arm (:290-314)"
        );
        // What is written is the class's own name, so the alias cannot come back
        // out of `to_compound`.
        let round_trip = OrderClass::from_saved_name(LEGACY_REMOVAL).map(OrderClass::mapping_name);
        assert_eq!(round_trip, Some("building"));
    }

    #[test]
    fn an_unknown_name_is_none_rather_than_a_guess() {
        for name in ["", "Building", "building ", "workorder_building", "removals"] {
            assert_eq!(OrderClass::from_saved_name(name), None, "{name:?} names no class");
        }
    }

    #[test]
    fn a_class_prints_as_the_name_it_is_saved_under() {
        assert_eq!(OrderClass::Miner.to_string(), "miner");
        assert_eq!(OrderClass::Decoration.to_string(), "decoration");
    }
}
