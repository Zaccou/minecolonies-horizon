//! L'enregistrement d'un animal de colonie : les quatre refus, l'identifiant qui
//! se répare tout seul, et le client qui se met à jour une fois.
//!
//! Java reference : `core/entity/mobs/AnimalColonyHandler.java` (167 lignes) et
//! `IAnimalColonyHandler.java` (52). Ce n'est pas une entité hostile : c'est le
//! greffon d'une entité **domestiquée et possédée** par une colonie
//! (`IManagedAnimal`), qui répond à « à quelle colonie suis-je ? ». Le paquet
//! `core/entity/mobs/` le contient, donc le brief le couvre, et il n'appartient à
//! aucun autre module.
//!
//! **Trois `if` qui jettent l'entité, et un qui ne jette rien.** Les trois premiers
//! sont dans `registerWithColony` (`:54-84`) : identifiant nul, colonie nulle. Le
//! quatrième (`updateColonyClient`, `:137-141`) jette aussi, mais **côté client**,
//! et seulement après avoir relu l'identifiant depuis les données synchronisées.
//!
//! **`setColonyId` ne re-résout que si la valeur change** (`:114-122`) : c'est un
//! cache, et le réutiliser avec la même valeur ne doit pas coûter une recherche de
//! colonie. Il ne jette **jamais** l'entité, même avec `0` — un animal déplacé
//! avant d'être enregistré reste en vie.

// ---------------------------------------------------------------------------
// 1. Le refus nommé
// ---------------------------------------------------------------------------

/// Pourquoi un animal n'a pas été enregistré.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three `return` paths of `registerWithColony`
pub enum Refusal {
    /// Déjà enregistré : la méthode sort sans rien faire (`:56-59`). Ce n'est pas
    /// une erreur, c'est la première ligne.
    Already,
    /// `colonyId == 0 || animalId == 0` (`:65-70`) : `DISCARDED`, avec un message
    /// qui donne **les deux** identifiants.
    ZeroId {
        /// L'identifiant de colonie reçu.
        colony_id: i32,
        /// L'identifiant d'animal reçu.
        animal_id: i32,
    },
    /// `IColonyManager.getColonyByWorld` rend `null` (`:74-79`) : colonie
    /// introuvable dans ce niveau, l'entité est jetée aussi.
    ColonyMissing {
        /// La colonie cherchée.
        colony_id: i32,
    },
}

/// Le résultat d'un `registerWithColony`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: registered, or refused for one of three reasons
pub enum Registration {
    /// `colony.getAnimalManager().registerAnimal(animal)` a été appelé (`:82`) et
    /// `registered` passe à `true` (`:83`).
    Registered,
    /// L'entité est jetée, ou l'appel était inutile.
    Refused(Refusal),
}

/// `registerWithColony` (`:53-84`), en une fonction pure.
///
/// L'ordre des tests est la règle : `registered` d'abord (`:56`), puis les
/// identifiants (`:65`), puis la colonie (`:74`). Un animal déjà enregistré avec un
/// identifiant entretemps mis à zéro sort donc en [`Refusal::Already`] et **reste
/// en vie** — c'est le cas qu'un `if` réordonné casserait.
pub fn register(
    registered: bool,
    colony_id: i32,
    animal_id: i32,
    colony_found: bool,
) -> Registration {
    if registered {
        return Registration::Refused(Refusal::Already);
    }
    if colony_id == 0 || animal_id == 0 {
        return Registration::Refused(Refusal::ZeroId {
            colony_id,
            animal_id,
        });
    }
    if !colony_found {
        return Registration::Refused(Refusal::ColonyMissing { colony_id });
    }
    Registration::Registered
}

/// Ce qu'un refus fait au monde (`:67-79`) : les trois refus jetent l'entité sauf
/// [`Refusal::Already`].
pub fn discards(refusal: Refusal) -> bool {
    !matches!(refusal, Refusal::Already)
}

// ---------------------------------------------------------------------------
// 2. `setColonyId`, le cache
// ---------------------------------------------------------------------------

/// Ce que `setColonyId` (`:113-122`) demande de faire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java looks the colony up, or does not
pub enum Resolve {
    /// L'identifiant a changé : `getColonyByWorld(colonyId, level)`.
    Lookup,
    /// Même identifiant : garder la colonie en cache, sans recherche.
    Keep,
}

/// `setColonyId` : recherche la colonie **seulement** si l'identifiant change.
pub fn set_colony_id(current: i32, new: i32) -> Resolve {
    if new != current {
        Resolve::Lookup
    } else {
        Resolve::Keep
    }
}

// ---------------------------------------------------------------------------
// 3. Le client
// ---------------------------------------------------------------------------

/// L'état client de [`Client`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Client {
    /// `needsClientUpdate` (`:34`), armé par `onSyncedDataUpdated` (`:158-165`).
    pub needs_update: bool,
}

/// Ce que `updateColonyClient` (`:127-151`) fait, dans l'ordre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four exits of `updateColonyClient`
pub enum ClientStep {
    /// Rien : le drapeau n'est pas armé (`:130`).
    Nothing,
    /// L'identifiant de colonie est encore `0` après relecture : `discard()`
    /// (`:137-141`).
    Discard,
    /// Il faut relire la colonie en **vue** client
    /// (`getColonyView`, `:142`).
    LookupView {
        /// La colonie relue depuis les données si elle était à zéro.
        colony_id: i32,
        /// L'identifiant d'animal relu de même (`:144-147`).
        animal_id: i32,
    },
}

/// Une tique de `updateColonyClient`.
///
/// Les deux identifiants sont relus **dans cet ordre** : la colonie d'abord, puis
/// l'animal, et l'animal n'est relu que si la colonie a survécu. Un animal dont la
/// colonie est nulle est jeté avant qu'on regarde son propre identifiant.
pub fn update_client(
    client: &mut Client,
    colony_id: i32,
    animal_id: i32,
    synced_colony_id: i32,
    synced_animal_id: i32,
) -> ClientStep {
    if !client.needs_update {
        return ClientStep::Nothing;
    }
    let colony_id = if colony_id == 0 {
        synced_colony_id
    } else {
        colony_id
    };
    if colony_id == 0 {
        // `:139` : `animal.getEntity().discard()`, et `return` — le drapeau reste
        // armé, l'entité n'ayant plus d'objet.
        return ClientStep::Discard;
    }
    let animal_id = if animal_id == 0 {
        synced_animal_id
    } else {
        animal_id
    };
    // `:149` : le drapeau retombe une fois la vue relue.
    client.needs_update = false;
    ClientStep::LookupView {
        colony_id,
        animal_id,
    }
}

/// `onSyncedDataUpdated` (`:158-165`) : le drapeau s'arme sur **l'un des deux**
/// accesseurs, pas seulement celui de la colonie.
pub fn on_synced_data(is_animal_id_accessor: bool, is_colony_id_accessor: bool) -> bool {
    is_animal_id_accessor || is_colony_id_accessor
}
