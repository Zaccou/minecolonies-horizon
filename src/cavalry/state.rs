//! L'état d'un cheval de cavalerie : ce que le monde lui donne, ce que la classe
//! décide, et la phase dans laquelle il est.
//!
//! Java référence : `core/entity/other/cavalry/CavalryHorseEntity.java` (1 182
//! lignes) pour les champs et leurs accès, `core/colony/AnimalData.java` pour les
//! cinq faits que la bête ne porte pas elle-même, et `core/entity/ai/cavalry/
//! {ReturnToStableGoal,CavalryStrollGoal}.java` pour les phases qu'ils lisent.
//!
//! **Ce que ce fichier ne fait pas.** Il ne fait rien : aucune transition n'est
//! ici, elles sont dans [`super::transitions`]. Un état sans transitions est une
//! table qu'on peut lire ; c'est ce que les trente tests de ce module vérifient
//! avant qu'une règle ne bouge.
//!
//! **La division des champs est la division du Java.** D'un côté ce que le monde
//! possède (`isAlive`, `isBaby`, `getPassengers`, `isInStable`, la santé, les
//! bonus de recherche) : Java le **lit** et ne le décide pas, donc le port le prend
//! en donnée. De l'autre ce que cette classe possède et borne (`combatCooldown`,
//! la réservation, `lastDismountTime`, la colonie, l'identifiant, les
//! modificateurs) : Java l'**écrit**, donc le port le garde privé et n'y touche que
//! par des fonctions qui portent leur ligne.

use crate::ai::facts::Pos;
use crate::util::attributes::Modifier;

use super::spec;

/// L'identité d'un animal, **réutilisée** de `crate::manager_03::animal` et non
/// redéfinie : c'est `AnimalData.uuid` (`AnimalData.java:34`), quatre `int` comme
/// `CompoundTag.putUUID` les écrit.
///
/// Elle compte deux fois dans ce module : `reservedBy().equals(reserver)`
/// (`CavalryHorseEntity.java:1063`) compare deux UUID, et
/// `AnimalManager.registerAnimal` (`:89-91`) **retire** une bête dont
/// `getUUID()` ne correspond pas à celui de son enregistrement.
pub use crate::manager_03::animal::Uuid;

/// Le métier du citoyen qui monte.
///
/// Java teste `guard.getCitizenJobHandler().getColonyJob() instanceof JobCavalry`
/// (`CavalryHorseEntity.java:348`) : deux réponses suffisent, et la seconde n'est
/// pas « aucun métier » mais « un autre métier » — un citoyen non-cavalier monte
/// aussi, il ne fait simplement pas de cette bête une monture de cavalerie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two answers `instanceof JobCavalry` has
pub enum Job {
    /// `JobCavalry` (`:348`).
    Cavalry,
    /// Tout autre métier, ou aucun (`:348` faux).
    Other,
}

impl Job {
    /// `instanceof JobCavalry` (`:348`) : la seule question que ce fichier pose.
    pub const fn is_cavalry(self) -> bool {
        matches!(self, Job::Cavalry)
    }
}

/// Un passager, réduit à ce que ce module lit : de qui il s'agit, et son métier.
///
/// Java garde une référence d'entité ; le port garde l'identifiant que le monde
/// connaît (`getUUID()` réduit à la clé stable que l'appelant sait fournir, comme
/// `crate::ai_work_10::facts::PenAnimal::id`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rider {
    /// L'identifiant de l'entité — `getUUID()`, celui que `AnimalData.owner` garde
    /// et que `clearFor` compare (`:1063`).
    pub id: Uuid,
    /// Son métier.
    pub job: Job,
}

impl Rider {
    /// Un cavalier : un citoyen dont le métier est `JobCavalry` (`:348`).
    pub const fn cavalry(id: Uuid) -> Rider {
        Rider {
            id,
            job: Job::Cavalry,
        }
    }

    /// Un passager qui n'est pas cavalier — un joueur, un autre citoyen.
    pub const fn other(id: Uuid) -> Rider {
        Rider {
            id,
            job: Job::Other,
        }
    }

    /// `instanceof JobCavalry` (`:348`).
    pub const fn is_cavalry(self) -> bool {
        self.job.is_cavalry()
    }
}

