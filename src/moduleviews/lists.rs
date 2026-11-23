//! The two filterable lists, the graveyard's plots, and the field list's order.
//!
//! Java reference: `ItemListModuleView.java` (152), `EntityListModuleView.java`
//! (131), `GraveyardManagementModuleView.java` (151) and `FieldsModuleView.java`
//! (238) — see `super::CLASSES` for where the other 31 went.
//!
//! **A filtered list is a `List`, not a set.** Two of Java's four operations depend
//! on that, and the port keeps it: `addItem` is `listsOfItems.add(item)`
//! (`ItemListModuleView.java:75`), so adding the same item twice leaves two
//! entries; `removeItem` is `listsOfItems.remove(item)`
//! (`java.util.List.remove(Object)`), which takes the **first** match and leaves
//! the second (`:94`); and `isAllowedItem` is `contains` (`:81`), which finds
//! either. A `HashSet` would answer all three "yes, it is in there" and would
//! silently lose the duplicate the player can see in the window.
//!
//! **`inverted` is not applied in this file, and that is Java.** Both views carry
//! the flag (`ItemListModuleView.java:48`, `EntityListModuleView.java:39`) and
//! neither reads it in `isAllowedItem` (`:78-82`, `:67-71`): the flag changes what
//! the *server* module does with the list, which is `crate::colony_modules`. A
//! port that flipped the answer here would invert a list twice.
//!
//! **Clearing the two lists is not the same request.** `clearItems` sends
//! `ResetFilterableItemMessage` and then empties (`ItemListModuleView.java:115-120`);
//! `clearEntities` only empties its own copy (`EntityListModuleView.java:98-99`)
//! and sends nothing at all, so the server's entity list survives a clear until it
//! sends the list back. [`Clear`] names the difference rather than hiding it.
//!
//! **The field list orders by what is taken, then by distance.** `FieldsComparator`
//! (`FieldsModuleView.java:202-237`) puts every field another hut took **first** —
//! a taken field is a warning to show, not a candidate — and only then compares
//! squared distances. `getFields` keeps the free ones and its own
//! (`:137-145`); `getOwnedFields` keeps its own only (`:114-122`). Both call
//! `.distinct()`, which is what stops a field listed twice by two views from
//! appearing twice.
//!
//! **`canAssignField` and the warning disagree by one, on purpose.**
//! `canAssignField` asks `owned.size() < maxFieldCount` (`:104-107`) while
//! `getFieldWarningTooltip` warns at `owned.size() >= maxFieldCount`
//! (`:180-187`) — the same boundary seen from the two sides, so the field that can
//! no longer be added is exactly the one that carries the warning. The port keeps
//! both, and the test walks the boundary.

/// Which of the two Java classes a [`FilterList`] is.
///
/// The only difference that survives the port is what a clear does; the list
/// mechanics are the same class of `java.util.List` in both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: two lists, one class each
pub enum Family {
    /// `ItemListModuleView`: `List<ItemStorage>`.
    Items,
    /// `EntityListModuleView`: `List<ResourceLocation>`.
    Entities,
}

/// What a clear did to the server's copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java sends a reset from one list and nothing from the other
pub enum Clear {
    /// `ResetFilterableItemMessage` goes out (`ItemListModuleView.java:118`).
    RequestsReset,
    /// Nothing goes out (`EntityListModuleView.java:99`).
    LocalOnly,
}

/// One filterable list, as the window holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterList {
    /// Which Java class this is — it decides [`Self::clear`], and nothing else.
    pub family: Family,
    /// `getId()` (`ItemListModuleView.java:98-101`): the module's own id, which is
    /// also the icon's file name (`:150`).
    pub id: String,
    /// `isInverted()` (`:109-113`): read by the server module, never by this list.
    pub inverted: bool,
    /// The entries, in the order they arrived. Strings, because the crate has no
    /// item or entity registry: `minecraft:wheat` is what the buffer carries.
    pub entries: Vec<String>,
}

impl FilterList {
    /// An empty list of that family.
    pub fn new(family: Family, id: impl Into<String>, inverted: bool) -> FilterList {
        FilterList { family, id: id.into(), inverted, entries: Vec::new() }
    }

    /// `isAllowedItem` / `isAllowedEntity` (`:78-82`, `:67-71`): `contains`, and
    /// **the first match** is enough. `inverted` is not consulted; see the module
    /// note.
    pub fn allowed(&self, entry: &str) -> bool {
        self.entries.iter().any(|held| held == entry)
    }

    /// `addItem` / `addEntity` (`:71-76`, `:60-65`): a `List.add`, so a second copy
    /// of the same entry is a second entry.
    pub fn add(&mut self, entry: impl Into<String>) {
        self.entries.push(entry.into());
    }

