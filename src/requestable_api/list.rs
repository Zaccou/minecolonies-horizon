//! Une liste de candidats : n'importe lequel de ces objets, et un reliquat.
//!
//! Java : `StackList.java` (489 lignes).
//!
//! # Deux interfaces, donc deux propriétés
//!
//! `implements IConcreteDeliverable, INonExhaustiveDeliverable` (`:36`) : la liste
//! sait nommer ses objets (`getRequestedItems`, `:433-437`), donc un entrepôt la
//! cherche par objet au lieu de la balayer, et elle laisse un **reliquat** sur
//! l'étagère (`getLeftOver`, `:331-341`). Le reliquat n'est pas décoratif :
//! `AbstractWarehouseRequestResolver.java:180-214` soustrait `toKeep` de ce qu'il
//! peut livrer, et `:256-283` s'arrête de pomper quand l'étagère est à `keep`. Un
//! `leftOver` de 8 sur une demande de 16 veut dire « prends seize au-dessus des huit
//! que tu gardes ».
//!
//! # Trois drapeaux, dont un qui change la question
//!
//! `matchMeta` et `matchNBT` (`:65-70`) font ce qu'ils font pour une pile.
//! `matchOreDic` (`:75`) change la question : au lieu de « est-ce un de ces
//! objets ? », c'est « cet objet partage-t-il un tag avec un de ces objets ? »
//! (`:311-320`), donc « est-ce du bois ? » plutôt que « est-ce du chêne ? ».
//!
//! Le Java ne teste le tag que si `matchOreDic` est armé, **puis retombe** sur la
//! comparaison d'objets (`:322`) : un objet qui partage un tag répond, et un objet
//! identique répond aussi même s'il n'est dans aucun tag. Les deux portes sont donc
//! bien un `||`, et `:318` (`return true` au premier partage) est la première.
//!
//! # Une liste vide est immortelle
//!
//! `tagToStacks` (`:465-488`) rend `List.of()` quand le registre ne connaît pas le
//! tag (`:472-475`), et rien ne le signale : `matches` rend alors `false` pour tout
//! objet, la requête ne se résout jamais, et le joueur voit « Stack List » sans
//! rien derrière. [`StackList::new`] refuse la liste vide à la construction
//! ([`Refusal::NoCandidates`]).
//!
//! # L'égalité oublie quatre champs
//!
//! `equals` (`:369-410`) compare les trois drapeaux, l'appartenance des piles dans
//! les deux sens et le résultat — mais **ni `count`, ni `minCount`, ni `leftOver`,
//! ni `description`**. Une demande de 8 échelles et une de 64 sont donc le même
//! demandable, donc la même clé dans la carte du gestionnaire.
//! [`StackList::same_request_as`] nomme cette relation au lieu de la laisser
//! déduire d'un `equals` qui ment.

use super::{Amount, Facts, Kind, Refusal};
use crate::crafting::ItemId;

/// La clé `lang` qu'un `StackList` porte quand son auteur n'en a pas donné —
/// `RequestSystemTranslationConstants.java:37`, lue par défaut à la désérialisation
/// (`StackList.java:239`).
pub const DEFAULT_DESCRIPTION: &str = "com.minecolonies.coremod.request.stacklist";

/// Une liste de candidats — `StackList.java:36-182`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StackList {
    stacks: Vec<ItemId>,
    description: String,
    amount: Amount,
    match_meta: bool,
    match_nbt: bool,
    match_ore_dic: bool,
    left_over: u32,
    result: Option<ItemId>,
}

impl StackList {
    /// `new StackList(stacks, description, count)` (`:110-113`) : le minimum vaut
    /// le total, les deux comparaisons d'objets sont armées, l'`oreDic` non, et le
    /// reliquat est nul (`:125`).
    pub fn new(
        stacks: Vec<ItemId>,
        description: impl Into<String>,
        count: u32,
    ) -> Result<Self, Refusal> {
        Self::with_counts(stacks, description, count, count, 0)
    }

