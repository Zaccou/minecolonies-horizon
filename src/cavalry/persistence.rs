//! Ce qui est sauvegardé sur **la bête**, ce qui l'est par la colonie, ce qui est
//! recalculé — et la preuve qu'un rechargement ne perd pas l'état.
//!
//! Java référence : `CavalryHorseEntity.addAdditionalSaveData` /
//! `readAdditionalSaveData` (`:901-949`), qui écrivent **deux** tags, et
//! `core/colony/AnimalData.java:133-186`, qui en écrit sept — mais dans le
//! **registre de la colonie**, pas sur l'entité.
//!
//! # Le partage, mesuré ligne par ligne
//!
//! | Fait | Où Java l'écrit | Qui le sauvegarde dans le port |
//! | --- | --- | --- |
//! | la colonie | `:906` (`putInt`) | **cet attachement** — [`spec::TAG_COLONY_ID`] |
//! | l'identifiant d'animal | `:909`, seulement si `animalData != null` | **cet attachement** — [`spec::TAG_MANAGED_ANIMALID`] |
//! | la santé maximale, le compte à rebours, le réservant, l'écurie, la position, l'UUID | `AnimalData.java:146-163` | `crate::manager_03::animal::Registry::write` — **déjà porté** |
//! | `reservationExpiration` | `:133` | **rien** |
//! | `lastDismountTime` | `:143` | **rien** |
//! | `lastHorizontalCollision` | `:138` | **rien** |
//! | `logCooldown` | `:105` | **rien** |
//! | `registered` | `AnimalColonyHandler.java:21` | **rien** |
//! | la santé courante, les modificateurs d'attribut | vanilla, `addPermanentModifier` (`:818`) | le moteur, avec l'entité |
//!
//! **Le port ne recopie donc pas `AnimalData` sur l'entité.** Le registre de la
//! colonie existe (`crate::manager_03::animal`, 447 lignes d'`AnimalManager` et 410
//! d'`AnimalData`), il sauvegarde déjà les six faits et son `Entry` est la structure
//! de `AnimalData` ; un second exemplaire dans cet attachement aurait donné deux
//! copies du compte à rebours, et le jour où l'une bouge, la bête se bat avec un
//! nombre que personne ne relit.
//!
//! # Les cinq « rien », et les deux qui changent le comportement
//!
//! 1. `lastDismountTime` revient à `-1` (`:143`), et `ReturnToStableGoal.java:136`
//!    teste `lastDismountTime > 0` **avant** de comparer à 6 000 : une bête
//!    rechargée rentre donc **tout de suite** à l'écurie, sans les cinq minutes
//!    d'attente. C'est le test `the_linger_is_lost_by_a_reload_so_the_horse_leaves_at_once`.
//! 2. `reservationExpiration` revient à 0 (`:133`) : la réservation, elle, survit
//!    (le réservant est dans le registre, `AnimalData.java:157-160`), donc elle
//!    repart pour 200 ticks pleins — et si le registre n'a **aucun** enregistrement
//!    sous cet identifiant (`AnimalManager.java:80`), la bête est retirée au premier
//!    enregistrement, ce que `transitions::Discard::UnknownRecord` nomme.
//!
//! **Une troisième conséquence, qui n'est pas un délai** : l'identité. À
//! l'enregistrement, `AnimalManager.java:89-91` compare `getUUID()` de la bête à
//! `AnimalData.uuid` de l'enregistrement et **retire** la bête si les deux
//! diffèrent. C'est pourquoi [`CavalryHorse::uuid`] est un fait de l'état et pas un
//! détail : `manager_03::animal::Entry::uuid` est l'autre moitié de la comparaison.
//!
//! # Le porteur
//!
//! [`CAVALRY_HORSE`] est un `AttachmentType` à codec — le seul porteur d'état qui
//! survit à une sauvegarde dans le SDK
//! (`crates/horizon-mod-runtime/src/attachments.rs:355-372`), et le même choix que
//! `crate::entity_mobs::state::RAIDER`.
//!
//! **`sync` est vrai, et c'est exactement ce que Java synchronise** : les deux tags
//! passent par deux `EntityDataAccessor` (`:85-86`, définis `:271-276`). Le compte à
//! rebours, lui, part par le paquet d'`AnimalData`
//! (`AnimalData.serializeViewNetworkData`, `AnimalData.java:196-207`), que
//! `crate::manager_03::animal::Registry::send_plan` porte déjà : il n'a rien à faire
//! ici.

use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, Tag};

use crate::ai::facts::Pos;
use crate::manager_03::animal::Entry;