/// La réservation : qui l'a posée, et depuis combien de ticks elle n'a pas été
/// rafraîchie.
///
/// Java la garde en deux endroits qu'il faut lire ensemble :
/// `animalData.owner` (`AnimalData.java:55`, l'identifiant, **sauvegardé** `:157-160`)
/// et `reservationExpiration` (`CavalryHorseEntity.java:133`, le compteur,
/// **transitoire**).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reservation {
    /// `animalData.getOwner()` : l'entité qui a réservé (`:1025`).
    pub by: Uuid,
    /// `reservationExpiration` : les ticks écoulés depuis la réservation ou le
    /// dernier `reserve` (`:1026`, `:526`).
    pub ticks: u32,
}

/// La phase d'un cheval, dérivée de ce que les buts lisent.
///
/// **Ce n'est pas un état interne du Java** — le Java n'a pas d'énumération : il a
/// six prédicats que trois buts interrogent séparément. La phase est l'ordre dans
/// lequel ces prédicats se répondent, et l'ordre est celui des gardes :
///
/// 1. `getAnimalData() == null` arrête `ReturnToStableGoal` (`:260`) et
///    `CavalryStrollGoal` (`:66`) — une bête non gérée ne fait rien.
/// 2. `getControllingPassenger() == null` est la première garde des deux buts
///    (`ReturnToStableGoal.java:258`, `CavalryStrollGoal.java:66`).
/// 3. `hasReservation()` est la deuxième (`:259`, `:66`).
/// 4. `lastDismountTime` est la troisième de `ReturnToStableGoal` (`:134-139`).
/// 5. `isInStable()` est la dernière (`:129`), et `CavalryStrollGoal` s'en sert
///    pour choisir le box (`:83-91`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the five guards the two goals ask, in their order
pub enum Phase {
    /// Aucune donnée d'animal : la bête n'est pas encore enregistrée à une colonie
    /// (`:236-242`, `:972`).
    Unmanaged,
    /// Quelqu'un est dessus (`!getPassengers().isEmpty()`).
    Ridden,
    /// Personne dessus, mais réservée (`:1089-1092`).
    Reserved,
    /// Descendue depuis moins de [`spec::LINGER_AFTER_DISMOUNT`] ticks
    /// (`ReturnToStableGoal.java:134-139`).
    Lingering,
    /// Dans son écurie (`:1119-1130`).
    Resting,
    /// Ni l'un ni l'autre : elle erre, et c'est `CavalryStrollGoal` qui parle.
    Loose,
}

/// Le cheval de cavalerie, comme état.
#[derive(Clone, Debug, PartialEq)]
pub struct CavalryHorse {
    // -----------------------------------------------------------------------
    // Ce que le monde possède : Java le lit, ne le décide pas.
    // -----------------------------------------------------------------------
    /// `blockPosition()` (`:1124`, `:232`).
    pub at: Pos,
    /// `getUUID()` : l'identité de l'entité, que
    /// `AnimalManager.registerAnimal` compare à celle de l'enregistrement avant de
    /// lier la bête (`AnimalManager.java:89-91`).
    pub uuid: Uuid,
    /// `isAlive()` (`EntityAICavalry.java:336`, `:236`).
    pub alive: bool,
    /// `isBaby()` (`EntityAICavalry.java:339`, `CavalryHorseEntity.java:496`).
    pub baby: bool,
    /// `getHealth()` (`:674`, `:824`).
    pub health: f32,
    /// `getMaxHealth()` (`:974`), c'est-à-dire **la valeur de l'attribut**, bonus de
    /// recherche compris. C'est un fait du monde : Java la lit et la borne
    /// (`:824-827`), et seule `applyHealthTraining` la fait bouger — en écrivant
    /// l'attribut (`:818-822`).
    pub max_health: f32,
    /// `getPassengers()` (`:341`, `EntityAICavalry.java:244`), dans l'ordre où Java
    /// les rend.
    pub passengers: Vec<Rider>,
    /// `getControllingPassenger()` — **fait observé, pas calculé**.
    ///
    /// Java l'appelle trois fois (`:535`, `ReturnToStableGoal.java:258`,
    /// `CavalryStrollGoal.java:66`) et ne l'écrit jamais : c'est
    /// `Entity.getControllingPassenger`, donc vanilla, et le port ne prétend pas
    /// savoir ce qui, dans la selle, le fait répondre. L'appelant le lit et le
    /// pose.
    pub controlling: Option<Rider>,
    /// `getLeashHolder() instanceof EntityCitizen` (`:362-372`), la seule chose que
    /// `hasTrainer` répond.
    pub leashed_to_citizen: bool,
    /// Le bâtiment de la maison est-il un `BuildingStable` (`:1122`) ?
    pub home_is_stable: bool,
    /// `stable.isInBuilding(this.blockPosition())` (`:1124`).
    pub home_contains_horse: bool,
    /// `distanceToSqr(building.getPosition().getX() + 0.5, …)`
    /// (`ReturnToStableGoal.java:149`) — calculée par l'appelant avec
    /// [`spec::distance_to_centre_sqr`].
    pub distance_to_home_sqr: f64,
    /// `colony.getResearchManager().getResearchEffects().getEffectStrength(MOUNT_ARMOR)`
    /// (`:878-880`).
    pub mount_armour_bonus: f32,

