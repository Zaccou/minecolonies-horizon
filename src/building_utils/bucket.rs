//! `BuilderBucket` : les items qu'un builder emporte au chantier, et le nombre
//! de cases qu'ils y prennent.
//!
//! Java : `core/colony/buildings/utils/BuilderBucket.java`, **71 lignes**, une
//! classe de sac avec cinq méthodes et aucun calcul. Tout ce qui décide *quoi*
//! mettre dedans est dans `BuildingResourcesModule.addNeededResource`
//! (`:199-245`), et ce fichier n'en recopie rien — il fournit la seule
//! arithmétique que cette méthode demande, [`stacks_for`], et le champ qu'elle
//! écrit, [`Bucket::set_total_stacks`].
//!
//! # Deux pièges que le nom cache
//!
//! 1. **`addOrAdjustResource` n'additionne pas.** Elle appelle `put(key, qty)`
//!    (`:59`) : la quantité **remplace** celle qui était là. Le nom dit « ajuste »,
//!    le code écrase, et c'est bien ce que le module attend — il n'appelle cette
//!    méthode qu'après avoir calculé lui-même `currentQty + amount`
//!    (`BuildingResourcesModule.java:238`). Un port qui additionnerait
//!    compterait l'item deux fois.
//! 2. **`setTotalStacks` ne recalcule rien.** Le total est un compteur tenu par
//!    l'appelant, qui l'incrémente des différences de piles
//!    (`:239` : `last.getTotalStacks() + newStacks - currentStacks`). Ce sac le
//!    stocke et le rend ; il ne le déduit pas de sa propre table.
//!
//! # Ce que le port change, et pourquoi
//!
//! - **l'ordre de lecture est stable.** Java range dans un `HashMap` (`:14`), donc
//!   l'ordre de `getResourceMap()` change d'une JVM à l'autre : deux parties
//!   identiques peuvent demander les items dans deux ordres. [`Bucket::entries`]
//!   les rend triés par identifiant, ce qui ne change aucune décision et rend les
//!   tests possibles.
//! - **la clé est un couple, pas une chaîne concaténée.** Java fabrique
//!   `descriptionId + "-" + hashCodeDuTag` (`BuildingResourcesModule.java:205-206`)
//!   et le relit par `substring` nulle part : la chaîne n'est jamais décomposée. Le
//!   port réutilise [`NeedKey`], qui existe déjà dans `crate::ai_build` pour cette
//!   même clé et affiche exactement la chaîne de Java (`ai_build/materials.rs:60-102`).
//!   Aucune deuxième façon d'identifier un item n'est créée.

use std::collections::HashMap;

use crate::ai_build::NeedKey;

use super::Refusal;

/// Le nombre de cases d'inventaire qu'un montant occupe.
///
/// `(int) Math.ceil((double) amount / res.getMaxStackSize())`
/// (`BuildingResourcesModule.java:222`, et `:237-238` pour la variante). En entiers
/// c'est `(amount + max - 1) / max`, calculé en `i64` : `i32::MAX + 63` déborde un
/// `i32`, et un débordement ici rendrait un compte négatif.
///
/// Java calcule en `double` et caste : `max == 0` donne `Infinity`, que le cast
/// transforme en `Integer.MAX_VALUE` (`:222`) — une comparaison de plafond réussie
/// pour un sac impossible. Le port refuse, nommé.
pub fn stacks_for(amount: i32, max_stack_size: i32) -> Result<i32, Refusal> {
    if max_stack_size <= 0 {
        return Err(Refusal::NotAQuantity {
            value: max_stack_size,
            what: "max_stack_size",
        });
    }
    if amount < 0 {
        return Err(Refusal::NotAQuantity {
            value: amount,
            what: "amount",
        });
    }
    let amount = i64::from(amount);
    let max = i64::from(max_stack_size);
    // `cargo` renvoie ici un `i32` : le maximum possible est `i32::MAX` quand
    // `max` vaut 1, donc le cast ne tronque pas.
    Ok(((amount + max - 1) / max) as i32)
}

