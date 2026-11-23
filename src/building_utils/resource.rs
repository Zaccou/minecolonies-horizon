//! `BuildingBuilderResource` : une ressource du build, et l'état de son stock.
//!
//! Java : `core/colony/buildings/utils/BuildingBuilderResource.java`, **241
//! lignes**. C'est un `ItemStorage` — un item et la quantité qu'on en veut — plus
//! trois compteurs (`:18-24`) : ce qui est disponible chez le builder et dans le
//! coffre, ce que le joueur porte, ce qui est en route. Les quatre règles que
//! personne ne doit réécrire :
//!
//! | Règle | Java |
//! | --- | --- |
//! | ce qui manque au joueur : `player + available - amount` | `:70-73` |
//! | cinq états, dans cet ordre de déclaration | `:194-201` |
//! | quelle branche donne quel état | `:95-118` |
//! | l'ordre de tri, **inversé** | `:226-240` |
//!
//! # La cascade, telle quelle
//!
//! ```text
//! if getAmount() > amountAvailable {          // :97
//!     if amountPlayer == 0 {                  // :99  (== 0, pas <= 0)
//!         in_delivery > 0 ? IN_DELIVERY : DONT_HAVE
//!     } else if amountPlayer < getAmount() - amountAvailable {   // :107, strict
//!         in_delivery > 0 ? IN_DELIVERY : NEED_MORE
//!     } else { HAVE_ENOUGH }
//! } else { NOT_NEEDED }                       // :117
//! ```
//!
//! Deux bornes valent un test à elles seules : un joueur qui porte **exactement**
//! le manque est `HAVE_ENOUGH` (`:107` est un `<` strict), et un stock qui couvre
//! la demande est `NOT_NEEDED` même avec des livraisons en route — `:117` est la
//! dernière branche, elle ne consulte rien d'autre.
//!
//! # Ce que le port ne peut pas copier
//!
//! - **le nom affiché.** `getName()` rend `getHoverName().getString()` (`:92`), le
//!   nom traduit de l'item, et le tri à état égal compare **ce** nom
//!   (`:231`). Le port n'a pas de table de langue pour les items : il compare
//!   l'identifiant de registre, ou le libellé qu'un appelant lui passe
//!   ([`BuilderResource::named`]). Deux ordres alphabétiques peuvent donc différer
//!   en français. Inscrit dans `MANQUANT.md`.
//! - **l'identité complète.** `ItemStorage.equals` compare l'item **et** les dégâts
//!   **et** le NBT (`api/crafting/ItemStorage.java:255-269`), parce que son
//!   constructeur reçoit `false` pour `ignoreDamageValue` (`:47`). Le port n'a que
//!   [`ItemName`] : ni dégât, ni composant. Le couple `(id, hash de tag)` existe
//!   dans `crate::ai_build::NeedKey` et sert de clé de sac, mais il n'est pas
//!   l'identité de cette structure.
//! - **le hash de Java.** `31 * (31 * super.hashCode() + available) + player`
//!   (`:123`), où `super.hashCode()` est `Objects.hash(stack.getItem())` — un hash
//!   d'identité d'objet, différent à chaque exécution (`ItemStorage.java:248-252`).
//!   Le port garde la **règle** (le montant demandé n'entre ni dans l'égalité ni
//!   dans le hash, `:129-133`), pas le nombre.
//! - **le `ClassCastException`.** `equals` teste `super.equals(o)` puis caste `o`
//!   en `BuildingBuilderResource` (`:131`) : comparer une ressource à un
//!   `ItemStorage` du même item lève. En Rust les deux types sont distincts, le
//!   cas ne se présente pas.

use std::cmp::Ordering;

use crate::inventory::ItemName;

use super::Refusal;

/// L'état d'une ressource du point de vue du build (`:194-201`), **dans l'ordre de
/// déclaration** — c'est cet ordre que `Enum.ordinal()` rend et que le repli du
/// comparateur utilise (`:239`).
///
/// Le `Ord` dérivé suit la déclaration : `NotNeeded < InDelivery < DontHave <
/// NeedMore < HaveEnough`. Ce n'est **pas** l'ordre du tri de la fenêtre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: the five tags Java declares, in its declaration order
pub enum Availability {
    NotNeeded,
    InDelivery,
    DontHave,
    NeedMore,
    HaveEnough,
}

