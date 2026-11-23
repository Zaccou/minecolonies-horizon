//! Une pile : un objet précis, un total, un plancher, et deux comparaisons.
//!
//! Java : `Stack.java` (416 lignes) et `MinimumStack.java` (166).
//!
//! # Deux drapeaux qui décident de ce qui répond
//!
//! `matchDamage` et `matchNBT` (`Stack.java:47-52`) ne sont pas une politesse :
//! ils décident si une pile du monde répond à la demande
//! (`compareItemStacksIgnoreStackSize(getStack(), stack, matchDamage, matchNBT)`,
//! `:291`). Une demande de « une pioche » sans NBT accepte une pioche enchantée ;
//! la même avec `matchNBT` la refuse.
//!
//! **Un des deux n'a rien à comparer dans ce port.** 26.3 n'a plus de valeur de
//! dégâts : la durabilité est le composant `minecraft:damage`, et l'identité d'un
//! objet ici est un nom plus un suffixe SNBT (`crafting::ItemId`,
//! `ingredient.rs:44-93`). Le drapeau est gardé — il est écrit par un fichier
//! (`Stack.java:192`), il entre dans `equals` (`:363-366`) et les appelants le
//! lisent (`WarehouseConcreteRequestResolver.java:42-49` en déduit ses deux
//! `ignore*`) — mais il ne décide rien de plus que `match_nbt` ici : la durabilité
//! d'un objet voyage dans le suffixe SNBT. `crafting/MANQUANT.md` §1 est le même
//! constat pour `ItemStorage.shouldIgnoreDamageValue`.
//!
//! # Le compte de la pile et le compte de la demande
//!
//! `Stack.java:167-170` avertit quand les deux diffèrent, puis **ignore celui de
//! la pile** : `theStack = stack.copyWithCount(1)` (`:172`). La structure du port
//! rend l'avertissement impossible à oublier : [`Stack`] porte un `ItemId`, qui
//! n'a pas de compte. Le total et le plancher sont [`Amount`], et c'est le seul
//! endroit où un compte existe.

use super::{Amount, Facts, Kind, Refusal};
use crate::crafting::ItemId;

/// Une pile demandée — `Stack`, ou `MinimumStack` quand [`Stack::kind`] le dit.
///
/// `MinimumStack` n'ajoute rien (`MinimumStack.java:20-166` : ses constructeurs
/// délèguent, sa désérialisation passe par le parent, `equals` ajoute un
/// `instanceof`) : c'est le même enregistrement avec une autre classe, donc le
/// même type avec un drapeau.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stack {
    kind: Kind,
    item: ItemId,
    amount: Amount,
    match_damage: bool,
    match_nbt: bool,
    can_be_resolved_by_building: bool,
    result: Option<ItemId>,
}

impl Stack {
    /// `new Stack(stack)` (`:77-80`) puis `this(stack, true)` (`:88-91`) : tout le
    /// compte, les deux comparaisons armées, et le bâtiment peut se servir.
    pub fn new(item: ItemId, count: u32) -> Result<Self, Refusal> {
        Self::with_count(Kind::Stack, item, count, count)
    }

    /// `new MinimumStack(stack)` (`MinimumStack.java:33-47`) : les mêmes règles,
    /// l'autre classe.
    pub fn minimum(item: ItemId, count: u32) -> Result<Self, Refusal> {
        Self::with_count(Kind::MinimumStack, item, count, count)
    }

    /// `new Stack(stack, count, minCount)` (`:101-104`).
    pub fn with_count(
        kind: Kind,
        item: ItemId,
        count: u32,
        min_count: u32,
    ) -> Result<Self, Refusal> {
        Self::flagged(kind, item, Amount::new(kind, count, min_count)?, true, true, true)
    }

    /// Le constructeur central (`:160-179`), drapeau par drapeau.
    ///
    /// `match_dimension` n'existe pas : Java ne compare que les dégâts et le NBT
    /// (`:291`).
    pub fn flagged(
        kind: Kind,
        item: ItemId,
        amount: Amount,
        match_damage: bool,
        match_nbt: bool,
        can_be_resolved_by_building: bool,
    ) -> Result<Self, Refusal> {
        if kind != Kind::Stack && kind != Kind::MinimumStack {
            // Ce constructeur est celui des deux classes de ce fichier ; les
            // autres types ont le leur. Refuser plutôt que de fabriquer un
            // `Kind::Food` dans une structure de pile.
            return Err(Refusal::FixedQuantity { kind, asked: amount.count() });
        }
        Ok(Self {
            kind,
            item,
            amount,
            match_damage,
            match_nbt,
            can_be_resolved_by_building,
            result: None,
        })
    }