    /// `new StackList(stacks, description, count, minCount, leftOver)` (`:137-140`).
    pub fn with_counts(
        stacks: Vec<ItemId>,
        description: impl Into<String>,
        count: u32,
        min_count: u32,
        left_over: u32,
    ) -> Result<Self, Refusal> {
        Self::flagged(
            stacks,
            description,
            Amount::new(Kind::StackList, count, min_count)?,
            true,
            true,
            false,
            left_over,
        )
    }

    /// Le constructeur complet (`:155-182`), drapeau par drapeau.
    ///
    /// Deux différences avec le Java, et les deux sont des refus :
    ///
    /// - une liste **vide** est refusée : Java la construit, et elle ne se résout
    ///   jamais (`:472-475`, puis `:322`) ;
    /// - le reliquat est un `u32`, donc négatif impossible : les deux seuls lecteurs
    ///   testent `> 0` (`AbstractWarehouseRequestResolver.java:180-183`, `:258`) et
    ///   un négatif n'y change rien, ce qui en fait un champ que personne ne lit.
    ///
    /// Ce qui n'est **pas** refusé : une description vide. Java la remplace par
    /// [`DEFAULT_DESCRIPTION`] à la **lecture** (`:239`), pas à la construction, et
    /// [`Self::description`] garde cette asymétrie.
    pub fn flagged(
        stacks: Vec<ItemId>,
        description: impl Into<String>,
        amount: Amount,
        match_meta: bool,
        match_nbt: bool,
        match_ore_dic: bool,
        left_over: u32,
    ) -> Result<Self, Refusal> {
        if stacks.is_empty() {
            return Err(Refusal::NoCandidates { kind: Kind::StackList });
        }
        Ok(Self {
            stacks,
            description: description.into(),
            amount,
            match_meta,
            match_nbt,
            match_ore_dic,
            left_over,
            result: None,
        })
    }

    /// `getStacks()` (`:343-347`).
    pub fn stacks(&self) -> Vec<&ItemId> {
        self.stacks.iter().collect()
    }

    /// `getDescription()` (`:428-431`) : une clé `lang`, pas une phrase. Celle que
    /// le fichier a écrite, ou [`DEFAULT_DESCRIPTION`] si elle est vide — la règle
    /// de `:239`, appliquée au même endroit qu'elle.
    pub fn description(&self) -> &str {
        if self.description.is_empty() {
            DEFAULT_DESCRIPTION
        } else {
            &self.description
        }
    }

    pub fn amount(&self) -> Amount {
        self.amount
    }

    /// `getCount()` (`:331-335`).
    pub fn count(&self) -> u32 {
        self.amount.count()
    }

    /// `getMinimumCount()` (`:325-329`).
    pub fn min_count(&self) -> u32 {
        self.amount.min_count()
    }

    /// `getLeftOver()` (`:337-341`).
    pub fn left_over(&self) -> u32 {
        self.left_over
    }

    pub fn match_meta(&self) -> bool {
        self.match_meta
    }

    pub fn match_nbt(&self) -> bool {
        self.match_nbt
    }

    pub fn match_ore_dic(&self) -> bool {
        self.match_ore_dic
    }

    /// `getResult()` (`:361-366`) / `setResult` (`:349-353`).
    pub fn result(&self) -> Option<&ItemId> {
        self.result.as_ref()
    }

    pub fn set_result(&mut self, item: ItemId) {
        self.result = Some(item);
    }

    /// `matches()` (`:308-323`).
    ///
    /// Deux portes, dans l'ordre du Java : le partage de tag quand l'`oreDic` est
    /// armé (`:311-320`, un `return true` au premier partage), puis
    /// l'appartenance à la liste (`:322`, `compareItemStackListIgnoreStackSize`,
    /// qui ignore les comptes et compare le NBT si `match_nbt`).
    pub fn matches<F: Facts + ?Sized>(&self, item: &ItemId, facts: &F) -> bool {
        if self.match_ore_dic && self.stacks.iter().any(|mine| facts.shares_tag(mine, item)) {
            return true;
        }
        self.stacks.iter().any(|mine| mine.same_item(item, !self.match_nbt))
    }