impl Availability {
    /// Un nom stable pour un journal ou un test — les minuscules avec tirets que
    /// les deux fenêtres du port emploient déjà (`ui_window_06/resources.rs:112-118`).
    pub fn name(self) -> &'static str {
        match self {
            Availability::NotNeeded => "not-needed",
            Availability::InDelivery => "in-delivery",
            Availability::DontHave => "dont-have",
            Availability::NeedMore => "need-more",
            Availability::HaveEnough => "have-enough",
        }
    }

    /// `ordinal()` (`:194-201`) : le rang de déclaration, `0` à `4`.
    pub fn declaration_rank(self) -> u8 {
        self as u8
    }
}

/// Une ressource du build : un item, ce qu'on en veut, ce qu'on en a.
///
/// Le montant demandé est un `i32` comme `ItemStorage.amount` (`:39`) et
/// `setAmount(int)` (`:216`), et non un `u32` : la comparaison de la cascade
/// (`amount > available`) est une soustraction d'entiers signés dans Java, et un
/// `u32` forcerait des conversions à chaque ligne pour un gain nul.
#[derive(Clone, Debug)]
pub struct BuilderResource {
    /// L'item, sans composant (`ItemStorage.getItemStack`).
    item: ItemName,
    /// Le nom affiché, quand l'appelant en a un — voir l'en-tête. `None` = le port
    /// trie sur l'identifiant de registre.
    label: Option<String>,
    /// `getAmount()` : ce que le build en demande.
    amount: i32,
    /// `amountAvailable` (`:18`) : coffre du builder **plus** son inventaire
    /// (`:141-142`).
    available: i32,
    /// `amountPlayer` (`:19`) : ce que le joueur porte, rempli côté client.
    player: i32,
    /// `amountInDelivery` (`:24`) : ce qui est en route.
    in_delivery: i32,
}

impl BuilderResource {
    /// `BuildingBuilderResource(ItemStack, int)` (`:45-50`) : rien de disponible, le
    /// joueur ne porte rien, rien en route.
    pub fn new(item: ItemName, amount: i32) -> BuilderResource {
        BuilderResource {
            item,
            label: None,
            amount,
            available: 0,
            player: 0,
            in_delivery: 0,
        }
    }

    /// `BuildingBuilderResource(ItemStack, int, int)` (`:33-37`) : le même, avec le
    /// stock du builder. Java délègue au constructeur à deux arguments, donc le
    /// joueur reste à zéro.
    pub fn with_available(item: ItemName, amount: i32, available: i32) -> BuilderResource {
        let mut resource = BuilderResource::new(item, amount);
        resource.available = available;
        resource
    }

    /// La même ressource, avec le nom que le joueur verra.
    ///
    /// **Ajout du port**, pas de Java : Java lit ce nom dans la pile
    /// (`getName()`, `:89-93`) et le port ne sait pas le faire. Le passer ici est
    /// ce qui rend le tri à état égal fidèle (`:231`).
    pub fn named(mut self, label: impl Into<String>) -> BuilderResource {
        self.label = Some(label.into());
        self
    }

    pub fn item(&self) -> &ItemName {
        &self.item
    }

    /// `getAmount()` : le montant demandé par le build.
    pub fn amount(&self) -> i32 {
        self.amount
    }

    /// `setAmount(int)` (`ItemStorage.java:214-218`), utilisé quand une seconde
    /// passe ajoute au besoin (`BuildingResourcesModule.java:216`).
    pub fn set_amount(&mut self, amount: i32) {
        self.amount = amount;
    }

    /// `getAvailable()` (`:146-149`).
    pub fn available(&self) -> i32 {
        self.available
    }

    /// `setAvailable(int)` (`:156-159`).
    pub fn set_available(&mut self, available: i32) {
        self.available = available;
    }

    /// `addAvailable(int)` (`:57-60`) : additionne, ne remplace pas — contrairement
    /// à `BuilderBucket.addOrAdjustResource`.
    pub fn add_available(&mut self, amount: i32) {
        self.available += amount;
    }

    /// `getPlayerAmount()` (`:166-169`).
    pub fn player(&self) -> i32 {
        self.player
    }

    /// `setPlayerAmount(int)` (`:176-179`).
    pub fn set_player(&mut self, amount: i32) {
        self.player = amount;
    }

    /// `getAmountInDelivery()` (`:181-184`).
    pub fn in_delivery(&self) -> i32 {
        self.in_delivery
    }

