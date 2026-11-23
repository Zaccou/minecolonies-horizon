//! Un tag, pas un objet : « huit planches, n'importe lesquelles ».
//!
//! Java : `RequestTag.java` (269 lignes).
//!
//! # Ce que la demande nomme
//!
//! Pas un objet mais un **tag d'objets** (`TagKey<Item>`, `:41`), et la résolution
//! est une appartenance : `stack.is(theTag)` (`:107`). C'est le seul demandable de
//! ce dossier dont la réponse dépend d'une donnée du monde qui n'est pas dans le
//! fichier de sauvegarde — un tag est fourni par le pack de données, donc il peut
//! ne pas exister.
//!
//! # Ce que la source fait d'un identifiant illisible
//!
//! `deserialize` (`:249-262`) construit `new ResourceLocation(compound.getString(NBT_TAG))`
//! (`:251`). Sur un caractère hors du jeu autorisé (un `#`, un espace, une
//! majuscule), ce constructeur **lève**, et la lecture échoue au milieu du
//! chargement du gestionnaire de requêtes. [`ItemTag::parse`] refuse à la
//! construction, avec le texte fautif ([`Refusal::UnparsableTag`]) : un refus nommé
//! vaut mieux qu'une colonie qui ne se charge pas.
//!
//! # Le seul des sept dont l'égalité compare le compte
//!
//! `RequestTag.equals` (`:174-189`) compare `count`, `minCount`, le tag et le
//! résultat — les quatre. C'est donc l'inverse de `Stack` (`:349-381`) et de
//! `StackList` (`:369-410`), qui les oublient. Deux demandes de tag de 8 et de 64
//! sont bien deux demandables différents ; [`Self::same_request_as`] le dit.

use super::{Amount, Facts, Kind, Refusal};
use crate::crafting::ItemId;
use crate::inventory::ItemName;

/// Un identifiant de tag : `namespace:path`, sans le `#`.
///
/// Le `#` est la syntaxe de la commande, pas celle du tag : `serialize` écrit
/// `getTag().location().toString()` (`:209`) et ce n'est donc jamais là. Un tag
/// écrit `#minecraft:logs` est refusé par le jeu de caractères d'`Identifier`
/// (`horizon-core/src/identifier.rs:26-29` : minuscules, chiffres, `_`, `.`, `-`,
/// et `/` dans le chemin), ce qui est exactement la règle de `ResourceLocation`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ItemTag(ItemName);

impl ItemTag {
    /// Un tag depuis son identifiant sauvegardé (`:209`, `:251`).
    pub fn parse(text: &str) -> Result<Self, Refusal> {
        ItemName::new(text)
            .map(Self)
            .ok_or_else(|| Refusal::UnparsableTag { text: text.to_owned() })
    }

    /// L'identifiant tel qu'il s'écrit, `minecraft:logs`.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl std::fmt::Display for ItemTag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0.as_str())
    }
}

/// Une demande par tag — `RequestTag.java:23-96`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestTag {
    tag: ItemTag,
    amount: Amount,
    result: Option<ItemId>,
}

impl RequestTag {
    /// `new RequestTag(tag, count)` (`:65-68`) : le minimum vaut le total.
    pub fn new(tag: ItemTag, count: u32) -> Result<Self, Refusal> {
        Self::with_count(tag, count, count)
    }

    /// `new RequestTag(tag, count, minCount)` (`:77-80`).
    pub fn with_count(tag: ItemTag, count: u32, min_count: u32) -> Result<Self, Refusal> {
        Ok(Self {
            tag,
            amount: Amount::new(Kind::RequestTag, count, min_count)?,
            result: None,
        })
    }

    /// `getTag()` (`:144-148`).
    pub fn tag(&self) -> &ItemTag {
        &self.tag
    }

    pub fn amount(&self) -> Amount {
        self.amount
    }

    /// `getCount()` (`:115-119`).
    pub fn count(&self) -> u32 {
        self.amount.count()
    }

    /// `getMinimumCount()` (`:126-130`).
    pub fn min_count(&self) -> u32 {
        self.amount.min_count()
    }

    /// `getResult()` (`:137-142`) / `setResult` (`:155-159`).
    pub fn result(&self) -> Option<&ItemId> {
        self.result.as_ref()
    }

    pub fn set_result(&mut self, item: ItemId) {
        self.result = Some(item);
    }

    /// `matches()` (`:104-108`) : `stack.is(theTag)`, c'est-à-dire l'appartenance
    /// de l'objet au tag — la question `in_tag` de `crafting::Facts`, posée avec
    /// l'identifiant du tag sans son `#`.
    pub fn matches<F: Facts + ?Sized>(&self, item: &ItemId, facts: &F) -> bool {
        facts.in_tag(self.tag.as_str(), item)
    }

    /// `copyWithCount` (`:167-171`) : le tag et le résultat sont repassés, le
    /// minimum l'est aussi — et c'est là que la source se contredit, puisque
    /// `:170` le recopie sans le borner alors que `Stack.java:177` le borne. Une
    /// seule règle ici : [`Amount::with_count`].
    pub fn copy_with_count(&self, count: u32) -> Result<Self, Refusal> {
        Ok(Self {
            tag: self.tag.clone(),
            amount: self.amount.with_count(Kind::RequestTag, count)?,
            result: self.result.clone(),
        })
    }

