//! Les transitions du cheval de cavalerie : apparaître, monter, descendre, mourir,
//! encaisser, rentrer, et les refus de chacune.
//!
//! Java référence : `core/entity/other/cavalry/CavalryHorseEntity.java` (1 182
//! lignes) pour les transitions de la bête, `core/entity/ai/workers/guard/
//! EntityAICavalry.java` (419) pour le cavalier qui la cherche et la monte,
//! `core/entity/ai/cavalry/ReturnToStableGoal.java` (378) et `CavalryStrollGoal.java`
//! (130) pour ce qu'elle fait seule, `core/entity/citizen/EntityCitizen.java:1356-1377`
//! pour le coup que le cavalier lui renvoie, et `core/entity/mobs/
//! AnimalColonyHandler.java` (167) pour l'enregistrement à la colonie.
//!
//! **Ce que ces fonctions ne font pas.** Aucune n'appelle le monde : elles changent
//! [`CavalryHorse`] et rendent une valeur qui dit ce que l'appelant doit faire
//! (`entity_start_riding`, `entity_eject_passengers`, `living_set_attribute_base`,
//! `entity_hurt`). C'est ce qui rend chaque transition rejouable dans un test sans
//! niveau, et c'est la même division que `crate::entity_mobs::state`.
//!
//! # Les trois prémisses du briefing que le Java refuse
//!
//! 1. **« fuite »** : il n'y a **pas** d'IA de fuite. `grep -ni "flee\|panic\|runaway"`
//!    sur `core/entity/` ne rend que `AbstractEntityAIGuard.flee` (`:392`), qui est
//!    celui du *citoyen*, et `EntityAICitizenAvoidEntity`, qui est celui du citoyen
//!    encore. Une bête sans cavalier n'a que trois buts (`:186-200`) : flotter,
//!    suivre son parent, s'accoupler, rentrer à l'écurie, flâner, regarder. Aucun ne
//!    fuit. Ce qui ressemble à une fuite est [`CavalryHorse::ejected_for_readiness`]
//!    — la bête **désarçonne** son cavalier quand elle n'est pas prête (`:530-533`).
//! 2. **« retour à l'état sauvage après un délai »** : la bête ne retourne **jamais**
//!    à l'état sauvage. Rien n'écrit `setTamed(false)` dans l'arbre, et
//!    `shouldBeSaved()` rend **toujours** vrai (`:836-840`). Le délai qui existe est
//!    [`spec::LINGER_AFTER_DISMOUNT`] (6 000 ticks, `ReturnToStableGoal.java:47`) et
//!    il mène à l'**écurie**, pas à la vie sauvage : voir
//!    [`CavalryHorse::wants_to_return_home`].
//! 3. **« avec quel objet en main »** : aucune ligne de ce lot ne teste l'objet tenu
//!    pour monter. Ce qui existe est le **bouclier** de `JobCavalry.ignoresDamage`
//!    (`JobCavalry.java:114-139`), qui ne décide pas de la montée mais des dégâts
//!    ignorés, et la selle, qui est vanilla (`AbstractHorse`) et que MineColonies
//!    n'écrit nulle part (mesuré : `grep -rn "SADDLE\|isSaddled"` sur
//!    `com/minecolonies` ne rend que deux générateurs de données, `:197` et `:902`).
//!    Le refus de montée du port porte donc les six tests que `EntityAICavalry`
//!    écrit, et rien sur l'objet.
//!
//! # La mort du cavalier, et ce que devient la bête
//!
//! Le Java **n'a pas de crochet de mort du cavalier**. Ce qui se passe est la
//! conséquence de deux mécaniques déjà écrites : `Entity.stopRiding` passe par
//! `removePassenger` (`:406-411`), donc `lastDismountTime` est posé à l'instant de
//! la mort ; et la réservation n'est **pas** effacée, donc elle expire par
//! [`spec::RESERVATION_EXPIRATION_LIMIT`] ticks de `tick` (`:517-528`). Six mille
//! ticks plus tard la bête rentre à l'écurie. C'est [`CavalryHorse::rider_died`],
//! et elle ne fait rien d'autre que cela : le port n'invente pas un deuil.

use crate::ai::facts::Pos;
use crate::jobs::kinds::militaire::MOUNT_DAMAGE_SPLIT;
use crate::util::attributes::{self, Modifier};

use super::spec::{self, Blow};
use super::state::{CavalryHorse, Job, Reservation, Rider, Uuid};

// ---------------------------------------------------------------------------
// 1. Apparaître : la conversion d'un cheval vanilla (`:660-756`)
// ---------------------------------------------------------------------------

/// Ce que `createFromVanilla` lit sur le cheval vanilla avant de le convertir
/// (`:671-696`).
///
/// Les champs sont exactement les six lectures du Java plus les trois attributs :
/// c'est le monde qui les donne, et le port ne les devine pas.
#[derive(Clone, Debug, PartialEq)]
pub struct VanillaHorse {
    /// `vanilla.isAlive()` (`:668`).
    pub alive: bool,
    /// `vanilla.isVehicle()` (`:668`) : une bête qui porte déjà quelqu'un n'est pas
    /// convertie.
    pub is_vehicle: bool,
    /// `vanilla.isTamed()` (`:671`).
    pub tamed: bool,
    /// `vanilla.getOwnerUUID()` (`:672`).
    pub owner: Option<[i32; 4]>,
    /// `vanilla.getTemper()` (`:673`).
    pub temper: i32,
    /// `vanilla.getHealth()` (`:674`).
    pub health: f32,
    /// `vanilla.hasCustomName() ? getName().getString() : null` (`:675`).
    pub custom_name: Option<String>,
    /// `vanilla instanceof Horse h ? h.getVariant() : null` (`:689-693`).
    pub variant: Option<[u8; 2]>,
    /// `getAttribute(Attributes.MAX_HEALTH)` base value, `None` si l'attribut
    /// manque (`:677`, `:681-683`).
    pub max_health: Option<f32>,
    /// `getAttribute(Attributes.MOVEMENT_SPEED)` base value (`:678`, `:685`).
    pub movement_speed: Option<f64>,
    /// `getAttribute(Attributes.JUMP_STRENGTH)` (`:679`) — lu par le Java puis jeté
    /// (`:686`, voir [`spec::CONVERTED_JUMP_STRENGTH`]). Gardé ici pour que le test
    /// puisse montrer qu'il ne sert à rien.
    pub jump_strength: Option<f64>,
    /// `vanilla.getLeashHolder()` (`:696`).
    pub leash_holder: Option<Uuid>,
}