    /// `setAmountInDelivery(int)` (`:186-189`).
    pub fn set_in_delivery(&mut self, amount: i32) {
        self.in_delivery = amount;
    }

    /// `getMissingFromPlayer()` (`:70-73`) : `player + available - amount`.
    ///
    /// Négatif quand le joueur en a de reste, zéro quand il a juste ce qu'il faut,
    /// positif quand il en manque. La fenêtre n'affiche que le négatif
    /// (`WindowResourceList.java:259-267`), ce qui inverse le sens du panneau — mais
    /// ce n'est pas cette fonction, elle est fidèle.
    pub fn missing_from_player(&self) -> i32 {
        self.player + self.available - self.amount
    }

    /// `getAvailabilityStatus()` (`:95-118`), branche pour branche.
    pub fn availability(&self) -> Availability {
        if self.amount > self.available {
            if self.player == 0 {
                // `:99` : `== 0`. Un joueur qui doit quelque chose de négatif
                // n'existe pas, mais un port qui écrirait `<= 0` changerait la
                // branche pour aucune raison.
                if self.in_delivery > 0 {
                    return Availability::InDelivery;
                }
                return Availability::DontHave;
            }
            if self.player < self.amount - self.available {
                if self.in_delivery > 0 {
                    return Availability::InDelivery;
                }
                return Availability::NeedMore;
            }
            return Availability::HaveEnough;
        }
        Availability::NotNeeded
    }

    /// Le nom sur lequel le tri à état égal se fait (`:231`) : le libellé s'il y en
    /// a un, l'identifiant de registre sinon.
    pub fn sort_name(&self) -> &str {
        match &self.label {
            Some(label) => label,
            None => self.item.as_str(),
        }
    }
}

/// `equals` (`:127-137`) : l'item, le stock disponible et ce que le joueur porte.
///
/// **Le montant demandé n'y est pas.** `super.equals` compare les piles sans leur
/// taille (`ItemStorage.java:267`, `compareItemStacksIgnoreStackSize`) et
/// `:133` n'ajoute que `available` et `player`. Deux ressources qui ne diffèrent
/// que par ce qu'elles demandent sont donc égales — et c'est voulu par Java.
impl PartialEq for BuilderResource {
    fn eq(&self, other: &Self) -> bool {
        self.item == other.item
            && self.available == other.available
            && self.player == other.player
    }
}

impl Eq for BuilderResource {}

/// Le hash suit la même règle que `equals` — sans quoi une `HashMap` perdrait ses
/// entrées. La forme de Java (`:123`) est `31 * (31 * h(item) + available) +
/// player`, où `h` est un hash d'identité non reproductible ; seule la forme est
/// portée.
impl std::hash::Hash for BuilderResource {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.item.hash(state);
        self.available.hash(state);
        self.player.hash(state);
    }
}

/// `ResourceComparator` (`:208-241`) : l'ordre du tri, reçu en paramètre.
///
/// Java reçoit un tableau de `RessourceAvailability` dans son constructeur
/// (`:213-219`) et range chaque état à l'index où il apparaît. **L'ordre n'est pas
/// dans la classe** : `WindowResourceList.java:131` passe `NOT_NEEDED, HAVE_ENOUGH,
/// IN_DELIVERY, NEED_MORE, DONT_HAVE`, et l'autre fenêtre qui s'en sert passe autre
/// chose. Ce type ne fixe donc aucun ordre, il applique celui qu'on lui donne.
#[derive(Clone, Debug, Default)]
pub struct ResourceOrder {
    /// `rank[ordinal] = index dans le tableau reçu`, `None` = état absent — c'est
    /// le `HashMap.get` qui rend `null` en Java (`:236`).
    ranks: [Option<usize>; 5],
}

impl ResourceOrder {
    /// `ResourceComparator(RessourceAvailability...)` (`:213-219`). Un état donné
    /// deux fois garde sa **dernière** position, comme `order.put(status, i)` dans
    /// Java.
    pub fn new(order: &[Availability]) -> ResourceOrder {
        let mut ranks = [None; 5];
        for (index, status) in order.iter().enumerate() {
            ranks[status.declaration_rank() as usize] = Some(index);
        }
        ResourceOrder { ranks }
    }

    /// Combien d'états cet ordre classe.
    pub fn len(&self) -> usize {
        self.ranks.iter().filter(|rank| rank.is_some()).count()
    }