    // -----------------------------------------------------------------------
    // Ce que cette classe possède, et borne.
    // -----------------------------------------------------------------------
    /// `DATA_COLONY_ID` (`:85`), `0` = aucune (`:274`).
    colony_id: i32,
    /// `DATA_MANAGED_ANIMAL_ID` (`:86`), `0` = aucune.
    animal_id: i32,
    /// `animalData.getCombatCooldown()` (`:983-988`), borné par
    /// `AnimalData.setCombatCooldown` (`AnimalData.java:404-408`).
    cooldown: f32,
    /// Les modificateurs de l'attribut de santé (`:777-783`).
    modifiers: Vec<Modifier>,
    /// La réservation : `animalData.owner` (`AnimalData.java:55`) et
    /// `reservationExpiration` (`:133`) réunis, parce que Java les lit ensemble et
    /// qu'aucun des deux ne va sans l'autre.
    reservation: Option<Reservation>,
    /// `lastDismountTime` (`:143`), `None` pour le `-1` du champ.
    last_dismount: Option<i64>,
    /// `lastHorizontalCollision` (`:138`).
    last_collision: i64,
    /// `AnimalColonyHandler.registered` (`AnimalColonyHandler.java:21`) : **non
    /// sauvegardé** (`:21-34`), donc faux à chaque rechargement, ce qui est pourquoi
    /// `registerWithColony` tourne de nouveau (`:56-59`).
    registered: bool,
    /// `getAnimalData() != null` (`:972`) : le fait, et non une déduction des deux
    /// identifiants.
    /// Java distingue trois cas que des identifiants confondraient : pas de données
    /// du tout (`:239-242` en crée), des données sans identifiant d'animal (l'écurie
    /// en attribue un), et des données complètes. `AnimalColonyHandler` refuse le
    /// deuxième cas à l'enregistrement (`AnimalColonyHandler.java:65-70`), ce qui
    /// n'est pas la même chose que le premier.
    has_animal_data: bool,
    /// `logCooldown` (`:105`).
    log_cooldown: u32,
    /// `animalData.getHomeBuilding()` (`AnimalData.java:45`), `None` pour
    /// `BlockPos.ZERO`.
    home: Option<Pos>,
}

impl CavalryHorse {
    /// Une bête pleine, en vie, adulte, sans colonie, à `at`.
    ///
    /// **Ce n'est pas une règle du Java** : c'est la scène de départ des tests et
    /// des appelants sans monde. Les six zéros sont ceux des champs
    /// (`:105`, `:133`, `:138`, `:143`, `:274`, `:275`) ; la santé pleine et
    /// l'absence de colonie sont ce qu'un `/summon` laisse avant le premier tick
    /// (`:227-246`).
    pub fn scene(at: Pos, max_health: f32) -> CavalryHorse {
        CavalryHorse {
            at,
            uuid: [0, 0, 0, 0],
            alive: true,
            baby: false,
            health: max_health,
            passengers: Vec::new(),
            controlling: None,
            leashed_to_citizen: false,
            home_is_stable: false,
            home_contains_horse: false,
            distance_to_home_sqr: 0.0,
            mount_armour_bonus: 0.0,
            colony_id: 0,
            animal_id: 0,
            cooldown: 0.0,
            max_health,
            modifiers: Vec::new(),
            reservation: None,
            last_dismount: None,
            last_collision: 0,
            registered: false,
            has_animal_data: false,
            log_cooldown: 0,
            home: None,
        }
    }