/// Pourquoi une conversion est refusée : `createFromVanilla` rend `null`
/// (`:662`, `:668`, `:699-700`).
// exhaustive: the three null returns of `createFromVanilla`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnRefusal {
    /// `if (level.isClientSide) return null;` (`:662`).
    ClientSide,
    /// `!vanilla.isAlive()` (`:668`).
    NotAlive,
    /// `vanilla.isVehicle()` (`:668`).
    HasRider,
    /// `vanilla.convertTo(ModEntities.CAVALRY_HORSE, true)` a rendu `null`
    /// (`:699-700`).
    ConversionFailed,
}

impl SpawnRefusal {
    /// Le nom du refus, pour une ligne de journal ou un test.
    pub const fn name(self) -> &'static str {
        match self {
            SpawnRefusal::ClientSide => "client_side",
            SpawnRefusal::NotAlive => "not_alive",
            SpawnRefusal::HasRider => "has_rider",
            SpawnRefusal::ConversionFailed => "conversion_failed",
        }
    }

    /// La ligne qui refuse.
    pub const fn source(self) -> &'static str {
        match self {
            SpawnRefusal::ClientSide => "CavalryHorseEntity.java:662",
            SpawnRefusal::NotAlive | SpawnRefusal::HasRider => "CavalryHorseEntity.java:668",
            SpawnRefusal::ConversionFailed => "CavalryHorseEntity.java:699-700",
        }
    }
}

/// `createFromVanilla` (`:660-756`) : le cheval vanilla devient une bête de
/// cavalerie, avec **six attributs et trois propriétés recopiés**.
///
/// L'ordre du Java est gardé : les attributs d'abord (`:703-720`), la santé ensuite
/// (`:722`), l'état `AbstractHorse` (`:724-728`), l'apparence (`:730-734`), le nom et
/// la laisse (`:736-745`), et l'enregistrement à la colonie en dernier (`:747-753`).
///
/// `colony_id` et `animal_id` sont les deux valeurs que
/// `colony.getAnimalManager().createAndRegisterAnimalData(cav)` (`:747`) rend à
/// l'appelant : Java les obtient d'un gestionnaire que le port n'a pas, l'appelant
/// les a déjà.
///
/// **Ce que la conversion ne copie pas, et c'est un fait du Java** : la force de
/// saut est posée à 0,7 quelle que soit la valeur lue (`:686`), et la santé est
/// **plafonnée** à la nouvelle maximale (`:722`), donc une bête blessée reste
/// blessée et une bête au-dessus de sa nouvelle maximale redescend.
pub fn from_vanilla(
    colony_id: i32,
    animal_id: i32,
    at: Pos,
    vanilla: &VanillaHorse,
) -> Result<CavalryHorse, SpawnRefusal> {
    if !vanilla.alive {
        return Err(SpawnRefusal::NotAlive);
    }
    if vanilla.is_vehicle {
        return Err(SpawnRefusal::HasRider);
    }

    let max_health = spec::converted_max_health(vanilla.max_health);
    if !max_health.is_finite() {
        return Err(SpawnRefusal::ConversionFailed);
    }
    let speed = spec::converted_movement_speed(vanilla.movement_speed);
    if !speed.is_finite() {
        return Err(SpawnRefusal::ConversionFailed);
    }
    if !vanilla.health.is_finite() {
        return Err(SpawnRefusal::ConversionFailed);
    }

    let max_health = max_health as f32;
    let mut horse = CavalryHorse::scene(at, max_health);
    // `:720` — `cav.setMaxUpStep(1.1F)` : déjà posé par le constructeur du Java
    // (`:161`) et reposé ici, donc la bête convertie monte les mêmes marches.
    // `:722` — `cav.setHealth((float) Math.min(health, maxHealth))`
    horse.health = vanilla.health.min(max_health);
    // `:724-728` — `setTamed`, `setOwnerUUID`, `setTemper`, `setPersistenceRequired`.
    // Les trois premiers ne sont pas des champs que ce module décide : la bête les
    // porte pour le rapport, et `persistence_required` est dans [`SpawnedFlags`].
    horse.set_colony_id(colony_id);
    horse.set_animal_id(animal_id);
    horse.set_animal_data(true);
    // `:747-749` — `createAndRegisterAnimalData`, `setAnimalData`, `setColonyId`.
    // `:752` — `animalData.setCombatCooldown((float) maxHealth)` : la bête sort de
    // conversion **non prête**, et c'est ce qui la fait désarçonner son premier
    // cavalier si personne ne l'a nourrie.
    horse.set_cooldown(spec::fresh_cooldown(max_health));
    // `:753` — `animalData.markDirty()`. Le port n'a pas de drapeau « sale » : la
    // sauvegarde est l'affaire de l'attachement (`super::persistence`).
    Ok(horse)
}

/// Les deux propriétés que la conversion pose sur l'entité et que le port nomme
/// plutôt que de les perdre : `setPersistenceRequired()` (`:728`) et la laisse
/// recopiée (`:742-745`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpawnedFlags {
    /// `cav.setPersistenceRequired()` (`:728`) : la bête ne se désélectionne pas.
    pub persistence_required: bool,
    /// `cav.setLeashedTo(leashHolder, true)` (`:742-745`).
    pub leashed_to: Option<Uuid>,
    /// `cav.setCustomName(Component.literal(customName))` (`:737-740`).
    pub custom_name: Option<String>,
    /// `cav.setVariant(variant)` (`:731-734`).
    pub variant: Option<[u8; 2]>,
}

impl SpawnedFlags {
    /// Ce qu'une conversion donnée pose, et ce qu'elle ne pose pas.
    pub fn of(vanilla: &VanillaHorse) -> SpawnedFlags {
        SpawnedFlags {
            persistence_required: true,
            leashed_to: vanilla.leash_holder,
            custom_name: vanilla.custom_name.clone(),
            variant: vanilla.variant,
        }
    }
}

// ---------------------------------------------------------------------------
// 2. S'enregistrer à la colonie (`:227-246`, `AnimalColonyHandler.java:54-84`)
// ---------------------------------------------------------------------------

/// Ce que le premier tick d'une bête fait de sa colonie (`:227-246`).
// exhaustive: the three exits of `aiStep`'s registration block
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enrolment {
    /// Une colonie a été trouvée et adoptée : `setColonyId(colonyId)` (`:245`), et
    /// des données d'animal créées si la bête n'en avait pas (`:239-242`).
    Adopted {
        /// `colony.getID()`.
        colony_id: i32,
        /// L'identifiant que `createAndRegisterAnimalData` a rendu, `0` quand la
        /// bête en avait déjà.
        animal_id: i32,
    },
    /// Rien à faire : la bête connaît déjà sa colonie (`:227` non nul).
    Unchanged,
    /// `colony == null` (`:234-237`) : `return`, c'est-à-dire **le reste de `aiStep`
    /// est sauté** — donc pas d'enregistrement ce tick-là.
    NoColony,
}