    /// `removeItem` / `removeEntity` (`:90-95`, `:79-84`): the **first** occurrence
    /// goes, and the answer is Java's `List.remove` boolean.
    pub fn remove(&mut self, entry: &str) -> bool {
        match self.entries.iter().position(|held| held == entry) {
            Some(index) => {
                self.entries.remove(index);
                true
            }
            None => false,
        }
    }

    /// `getSize()` (`:84-88`, `:73-77`).
    pub fn size(&self) -> usize {
        self.entries.len()
    }

    /// `clearItems` / `clearEntities`, and the one thing that differs between
    /// them: what the server is asked to do.
    pub fn clear(&mut self) -> Clear {
        self.entries.clear();
        match self.family {
            Family::Items => Clear::RequestsReset,
            Family::Entities => Clear::LocalOnly,
        }
    }
}

/// One field of the colony, as the window sees it: where it is, who holds it, and
/// how far it is from the hut that is asking.
///
/// `distance` is `getSqDistance(buildingView)` (`FieldsModuleView.java:224`,
/// `:235`) already reduced to a number — the extension knows the hut, the port's
/// caller knows both positions, and `crate::plantation_specific::field` is where
/// the squared distance is computed for its own fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
    pub at: [i32; 3],
    /// `getBuildingId()`, `None` while nobody holds the field.
    pub owner: Option<[i32; 3]>,
    /// `getSqDistance(...)`.
    pub distance: i64,
}

/// The list a `FieldsModuleView` shows, without its fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fields {
    /// `maxFieldCount`, from the packet (`FieldsModuleView.java:37`, `:43`).
    pub max: i32,
    /// `shouldAssignFieldManually` (`:32`).
    pub manual: bool,
}

impl Fields {
    /// `getFields()` (`:137-145`): free fields and the hut's own, deduplicated by
    /// position, taken ones first, nearest first.
    pub fn listed<'a>(&self, fields: &'a [Field], hut: [i32; 3]) -> Vec<&'a Field> {
        let mut kept: Vec<&Field> = Vec::new();
        for field in fields {
            if field.owner.is_none() || field.owner == Some(hut) {
                if !kept.iter().any(|seen| seen.at == field.at) {
                    kept.push(field);
                }
            }
        }
        kept.sort_by_key(|field| (field.owner.is_none(), field.distance));
        kept
    }

    /// `getOwnedFields()` (`:114-122`): the hut's own, deduplicated, same order.
    pub fn owned<'a>(&self, fields: &'a [Field], hut: [i32; 3]) -> Vec<&'a Field> {
        let mut kept: Vec<&Field> = Vec::new();
        for field in fields {
            if field.owner == Some(hut) && !kept.iter().any(|seen| seen.at == field.at) {
                kept.push(field);
            }
        }
        kept.sort_by_key(|field| (field.owner.is_none(), field.distance));
        kept
    }

    /// `canAssignField` (`:104-107`), **first half only**: is there a seat left?
    ///
    /// The second half is `canAssignFieldOverride`, which each view implements: for
    /// the plantation it is `crate::plantation_specific::field::may_assign` (a field
    /// count **and** a crop count), for the farmer it is nothing. The port keeps the
    /// two apart because they answer different questions at different moments — a
    /// candidate field is measured against the override *after* the seat test, which
    /// is Java's `&&` order and the only order that keeps the warning meaningful.
    pub fn has_room(&self, fields: &[Field], hut: [i32; 3]) -> bool {
        (self.owned(fields, hut).len() as i32) < self.max
    }

    /// `getFieldWarningTooltip(...) != null` (`:180-187`): the list is at its
    /// bound, so every row carries the warning — including the ones already owned.
    pub fn warns(&self, fields: &[Field], hut: [i32; 3]) -> bool {
        self.owned(fields, hut).len() as i32 >= self.max
    }
}

/// The graves and resting places of one graveyard, as its window holds them.
///
/// `graves` is the **live** list: `getGraves()` returns the field itself
/// (`GraveyardManagementModuleView.java:93-96`), and the window mutates it
/// (`cleanGraves`). `restingCitizen` is wrapped in
/// `Collections.unmodifiableList` (`:118-122`) — the two accessors of one class do
/// not treat their list the same way, and the port says so with one `&mut` and one
/// `&`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Graveyard {
    /// `graves`: one position per grave known to the window.
    pub graves: Vec<[i32; 3]>,
    /// `restingCitizen`: the names carved on them, in arrival order.
    pub resting: Vec<String>,
    /// `gravePlotPositions`: the plots the schematic declares (`:39-40`).
    pub plots: Vec<[i32; 3]>,
}