    // -----------------------------------------------------------------------
    // Les accès que Java expose (`:283-330`, `:458-461`, `:983-988`, `:1077-1092`)
    // -----------------------------------------------------------------------

    /// `getColonyId()` (`:289-293`).
    pub const fn colony_id(&self) -> i32 {
        self.colony_id
    }

    /// `getManagedAnimalId()` (`:318-322`).
    pub const fn animal_id(&self) -> i32 {
        self.animal_id
    }

    /// `setColonyId` (`:295-300`).
    pub fn set_colony_id(&mut self, colony_id: i32) {
        self.colony_id = colony_id;
    }

    /// `setManagedAnimalId` (`:325-329`).
    pub fn set_animal_id(&mut self, animal_id: i32) {
        self.animal_id = animal_id;
    }

    /// `getCombatCooldown()` (`:983-988`) : `0.0` quand il n'y a pas de données
    /// d'animal.
    pub fn cooldown(&self) -> f32 {
        if self.has_animal_data() {
            self.cooldown
        } else {
            0.0
        }
    }

    /// `animalData.setCombatCooldown` (`AnimalData.java:404-408`) : écrit **borné**
    /// entre zéro et la santé maximale.
    pub fn set_cooldown(&mut self, cooldown: f32) {
        self.cooldown = spec::clamp_cooldown(cooldown, self.max_health);
    }

    /// `getMaxHealth()` (`:974`).
    pub const fn max_health(&self) -> f32 {
        self.max_health
    }

    /// `getLastDismountTime()` (`:458-461`) : `None` est le `-1` du champ (`:143`).
    pub const fn last_dismount(&self) -> Option<i64> {
        self.last_dismount
    }

    /// La dernière collision horizontale mineure (`:1001`).
    pub const fn last_collision(&self) -> i64 {
        self.last_collision
    }

    /// `getAnimalData() == null` (`:972`, `:1138-1141`) : le port n'a pas d'objet
    /// `AnimalData`, il a ses cinq faits et ce booléen dit si Java en aurait un.
    pub const fn has_animal_data(&self) -> bool {
        self.has_animal_data
    }

    /// `setAnimalData` (`:1159-1168`) : Java **ignore** une valeur nulle au lieu de
    /// l'effacer (`:1162-1165`), donc ce passeur ne peut que poser des données, pas
    /// les retirer.
    pub fn set_animal_data(&mut self, present: bool) {
        if present {
            self.has_animal_data = true;
        }
    }

    /// `AnimalColonyHandler.registered` (`AnimalColonyHandler.java:21`) : vrai une
    /// fois enchantée à une colonie, et **faux à chaque rechargement** puisque rien
    /// ne le sauvegarde.
    pub const fn is_registered(&self) -> bool {
        self.registered
    }

    /// `registered = true` (`AnimalColonyHandler.java:83`), et le `false` que le
    /// rechargement produit sans que personne ne l'écrive.
    pub fn set_registered(&mut self, registered: bool) {
        self.registered = registered;
    }

    /// `animalData.getOwner()`, la réservation sauvegardée seule
    /// (`AnimalData.java:237-240`).
    pub fn owner(&self) -> Option<Uuid> {
        self.reserved_by()
    }

    /// `animalData.setOwner` (`AnimalData.java:248-251`).
    ///
    /// **Le compteur repart à zéro**, parce que c'est ce qu'un rechargement fait :
    /// `owner` est sauvegardé (`:157-160`) et `reservationExpiration` ne l'est pas
    /// (`CavalryHorseEntity.java:133`). Java ne distingue pas les deux écritures
    /// dans `AnimalData` ; le port les réunit ici pour qu'il n'y ait qu'un état.
    pub fn set_owner(&mut self, owner: Option<Uuid>) {
        self.set_reservation(owner.map(|by| Reservation { by, ticks: 0 }));
    }