/// Pourquoi une bête est **retirée** du monde à l'enregistrement
/// (`AnimalColonyHandler.java:65-78`, `AnimalManager.java:76-96`).
// exhaustive: the four `remove(DISCARDED)` paths of the two classes
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Discard {
    /// `colonyId == 0` (`AnimalColonyHandler.java:65`).
    ZeroColonyId,
    /// `animal.getManagedAnimalId() == 0` (`AnimalColonyHandler.java:65`).
    ZeroAnimalId,
    /// `IColonyManager.getColonyByWorld(colonyId, level)` a rendu `null`
    /// (`AnimalColonyHandler.java:74-79`).
    UnknownColony,
    /// `animalMap.get(animal.getManagedAnimalId()) == null`
    /// (`AnimalManager.java:80`) : l'identifiant que la bête a sauvegardé ne
    /// correspond à **aucun** enregistrement de la colonie.
    UnknownRecord,
    /// `!animalEntity.getUUID().equals(data.getUUID())`
    /// (`AnimalManager.java:89-91`) : l'enregistrement existe, mais il appartient à
    /// une autre entité. C'est le seul refus qui dépend de l'**identité** de la
    /// bête, et c'est pourquoi le port la porte.
    UuidMismatch,
}

impl Discard {
    /// Le nom du refus.
    pub const fn name(self) -> &'static str {
        match self {
            Discard::ZeroColonyId => "zero_colony_id",
            Discard::ZeroAnimalId => "zero_animal_id",
            Discard::UnknownColony => "unknown_colony",
            Discard::UnknownRecord => "unknown_record",
            Discard::UuidMismatch => "uuid_mismatch",
        }
    }
}

/// Ce que l'enregistrement rend.
// exhaustive: `registerWithColony` either returns early, registers, or discards
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Registration {
    /// Déjà enregistrée : `if (registered) return;` (`:56-59`).
    AlreadyRegistered,
    /// `registered = true` et `registerAnimal` (`:81-83`).
    Registered,
    /// `remove(RemovalReason.DISCARDED)` (`:68`, `:77`).
    Discarded(Discard),
}

impl CavalryHorse {
    /// `aiStep`'s colony block (`:227-246`) : une bête apparue par `/summon` adopte
    /// la colonie la plus proche.
    ///
    /// `closest_colony` est la réponse de
    /// `IColonyManager.getClosestColony(level, blockPosition())` (`:232`) ;
    /// `new_animal_id` est celle de `createAndRegisterAnimalData` (`:241`), que le
    /// Java n'appelle que si la bête n'a pas de données (`:239`).
    ///
    /// **Côté client, rien** (`:230`, `:248`) : le Java sépare les deux branches et
    /// la création de données n'a lieu que côté serveur.
    pub fn enter_world(
        &mut self,
        server_side: bool,
        closest_colony: Option<i32>,
        new_animal_id: i32,
    ) -> Enrolment {
        if self.colony_id() != 0 || !server_side {
            return Enrolment::Unchanged;
        }
        let Some(colony_id) = closest_colony else {
            return Enrolment::NoColony;
        };
        let animal_id = if self.has_animal_data() {
            0
        } else {
            self.set_animal_data(true);
            self.set_animal_id(new_animal_id);
            new_animal_id
        };
        self.set_colony_id(colony_id);
        Enrolment::Adopted {
            colony_id,
            animal_id,
        }
    }

    /// `registerWithColony` (`AnimalColonyHandler.java:54-84`) puis
    /// `registerAnimal` (`AnimalManager.java:76-130`), dont le seul travail est de
    /// **retirer** la bête quand ses identifiants, sa colonie ou son identité ne
    /// tiennent pas.
    ///
    /// `colony_found` est la réponse de
    /// `IColonyManager.getColonyByWorld(colonyId, level())`
    /// (`AnimalColonyHandler.java:72`), et `record_uuid` celle du champ
    /// `AnimalData.uuid` de l'enregistrement `animal_id` dans le registre de la
    /// colonie (`AnimalManager.java:87`), `None` quand il n'y en a pas.
    ///
    /// **Le registre existe déjà** : `crate::manager_03::animal::Registry` porte
    /// `AnimalManager` et son `get`/`register`. Ce module ne le double pas — il
    /// demande au registre l'UUID de l'enregistrement et applique le verdict de
    /// Java. Le port n'a pas d'index de colonies (`src/wiring.rs:32-37`), donc les
    /// deux réponses arrivent en paramètre, comme `crate::entity_mobs::state` reçoit
    /// `main_pos`.
    pub fn register_with_colony(
        &mut self,
        colony_found: bool,
        record_uuid: Option<Uuid>,
    ) -> Registration {
        if self.is_registered() {
            return Registration::AlreadyRegistered;
        }
        // `AnimalColonyHandler.java:61` — `this.colonyId = registeringToColony`
        if self.colony_id() == 0 {
            return Registration::Discarded(Discard::ZeroColonyId);
        }
        // `:63` — `animal.setManagedAnimalId(animalID)` puis `:65`
        let animal_id = self.animal_id();
        if animal_id == 0 {
            return Registration::Discarded(Discard::ZeroAnimalId);
        }
        // `:72-79` — la colonie inconnue retire aussi la bête.
        if !colony_found {
            return Registration::Discarded(Discard::UnknownColony);
        }
        // `AnimalManager.java:80` — pas d'enregistrement sous cet identifiant.
        let Some(record_uuid) = record_uuid else {
            return Registration::Discarded(Discard::UnknownRecord);
        };
        // `AnimalManager.java:89-91` — l'enregistrement est celui d'une autre bête.
        if record_uuid != self.uuid {
            return Registration::Discarded(Discard::UuidMismatch);
        }
        // `:82-83` — `colony.getAnimalManager().registerAnimal(animal); registered = true;`
        self.set_registered(true);
        Registration::Registered
    }
}

// ---------------------------------------------------------------------------
// 3. Monter : la réservation, puis la selle (`EntityAICavalry.java:168-263`)
// ---------------------------------------------------------------------------