use super::spec;
use super::state::CavalryHorse;

/// Le namespace de tous les identifiants du mod (`Constants.MOD_ID`).
pub const NAMESPACE: &str = "minecolonies";

/// Le nom de l'attachement : `minecolonies:cavalry_horse`.
pub const ATTACHMENT_NAME: &str = "cavalry_horse";

/// Les **deux** faits que Java écrit sur la bête.
///
/// Un `Copy` de deux entiers, comme `crate::entity_mobs::state::Raider` : rien qui
/// ne puisse être relu dans un test sans monde.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Saved {
    /// `:906` — `TAG_COLONY_ID`, `0` pour aucune.
    pub colony_id: i32,
    /// `:909` — `TAG_MANAGED_ANIMALID`, `0` quand `animalData == null`
    /// (`:907-910`), c'est-à-dire quand le port n'a pas encore d'enregistrement.
    pub animal_id: i32,
}

impl Saved {
    /// Les deux faits tels que la bête les a maintenant.
    pub fn of(horse: &CavalryHorse) -> Saved {
        Saved {
            colony_id: horse.colony_id(),
            animal_id: if horse.has_animal_data() {
                horse.animal_id()
            } else {
                0
            },
        }
    }

    /// `readAdditionalSaveData` (`:925-949`), en un verdict.
    pub fn reload(&self) -> Reload {
        // `:930` — `if (tag.contains(TAG_COLONY_ID))` : sans ce tag, **rien** n'est
        // lu, ni colonie ni identifiant.
        if self.colony_id == 0 {
            return Reload::Nothing;
        }
        // `:935-938` — le tag de l'identifiant est là : Java le pose et s'arrête, et
        // les données viendront du registre à l'enregistrement (`:82`).
        if self.animal_id != 0 {
            return Reload::ById(self.animal_id);
        }
        // `:939-947` — sinon des données d'animal sont recréées : un `new
        // AnimalData`, donc `owner = null` (`AnimalData.java:55`) et
        // `combatCooldown = 0` (`:50`).
        Reload::Fresh
    }

    /// Écrit ces faits dans une bête fraîche, avec ce qu'un rechargement **perd** et
    /// ce que le registre de la colonie lui rend.
    ///
    /// `entry` est l'enregistrement `animal_id` du registre — la réponse de
    /// `colony.getAnimalManager().getAnimal(id)` (`AnimalManager.java:265-268`), que
    /// `crate::manager_03::animal::Registry::get` porte déjà. `None` veut dire que le
    /// registre n'en a **aucun**, et c'est `AnimalManager.java:80` : la bête sera
    /// retirée à son enregistrement.
    ///
    /// **Trois choses ne sont pas restaurées, et c'est mesuré :**
    /// - la santé maximale de l'entrée : `AnimalData.setManagedAnimal` la réécrit
    ///   avec celle de l'entité au moment où le registre lie la bête
    ///   (`AnimalData.java:290`), donc c'est l'attribut de l'entité qui fait foi, et
    ///   il revient avec l'entité ;
    /// - `lastDismountTime`, `reservationExpiration`, `lastHorizontalCollision`,
    ///   `logCooldown` et `registered` : cinq champs que Java ne sauvegarde pas ;
    /// - la santé courante : vanilla, pas ce lot.
    pub fn restore_into(&self, horse: &mut CavalryHorse, entry: Option<&Entry>) -> Restored {
        match self.reload() {
            Reload::Nothing => Restored::Nothing,
            Reload::Fresh => {
                horse.set_colony_id(self.colony_id);
                horse.set_animal_data(true);
                // `new AnimalData(...)` : zéro partout (`AnimalData.java:50`, `:55`).
                horse.set_owner(None);
                horse.set_cooldown(0.0);
                horse.set_home(None);
                // L'identifiant sera attribué par le registre (`:238-246`), donc il
                // reste à 0 jusqu'à `AnimalManager.create`.
                Restored::Fresh
            }
            Reload::ById(animal_id) => {
                horse.set_colony_id(self.colony_id);
                horse.set_animal_id(animal_id);
                horse.set_animal_data(true);
                match entry {
                    None => Restored::NotFound,
                    Some(entry) => {
                        // Les quatre faits de `AnimalData` qui ne vivent que là.
                        horse.set_owner(entry.owner);
                        horse.set_cooldown(entry.combat_cooldown);
                        horse.set_home(entry.home.map(|[x, y, z]| Pos::new(x, y, z)));
                        Restored::Bound
                    }
                }
            }
        }
    }
}