    /// `getAnimalData().getHomeBuilding()` (`:1100-1107`).
    pub const fn home(&self) -> Option<Pos> {
        self.home
    }

    /// `animalData.setHomeBuilding` (`AnimalData.java:345-349`).
    pub fn set_home(&mut self, home: Option<Pos>) {
        self.home = home;
    }

    /// Les modificateurs de l'attribut de santé (`:777`).
    pub fn modifiers(&self) -> &[Modifier] {
        &self.modifiers
    }

    /// La même liste, en écriture : c'est `AttributeInstance.addPermanentModifier`
    /// et `removeModifier` (`:808-822`).
    pub fn modifiers_mut(&mut self) -> &mut Vec<Modifier> {
        &mut self.modifiers
    }

    // -----------------------------------------------------------------------
    // Ce que la classe répond
    // -----------------------------------------------------------------------

    /// `getFirstPassenger()` (`:346`) : le premier passager, quel qu'il soit.
    pub fn first_passenger(&self) -> Option<Rider> {
        self.passengers.first().copied()
    }

    /// `hasCavalryRider()` (`:339-354`) : le **premier** passager est un citoyen
    /// dont le métier est `JobCavalry`. Une bête avec un passager non-cavalier
    /// répond faux, et Java ne regarde pas plus loin.
    pub fn has_cavalry_rider(&self) -> bool {
        self.first_passenger().is_some_and(Rider::is_cavalry)
    }

    /// `getPassengers().isEmpty()` (`:341`, `EntityAICavalry.java:337`).
    pub fn riderless(&self) -> bool {
        self.passengers.is_empty()
    }

    /// `hasTrainer()` (`:362-372`) : une laisse tenue par un citoyen.
    ///
    /// **Java ne l'appelle jamais** : mesuré, `grep -rn hasTrainer` ne rend que sa
    /// déclaration. Le commentaire de `:356-360` annonce qu'elle choisit entre la
    /// boîte étroite et la boîte large, et `EntityInitializer.java:151` passe
    /// `SLIM_W × BASE_H` **sans condition** : la méthode est morte, et le port la
    /// porte comme telle plutôt que d'inventer le choix qu'elle décrit.
    pub const fn has_trainer(&self) -> bool {
        self.leashed_to_citizen
    }

    /// `getStableBuilding()` (`:1100-1107`) : la maison, ou rien.
    pub fn stable_building(&self) -> Option<Pos> {
        self.home
    }

    /// `isInStable()` (`:1119-1130`) : il faut que la maison soit une écurie **et**
    /// que la bête soit dedans.
    pub const fn is_in_stable(&self) -> bool {
        self.home_is_stable && self.home_contains_horse
    }

    /// `shouldBeSaved()` (`:836-840`) : **toujours vrai**. Une bête de cavalerie ne
    /// disparaît pas au rechargement, même sans colonie.
    pub const fn should_be_saved(&self) -> bool {
        true
    }

    /// `isReadyForCombat()` (`:970-975`) : `cooldown <= maxHealth * .66`, et **pas
    /// de données d'animal, pas prêt** (`:972`).
    pub fn is_ready_for_combat(&self) -> bool {
        spec::ready_for_combat(self.has_animal_data(), self.cooldown, self.max_health)
    }

    /// Le seuil absolu de `:974` : `maxHealth * .66`.
    pub fn combat_threshold(&self) -> f32 {
        spec::readiness_threshold(self.max_health)
    }

    /// La jauge de `CavalryOverlayLayer.java:48-53`, `[0, 1]`.
    pub fn readiness(&self) -> f32 {
        spec::readiness(self.cooldown, self.max_health)
    }

    /// Le nombre de segments de cette jauge, `0..=5`
    /// (`CavalryOverlayLayer.java:51-53`).
    pub fn readiness_segments(&self) -> u8 {
        spec::readiness_segments(self.cooldown, self.max_health)
    }

    /// `hasReservation()` (`:1089-1092`) : `reservedBy() != null`.
    pub fn has_reservation(&self) -> bool {
        self.reserved_by().is_some()
    }

    /// `reservedBy()` (`:1077-1082`) : l'identifiant du réservant, ou rien.
    pub fn reserved_by(&self) -> Option<Uuid> {
        self.reservation.map(|reservation| reservation.by)
    }