/// Pourquoi une monture est refusée (`EntityAICavalry.java:308-343`).
// exhaustive: the six tests of `isAvailableFor` plus the level check
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MountRefusal {
    /// `horse.level() != worker.level()` (`:310`).
    OtherLevel,
    /// `!h.isAlive()` (`:336`).
    Dead,
    /// `!h.getPassengers().isEmpty()` (`:337`) — et le passager n'est pas le
    /// demandeur (`:244` teste les deux).
    Occupied,
    /// `h.isBaby()` (`:339`).
    Baby,
    /// `h.reservedBy() != null && !reservedBy().equals(reserver)` (`:340`).
    ReservedByOther(Uuid),
    /// `!h.isReadyForCombat()` (`:341`).
    NotReadyForCombat,
    /// `!EntitySelector.NO_SPECTATORS.test(h)` (`:342`).
    Spectator,
}

impl MountRefusal {
    /// Le nom du refus.
    pub const fn name(self) -> &'static str {
        match self {
            MountRefusal::OtherLevel => "other_level",
            MountRefusal::Dead => "dead",
            MountRefusal::Occupied => "occupied",
            MountRefusal::Baby => "baby",
            MountRefusal::ReservedByOther(_) => "reserved_by_other",
            MountRefusal::NotReadyForCombat => "not_ready_for_combat",
            MountRefusal::Spectator => "spectator",
        }
    }

    /// La ligne qui refuse.
    pub const fn source(self) -> &'static str {
        match self {
            MountRefusal::OtherLevel => "EntityAICavalry.java:310",
            MountRefusal::Dead => "EntityAICavalry.java:336",
            MountRefusal::Occupied => "EntityAICavalry.java:337",
            MountRefusal::Baby => "EntityAICavalry.java:339",
            MountRefusal::ReservedByOther(_) => "EntityAICavalry.java:340",
            MountRefusal::NotReadyForCombat => "EntityAICavalry.java:341",
            MountRefusal::Spectator => "EntityAICavalry.java:342",
        }
    }
}

/// Pourquoi une réservation est refusée (`:1021-1033`) : sans données d'animal, il
/// n'y a rien à écrire, et Java se contente d'un avertissement (`:1030`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReserveRefusal {
    /// `animalData == null` (`:1023`, `:1028-1031`).
    NoAnimalData,
}

impl ReserveRefusal {
    /// Le nom du refus.
    pub const fn name(self) -> &'static str {
        "no_animal_data"
    }
}

impl CavalryHorse {
    /// Les six tests de `isAvailableFor` (`:334-343`), dans l'ordre du Java, plus
    /// celui de `validateMountTarget` (`:310`).
    ///
    /// **Ce que le Java ne teste pas, et qui surprend** : `isTamed()`. Le
    /// commentaire de `:319` annonce « alive, riderless, adult, tamed, not
    /// reserved » et le corps de `:336-343` **n'a pas** le test de dressage. Une
    /// bête non dressée est donc une monture valable pour un cavalier — c'est ce que
    /// le test `an_untamed_horse_is_still_a_valid_mount` épingle, et c'est une
    /// divergence entre le commentaire et le code, pas une erreur de portage.
    pub fn may_be_mounted_by(
        &self,
        rider: &Rider,
        same_level: bool,
        spectator: bool,
    ) -> Result<(), MountRefusal> {
        if !same_level {
            return Err(MountRefusal::OtherLevel);
        }
        if !self.alive {
            return Err(MountRefusal::Dead);
        }
        if !self.riderless() {
            return Err(MountRefusal::Occupied);
        }
        if self.baby {
            return Err(MountRefusal::Baby);
        }
        if let Some(owner) = self.reserved_by() {
            if owner != rider.id {
                return Err(MountRefusal::ReservedByOther(owner));
            }
        }
        if !self.is_ready_for_combat() {
            return Err(MountRefusal::NotReadyForCombat);
        }
        if spectator {
            return Err(MountRefusal::Spectator);
        }
        Ok(())
    }

    /// `reserve(reserver)` (`:1021-1033`) : pose `owner` **et remet le compteur à
    /// zéro** (`:1026`).
    ///
    /// Java ne rafraîchit pas une réservation existante : il l'écrase. Un second
    /// réservant prend donc la bête au premier, ce que `EntityAICavalry` évite par
    /// son test de disponibilité (`:340`) et non par un verrou.
    pub fn reserve(&mut self, by: Uuid) -> Result<(), ReserveRefusal> {
        if !self.has_animal_data() {
            return Err(ReserveRefusal::NoAnimalData);
        }
        self.set_reservation(Some(Reservation { by, ticks: 0 }));
        Ok(())
    }

    /// `clearReservation()` (`:1039-1050`) : `owner = null` et compteur à zéro.
    pub fn clear_reservation(&mut self) -> Result<(), ReserveRefusal> {
        if !self.has_animal_data() {
            return Err(ReserveRefusal::NoAnimalData);
        }
        self.set_reservation(None);
        Ok(())
    }

    /// `clearFor(reserver)` (`:1058-1070`) : n'efface que si c'est **le même**
    /// réservant, et répond s'il a effacé.
    pub fn clear_for(&mut self, reserver: Uuid) -> bool {
        if self.reserved_by() == Some(reserver) {
            self.set_reservation(None);
            return true;
        }
        false
    }

    /// `addPassenger(passenger)` (`:393-399`) : la laisse **tombe**
    /// (`dropLeash(true, false)`) et `lastDismountTime` repasse à `-1`.
    ///
    /// Le passage de `-1` est ce qui compte : c'est lui qui efface la fenêtre
    /// d'attente de 6 000 ticks quand un cavalier remonte.
    pub fn board(&mut self, rider: Rider) -> Result<(), MountRefusal> {
        if !self.riderless() {
            return Err(MountRefusal::Occupied);
        }
        self.passengers.push(rider);
        // `:397` — `dropLeash(true, false)` : la laisse est lâchée sans rendre le
        // licol (`false`), donc le joueur ne récupère pas l'objet.
        self.leashed_to_citizen = false;
        // `:398` — `lastDismountTime = -1`
        self.set_last_dismount(None);
        // `getControllingPassenger()` n'est **pas** posé ici : c'est une réponse du
        // monde (voir le champ), et elle peut être nulle même avec un passager — le
        // Java la relit à `:535` au tick suivant. L'appelant la rafraîchit.
        Ok(())
    }