impl Graveyard {
    /// An empty graveyard, which is what a fresh view is before its first packet.
    pub fn new() -> Graveyard {
        Graveyard { graves: Vec::new(), resting: Vec::new(), plots: Vec::new() }
    }

    /// `getTotalGravePlotCount()` (`:129-132`): the plots the blueprint gives,
    /// whatever stands on them.
    pub fn total_plots(&self) -> usize {
        self.plots.len()
    }

    /// `getFilledGravePlotCount()` (`:139-150`): the plots holding a **named**
    /// grave block — `ModBlocks.blockNamedGrave`, not any grave. A nameless grave
    /// therefore leaves its plot counted as free.
    pub fn filled_plots(&self, is_named_grave: impl Fn([i32; 3]) -> bool) -> usize {
        self.plots.iter().filter(|at| is_named_grave(**at)).count()
    }

    /// `cleanGraves()` (`:101-111`): drop every position whose block entity is not
    /// a grave, and answer what was dropped.
    ///
    /// Java walks a **copy** (`new ArrayList<>(graves)`) while removing from the
    /// list, which is the only way to remove during a walk in Java; the port walks
    /// the slice and keeps the survivors, which is the same set.
    pub fn clean(&mut self, holds_grave: impl Fn([i32; 3]) -> bool) -> Vec<[i32; 3]> {
        let before = self.graves.clone();
        self.graves.retain(|at| holds_grave(*at));
        before
            .into_iter()
            .filter(|at| !self.graves.contains(at))
            .collect()
    }

    /// `getRestingCitizen()` (`:118-122`): read-only, as Java's unmodifiable view.
    pub fn resting(&self) -> &[String] {
        &self.resting
    }

    /// `getGraves()` (`:93-96`): the live list, mutable, as Java hands it out.
    pub fn graves_mut(&mut self) -> &mut Vec<[i32; 3]> {
        &mut self.graves
    }
}