    /// `reservedBy().equals(reserver)` (`EntityAICavalry.java:340`,
    /// `CavalryHorseEntity.java:1063`) : la même comparaison, sans le
    /// `NullPointerException` que Java risque.
    pub fn reserved_by_is(&self, id: Uuid) -> bool {
        self.reserved_by() == Some(id)
    }

    /// La réservation entière, compteur compris.
    pub const fn reservation(&self) -> Option<Reservation> {
        self.reservation
    }

    /// Écrit la réservation (les deux champs d'un coup). C'est ce que fait
    /// `reserve` (`:1021-1033`) : `owner` **et** compteur à zéro.
    pub fn set_reservation(&mut self, reservation: Option<Reservation>) {
        self.reservation = reservation;
    }

    /// Écrit le compteur seul, ce que fait `tick` (`:526`).
    pub fn set_reservation_ticks(&mut self, ticks: u32) {
        if let Some(mut reservation) = self.reservation {
            reservation.ticks = ticks;
            self.reservation = Some(reservation);
        }
    }

    /// Écrit `lastDismountTime`. `None` est le `-1` que `addPassenger` remet
    /// (`:398`), un `Some(now)` est `removePassenger` (`:410`).
    pub fn set_last_dismount(&mut self, when: Option<i64>) {
        self.last_dismount = when;
    }

    /// Écrit `lastHorizontalCollision` (`:1001`).
    pub fn set_last_collision(&mut self, when: i64) {
        self.last_collision = when;
    }

    /// `hadHorizontalCollission()` (`:1010-1013`) : l'écart est **strictement**
    /// inférieur à dix ticks.
    pub fn had_horizontal_collision(&self, now: i64) -> bool {
        now - self.last_collision < spec::COLLISION_WINDOW
    }

    /// `getLastDismountTime() > 0 && now - lastDismountTime < LINGER_AFTER_DISMOUNT`
    /// (`ReturnToStableGoal.java:134-139`).
    ///
    /// Les deux conditions comptent : `> 0` écarte le `-1` du champ **et** le tick
    /// zéro du monde, et c'est ce qui fait qu'une bête rechargée (où le champ
    /// revient à `-1`) n'attend pas du tout.
    pub fn is_lingering(&self, now: i64) -> bool {
        match self.last_dismount {
            Some(when) => when > 0 && now - when < spec::LINGER_AFTER_DISMOUNT,
            None => false,
        }
    }

    /// La phase, dans l'ordre des gardes (voir [`Phase`]).
    pub fn phase(&self, now: i64) -> Phase {
        if !self.has_animal_data() {
            Phase::Unmanaged
        } else if !self.riderless() {
            Phase::Ridden
        } else if self.has_reservation() {
            Phase::Reserved
        } else if self.is_lingering(now) {
            Phase::Lingering
        } else if self.is_in_stable() {
            Phase::Resting
        } else {
            Phase::Loose
        }
    }

    /// `isFreeToRoam()` (`CavalryStrollGoal.java:59-72`) : pas de passager
    /// conducteur, pas de réservation, des données d'animal.
    ///
    /// Les trois conditions sont celles du Java, dans son ordre, et **la première
    /// est `getControllingPassenger()`**, pas `getPassengers().isEmpty()` : un
    /// passager qui ne conduit pas ne l'empêche pas d'errer.
    pub fn is_free_to_roam(&self) -> bool {
        self.controlling.is_none() && !self.has_reservation() && self.has_animal_data()
    }

    /// La porte du journal de `logActiveGoals` (`:624-632`) : rend vrai une fois
    /// par [`spec::LOG_COOLDOWN_INTERVAL`] appels.
    ///
    /// Java décrémente puis remet le compteur à 200 quand il tombe à zéro — donc la
    /// première ligne s'écrit au **premier** appel (le champ part à 0), puis une
    /// fois tous les 201 appels. La porte est recopiée à l'identique plutôt que
    /// « corrigée » en 200, parce que le compte exact est ce que le journal montre.
    pub fn log_window(&mut self) -> bool {
        if self.log_cooldown > 0 {
            self.log_cooldown -= 1;
            return false;
        }
        self.log_cooldown = spec::LOG_COOLDOWN_INTERVAL;
        true
    }
}