/// Un sac d'items pour un voyage du builder (`BuilderBucket.java:9-70`).
///
/// `total_stacks` est le nombre de cases du sac ; il plafonne à
/// `slots - 9` de l'inventaire du citoyen, neuf cases de barre rapide exclues
/// (`BuildingResourcesModule.java:223`, `:225`). Ce plafond est une règle du
/// module de ressources, pas du sac : il n'est pas vérifié ici.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bucket {
    /// `requiredResources` (`:14`).
    resources: HashMap<NeedKey, i32>,
    /// `totalStacks` (`:19`).
    total_stacks: i32,
}

impl Bucket {
    pub fn new() -> Bucket {
        Bucket::default()
    }

    /// Combien d'items différents sont dans ce sac.
    pub fn len(&self) -> usize {
        self.resources.len()
    }

    /// Le sac que Java rend `null` avant le premier build
    /// (`BuildingResourcesModule.java:175-181` : pas de sac tant que le progrès est
    /// nul ou en phase `CLEAR`).
    pub fn is_empty(&self) -> bool {
        self.resources.is_empty()
    }

    /// `getTotalStacks()` (`:36-39`).
    pub fn total_stacks(&self) -> i32 {
        self.total_stacks
    }

    /// `setTotalStacks(int)` (`:46-49`) — stocke, ne recalcule pas (voir l'en-tête).
    pub fn set_total_stacks(&mut self, total_stacks: i32) {
        self.total_stacks = total_stacks;
    }

    /// `getResourceMap().getOrDefault(key, 0)` (`BuildingResourcesModule.java:233`) :
    /// absent vaut zéro, comme dans le module.
    pub fn amount(&self, key: &NeedKey) -> i32 {
        self.resources.get(key).copied().unwrap_or(0)
    }

    /// Les entrées, triées par identifiant d'item.
    ///
    /// Java rend la `Map` vivante et modifiable (`:26-29`) ; le port rend une vue
    /// en lecture, et les deux écritures passent par [`Self::add_or_adjust`] et
    /// [`Self::remove`]. C'est le seul changement de forme, et il empêche un
    /// appelant de modifier le sac sans passer par sa règle.
    pub fn entries(&self) -> Vec<(&NeedKey, i32)> {
        let mut entries: Vec<(&NeedKey, i32)> = self.resources.iter().map(|(k, v)| (k, *v)).collect();
        entries.sort_by(|(a, _), (b, _)| {
            a.description_id
                .cmp(&b.description_id)
                .then(a.tag_hash.cmp(&b.tag_hash))
        });
        entries
    }

    /// `addOrAdjustResource(String, int)` (`:57-60`) : **`put`, donc remplace**.
    ///
    /// La quantité zéro est légale et laisse une entrée à zéro, comme Java ; c'est
    /// [`Self::remove`] qui retire l'entrée (`:67-70`), et le module ne retire
    /// qu'après avoir vu le montant tomber à zéro ou moins
    /// (`BuildingResourcesModule.java:255-275`).
    pub fn add_or_adjust(&mut self, key: NeedKey, qty: i32) {
        self.resources.insert(key, qty);
    }