impl Default for Graveyard {
    fn default() -> Graveyard {
        Graveyard::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HUT: [i32; 3] = [0, 70, 0];
    const OTHER: [i32; 3] = [60, 70, 0];

    fn field(at: i32, owner: Option<[i32; 3]>, distance: i64) -> Field {
        Field { at: [at, 70, 0], owner, distance }
    }

    #[test]
    fn a_filter_list_keeps_the_duplicates_the_window_shows() {
        // `List.add`, twice (`ItemListModuleView.java:75`).
        let mut list = FilterList::new(Family::Items, "itemlist_fuel", false);
        list.add("minecraft:coal");
        list.add("minecraft:coal");
        assert_eq!(list.size(), 2, "a List, not a set");
        assert!(list.allowed("minecraft:coal"));
        assert!(!list.allowed("minecraft:charcoal"));
        // `List.remove(Object)`: the first one goes, the second stays.
        assert!(list.remove("minecraft:coal"));
        assert_eq!(list.size(), 1);
        assert!(list.allowed("minecraft:coal"));
        assert!(list.remove("minecraft:coal"));
        assert!(!list.remove("minecraft:coal"), "an empty list refuses to remove");
        assert_eq!(list.size(), 0);
    }

    #[test]
    fn the_inverted_flag_is_carried_and_never_read_by_the_list() {
        // `ItemListModuleView.java:109-113` and `:78-82`: the flag is a field, and
        // `isAllowedItem` is a bare `contains`.
        let mut inverted = FilterList::new(Family::Items, "itemlist_flower", true);
        inverted.add("minecraft:poppy");
        assert!(inverted.allowed("minecraft:poppy"), "inverted still contains it");
        assert!(!inverted.allowed("minecraft:dandelion"));
        assert!(inverted.inverted);
        let plain = FilterList::new(Family::Items, "itemlist_ore", false);
        assert!(!plain.inverted);
    }

    #[test]
    fn the_two_lists_do_not_clear_the_same_way() {
        // `ItemListModuleView.java:115-120` against `EntityListModuleView.java:98-99`.
        let mut items = FilterList::new(Family::Items, "itemlist_compostable", false);
        items.add("minecraft:wheat_seeds");
        assert_eq!(items.clear(), Clear::RequestsReset);
        assert_eq!(items.size(), 0);

        let mut entities = FilterList::new(Family::Entities, "entitylist", false);
        entities.add("minecraft:zombie");
        assert_eq!(entities.clear(), Clear::LocalOnly);
        assert_eq!(entities.size(), 0);
    }

    #[test]
    fn the_field_list_only_shows_free_fields_and_its_own_taken_ones() {
        // `FieldsModuleView.java:137-145`.
        let fields = vec![
            field(1, None, 40),
            field(2, Some(OTHER), 5),
            field(3, Some(HUT), 90),
            field(4, None, 10),
        ];
        let view = Fields { max: 4, manual: true };
        let listed = view.listed(&fields, HUT);
        // Taken-by-this-hut first (Java's comparator puts every taken field first),
        // then the free ones by distance; the other hut's field is not shown.
        assert_eq!(
            listed.iter().map(|field| field.at[0]).collect::<Vec<i32>>(),
            vec![3, 4, 1]
        );
        assert!(view.manual);
    }

    #[test]
    fn a_field_listed_twice_is_shown_once() {
        // `.distinct()` on the stream (`:119`, `:142`).
        let fields = vec![field(7, None, 3), field(7, None, 3)];
        let view = Fields { max: 1, manual: false };
        assert_eq!(view.listed(&fields, HUT).len(), 1);
    }

    #[test]
    fn the_seat_test_and_the_warning_meet_at_the_same_field() {
        // `canAssignField` (`:104-107`) against `getFieldWarningTooltip` (`:180-187`).
        let view = Fields { max: 2, manual: false };
        let none: Vec<Field> = Vec::new();
        assert!(view.has_room(&none, HUT));
        assert!(!view.warns(&none, HUT));
        let one = vec![field(1, Some(HUT), 1)];
        assert!(view.has_room(&one, HUT));
        assert!(!view.warns(&one, HUT), "one of two is not a warning");
        // `getOwnedFields()` keeps the hut's own only — `buildingView.getID().equals(
        // field.getBuildingId())` (`FieldsModuleView.java:114-122`) — so the bound is
        // reached by two **owned** fields, and a free field is not a seat taken.
        let two = vec![field(1, Some(HUT), 1), field(2, Some(HUT), 2)];
        assert!(!view.has_room(&two, HUT), "the second owned field is the last seat");
        assert!(
            view.warns(&two, HUT),
            "at the bound, every row carries the warning — free or not"
        );
        let one_owned_and_one_free = vec![field(1, Some(HUT), 1), field(9, None, 9)];
        assert!(
            view.has_room(&one_owned_and_one_free, HUT),
            "a free field is not owned, so it takes no seat"
        );
        assert!(!view.warns(&one_owned_and_one_free, HUT));
        // A field another hut owns is neither a seat here nor counted.
        let one_owned_one_foreign = vec![field(1, Some(HUT), 1), field(8, Some(OTHER), 8)];
        assert!(view.has_room(&one_owned_one_foreign, HUT));
    }

    #[test]
    fn a_max_of_zero_has_no_room_and_warns_immediately() {
        // A level-0 hut carries `maxFieldCount = 0`, and the two answers are
        // `false` and `true` from the first moment.
        let view = Fields { max: 0, manual: false };
        let none: Vec<Field> = Vec::new();
        assert!(!view.has_room(&none, HUT));
        assert!(view.warns(&none, HUT));
    }

    #[test]
    fn the_grave_plot_count_is_the_blueprint_and_the_fill_is_the_named_grave() {
        // `:129-132` and `:139-150`.
        let mut yard = Graveyard::new();
        yard.plots = vec![[1, 60, 1], [2, 60, 1], [3, 60, 1]];
        assert_eq!(yard.total_plots(), 3);
        assert_eq!(yard.filled_plots(|_| false), 0);
        assert_eq!(yard.filled_plots(|at| at[0] == 2), 1);
        assert_eq!(yard.filled_plots(|at| at[0] != 2), 2);
    }

    #[test]
    fn cleaning_answers_what_it_dropped_and_keeps_the_order() {
        // `:101-111`.
        let mut yard = Graveyard::new();
        yard.graves = vec![[1, 60, 1], [2, 60, 1], [3, 60, 1]];
        let removed = yard.clean(|at| at[0] != 2);
        assert_eq!(removed, vec![[2, 60, 1]]);
        assert_eq!(yard.graves, vec![[1, 60, 1], [3, 60, 1]]);
        assert!(yard.clean(|_| true).is_empty(), "nothing left to drop");
    }

    #[test]
    fn the_graves_list_is_live_and_the_resting_names_are_not() {
        // `:93-96` hands out the field, `:118-122` an unmodifiable view.
        let mut yard = Graveyard::new();
        yard.resting = vec!["Jim".to_owned()];
        assert_eq!(yard.resting().len(), 1);
        assert_eq!(yard.resting()[0], "Jim");
        yard.graves_mut().push([4, 60, 4]);
        assert_eq!(yard.graves, vec![[4, 60, 4]]);
    }
}