    /// La séquence entière de `findMount` (`:168-263`) : valider, réserver, monter,
    /// puis **lever la réservation une fois monté** (`:256`).
    ///
    /// C'est cette dernière ligne qui rend la réservation une location et non un
    /// propriété : elle ne survit pas à la montée, et `hasReservation()` est faux
    /// sur une bête sellée.
    ///
    /// **Ce que la fonction ne fait pas** : marcher jusqu'à la bête
    /// (`walkToPos`, `:231-234`), que `:236-242` et `:244-250` testent entre-temps —
    /// c'est l'appelant qui les constate et qui rappelle. Les deux refus qui en
    /// sortent (`:239` morte, `:247` prise par un autre) sont déjà
    /// [`MountRefusal::Dead`] et [`MountRefusal::Occupied`], donc la boucle du
    /// cavalier se contente de les relire.
    pub fn try_mount(
        &mut self,
        rider: Rider,
        same_level: bool,
        spectator: bool,
    ) -> Result<(), MountRefusal> {
        self.may_be_mounted_by(&rider, same_level, spectator)?;
        // `:229` — `targetMount.reserve(worker)` ; une bête sans données d'animal
        // ne peut pas être réservée, et Java l'avertit sans refuser (`:1028-1031`).
        // Le refus, lui, vient de `hasCavalryRider`/des données au tick suivant.
        let _ = self.reserve(rider.id);
        self.board(rider)?;
        // `:256` — `targetMount.clearFor(worker)` : la réservation est levée.
        let _ = self.clear_for(rider.id);
        Ok(())
    }

    /// `removePassenger(passenger)` (`:406-411`) : `lastDismountTime =
    /// level().getGameTime()`.
    ///
    /// Rend vrai si quelqu'un est descendu ; un `false` ne pose **pas** de temps,
    /// ce qui est exactement le comportement de Java quand la liste est vide.
    pub fn dismount(&mut self, who: Uuid, now: i64) -> bool {
        let before = self.passengers.len();
        self.passengers.retain(|rider| rider.id != who);
        if self.passengers.len() == before {
            return false;
        }
        // Une bête sans passager n'a pas de passager conducteur : c'est la seule
        // déduction que le port se permette sur ce fait, et elle est vraie par
        // définition de `getControllingPassenger` (il rend *un* passager).
        if self.passengers.is_empty() {
            self.controlling = None;
        }
        self.set_last_dismount(Some(now));
        true
    }

    /// La mort du cavalier : `stopRiding` passe par `removePassenger` (`:406-411`),
    /// donc la bête note l'instant, et **rien d'autre ne change**.
    ///
    /// La réservation n'est pas effacée : elle expirera par
    /// [`CavalryHorse::tick`] au bout de 200 ticks, et la bête rentrera 6 000 ticks
    /// après la descente si elle n'est pas reprise. Les deux délais sont rendus pour
    /// que l'appelant puisse les journaliser, et aucun n'est décidé ici.
    pub fn rider_died(&mut self, who: Uuid, now: i64) -> RiderDeath {
        let dismounted = self.dismount(who, now);
        RiderDeath {
            dismounted,
            lingering_ticks: if dismounted {
                Some(spec::LINGER_AFTER_DISMOUNT)
            } else {
                None
            },
            reservation_expires_in: if self.has_reservation() {
                Some(spec::RESERVATION_EXPIRATION_LIMIT.saturating_sub(
                    self.reservation().map_or(0, |reservation| reservation.ticks),
                ))
            } else {
                None
            },
        }
    }
}

/// Ce que la mort d'un cavalier laisse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RiderDeath {
    /// La bête a-t-elle senti quelqu'un descendre.
    pub dismounted: bool,
    /// Le délai avant qu'elle ne rentre à l'écurie, si elle vient de descendre.
    pub lingering_ticks: Option<i64>,
    /// Les ticks qui restent à la réservation, si elle en avait une.
    pub reservation_expires_in: Option<u32>,
}

// ---------------------------------------------------------------------------
// 4. Le tick (`:511-576`)
// ---------------------------------------------------------------------------

/// Un nœud du chemin à venir, réduit à la question que
/// `upcomingPathRequiresClimbing` lui pose (`:600-613`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LadderNode {
    /// `node instanceof PathPointExtended extended && extended.isOnLadder()`
    /// (`:604`).
    pub on_ladder: bool,
    /// Le repli : `level().getBlockState(...).getBlock() instanceof LadderBlock`
    /// (`:610`).
    pub ladder_block: bool,
}

impl LadderNode {
    /// Un nœud d'échelle, par l'un ou l'autre des deux tests.
    pub const fn ladder() -> LadderNode {
        LadderNode {
            on_ladder: true,
            ladder_block: false,
        }
    }

    /// Un nœud d'échelle par le seul repli de bloc.
    pub const fn ladder_block() -> LadderNode {
        LadderNode {
            on_ladder: false,
            ladder_block: true,
        }
    }

    /// Un nœud ordinaire.
    pub const fn ground() -> LadderNode {
        LadderNode {
            on_ladder: false,
            ladder_block: false,
        }
    }

    /// `extended.isOnLadder() || block instanceof LadderBlock` (`:604`, `:610`).
    pub const fn is_ladder(self) -> bool {
        self.on_ladder || self.ladder_block
    }
}

/// `upcomingPathRequiresClimbing` (`:590-617`) : l'échelle est cherchée dans les
/// **huit** nœuds qui suivent le prochain.
///
/// La fenêtre est inclusive aux deux bouts (`for (int i = start; i <= end; i++)`),
/// et `end` est borné par le dernier nœud (`Math.min(getNodeCount() - 1, start + 8)`)
/// — donc huit nœuds après `start` au plus, c'est-à-dire **neuf** regardés.
pub fn upcoming_path_requires_climbing(nodes: &[LadderNode], next_index: usize) -> bool {
    if nodes.is_empty() || next_index >= nodes.len() {
        return false;
    }
    let end = (nodes.len() - 1).min(next_index + spec::CLIMB_LOOKAHEAD_NODES);
    nodes[next_index..=end]
        .iter()
        .any(|node| node.is_ladder())
}

/// Ce qu'un tick a changé, et ce que l'appelant doit faire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TickOutcome {
    /// La réservation a expiré (`:517-528`).
    pub reservation_expired: bool,
    /// La bête a désarçonné tout le monde parce qu'elle n'est pas prête
    /// (`:530-533`) : c'est le seul « lâcher » du lot, et il n'est pas une fuite.
    pub ejected_for_readiness: bool,
    /// Le chemin monté passe une échelle : le cavalier descend et la navigation
    /// s'arrête (`:567-573`).
    pub dismounted_for_ladder: bool,
    /// Le cap du cavalier après alignement (`:538-541`), quand il y a un cavalier.
    pub rider_yaw: Option<f32>,
}