    /// `equals` (`:174-189`) : les quatre champs, compte compris. Le seul des sept
    /// à être complet.
    pub fn same_request_as(&self, other: &RequestTag) -> bool {
        self.count() == other.count()
            && self.min_count() == other.min_count()
            && self.tag == other.tag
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

    /// Un monde où les planches sont dans `minecraft:planks` et rien d'autre.
    struct Planks;

    impl crate::crafting::Facts for Planks {
        fn in_tag(&self, tag: &str, item: &ItemId) -> bool {
            tag == "minecraft:planks" && item.name().as_str().ends_with("_planks")
        }
        fn food(&self, _item: &ItemId) -> Option<crate::crafting::Food> {
            None
        }
        fn crop(&self, _item: &ItemId) -> bool {
            false
        }
    }

    impl Facts for Planks {
        fn is_fuel(&self, _item: &ItemId) -> bool {
            false
        }
        fn smelting_result(&self, _item: &ItemId) -> Option<ItemId> {
            None
        }
        fn equipment_level(
            &self,
            _kind: crate::requestable_api::EquipmentKind,
            _item: &ItemId,
        ) -> Option<i32> {
            None
        }
        fn shares_tag(&self, _a: &ItemId, _b: &ItemId) -> bool {
            false
        }
        fn max_enchantment_level(&self, _item: &ItemId) -> i32 {
            0
        }
    }

    #[test]
    fn a_tag_id_is_namespaced_and_carries_no_hash() {
        let tag = ItemTag::parse("minecraft:planks").expect("a tag");
        assert_eq!(tag.as_str(), "minecraft:planks");
        // Un chemin nu prend `minecraft:`, comme tout identifiant du moteur.
        assert_eq!(ItemTag::parse("logs").expect("a tag").as_str(), "minecraft:logs");
    }

    #[test]
    fn a_hash_space_or_capital_is_refused_before_the_save_is_read() {
        // `RequestTag.java:251` laisse `new ResourceLocation(...)` lever.
        for bad in ["#minecraft:planks", "minecraft:planks two", "Minecraft:planks", ""] {
            assert_eq!(
                ItemTag::parse(bad),
                Err(Refusal::UnparsableTag { text: bad.to_owned() }),
                "{bad}"
            );
        }
    }

    #[test]
    fn matching_is_tag_membership() {
        let tag = RequestTag::new(ItemTag::parse("minecraft:planks").expect("a tag"), 8)
            .expect("a request");
        assert!(tag.matches(&id("minecraft:oak_planks"), &Planks));
        assert!(tag.matches(&id("minecraft:birch_planks"), &Planks));
        assert!(!tag.matches(&id("minecraft:oak_log"), &Planks));
        // Sans monde, aucun tag n'est chargé : rien ne répond.
        assert!(!tag.matches(&id("minecraft:oak_planks"), &NoFacts));
    }

    #[test]
    fn a_tag_request_asks_for_its_whole_count_by_default() {
        let tag = RequestTag::new(ItemTag::parse("minecraft:planks").expect("a tag"), 8)
            .expect("a request");
        assert_eq!(tag.count(), 8);
        assert_eq!(tag.min_count(), 8);
        let partial = RequestTag::with_count(ItemTag::parse("minecraft:planks").expect("a tag"), 8, 2)
            .expect("a request");
        assert_eq!(partial.min_count(), 2);
    }

    #[test]
    fn equality_is_the_one_of_the_seven_that_compares_the_count() {
        // `RequestTag.java:185-188`.
        let small = RequestTag::new(ItemTag::parse("minecraft:planks").expect("a tag"), 8)
            .expect("a request");
        let big = RequestTag::new(ItemTag::parse("minecraft:planks").expect("a tag"), 64)
            .expect("a request");
        assert!(!small.same_request_as(&big));
        let same = RequestTag::new(ItemTag::parse("minecraft:planks").expect("a tag"), 8)
            .expect("a request");
        assert!(small.same_request_as(&same));
        let other_tag = RequestTag::new(ItemTag::parse("minecraft:logs").expect("a tag"), 8)
            .expect("a request");
        assert!(!small.same_request_as(&other_tag));
    }

    #[test]
    fn a_copy_brings_the_minimum_down_with_the_total() {
        let tag = RequestTag::with_count(ItemTag::parse("minecraft:planks").expect("a tag"), 8, 3)
            .expect("a request");
        let half = tag.copy_with_count(2).expect("a copy");
        assert_eq!(half.count(), 2);
        assert_eq!(half.min_count(), 2);
        assert_eq!(
            tag.copy_with_count(0),
            Err(Refusal::EmptyQuantity { kind: Kind::RequestTag })
        );
    }

    #[test]
    fn the_chosen_item_is_part_of_the_identity() {
        let mut tag = RequestTag::new(ItemTag::parse("minecraft:planks").expect("a tag"), 8)
            .expect("a request");
        let before = tag.clone();
        tag.set_result(id("minecraft:oak_planks"));
        assert!(!before.same_request_as(&tag), "RequestTag.java:188 compares the result");
    }
}