    /// `Stack` ou `MinimumStack` — la seule différence observable entre les deux
    /// classes (`MinimumStack.java:161-165` contre `Stack.java:411-415`).
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// `getStack()` (`:306-310`).
    pub fn item(&self) -> &ItemId {
        &self.item
    }

    pub fn amount(&self) -> Amount {
        self.amount
    }

    /// `getCount()` (`:294-298`).
    pub fn count(&self) -> u32 {
        self.amount.count()
    }

    /// `getMinimumCount()` (`:300-304`).
    pub fn min_count(&self) -> u32 {
        self.amount.min_count()
    }

    /// `matchDamage()` (`:330-334`).
    pub fn match_damage(&self) -> bool {
        self.match_damage
    }

    /// `matchNBT()` (`:321-325`).
    pub fn match_nbt(&self) -> bool {
        self.match_nbt
    }

    /// `canBeResolvedByBuilding()` (`:394-398`) et son setter (`:400-403`).
    pub fn can_be_resolved_by_building(&self) -> bool {
        self.can_be_resolved_by_building
    }

    pub fn set_can_be_resolved_by_building(&mut self, allowed: bool) {
        self.can_be_resolved_by_building = allowed;
    }

    /// `getResult()` (`:342-347`).
    pub fn result(&self) -> Option<&ItemId> {
        self.result.as_ref()
    }

    /// `setResult()` (`:312-316`).
    pub fn set_result(&mut self, item: ItemId) {
        self.result = Some(item);
    }

    /// `matches()` (`:288-292`) : le même objet, et le NBT comparé **seulement**
    /// si la demande le demande.
    ///
    /// `ItemId::same_item(other, ignore_nbt)` est exactement
    /// `compareItemStacksIgnoreStackSize(getStack(), stack, matchDamage, matchNBT)` :
    /// le nom d'abord, le suffixe SNBT si `match_nbt`. Le compte n'entre pas en
    /// jeu (`IgnoreStackSize`).
    pub fn matches<F: Facts + ?Sized>(&self, item: &ItemId, _facts: &F) -> bool {
        self.item.same_item(item, !self.match_nbt)
    }

    /// `copyWithCount` (`:336-340`), avec le drapeau que le Java perd.
    ///
    /// Java appelle le constructeur à six arguments (`:138-147`), qui passe `true`
    /// à `canBeResolvedByBuilding` (`:146`) : **la copie d'une pile que le
    /// bâtiment ne peut pas résoudre devient résoluble**. Le port repasse le
    /// drapeau, et le plancher suit le total comme `Amount::with_count` le
    /// décide.
    pub fn copy_with_count(&self, count: u32) -> Result<Self, Refusal> {
        Ok(Self {
            kind: self.kind,
            item: self.item.clone(),
            amount: self.amount.with_count(self.kind, count)?,
            match_damage: self.match_damage,
            match_nbt: self.match_nbt,
            can_be_resolved_by_building: self.can_be_resolved_by_building,
            // `:339` repasse `this.result` : le résultat choisi pour l'ancien
            // compte reste celui de la copie.
            result: self.result.clone(),
        })
    }

