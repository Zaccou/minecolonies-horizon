//! La flèche enflammée : deux méthodes changées par rapport à
//! [`super::arrow::Arrow`], et rien d'autre.
//!
//! Java de référence : `core/entity/other/FireArrowEntity.java`, 36 lignes — dont
//! 9 de commentaire, 3 d'imports inutilisés et 2 de `package`. La classe **hérite**
//! de `CustomArrowEntity` et ne surcharge que `setOwner` et `getPickupItem` :
//!
//! | Ce que Java change | Valeur | Ligne |
//! | --- | --- | --- |
//! | position à la pose | `shooter.getX()`, `shooter.getEyeY() - 0.1F`, `shooter.getZ()` | `:27` |
//! | flèche ramassable | `new ItemStack(ModItems.firearrow, 1)` | `:34` |
//!
//! Tout le reste — durée de vol, durée au sol, division des dégâts, perce-armure,
//! rappel, persistance, chute — est celui de [`super::arrow`] et **n'est pas
//! réécrit ici**. `FireArrow` porte un [`Arrow`] et le rend ; un test vérifie que les
//! deux vivent et meurent sous les mêmes règles.
//!
//! **Le feu n'est pas dans ce fichier.** Malgré son nom, `FireArrowEntity` n'allume
//! rien : ce sont les appelants qui posent les secondes de feu
//! (`RaiderRangedAI.java:116`, `ItemPharaoScepter.java:142`) et le feu lui-même est
//! une écriture d'hôte (`entity_set_remaining_fire_ticks`, `host/entities.rs:957`).
//! Ce que la flèche enflammée décide, c'est ce qu'elle laisse ramasser et où elle
//! naît.
//!
//! **Java est incohérent sur un point, et le port le dit au lieu de le recopier** :
//! `setOwner(@Nullable Entity shooter)` (`:24`) déréférence `shooter` à la ligne
//! suivante sans test. Un appelant qui remet l'owner à `null` — ce que le moteur fait
//! quand un lanceur est retiré — lève donc un `NullPointerException`. Le port refuse
//! par un nom.

use super::arrow::Arrow;
use crate::entity_ai::threat::EntityId;
use crate::entity_ai::TunedF;
use crate::items;

/// `(double) 0.1F` (`:27`) : le littéral Java est un **`float`**, élargi en `double`
/// par le transtypage. La valeur exacte est donc `0.10000000149011612`, pas `0.1` —
/// un cent-millionième de bloc, mais c'est la valeur que Java écrit, et une position
/// n'est pas arrondie en chemin.
pub const EYE_DROP: f32 = 0.1;

/// `new ItemStack(ModItems.firearrow, 1)` (`:34`) : **une** flèche.
pub const PICKUP_COUNT: u32 = 1;

/// Le décalage vertical appliqué à l'œil du lanceur (`:27`), en `f64` comme Java le
/// calcule.
pub const EYE_DROP_DOUBLE: TunedF = TunedF::new(
    EYE_DROP as f64,
    "core/entity/other/FireArrowEntity.java:27",
);

/// Pourquoi `setOwner` refuse (`:27`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: one refusal, and it is the whole class's
pub enum Refusal {
    /// `setOwner(null)` : Java lève un `NullPointerException` sur
    /// `shooter.getX()` (`:27`). Le port refuse et **ne déplace pas** la flèche.
    NoShooter,
}

impl Refusal {
    /// Le nom du refus, pour un journal ou un test.
    pub const fn name(self) -> &'static str {
        match self {
            Refusal::NoShooter => "entity_other.fire_arrow.no_shooter",
        }
    }

    /// La ligne Java qui le décide.
    pub const fn source(self) -> &'static str {
        match self {
            Refusal::NoShooter => "FireArrowEntity.java:24-27",
        }
    }
}

/// Les trois lectures que `:27` fait du lanceur : `getX()`, `getEyeY()`, `getZ()`.
#[derive(Clone, Copy, Debug, PartialEq)]
// not Eq: `eye_y` is a float
pub struct Shooter {
    /// `shooter.getX()` et `shooter.getZ()`, les deux coordonnées horizontales du
    /// **corps** (pas de l'œil).
    pub feet: [f64; 3],
    /// `shooter.getEyeY()` — la seule des trois qui vienne des yeux.
    pub eye_y: f64,
}

/// La position de naissance : `setPos(shooter.getX(), shooter.getEyeY() - 0.1F,
/// shooter.getZ())` (`:27`).
///
/// **Un axe vient des yeux, deux du corps.** `getX()` et `getZ()` sont ceux du corps
/// même quand la flèche naît à hauteur d'œil : pour une entité droite les deux
/// coïncident, et Java n'a pas eu à choisir. La valeur de `y` n'est donc pas
/// `eye_y` : elle est un dixième en dessous, pour que la flèche ne naisse pas dans la
/// tête du lanceur.
pub fn spawn_position(shooter: Shooter) -> [f64; 3] {
    [
        shooter.feet[0],
        shooter.eye_y - EYE_DROP as f64,
        shooter.feet[2],
    ]
}

/// `setOwner(shooter)` (`:23-28`) : la position, ou le refus quand il n'y a pas de
/// lanceur.
pub fn place(shooter: Option<Shooter>) -> Result<[f64; 3], Refusal> {
    match shooter {
        Some(shooter) => Ok(spawn_position(shooter)),
        None => Err(Refusal::NoShooter),
    }
}

/// La pile que la flèche laisse ramasser : `ModItems.firearrow`, une fois.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stack {
    /// L'id complet, `minecolonies:firearrow`.
    pub item: String,
    /// Le nombre dans la pile.
    pub count: u32,
}

/// `getPickupItem()` (`:30-35`).
///
/// **La ligne est lue dans la table d'items du port**, pas réécrite :
/// `ModItemsInitializer.java:263` enregistre `ModItems.firearrow`, et
/// [`crate::items::require`] retrouve cette ligne. Un id écrit à la main ici
/// divergerait en silence le jour où la table bouge ; `require` refuse par
/// `items.refusal.unknown_item` au lieu de rendre une chaîne vide.
pub fn pickup_item() -> Result<Stack, items::Refusal> {
    let entry = items::require("firearrow")?;
    Ok(Stack {
        item: items::full_id(entry),
        count: PICKUP_COUNT,
    })
}

/// La flèche enflammée : un [`Arrow`] et les deux règles ci-dessus.
///
/// L'enveloppe n'ajoute aucun état. Elle existe pour que l'appelant qui tient une
/// flèche enflammée puisse encore lui demander sa durée de vie, ses dégâts et son
/// rappel — c'est-à-dire pour que l'héritage de Java ne se perde pas dans le port.
#[derive(Clone, Copy, Debug, PartialEq)]
// not Eq: it holds an `Arrow`
pub struct FireArrow {
    /// Tout ce que `CustomArrowEntity` porte.
    arrow: Arrow,
}

impl FireArrow {
    /// Une flèche enflammée neuve, avec la base que l'IA lui donnera.
    pub fn new(owner: Option<EntityId>, base_damage: f64) -> FireArrow {
        FireArrow {
            arrow: Arrow::new(owner, base_damage),
        }
    }

    /// L'état hérité, pour les règles de [`super::arrow`].
    pub const fn arrow(&self) -> &Arrow {
        &self.arrow
    }

    /// L'état hérité, en écriture.
    pub fn arrow_mut(&mut self) -> &mut Arrow {
        &mut self.arrow
    }
}