    /// `removeResources(String)` (`:67-70`) : rend le montant retiré, ou `None` si
    /// l'item n'était pas là. Java rend `void` et son `Map.remove` rend la valeur,
    /// que personne ne lisait.
    pub fn remove(&mut self, key: &NeedKey) -> Option<i32> {
        self.resources.remove(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn oak() -> NeedKey {
        NeedKey::plain("minecraft:oak_planks")
    }

    fn stone() -> NeedKey {
        NeedKey::plain("minecraft:stone")
    }

    #[test]
    fn un_sac_neuf_ne_porte_rien_et_ne_compte_aucune_case() {
        let bucket = Bucket::new();
        assert!(bucket.is_empty());
        assert_eq!(bucket.len(), 0);
        assert_eq!(bucket.total_stacks(), 0);
        assert_eq!(bucket.entries(), Vec::new());
    }

    #[test]
    fn lire_un_item_absent_rend_zero() {
        // `getOrDefault(key, 0)`, BuildingResourcesModule.java:233.
        assert_eq!(Bucket::new().amount(&oak()), 0);
    }

    #[test]
    fn add_or_adjust_remplace_le_montant_au_lieu_de_l_additionner() {
        // `:59` est un `put`. Le module lui passe déjà `currentQty + amount`
        // (`:238`) : additionner ici doublerait le compte.
        let mut bucket = Bucket::new();
        bucket.add_or_adjust(oak(), 8);
        bucket.add_or_adjust(oak(), 3);
        assert_eq!(bucket.amount(&oak()), 3);
        assert_eq!(bucket.len(), 1);
    }

    #[test]
    fn add_or_adjust_accepte_le_zero_et_l_entree_reste() {
        let mut bucket = Bucket::new();
        bucket.add_or_adjust(oak(), 0);
        assert_eq!(bucket.amount(&oak()), 0);
        assert_eq!(bucket.len(), 1, "Java ne retire pas sur un put à zéro");
    }

    #[test]
    fn remove_rend_le_montant_et_ensuite_plus_rien() {
        let mut bucket = Bucket::new();
        bucket.add_or_adjust(oak(), 12);
        assert_eq!(bucket.remove(&oak()), Some(12));
        assert_eq!(bucket.remove(&oak()), None);
        assert!(bucket.is_empty());
    }

    #[test]
    fn set_total_stacks_stocke_sans_recalculer() {
        // `:46-49` : le compteur appartient à l'appelant.
        let mut bucket = Bucket::new();
        bucket.add_or_adjust(oak(), 640);
        bucket.set_total_stacks(10);
        assert_eq!(bucket.total_stacks(), 10);
        bucket.add_or_adjust(stone(), 64);
        assert_eq!(bucket.total_stacks(), 10, "aucun ajout ne le fait bouger");
        bucket.set_total_stacks(0);
        assert_eq!(bucket.total_stacks(), 0);
    }

    #[test]
    fn la_lecture_est_triee_et_ne_depend_pas_du_hash() {
        // Java : `HashMap` (`:14`), donc ordre non spécifié. Le port trie.
        let mut bucket = Bucket::new();
        bucket.add_or_adjust(stone(), 1);
        bucket.add_or_adjust(oak(), 2);
        let keys: Vec<&str> = bucket.entries().iter().map(|(k, _)| k.description_id.as_str()).collect();
        assert_eq!(keys, vec!["minecraft:oak_planks", "minecraft:stone"]);
        // Deux sacs remplis dans deux ordres différents se lisent pareil.
        let mut other = Bucket::new();
        other.add_or_adjust(oak(), 2);
        other.add_or_adjust(stone(), 1);
        assert_eq!(bucket.entries(), other.entries());
    }

    #[test]
    fn stacks_for_arrondit_vers_le_haut() {
        // `Math.ceil(amount / maxStackSize)`, BuildingResourcesModule.java:222.
        assert_eq!(stacks_for(0, 64), Ok(0));
        assert_eq!(stacks_for(1, 64), Ok(1));
        assert_eq!(stacks_for(63, 64), Ok(1));
        assert_eq!(stacks_for(64, 64), Ok(1));
        assert_eq!(stacks_for(65, 64), Ok(2));
        assert_eq!(stacks_for(128, 64), Ok(2));
        assert_eq!(stacks_for(129, 64), Ok(3));
        assert_eq!(stacks_for(7, 1), Ok(7));
        assert_eq!(stacks_for(1, 16), Ok(1));
        assert_eq!(stacks_for(17, 16), Ok(2));
    }

    #[test]
    fn stacks_for_refuse_une_taille_de_pile_nulle_au_lieu_de_diviser() {
        // Java : `Infinity`, casté en `Integer.MAX_VALUE` (`:222`). Le port nomme.
        assert_eq!(
            stacks_for(64, 0),
            Err(Refusal::NotAQuantity {
                value: 0,
                what: "max_stack_size"
            })
        );
        assert_eq!(
            stacks_for(64, -1),
            Err(Refusal::NotAQuantity {
                value: -1,
                what: "max_stack_size"
            })
        );
    }

    #[test]
    fn stacks_for_refuse_un_montant_negatif() {
        assert_eq!(
            stacks_for(-1, 64),
            Err(Refusal::NotAQuantity {
                value: -1,
                what: "amount"
            })
        );
    }

    #[test]
    fn stacks_for_ne_deborde_pas_sur_le_plus_grand_montant() {
        // `i32::MAX + 64 - 1` déborde un `i32` : le calcul est fait en `i64`.
        assert_eq!(stacks_for(i32::MAX, 64), Ok(i32::MAX / 64 + 1));
        assert_eq!(stacks_for(i32::MAX, 1), Ok(i32::MAX));
    }
}