    /// `order.isEmpty()` (`:234`) : Java accepte `new ResourceComparator()` et prend
    /// alors une autre branche.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// La position d'un état, ou un refus nommé — c'est le `null` de Java.
    pub fn rank(&self, status: Availability) -> Result<usize, Refusal> {
        self.ranks[status.declaration_rank() as usize].ok_or(Refusal::StatusNotRanked {
            status: status.name(),
        })
    }

    /// `compare` (`:226-240`).
    ///
    /// Trois branches, dans l'ordre du code :
    ///
    /// 1. **même état** → les noms, croissants (`:229-232`) ;
    /// 2. **ordre non vide** → le rang **inversé** (`:236` :
    ///    `order.get(resource2).compareTo(order.get(resource1))`) : le plus grand
    ///    rang passe devant, donc avec l'ordre de la fenêtre la ressource la plus
    ///    rare est en tête. Le commentaire de Java annonce l'inverse
    ///    (« disponible d'abord », `:255-257`) ; c'est le code qui décide ;
    /// 3. **ordre vide** → `Enum.compareTo` **inversé** (`:239`), donc l'ordre de
    ///    déclaration décroissant : `HAVE_ENOUGH` passe devant `NOT_NEEDED`. Ce
    ///    n'est pas le même ordre que la branche 2.
    pub fn compare(&self, left: &BuilderResource, right: &BuilderResource) -> Result<Ordering, Refusal> {
        let (left_status, right_status) = (left.availability(), right.availability());
        if left_status == right_status {
            return Ok(left.sort_name().cmp(right.sort_name()));
        }
        if !self.is_empty() {
            return Ok(self.rank(right_status)?.cmp(&self.rank(left_status)?));
        }
        Ok(right_status.cmp(&left_status))
    }