/// Ce que `readAdditionalSaveData` décide (`:925-949`).
// exhaustive: the three ways the Java read ends
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reload {
    /// `:930` faux : rien n'est lu, la bête repart de zéro et le premier tick
    /// adoptera la colonie la plus proche (`:227-246`).
    Nothing,
    /// Les deux tags : la bête nomme son enregistrement et le registre le lui rend.
    ById(i32),
    /// `:939-947` : la colonie seule, et un enregistrement **neuf**.
    Fresh,
}

/// Ce que [`Saved::restore_into`] a pu faire.
// exhaustive: the four outcomes of the restore, one per Java branch plus the missing record
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restored {
    /// `Reload::Nothing`.
    Nothing,
    /// Les quatre faits de `AnimalData` sont revenus du registre.
    Bound,
    /// Un enregistrement neuf, à zéro : la bête est prête.
    Fresh,
    /// L'identifiant nomme un enregistrement que le registre n'a pas
    /// (`AnimalManager.java:80`) : la bête sera retirée à l'enregistrement.
    NotFound,
}

/// **L'attachement** : `minecolonies:cavalry_horse`, sauvegardé avec l'entité,
/// copié à personne.
///
/// `copy_on_death` est faux : la bête *est* la valeur, comme les deux tags de Java
/// vivent sur l'entité (`:901-911`).
///
/// `sync` est vrai : les deux entiers sont exactement ce que Java envoie par
/// `DATA_COLONY_ID` et `DATA_MANAGED_ANIMAL_ID` (`:85-86`, `:271-276`, lus par
/// `onSyncedDataUpdated` `:207-215`). Le compte à rebours n'est **pas** ici : il part
/// par le paquet d'`AnimalData`, porté par `crate::manager_03::animal`.
pub static CAVALRY_HORSE: AttachmentType<Saved> = AttachmentType {
    namespace: NAMESPACE,
    name: ATTACHMENT_NAME,
    default: || Saved {
        colony_id: 0,
        animal_id: 0,
    },
    codec: Some(AttachmentCodec {
        encode,
        decode,
    }),
    copy_on_death: false,
    sync: true,
};

/// La forme sauvegardée : les deux tags, dans l'ordre de Java (`:906` puis `:909`).
///
/// Rien d'autre n'est écrit — c'est le point de ce fichier. Pas de refus possible :
/// deux `i32` sont toujours représentables.
pub fn to_compound(saved: &Saved) -> Compound {
    Compound::from([
        // `:906` — `tag.putInt(TAG_COLONY_ID, animalColonyHandler.getColonyId())`
        (spec::TAG_COLONY_ID.into(), Tag::Int(saved.colony_id)),
        // `:909` — `tag.putInt(TAG_MANAGED_ANIMALID, getManagedAnimalId())`
        (
            spec::TAG_MANAGED_ANIMALID.into(),
            Tag::Int(saved.animal_id),
        ),
    ])
}

/// Le [`Saved`] d'un compound.
///
/// **Aucun refus, et c'est le Java** : `readAdditionalSaveData` lit par
/// `compound.contains(...)` puis `getInt`, et `CompoundTag.getInt` répond **zéro**
/// pour un tag absent comme pour un tag d'un autre genre (`:930`, `:936`). Le zéro
/// est ensuite traité comme « rien » par [`Saved::reload`]. Refuser ici serait un
/// comportement *différent* : une bête dont un tag a été édité à la main serait
/// perdue, là où Java la garde et l'envoie adopter une colonie.
pub fn from_compound(data: &Compound) -> Saved {
    Saved {
        colony_id: number(data, spec::TAG_COLONY_ID),
        animal_id: number(data, spec::TAG_MANAGED_ANIMALID),
    }
}

/// Un `int` lu comme `CompoundTag.getInt` : zéro pour un tag absent ou d'un autre
/// genre.
fn number(data: &Compound, key: &str) -> i32 {
    match data.get(&key.into()) {
        Some(Tag::Int(value)) => *value,
        Some(Tag::Byte(value)) => i32::from(*value),
        Some(Tag::Short(value)) => i32::from(*value),
        Some(Tag::Long(value)) => *value as i32,
        _ => 0,
    }
}

/// L'encodeur du codec : [`to_compound`], qui ne peut pas échouer.
fn encode(saved: &Saved) -> Result<Compound, AttachmentError> {
    Ok(to_compound(saved))
}

/// Le décodeur du codec : [`from_compound`], qui ne peut pas échouer.
fn decode(data: &Compound) -> Result<Saved, AttachmentError> {
    Ok(from_compound(data))
}