    /// `equals` (`:349-381`), nommé.
    ///
    /// Il compare les trois drapeaux, la pile et le résultat — et **ni `count`, ni
    /// `minCount`**. `MinimumStack.equals` (`:147-159`) ajoute un `instanceof`, ce
    /// qui rend la relation **asymétrique** en Java : `stack.equals(minimum)` est
    /// vrai et `minimum.equals(stack)` faux (`Stack.java:356` accepte un
    /// `MinimumStack`, `MinimumStack.java:154` non). Le port compare les classes des
    /// deux côtés : une clé de carte introuvable est un pire défaut que deux
    /// demandes fusionnées, et la fusion, elle, reste possible explicitement.
    pub fn same_request_as(&self, other: &Stack) -> bool {
        self.kind == other.kind
            && self.match_damage == other.match_damage
            && self.match_nbt == other.match_nbt
            && self.can_be_resolved_by_building == other.can_be_resolved_by_building
            && self.item == other.item
            && self.result == other.result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafting::NoFacts;

    fn id(text: &str) -> ItemId {
        ItemId::parse("item", text).expect("a name")
    }

    #[test]
    fn the_short_constructor_asks_for_the_whole_count() {
        let stack = Stack::new(id("minecraft:oak_planks"), 8).expect("a stack");
        assert_eq!(stack.count(), 8);
        assert_eq!(stack.min_count(), 8);
        assert_eq!(stack.kind(), Kind::Stack);
        assert!(stack.match_damage() && stack.match_nbt());
        assert!(stack.can_be_resolved_by_building());
        assert!(stack.result().is_none());
    }

    #[test]
    fn a_minimum_stack_is_the_same_record_with_another_class() {
        let plain = Stack::new(id("minecraft:cobblestone"), 4).expect("a stack");
        let minimum = Stack::minimum(id("minecraft:cobblestone"), 4).expect("a stack");
        assert_eq!(plain.count(), minimum.count());
        assert_ne!(plain.kind(), minimum.kind());
        // `MinimumStack.java:161-165` : la classe est la seule chose qui change,
        // et elle ne change pas la famille que lit un résolveur.
        assert_eq!(plain.kind().family(), minimum.kind().family());
        assert!(!plain.same_request_as(&minimum));
    }

    #[test]
    fn the_nbt_is_compared_only_when_the_request_arms_it() {
        let plain = id("minecraft:diamond_pickaxe");
        let enchanted = id("minecraft:diamond_pickaxe{Enchantments:[{lvl:3s,id:\"minecraft:efficiency\"}]}");
        let strict = Stack::new(plain.clone(), 1).expect("a stack");
        assert!(strict.matches(&plain, &NoFacts), "the same item answers");
        assert!(
            !strict.matches(&enchanted, &NoFacts),
            "matchNBT is armed by the short constructor (Stack.java:88-91)"
        );
        let loose = Stack::flagged(
            Kind::Stack,
            plain.clone(),
            Amount::all(Kind::Stack, 1).expect("a count"),
            true,
            false,
            true,
        )
        .expect("a stack");
        assert!(
            loose.matches(&enchanted, &NoFacts),
            "with matchNBT off any NBT answers (Stack.java:291)"
        );
        assert!(!loose.matches(&id("minecraft:iron_pickaxe"), &NoFacts));
    }

    #[test]
    fn a_copy_keeps_the_flag_the_java_loses() {
        // `Stack.java:337-340` appelle le constructeur à six arguments, qui remet
        // `canBeResolvedByBuilding` à `true` (`:146`).
        let mut stack = Stack::new(id("minecraft:bread"), 4).expect("a stack");
        stack.set_can_be_resolved_by_building(false);
        let copy = stack.copy_with_count(2).expect("a copy");
        assert_eq!(copy.count(), 2);
        assert!(
            !copy.can_be_resolved_by_building(),
            "the copy must not become resolvable by the building"
        );
    }

    #[test]
    fn a_copy_brings_the_minimum_down_with_the_total() {
        let stack = Stack::with_count(Kind::Stack, id("minecraft:ladder"), 8, 3).expect("a stack");
        let half = stack.copy_with_count(2).expect("a copy");
        assert_eq!(half.count(), 2);
        assert_eq!(half.min_count(), 2);
        let more = stack.copy_with_count(16).expect("a copy");
        assert_eq!(more.min_count(), 3, "a bigger copy keeps the floor");
        assert_eq!(
            stack.copy_with_count(0),
            Err(Refusal::EmptyQuantity { kind: Kind::Stack })
        );
    }

    #[test]
    fn equality_ignores_the_count_as_the_java_does() {
        // `Stack.java:349-381` : trois drapeaux, la pile, le résultat.
        let eight = Stack::new(id("minecraft:ladder"), 8).expect("a stack");
        let sixty_four = Stack::new(id("minecraft:ladder"), 64).expect("a stack");
        assert!(eight.same_request_as(&sixty_four));
        assert_ne!(eight, sixty_four, "the value itself still knows its count");
    }

    #[test]
    fn equality_keeps_the_comparison_flags_and_the_result() {
        let base = Stack::new(id("minecraft:ladder"), 8).expect("a stack");
        let loose = Stack::flagged(
            Kind::Stack,
            id("minecraft:ladder"),
            Amount::all(Kind::Stack, 8).expect("a count"),
            true,
            false,
            true,
        )
        .expect("a stack");
        assert!(!base.same_request_as(&loose), "matchNBT is compared (:371-374)");
        let mut delivered = base.clone();
        delivered.set_result(id("minecraft:oak_planks"));
        assert!(!base.same_request_as(&delivered), "the result is compared (:380)");
    }

    #[test]
    fn this_constructor_only_builds_the_two_stack_classes() {
        assert_eq!(
            Stack::flagged(
                Kind::Food,
                id("minecraft:bread"),
                Amount::all(Kind::Food, 2).expect("a count"),
                true,
                true,
                true,
            ),
            Err(Refusal::FixedQuantity { kind: Kind::Food, asked: 2 })
        );
    }
}