    /// `copyWithCount` (`:356-359`), qui repasse **tout** : les piles, les trois
    /// drapeaux, le résultat, la description, et le reliquat.
    ///
    /// Une différence assumée : le minimum suit le total au lieu d'être recopié tel
    /// quel. Java garde `minCount` (`:358`) et peut donc fabriquer une copie dont le
    /// minimum dépasse le total, c'est-à-dire une requête qui attend un objet que
    /// personne ne demandera (`BuildingRequestResolver.java:93` compare au minimum).
    pub fn copy_with_count(&self, count: u32) -> Result<Self, Refusal> {
        Ok(Self {
            stacks: self.stacks.clone(),
            description: self.description.clone(),
            amount: self.amount.with_count(Kind::StackList, count)?,
            match_meta: self.match_meta,
            match_nbt: self.match_nbt,
            match_ore_dic: self.match_ore_dic,
            left_over: self.left_over,
            result: self.result.clone(),
        })
    }

    /// `equals` (`:369-410`), nommé : les drapeaux, les deux sens de
    /// l'appartenance, le résultat — et les quatre champs oubliés sont nommés ici
    /// pour qu'on ne les croie pas comparés.
    ///
    /// L'appartenance se lit dans les deux sens (`:395-408`), ce qui revient à
    /// comparer des **ensembles** : l'ordre et les doublons ne comptent pas.
    pub fn same_request_as(&self, other: &StackList) -> bool {
        self.match_meta == other.match_meta
            && self.match_nbt == other.match_nbt
            && self.match_ore_dic == other.match_ore_dic
            && self.result == other.result
            && self
                .stacks
                .iter()
                .all(|mine| other.stacks.iter().any(|theirs| theirs.same_item(mine, false)))
            && other
                .stacks
                .iter()
                .all(|theirs| self.stacks.iter().any(|mine| mine.same_item(theirs, false)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> ItemId {
        ItemId::parse("item", text).expect("a name")
    }

    /// Un monde où deux objets partagent le tag `minecraft:logs`.
    struct Forest;

    impl crate::crafting::Facts for Forest {
        fn in_tag(&self, tag: &str, item: &ItemId) -> bool {
            tag == "minecraft:logs" && item.name().as_str().ends_with("_log")
        }
        fn food(&self, _item: &ItemId) -> Option<crate::crafting::Food> {
            None
        }
        fn crop(&self, _item: &ItemId) -> bool {
            false
        }
    }

    impl Facts for Forest {
        fn is_fuel(&self, _item: &ItemId) -> bool {
            false
        }
        fn smelting_result(&self, _item: &ItemId) -> Option<ItemId> {
            None
        }
        fn equipment_level(&self, _kind: super::super::EquipmentKind, _item: &ItemId) -> Option<i32> {
            None
        }
        fn shares_tag(&self, a: &ItemId, b: &ItemId) -> bool {
            // `Collections.disjoint(a.getTags(), b.getTags())`, nié (`:315`).
            let a_log = a.name().as_str().ends_with("_log");
            let b_log = b.name().as_str().ends_with("_log");
            a_log && b_log
        }
        fn max_enchantment_level(&self, _item: &ItemId) -> i32 {
            0
        }
    }

    #[test]
    fn the_short_constructor_wants_everything_and_keeps_nothing() {
        let list = StackList::new(
            vec![id("minecraft:oak_log"), id("minecraft:birch_log")],
            "com.example.logs",
            8,
        )
        .expect("a list");
        assert_eq!(list.count(), 8);
        assert_eq!(list.min_count(), 8);
        assert_eq!(list.left_over(), 0);
        assert!(list.match_meta() && list.match_nbt());
        assert!(!list.match_ore_dic(), "StackList.java:125 arms oreDic last");
        assert_eq!(list.description(), "com.example.logs");
    }

    #[test]
    fn an_empty_list_is_refused_because_it_would_never_resolve() {
        // `StackList.java:472-475` fabrique exactement ça depuis un tag inconnu.
        assert_eq!(
            StackList::new(Vec::new(), "com.example.logs", 8),
            Err(Refusal::NoCandidates { kind: Kind::StackList })
        );
    }

    #[test]
    fn an_empty_description_falls_back_to_the_one_lang_key_the_java_uses() {
        // `:239` : `compound.contains(TAG_DESCRIPTION) ? … : REQUEST_SYSTEM_STACK_LIST`.
        let list = StackList::new(vec![id("minecraft:ladder")], "", 4).expect("a list");
        assert_eq!(list.description(), DEFAULT_DESCRIPTION);
        assert_eq!(DEFAULT_DESCRIPTION, "com.minecolonies.coremod.request.stacklist");
    }

    #[test]
    fn matching_is_membership_and_honours_the_nbt_flag() {
        let plain = id("minecraft:oak_log");
        let with_nbt = id("minecraft:oak_log{Damage:3}");
        let list = StackList::new(vec![plain.clone(), id("minecraft:ladder")], "k", 8)
            .expect("a list");
        assert!(list.matches(&plain, &Forest));
        assert!(!list.matches(&with_nbt, &Forest), "match_nbt is armed by :125");
        assert!(!list.matches(&id("minecraft:dirt"), &Forest));
    }

    #[test]
    fn the_ore_dictionary_branch_answers_by_shared_tag() {
        // `:311-320` : un tag partagé suffit, l'objet lui-même peut différer.
        let list = StackList::flagged(
            vec![id("minecraft:oak_log")],
            "k",
            Amount::all(Kind::StackList, 8).expect("a count"),
            true,
            true,
            true,
            0,
        )
        .expect("a list");
        assert!(list.matches(&id("minecraft:spruce_log"), &Forest));
        assert!(!list.matches(&id("minecraft:dirt"), &Forest));
        // Le même sans l'oreDic : seul l'objet nommé répond (`:322`).
        let exact = StackList::new(vec![id("minecraft:oak_log")], "k", 8).expect("a list");
        assert!(!exact.matches(&id("minecraft:spruce_log"), &Forest));
    }

    #[test]
    fn a_copy_keeps_the_stock_and_the_floor_follows_the_total() {
        let list = StackList::with_counts(vec![id("minecraft:ladder")], "k", 16, 4, 8)
            .expect("a list");
        let half = list.copy_with_count(8).expect("a copy");
        assert_eq!(half.count(), 8);
        assert_eq!(half.min_count(), 4, "the floor stays under the new total");
        assert_eq!(half.left_over(), 8, "StackList.java:358 keeps it");
        let tiny = list.copy_with_count(2).expect("a copy");
        assert_eq!(tiny.min_count(), 2, "and comes down when it must");
    }

    #[test]
    fn equality_ignores_the_four_fields_the_java_forgets() {
        // `:369-410` : ni count, ni minCount, ni leftOver, ni description.
        let eight = StackList::with_counts(vec![id("minecraft:ladder")], "a", 8, 8, 0)
            .expect("a list");
        let sixty_four = StackList::with_counts(vec![id("minecraft:ladder")], "b", 64, 1, 9)
            .expect("a list");
        assert!(eight.same_request_as(&sixty_four));
        assert_ne!(eight, sixty_four, "the value still knows what it asks");
    }

    #[test]
    fn equality_compares_the_sets_whatever_the_order_and_the_duplicates() {
        let a = StackList::new(vec![id("minecraft:oak_log"), id("minecraft:ladder")], "k", 8)
            .expect("a list");
        let b = StackList::new(
            vec![id("minecraft:ladder"), id("minecraft:oak_log"), id("minecraft:ladder")],
            "k",
            8,
        )
        .expect("a list");
        assert!(a.same_request_as(&b), "membership both ways is set equality");
        let c = StackList::new(vec![id("minecraft:oak_log"), id("minecraft:dirt")], "k", 8)
            .expect("a list");
        assert!(!a.same_request_as(&c));
    }

    #[test]
    fn a_list_names_every_object_it_accepts() {
        // `IConcreteDeliverable.getRequestedItems` (`:433-437`) : c'est ce qui
        // permet à l'entrepôt de chercher par objet au lieu de balayer.
        let list = StackList::new(
            vec![id("minecraft:oak_log"), id("minecraft:birch_log")],
            "k",
            8,
        )
        .expect("a list");
        let items = list.stacks();
        assert_eq!(items.len(), 2);
        assert_eq!(items[1].name().as_str(), "minecraft:birch_log");
    }
}