impl CavalryHorse {
    /// `tick()` (`:511-576`), dans l'ordre du Java : la réservation, la
    /// disponibilité, l'alignement du cavalier, l'échelle.
    ///
    /// `rider_yaw` est le cap du citoyen qui conduit (lu `:539`) et `horse_yaw`
    /// celui de la bête (`:538`) ; `ladder_ahead` est la réponse de
    /// [`upcoming_path_requires_climbing`] sur le chemin courant.
    ///
    /// **La ligne qui étonne** : `:530-533` désarçonne **tous** les passagers dès
    /// que la bête n'est pas prête, c'est-à-dire tant que son compte à rebours est
    /// au-dessus de `maxHealth * .66`. Une bête fraîchement convertie (`:752`) fait
    /// tomber son cavalier à la première selle. Le `stopRiding` passe par
    /// `removePassenger`, donc la fenêtre d'attente repart à chaque fois
    /// (`:410`).
    pub fn tick(
        &mut self,
        now: i64,
        server_side: bool,
        rider_yaw: Option<f32>,
        horse_yaw: f32,
        ladder_ahead: bool,
    ) -> TickOutcome {
        let mut outcome = TickOutcome {
            reservation_expired: false,
            ejected_for_readiness: false,
            dismounted_for_ladder: false,
            rider_yaw: None,
        };
        // `:515` — `if (level().isClientSide) return;`
        if !server_side {
            return outcome;
        }
        // `:517-528` — la réservation s'incrémente, et se lève **au-delà** de 200.
        if let Some(reservation) = self.reservation() {
            if reservation.ticks > spec::RESERVATION_EXPIRATION_LIMIT {
                let _ = self.clear_reservation();
                self.set_reservation_ticks(0);
                outcome.reservation_expired = true;
            } else {
                self.set_reservation_ticks(reservation.ticks + 1);
            }
        }
        // `:530-533` — pas prête, tout le monde descend.
        if !self.is_ready_for_combat() && !self.passengers.is_empty() {
            self.passengers.clear();
            self.controlling = None;
            self.set_last_dismount(Some(now));
            outcome.ejected_for_readiness = true;
        }
        // `:535-575` — le cavalier qui conduit : alignement, regard, échelle.
        if let Some(rider) = self.controlling {
            if rider.is_cavalry() {
                if let Some(current_yaw) = rider_yaw {
                    outcome.rider_yaw = Some(spec::approach_yaw(
                        current_yaw,
                        horse_yaw,
                        spec::RIDER_ALIGN_MAX_STEP_DEGREES,
                    ));
                }
                // `:567-573` — une échelle sur le chemin monté : on descend, et la
                // navigation s'arrête. Le `return` du Java saute le reste du tick.
                if ladder_ahead {
                    self.passengers.retain(|passenger| passenger.id != rider.id);
                    if self.passengers.is_empty() {
                        self.controlling = None;
                    }
                    self.set_last_dismount(Some(now));
                    outcome.dismounted_for_ladder = true;
                }
            }
        }
        outcome
    }
}

// ---------------------------------------------------------------------------
// 5. Encaisser (`:850-894`), et le coup que le cavalier renvoie
// (`EntityCitizen.java:1356-1377`)
// ---------------------------------------------------------------------------

/// Ce qu'un coup a fait à la bête.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blown {
    /// Ce qui part à `super.hurt` (`:893`), c'est-à-dire **après** les trois
    /// facteurs et le bonus d'armure — ce que la santé perd dépend ensuite de
    /// l'armure vanilla, que le port ne calcule pas.
    pub to_health: f32,
    /// Le compte à rebours après le coup (`:889`), borné par
    /// `AnimalData.setCombatCooldown` (`AnimalData.java:404-408`).
    pub cooldown: f32,
}

/// Pourquoi un coup n'est pas traité (`:854-857`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlowRefusal {
    /// `if (level().isClientSide) return true;` (`:854-857`) : le client ne calcule
    /// ni dégât ni compte à rebours, il répond « vrai » et s'arrête là.
    ClientSide,
}

impl BlowRefusal {
    /// Le nom du refus.
    pub const fn name(self) -> &'static str {
        "client_side"
    }
}

impl CavalryHorse {
    /// `hurt(damageSource, damageAmount)` (`:850-894`) : trois facteurs de source,
    /// un bonus de recherche, puis `cooldown += damage * .40`.
    ///
    /// L'ordre du Java est gardé, et il compte : une explosion de creeper est
    /// d'abord divisée par `.30f` (`:864`), l'enlisement est annulé ensuite
    /// (`:869`), le projectile multiplie après (`:875`), et **l'armure de recherche
    /// s'applique en dernier** (`:878-885`). Le compte à rebours ne reçoit que ce
    /// qui reste (`:889`).
    pub fn blown(&mut self, blow: Blow, amount: f32, client_side: bool) -> Result<Blown, BlowRefusal> {
        if client_side {
            return Err(BlowRefusal::ClientSide);
        }
        let after_tags = blow.after_tags(amount);
        let to_health = Blow::after_mount_armour(after_tags, self.mount_armour_bonus);
        // `:887-891` — `setCombatCooldown(getCombatCooldown() + damageAmount * .40)`,
        // écrit seulement s'il y a des données d'animal.
        if self.has_animal_data() {
            self.set_cooldown(self.cooldown() + to_health * spec::COOLDOWN_IMPACT);
        }
        Ok(Blown {
            to_health,
            cooldown: self.cooldown(),
        })
    }

    /// Le coup que le **cavalier** encaisse et dont une part retombe sur la bête
    /// (`EntityCitizen.java:1356-1377`).
    ///
    /// Trois lignes, et chacune compte :
    /// - `damageInc = Math.min(damage, getMaxHealth() * 0.2f)` (`:1358`) : le coup
    ///   est d'abord **plafonné** au cinquième de la santé du cavalier ;
    /// - `horseSplit = cav.getMountDamageSplit() * damageInc` (`:1372`) : un
    ///   cinquième de ce qui reste part sur la bête
    ///   ([`MOUNT_DAMAGE_SPLIT`], `JobCavalry.java:36`) ;
    /// - `mount.hurt(damageSource, horseSplit)` (`:1375`) : la **même** source, donc
    ///   les facteurs de [`CavalryHorse::blown`] s'appliquent encore.
    ///
    /// Un cavalier qui n'est pas `JobCavalry` ne partage rien (`:1367`) : tout le
    /// coup reste sur lui, et `horse` est vide.
    pub fn rider_blown(
        &mut self,
        rider_job: Job,
        blow: Blow,
        damage: f32,
        rider_max_health: f32,
    ) -> RiderSplit {
        let capped = damage.min(rider_max_health * spec::RIDER_DAMAGE_CAP);
        if !rider_job.is_cavalry() {
            return RiderSplit {
                for_rider: capped,
                for_horse: 0.0,
                horse: None,
            };
        }
        let for_horse = MOUNT_DAMAGE_SPLIT as f32 * capped;
        let for_rider = capped - for_horse;
        let horse = self.blown(blow, for_horse, false).ok();
        RiderSplit {
            for_rider,
            for_horse,
            horse,
        }
    }
}