    /// Trie sur place, comme `resources.sort(comparator)` (`WindowResourceList.java:131`).
    ///
    /// **La validation passe avant le tri.** `sort_by` ne peut pas rendre d'échec :
    /// un état non classé y serait avalé en `Ordering::Equal`, donc la liste
    /// sortirait dans un ordre faux sans que personne ne le sache. Ici un état
    /// absent de l'ordre rend un refus et **la tranche n'est pas touchée** — ce que
    /// Java ne fait pas, puisqu'il lève au milieu du tri, laissant la liste à moitié
    /// réordonnée.
    pub fn sort(&self, resources: &mut [BuilderResource]) -> Result<(), Refusal> {
        if !self.is_empty() {
            for resource in resources.iter() {
                self.rank(resource.availability())?;
            }
        }
        resources.sort_by(|left, right| {
            // Inatteignable : la boucle au-dessus a validé tous les états présents.
            // `unwrap_or` plutôt qu'`unwrap` : un tri ne justifie pas un panic, même
            // mort.
            self.compare(left, right).unwrap_or(Ordering::Equal)
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn item() -> ItemName {
        ItemName::new("minecraft:oak_planks").expect("un identifiant valide")
    }

    /// Les cinq états, chacun avec le triplet de compteurs qui le produit — vérifié
    /// par `availability()` dans `with_state`.
    fn with_state(status: Availability) -> BuilderResource {
        let mut resource = BuilderResource::new(item(), 64);
        let (available, player, in_delivery) = match status {
            Availability::NotNeeded => (64, 0, 0),
            Availability::InDelivery => (0, 0, 1),
            Availability::DontHave => (0, 0, 0),
            Availability::NeedMore => (0, 1, 0),
            Availability::HaveEnough => (0, 64, 0),
        };
        resource.set_available(available);
        resource.set_player(player);
        resource.set_in_delivery(in_delivery);
        assert_eq!(resource.availability(), status);
        resource
    }

    // --- les compteurs -----------------------------------------------------

    #[test]
    fn une_ressource_neuve_ne_compte_rien_de_disponible() {
        // `:45-50` : `available = 0`, `player = 0`, et le champ `:24` vaut 0.
        let resource = BuilderResource::new(item(), 40);
        assert_eq!(resource.amount(), 40);
        assert_eq!(resource.available(), 0);
        assert_eq!(resource.player(), 0);
        assert_eq!(resource.in_delivery(), 0);
    }

    #[test]
    fn with_available_remplit_le_stock_et_laisse_le_joueur_a_zero() {
        // `:33-37` délègue à `:45-50` puis écrit `amountAvailable`.
        let resource = BuilderResource::with_available(item(), 40, 12);
        assert_eq!(resource.amount(), 40);
        assert_eq!(resource.available(), 12);
        assert_eq!(resource.player(), 0);
        assert_eq!(resource.in_delivery(), 0);
    }

    #[test]
    fn add_available_additionne_au_lieu_de_remplacer() {
        // `:57-60`.
        let mut resource = BuilderResource::with_available(item(), 40, 12);
        resource.add_available(8);
        assert_eq!(resource.available(), 20);
        resource.add_available(-20);
        assert_eq!(resource.available(), 0, "Java additionne même un négatif");
    }

    #[test]
    fn le_montant_demande_se_modifie_par_set_amount() {
        // `ItemStorage.setAmount` (`:214-218`), l'appel de `BuildingResourcesModule.java:216`.
        let mut resource = BuilderResource::new(item(), 40);
        resource.set_amount(resource.amount() + 24);
        assert_eq!(resource.amount(), 64);
    }

    #[test]
    fn ce_qui_manque_au_joueur_est_le_stock_plus_sa_poche_moins_le_besoin() {
        // `:72` : `amountPlayer + amountAvailable - getAmount()`.
        let mut resource = BuilderResource::with_available(item(), 64, 20);
        resource.set_player(10);
        assert_eq!(resource.missing_from_player(), 10 + 20 - 64);
        resource.set_player(54);
        assert_eq!(resource.missing_from_player(), 10, "54 + 20 - 64");
        resource.set_player(60);
        assert_eq!(resource.missing_from_player(), 16, "trop : le manque est négatif");
    }

    // --- la cascade de `:95-118` -------------------------------------------

    #[test]
    fn un_stock_qui_couvre_le_besoin_est_not_needed() {
        // `:97` faux → `:117`.
        assert_eq!(with_state(Availability::NotNeeded).availability(), Availability::NotNeeded);
        let mut exact = BuilderResource::with_available(item(), 64, 64);
        assert_eq!(exact.availability(), Availability::NotNeeded, "amount == available");
        exact.set_player(0);
        exact.set_in_delivery(9);
        assert_eq!(
            exact.availability(),
            Availability::NotNeeded,
            ":117 ne consulte ni la poche ni les livraisons"
        );
    }

    #[test]
    fn un_joueur_qui_ne_porte_rien_et_rien_en_route_est_dont_have() {
        // `:99` vrai, `:101` faux → `:105`.
        assert_eq!(with_state(Availability::DontHave).availability(), Availability::DontHave);
    }

    #[test]
    fn une_livraison_en_route_prend_le_pas_sur_dont_have() {
        // `:99` vrai, `:101` vrai → `:103`.
        assert_eq!(with_state(Availability::InDelivery).availability(), Availability::InDelivery);
    }

    #[test]
    fn un_joueur_strictement_court_est_need_more() {
        // `:107` vrai, `:109` faux → `:113`.
        assert_eq!(with_state(Availability::NeedMore).availability(), Availability::NeedMore);
    }

    #[test]
    fn une_livraison_en_route_prend_le_pas_sur_need_more() {
        // `:107` vrai, `:109` vrai → `:111`.
        let mut resource = BuilderResource::new(item(), 64);
        resource.set_player(1);
        resource.set_in_delivery(1);
        assert_eq!(resource.availability(), Availability::InDelivery);
    }

    #[test]
    fn un_joueur_qui_a_exactement_le_manque_est_have_enough() {
        // `:107` est un `<` strict : `player == amount - available` ne rentre pas
        // dans NEED_MORE, il tombe sur `:115`.
        let mut resource = BuilderResource::with_available(item(), 64, 14);
        resource.set_player(50);
        assert_eq!(resource.availability(), Availability::HaveEnough);
        resource.set_player(49);
        assert_eq!(resource.availability(), Availability::NeedMore, "un de moins suffit à changer");
    }

    #[test]
    fn le_montant_demande_nul_est_not_needed_et_rien_d_autre() {
        let mut resource = BuilderResource::new(item(), 0);
        resource.set_in_delivery(5);
        resource.set_player(5);
        assert_eq!(resource.availability(), Availability::NotNeeded);
    }

    // --- l'ordre de déclaration --------------------------------------------

    #[test]
    fn l_ordre_de_declaration_est_celui_de_java() {
        // `:194-201`, et c'est `Enum.ordinal()` que `:239` utilise.
        let all = [
            Availability::NotNeeded,
            Availability::InDelivery,
            Availability::DontHave,
            Availability::NeedMore,
            Availability::HaveEnough,
        ];
        assert_eq!(Availability::NotNeeded.declaration_rank(), 0);
        assert_eq!(Availability::InDelivery.declaration_rank(), 1);
        assert_eq!(Availability::DontHave.declaration_rank(), 2);
        assert_eq!(Availability::NeedMore.declaration_rank(), 3);
        assert_eq!(Availability::HaveEnough.declaration_rank(), 4);
        for (index, status) in all.iter().enumerate() {
            assert_eq!(status.declaration_rank() as usize, index);
        }
        assert!(Availability::NotNeeded < Availability::HaveEnough);
    }

    // --- égalité et hash ---------------------------------------------------

    #[test]
    fn l_egalite_ignore_le_montant_demande() {
        // `:129-133` : `super.equals` compare les piles sans leur taille
        // (`ItemStorage.java:267`) et seuls `available` / `player` sont ajoutés.
        let a = BuilderResource::with_available(item(), 40, 12);
        let b = BuilderResource::with_available(item(), 999, 12);
        assert_eq!(a, b);
        let mut c = b.clone();
        c.set_available(13);
        assert_ne!(a, c, "le stock compte");
        let mut d = a.clone();
        d.set_player(1);
        assert_ne!(a, d, "ce que le joueur porte compte");
    }

    #[test]
    fn le_hash_suit_l_egalite() {
        // Deux ressources égales doivent tomber dans la même case, sinon une
        // `HashMap` garde deux copies du même besoin.
        let a = BuilderResource::with_available(item(), 40, 12);
        let b = BuilderResource::with_available(item(), 500, 12);
        let mut map = HashMap::new();
        map.insert(a, "premier");
        assert_eq!(map.insert(b, "second"), Some("premier"));
        assert_eq!(map.len(), 1);
    }

    #[test]
    fn deux_items_differents_ne_sont_pas_egaux() {
        let a = BuilderResource::with_available(item(), 40, 12);
        let b = BuilderResource::with_available(
            ItemName::new("minecraft:stone").expect("un identifiant valide"),
            40,
            12,
        );
        assert_ne!(a, b);
    }

    // --- le comparateur ----------------------------------------------------

    #[test]
    fn un_ordre_vide_trie_sur_l_ordre_de_declaration_inverse() {
        // `:234` faux → `:239` : `resource2.compareTo(resource1)`, donc
        // HAVE_ENOUGH (4) passe devant NOT_NEEDED (0).
        let order = ResourceOrder::default();
        assert!(order.is_empty());
        let high = with_state(Availability::HaveEnough);
        let low = with_state(Availability::NotNeeded);
        assert_eq!(order.compare(&high, &low), Ok(Ordering::Less));
        assert_eq!(order.compare(&low, &high), Ok(Ordering::Greater));
    }

    #[test]
    fn un_ordre_non_vide_trie_sur_le_rang_inverse() {
        // `WindowResourceList.java:131`, l'ordre que la fenêtre passe.
        let order = ResourceOrder::new(&[
            Availability::NotNeeded,
            Availability::HaveEnough,
            Availability::InDelivery,
            Availability::NeedMore,
            Availability::DontHave,
        ]);
        assert_eq!(order.len(), 5);
        // `:236` inverse : le plus grand rang passe devant, donc DONT_HAVE (4)
        // devant HAVE_ENOUGH (1).
        let rare = with_state(Availability::DontHave);
        let enough = with_state(Availability::HaveEnough);
        assert_eq!(order.compare(&rare, &enough), Ok(Ordering::Less));
        assert_eq!(order.compare(&enough, &rare), Ok(Ordering::Greater));
    }

    #[test]
    fn un_ordre_non_vide_ne_suit_pas_l_ordre_de_declaration() {
        // La paire qui tranche : HAVE_ENOUGH et DONT_HAVE. À l'ordinal près,
        // HAVE_ENOUGH (4) passe devant DONT_HAVE (2) ; à l'ordre de la fenêtre près,
        // DONT_HAVE a le rang 4 et HAVE_ENOUGH le rang 1, donc DONT_HAVE passe
        // devant. Les deux ordres donnent deux tris opposés pour ce couple, ce qui
        // prouve que l'ordre est bien un paramètre et pas une propriété de
        // l'énumération.
        let declaration = ResourceOrder::default();
        let window = ResourceOrder::new(&[
            Availability::NotNeeded,
            Availability::HaveEnough,
            Availability::InDelivery,
            Availability::NeedMore,
            Availability::DontHave,
        ]);
        let a = with_state(Availability::HaveEnough);
        let b = with_state(Availability::DontHave);
        // `:239` : `resource2.compareTo(resource1)` → DONT_HAVE (2) contre
        // HAVE_ENOUGH (4) rend `Less`, donc HAVE_ENOUGH reste devant.
        assert_eq!(declaration.compare(&a, &b), Ok(Ordering::Less));
        // `:236` : rang de DONT_HAVE (4) contre celui de HAVE_ENOUGH (1) rend
        // `Greater`, donc DONT_HAVE devant.
        assert_eq!(window.compare(&a, &b), Ok(Ordering::Greater));
    }

    #[test]
    fn a_etat_egal_le_tri_se_fait_sur_le_nom() {
        // `:229-232`.
        let order = ResourceOrder::default();
        let a = BuilderResource::with_available(item(), 40, 12).named("Planches de chêne");
        let b = BuilderResource::with_available(item(), 40, 12).named("Bûches de chêne");
        assert_eq!(order.compare(&a, &b), Ok(Ordering::Greater), "B < P");
        assert_eq!(order.compare(&b, &a), Ok(Ordering::Less));
        // Sans libellé, c'est l'identifiant de registre — la divergence assumée.
        let c = BuilderResource::with_available(item(), 40, 12);
        let d = BuilderResource::with_available(
            ItemName::new("minecraft:stone").expect("un identifiant valide"),
            40,
            12,
        );
        assert_eq!(c.sort_name(), "minecraft:oak_planks");
        assert_eq!(order.compare(&c, &d), Ok(Ordering::Less));
    }

    #[test]
    fn un_etat_que_l_ordre_ne_classe_pas_est_un_refus_nomme() {
        // Java lève une `NullPointerException` sur `order.get(...).compareTo(...)`
        // (`:236`). Le port nomme, et rien ne lève.
        let order = ResourceOrder::new(&[Availability::NotNeeded]);
        let a = with_state(Availability::DontHave);
        let b = with_state(Availability::NotNeeded);
        assert_eq!(
            order.compare(&a, &b),
            Err(Refusal::StatusNotRanked {
                status: "dont-have"
            })
        );
        // Même état des deux côtés : Java ne touche pas à l'ordre, il compare les
        // noms (`:229-232`) — donc pas de refus.
        let c = with_state(Availability::HaveEnough);
        assert!(order.compare(&c, &c.clone()).is_ok());
    }

    #[test]
    fn le_tri_valide_avant_de_bouger_la_liste() {
        // Java laisse la liste à moitié triée quand il lève ; le port refuse sans y
        // toucher.
        let order = ResourceOrder::new(&[Availability::NotNeeded, Availability::HaveEnough]);
        let mut resources = vec![
            with_state(Availability::HaveEnough),
            with_state(Availability::DontHave),
            with_state(Availability::NotNeeded),
        ];
        let before: Vec<Availability> = resources.iter().map(|r| r.availability()).collect();
        assert_eq!(
            order.sort(&mut resources),
            Err(Refusal::StatusNotRanked {
                status: "dont-have"
            })
        );
        let after: Vec<Availability> = resources.iter().map(|r| r.availability()).collect();
        assert_eq!(before, after, "la tranche n'a pas bougé");
    }

    #[test]
    fn le_tri_complet_place_le_plus_rare_en_premier() {
        // L'effet que `WindowResourceList.java:131` cherche, sur les cinq états.
        let order = ResourceOrder::new(&[
            Availability::NotNeeded,
            Availability::HaveEnough,
            Availability::InDelivery,
            Availability::NeedMore,
            Availability::DontHave,
        ]);
        let mut resources = vec![
            with_state(Availability::NotNeeded),
            with_state(Availability::HaveEnough),
            with_state(Availability::InDelivery),
            with_state(Availability::NeedMore),
            with_state(Availability::DontHave),
        ];
        assert_eq!(order.sort(&mut resources), Ok(()));
        let sorted: Vec<Availability> = resources.iter().map(|r| r.availability()).collect();
        assert_eq!(
            sorted,
            vec![
                Availability::DontHave,
                Availability::NeedMore,
                Availability::InDelivery,
                Availability::HaveEnough,
                Availability::NotNeeded,
            ]
        );
    }
}