/// Le partage d'un coup entre le cavalier et sa bête.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RiderSplit {
    /// Ce que le cavalier encaisse (`damageInc - horseSplit`, `:1373`).
    pub for_rider: f32,
    /// Ce qui est envoyé à `mount.hurt` (`:1375`).
    pub for_horse: f32,
    /// Ce que la bête en a fait ; vide quand le cavalier n'est pas de la cavalerie.
    pub horse: Option<Blown>,
}

// ---------------------------------------------------------------------------
// 6. Se préparer au combat, et la recherche de santé de monture
// ---------------------------------------------------------------------------

/// `prepareForCombat(combatReadiness)` (`:957-962`) : le compte à rebours baisse de
/// la valeur absolue, borné à zéro.
///
/// Rend `None` quand il n'y a pas de données d'animal — le `return` de `:959`.
impl CavalryHorse {
    /// Voir la note ci-dessus. Le *montant* de récupération n'est pas ici : c'est
    /// `crate::ai_work_10::stablemaster::combat_recovery`
    /// (`EntityAIWorkStablemaster.java:486`).
    pub fn prepare_for_combat(&mut self, combat_readiness: f32) -> Option<f32> {
        if !self.has_animal_data() {
            return None;
        }
        let prepared =
            spec::prepared_cooldown(self.cooldown(), combat_readiness, self.max_health());
        self.set_cooldown(prepared);
        Some(self.cooldown())
    }
}

/// Ce qu'une mise à jour de la recherche de santé a changé.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Training {
    /// `needsHealthTraining()` était vrai et le corps a tourné (`:794-830`).
    pub applied: bool,
    /// Combien de modificateurs du bon nom ont été retirés (`:808-814`) — Java en
    /// retire **tous**, donc deux suffisent à ce que ce soit plus d'un.
    pub removed: usize,
    /// Un modificateur a-t-il été reposé (`:816-822`).
    pub added: bool,
    /// La santé maximale que l'attribut vaut après (`MULTIPLY_BASE` : `base × (1 +
    /// bonus)`), et `base` quand le bonus est nul.
    pub max_health_after: f32,
}

/// Pourquoi la recherche de santé ne peut pas être appliquée (`:794-802`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrainingRefusal {
    /// `colony == null` (`:765-770`) : sans colonie, aucune recherche, donc rien.
    NoColony,
}

impl TrainingRefusal {
    /// Le nom du refus.
    pub const fn name(self) -> &'static str {
        "no_colony"
    }
}

impl CavalryHorse {
    /// `needsHealthTraining()` (`:763-786`) : le bonus que la bête porte-t-elle
    /// est-il celui que la colonie accorde ?
    ///
    /// Trois réponses, dans l'ordre de Java :
    /// - sans colonie, **faux** (`:768-771`) — une bête orpheline n'a pas de
    ///   recherche à jour ;
    /// - si un modificateur du bon nom existe, `amount != expected` (`:777-783`) ;
    /// - sinon, `expected > 0` (`:785`) : sans modificateur et sans recherche, il n'y
    ///   a rien à faire.
    pub fn needs_health_training(&self, expected_bonus: f64) -> bool {
        if self.colony_id() == 0 {
            return false;
        }
        for modifier in self.modifiers() {
            if modifier.name == spec::MOUNT_HEALTH_RESEARCH_MODIFIER {
                return modifier.amount != expected_bonus;
            }
        }
        expected_bonus > 0.0
    }

    /// `applyHealthTraining()` (`:794-830`) : retire **tous** les modificateurs du
    /// bon nom, en pose un seul si le bonus est positif, et plafonne la santé.
    ///
    /// **La santé n'est pas rendue.** Java écrit d'abord, puis
    /// `if (getHealth() > getMaxHealth()) setHealth(getMaxHealth())` (`:824-827`) :
    /// une bête blessée reste blessée, et une bête **au-dessus** de la nouvelle
    /// maximale redescend. Le plafond est appliqué ici, pas la guérison.
    ///
    /// **Les modificateurs sont manipulés par `crate::util::attributes`** et non
    /// réécrits : `remove_named` (`AttributeModifierUtils.java:42-60`) et
    /// `clamped_health` (`:30-33`) sont déjà portés, et le test
    /// `the_training_removes_every_modifier_of_the_name_like_the_java` vérifie que
    /// deux copies partent ensemble.
    pub fn apply_health_training(
        &mut self,
        expected_bonus: f64,
        base_max_health: f32,
    ) -> Result<Training, TrainingRefusal> {
        if self.colony_id() == 0 {
            return Err(TrainingRefusal::NoColony);
        }
        if !self.needs_health_training(expected_bonus) {
            return Ok(Training {
                applied: false,
                removed: 0,
                added: false,
                max_health_after: self.max_health(),
            });
        }
        let removed = attributes::remove_named(
            self.modifiers_mut(),
            spec::MOUNT_HEALTH_RESEARCH_MODIFIER,
        );
        let mut added = false;
        if expected_bonus > 0.0 {
            attributes::add_modifier(
                self.modifiers_mut(),
                Modifier::new(spec::MOUNT_HEALTH_RESEARCH_MODIFIER, expected_bonus),
            );
            added = true;
        }
        // `MULTIPLY_BASE` (`:821`) : la maximale devient `base + base × amount`.
        let max_after = if added {
            base_max_health * (1.0 + expected_bonus as f32)
        } else {
            base_max_health
        };
        self.max_health = max_after;
        self.health = attributes::clamped_health(f64::from(self.health), f64::from(max_after)) as f32;
        Ok(Training {
            applied: true,
            removed,
            added,
            max_health_after: max_after,
        })
    }
}

// ---------------------------------------------------------------------------
// 7. Rentrer à l'écurie, ou flâner (`ReturnToStableGoal.java:126-159`)
// ---------------------------------------------------------------------------

/// Pourquoi la bête ne rentre pas.
// exhaustive: the five `return false` of `ReturnToStableGoal.canUse`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReturnRefusal {
    /// `!canStillRun()` (`:129`) — côté client, un conducteur, une réservation, ou
    /// pas de données d'animal (`:255-261`).
    NotFree,
    /// `isInStable()` (`:129`).
    AlreadyHome,
    /// Descendue depuis moins de 6 000 ticks (`:134-139`).
    Lingering,
    /// Pas d'écurie connue (`:143-147` : `!(building instanceof BuildingStable)`).
    NoStable,
    /// À moins de vingt blocs de l'écurie (`:149-154`).
    TooClose,
}

impl ReturnRefusal {
    /// Le nom du refus.
    pub const fn name(self) -> &'static str {
        match self {
            ReturnRefusal::NotFree => "not_free",
            ReturnRefusal::AlreadyHome => "already_home",
            ReturnRefusal::Lingering => "lingering",
            ReturnRefusal::NoStable => "no_stable",
            ReturnRefusal::TooClose => "too_close",
        }
    }

    /// La ligne qui refuse.
    pub const fn source(self) -> &'static str {
        match self {
            ReturnRefusal::NotFree => "ReturnToStableGoal.java:129",
            ReturnRefusal::AlreadyHome => "ReturnToStableGoal.java:129",
            ReturnRefusal::Lingering => "ReturnToStableGoal.java:134-139",
            ReturnRefusal::NoStable => "ReturnToStableGoal.java:143-147",
            ReturnRefusal::TooClose => "ReturnToStableGoal.java:149-154",
        }
    }
}

impl CavalryHorse {
    /// `ReturnToStableGoal.canUse()` (`:126-159`) : faut-il rentrer, et où.
    ///
    /// Les cinq refus sont dans l'ordre du Java, et le troisième — `Lingering` — est
    /// celui que rien d'autre ne porte : c'est **le** délai de ce lot, et il mène à
    /// l'écurie.
    ///
    /// `distance_to_home_sqr` est calculée par l'appelant
    /// ([`spec::distance_to_centre_sqr`]) : c'est une lecture du niveau, pas une
    /// décision.
    pub fn wants_to_return_home(&self, now: i64) -> Result<Pos, ReturnRefusal> {
        if !self.can_still_run() || self.is_in_stable() {
            return Err(if self.is_in_stable() {
                ReturnRefusal::AlreadyHome
            } else {
                ReturnRefusal::NotFree
            });
        }
        if self.is_lingering(now) {
            return Err(ReturnRefusal::Lingering);
        }
        let Some(home) = self.stable_building() else {
            return Err(ReturnRefusal::NoStable);
        };
        if !self.home_is_stable {
            return Err(ReturnRefusal::NoStable);
        }
        let start = spec::RETURN_START_DISTANCE;
        if self.distance_to_home_sqr <= start * start {
            return Err(ReturnRefusal::TooClose);
        }
        Ok(home)
    }

    /// `canStillRun()` (`:255-261`) : pas côté client, pas de conducteur, pas de
    /// réservation, des données d'animal.
    pub fn can_still_run(&self) -> bool {
        self.controlling.is_none() && !self.has_reservation() && self.has_animal_data()
    }
}

// ---------------------------------------------------------------------------
// 8. Ce que la bête lit du monde, et ce qu'elle en fait
// ---------------------------------------------------------------------------

impl CavalryHorse {
    /// `isHorizontalCollisionMinor(vec3)` (`:998-1003`) : toute collision
    /// horizontale mineure **estampille** l'instant avant de déléguer.
    pub fn collision_minor(&mut self, now: i64) {
        self.set_last_collision(now);
    }

    /// `configureMountedPathing` (`:166-171`) appliqué aux options du véhicule,
    /// c'est-à-dire la copie que `MinecoloniesAdvancedPathNavigate` fabrique avant
    /// d'appeler (`:362-382`).
    pub fn mounted_pathing(&self) -> spec::PathingProfile {
        spec::PathingProfile::navigation().mounted()
    }

    /// `canMate(other)` (`:491-505`) : l'espèce d'abord, le dressage **pas du
    /// tout**.
    ///
    /// Java saute explicitement `isTamed()` (`:498`) et refuse les bébés, les mules,
    /// et tout ce qui n'est pas un cheval ou un âne — donc une bête non dressée se
    /// reproduit, ce qui est le but de l'override.
    ///
    /// La candidate est donnée, pas devinée : `other == this` n'est pas une
    /// information que ce module peut lire sur une entité, et `:494` la teste en
    /// premier.
    pub fn can_mate(&self, other: MateCandidate) -> bool {
        if other.is_self {
            return false;
        }
        if self.baby || other.is_baby {
            return false;
        }
        // `:499` — une mule est refusée nommément, et le serait déjà par `:500`.
        if other.is_mule {
            return false;
        }
        // `:500-503` — `this instanceof Horse && (other instanceof Horse || other
        // instanceof Donkey)`. La bête elle-même est toujours un `Horse` : c'est le
        // type de cette structure.
        other.is_horse || other.is_donkey
    }
}

/// La candidate d'un accouplement, réduite aux six tests de `canMate` (`:491-505`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MateCandidate {
    /// `other == this` (`:494`).
    pub is_self: bool,
    /// `other instanceof Horse` (`:500`).
    pub is_horse: bool,
    /// `other instanceof Donkey` (`:500`).
    pub is_donkey: bool,
    /// `other instanceof Mule` (`:499`).
    pub is_mule: bool,
    /// `other.isBaby()` (`:496`).
    pub is_baby: bool,
}

impl MateCandidate {
    /// Un autre cheval adulte.
    pub const fn horse() -> MateCandidate {
        MateCandidate {
            is_self: false,
            is_horse: true,
            is_donkey: false,
            is_mule: false,
            is_baby: false,
        }
    }

    /// Un âne adulte.
    pub const fn donkey() -> MateCandidate {
        MateCandidate {
            is_self: false,
            is_horse: false,
            is_donkey: true,
            is_mule: false,
            is_baby: false,
        }
    }

    /// Une mule adulte.
    pub const fn mule() -> MateCandidate {
        MateCandidate {
            is_self: false,
            is_horse: false,
            is_donkey: false,
            is_mule: true,
            is_baby: false,
        }
    }

    /// Rien de tout cela : une vache, un mouton.
    pub const fn none() -> MateCandidate {
        MateCandidate {
            is_self: false,
            is_horse: false,
            is_donkey: false,
            is_mule: false,
            is_baby: false,
        }
    }
}
