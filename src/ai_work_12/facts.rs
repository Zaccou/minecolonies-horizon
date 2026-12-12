//! Ce qu'un but de ces trois métiers demande au monde, écrit en observations.
//!
//! Référence Java : `core/entity/ai/workers/service/{EntityAIWorkEnchanter,
//! EntityAIWorkHealer,EntityAIWorkUndertaker}.java`, plus les classes qu'ils lisent —
//! `colony/buildings/modules/EnchanterStationsModule.java` (`:94-113`),
//! `colony/buildings/modules/GraveyardManagementModule.java` (`:255-332`),
//! `core/entity/ai/workers/util/Patient.java` (les trois états),
//! `core/datalistener/model/Disease.java` (les remèdes) et `colony/jobs/JobEnchanter.java`.
//!
//! **Pourquoi la moitié de base est réutilisée et l'autre non.** Le citoyen, son
//! inventaire, sa hutte et la carte de blocs existent déjà dans `crate::ai::facts` et ce
//! module les lit là ([`WorldFacts`], [`Pos`]). La moitié du métier, elle, n'existe pas :
//! `WorldFacts::job` est une `JobFacts` à deux variantes (composteur, bâtisseur) et ce
//! fichier est hors de la zone d'écriture de ce module, donc les faits des trois métiers
//! vivent dans [`ServiceJob`] et [`ServiceScene`] **enveloppe** `WorldFacts` au lieu de
//! l'étendre. Rien n'est recopié : `ServiceScene::facts` est la même valeur.
//!
//! **Aucun tirage n'est une décision.** Chaque champ `*_draw` / `*_roll` est un nombre
//! que Java a obtenu de `worker.getRandom()` ou de `MathUtils.RANDOM`. Le port ne tire
//! jamais : une décision qu'on ne peut pas rejouer ne peut pas être testée, donc
//! l'appelant fournit le nombre et le champ nomme l'appel qu'il remplace.

use mod_api::{Compound, Tag};

use crate::ai::facts::{Pos, WorldFacts};
use crate::ai::worker::Memory;
use crate::ai_build::crafter::CraftFacts;
use crate::citizens::happiness::disease::Disease;

use super::enchanter::MANA_REQ_PER_LEVEL;
use super::healer::{
    PLAYER_HEAL_MARGIN, PLAYER_MIN_WOUND, PLAYER_RANGE, REMOTE_HEALTH, REMOTE_RANGE_PER_LEVEL,
};
use super::undertaker::{
    EFFORT_BURY, EFFORT_EMPTY_GRAVE, EFFORT_RESURRECT, TOTEM_BREAK_CHANCE, WALK_RANGE_TO_GRAVE,
};

// ------------------------------------------------------------------- enchanteur

/// Un citoyen que `gatherAndDrain` peut drainer.
///
/// Référence Java : `getModuleForJob().getAssignedEntities()`
/// (`EntityAIWorkEnchanter.java:329-330`), `citizen.getCitizenData()` (`:349`) et
/// `citizenToGatherFrom.getEntity().isPresent()` (`:354`).
///
/// **`getModuleForJob()`, c'est la hutte de l'enchanteur, pas la station drainée.**
/// `getModuleForJob()` rend `(WorkerBuildingModule) job.getWorkModule()`
/// (`AbstractEntityAIBasic.java:670-673`), et `AbstractJob.getWorkModule()`
/// (`core/colony/jobs/AbstractJob.java:148-152`) est le module qui **emploie** le
/// citoyen. Java prend donc le citoyen à drainer parmi les affectés de sa **propre**
/// hutte, alors que la marche, elle, va à la station tirée (`:313-317`) : les deux
/// positions ne sont pas la même. Le port garde la règle telle quelle et laisse
/// l'appelant fournir exactement la liste que Java lirait ; savoir si MineColonies
/// voulait l'autre bâtiment est `a verifier` (aucune ligne ne le dit).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrainWorker {
    /// `AbstractEntityCitizen.getId()` : ce que la mémoire retient du choix.
    pub id: u32,
    /// `citizen.blockPosition()` : la distance que `:363` mesure.
    pub at: Pos,
    /// `citizenToGatherFrom.getEntity().isPresent()` (`:354`).
    pub present: bool,
}

impl DrainWorker {
    /// Un citoyen présent à `at`.
    pub fn present(id: u32, at: Pos) -> DrainWorker {
        DrainWorker {
            id,
            at,
            present: true,
        }
    }
}

/// Ce que l'enchanteur lit du monde (`EntityAIWorkEnchanter.java:121-433`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnchanterFacts {
    /// L'atelier, déjà porté : `getNextCraftingState()` lui appartient
    /// (`AbstractEntityAICrafting.java:298-317`) et `crate::ai_build::crafter` en porte
    /// la règle et les tests. L'enchanteur hérite de `AbstractEntityAICrafting`
    /// (`EntityAIWorkEnchanter.java:53`), donc il lit les mêmes faits.
    pub craft: CraftFacts,
    /// `WorldUtil.isPastTime(world, 6000)` = `world.getDayTime() % 24000 <= 6000`
    /// (`WorldUtil.java:176-179`, lu à `EntityAIWorkEnchanter.java:130`).
    pub past_six_thousand: bool,
    /// `wantInventoryDumped()` (`:135`). L'enchanteur ne l'écrase pas :
    /// `AbstractEntityAIBasic.wantInventoryDumped()` rend `false` (`:435-438`).
    pub want_inventory_dumped: bool,
    /// `getPrimarySkillLevel()` (`:141`) : pour l'enchanteur, la compétence primaire est
    /// `Skill.Mana` (`BuildingModules.java:606-607` :
    /// `new CraftingWorkerBuildingModule(ModJobs.enchanter.get(), Skill.Mana,
    /// Skill.Knowledge, false, (b) -> 1)`), brute `0..99`.
    pub primary_skill: i32,
    /// `getSecondarySkillLevel()` (`:412`, `:420`) : pour l'enchanteur, la compétence
    /// **secondaire** est `Skill.Knowledge` (`BuildingModules.java:606-607`), et **pas**
    /// la mana — celle-ci est la primaire. Elle donne `attempts = secondaire / 5` essais
    /// d'enchantement par drain (`:412`) et le niveau 2 au-dessus de 50 (`:420`).
    pub secondary_skill: i32,
    /// `building.getBuildingLevel()` (`:141`, `:235`) : divise la durée d'un
    /// enchantement et multiplie l'exigence de mana.
    pub building_level: u8,
    /// `module.getBuildingsToGatherFrom()` (`:145`) : non vide, il y a des stations.
    pub drain_stations: Vec<Pos>,
    /// La même liste filtrée par `!k.getValue()` — les stations **pas encore** drainées
    /// (`EnchanterStationsModule.java:107`), celles parmi lesquelles
    /// `getRandomBuildingToDrainFrom` tire.
    pub drainable: Vec<Pos>,
    /// **Pas un appel Java.** `random.nextInt(drainable.size())`
    /// (`EnchanterStationsModule.java:112`) : l'appelant tire.
    pub drain_draw: usize,
    /// `InventoryUtils.getItemCountInItemHandler(worker.getInventoryCitizen(), IS_BOOK)`
    /// (`:155`).
    pub books_in_inventory: u32,
    /// `InventoryUtils.hasBuildingEnoughElseCount(building, IS_BOOK, 1)` (`:158`).
    pub books_in_building: u32,
    /// La même paire pour `ModItems.ancientTome` (`:190`, `:193`).
    pub ancient_tomes_in_inventory: u32,
    /// `:193`.
    pub ancient_tomes_in_building: u32,
    /// `castingModule.isDisabled(token)` sur une recette dont l'entrée est un tome
    /// (`:179-186`).
    pub ancient_tome_crafting_disabled: bool,
    /// `building.getColony().getServerBuildingManager().getBuilding(pos) != null`
    /// (`:313`).
    pub drain_building_exists: bool,
    /// `walkToBuilding(buildingWorker)` (`:314`) : le citoyen est arrivé.
    ///
    /// **Un bâtiment absent compte comme « arrivé ».** `walkToBuilding(building)` rend
    /// `true` quand son argument est nul (`AbstractEntityAIBasic.java:815-820`), donc
    /// `:314-317` ne refuse pas sur un bâtiment disparu : c'est `:319-324` qui le voit
    /// (`DrainBuildingGone`). Un appelant qui n'a pas trouvé le bâtiment doit donc poser
    /// `at_drain_building: true`, sinon le refus rendu est `NotAtHut` et le drain attend
    /// une station qui n'existe plus.
    pub at_drain_building: bool,
    /// Les citoyens que `getModuleForJob().getAssignedEntities()` rend (`:329-330`) : ceux
    /// de la **hutte de l'enchanteur**, et non ceux de la station drainée (voir
    /// [`DrainWorker`]).
    pub workers: Vec<DrainWorker>,
    /// **Pas un appel Java.** `random.nextInt(workers.size())` (`:337`).
    pub worker_draw: usize,
    /// `InventoryUtils.findFirstSlotInItemHandlerWith(worker.getInventoryCitizen(),
    /// Items.BOOK) != -1` (`:408`).
    pub book_in_hand: bool,
    /// `getFirstFulfillableRecipe(ItemStackUtils::isEmpty, 1, false) != null`
    /// (`:228`).
    pub enchant_recipe_available: bool,
    /// `fullfillRecipeAndCopy(...) != null` (`:271-272`) : le butin de la recette existe.
    /// Java n'applique la mana, les statistiques et l'action comptée que sous cette garde
    /// (`:272-282`) ; sans butin il remet seulement `progressTicks` à zéro et rend `IDLE`
    /// (`:285-287`).
    pub loot_obtained: bool,
    /// `enchantmentLevel` du butin, c'est-à-dire ce que
    /// `incrementLevel(Skill.Mana, -enchantmentLevel)` retire (`:274-279`).
    pub enchant_mana_cost: i32,
}

impl EnchanterFacts {
    /// La station tirée, `None` quand toutes sont déjà drainées
    /// (`EnchanterStationsModule.java:108-112`). Le tirage est ramené modulo la liste :
    /// un tirage périmé rend une station au lieu de paniquer.
    pub fn random_drain_building(&self) -> Option<Pos> {
        if self.drainable.is_empty() {
            return None;
        }
        self.drainable.get(self.drain_draw % self.drainable.len()).copied()
    }

    /// Le citoyen tiré, par identifiant (`:337`, `:349`).
    pub fn worker(&self, id: u32) -> Option<&DrainWorker> {
        self.workers.iter().find(|worker| worker.id == id)
    }

    /// `getPrimarySkillLevel() < building.getBuildingLevel() * MANA_REQ_PER_LEVEL`
    /// (`:141`) : la branche qui décide entre drainer et enchanter.
    pub fn needs_drain(&self) -> bool {
        self.primary_skill < i32::from(self.building_level) * MANA_REQ_PER_LEVEL
    }

    /// Le premier citoyen de la liste (`:346`) — le cas d'un seul travailleur, que Java
    /// prend sans tirer.
    pub fn only_worker(&self) -> Option<&DrainWorker> {
        self.workers.first()
    }
}

// ------------------------------------------------------------------- guérisseur

/// `Patient.PatientState` (`core/entity/ai/workers/util/Patient.java:16-21`) : les trois
/// états d'un dossier, dans l'ordre de la déclaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
// exhaustif : trois états dans Patient.java
pub enum PatientState {
    /// `NEW` : une demande de remède est à créer.
    New,
    /// `REQUESTED` : la demande est partie (ou le remède est là).
    Requested,
    /// `TREATED` : les remèdes ont été donnés, le patient les porte.
    Treated,
}

impl PatientState {
    /// L'identifiant Java.
    pub fn java(self) -> &'static str {
        match self {
            PatientState::New => "NEW",
            PatientState::Requested => "REQUESTED",
            PatientState::Treated => "TREATED",
        }
    }
}

/// Combien d'un remède un inventaire donné porte.
///
/// Référence Java : `InventoryUtils.getItemCountInItemHandler(handler,
/// Disease.hasCureItem(cure))` (`EntityAIWorkHealer.java:529`, `:346`, `:361`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CureStock {
    /// L'identifiant d'objet du remède, `cure.getItem()` (`Disease.java:24`).
    pub item: &'static str,
    /// Le compte observé.
    pub count: u32,
}

impl CureStock {
    /// Une ligne.
    pub fn new(item: &'static str, count: u32) -> CureStock {
        CureStock { item, count }
    }
}

/// `hasCureInInventory(disease, handler)` (`EntityAIWorkHealer.java:525-535`) : **tous**
/// les remèdes de la maladie, chacun au moins à son compte.
pub fn holds(cures: &[CureStock], disease: &Disease) -> bool {
    disease
        .cures
        .iter()
        .all(|cure| count_of(cures, cure.item) >= cure.count.max(0) as u32)
}

/// `InventoryUtils.getItemCountInItemHandler(handler, item)` : zéro quand la ligne
/// n'existe pas, comme un inventaire qui ne porte pas l'objet.
pub fn count_of(cures: &[CureStock], item: &str) -> u32 {
    cures.iter()
        .find(|stock| stock.item == item)
        .map(|stock| stock.count)
        .unwrap_or(0)
}

/// Un dossier de patient, tel que `decide` le lit (`EntityAIWorkHealer.java:118-215`).
#[derive(Clone, Debug, PartialEq)]
pub struct Patient {
    /// `patient.getId()` — l'identifiant du citoyen.
    pub id: u32,
    /// `patient.getState()` (`Patient.java:69-72`).
    pub state: PatientState,
    /// `citizen.getCitizenData().getCitizenDiseaseHandler().getDisease()` (`:127`),
    /// `None` quand il n'y a plus de maladie à soigner. `Disease` est `Copy`
    /// (`citizens/happiness/disease.rs`), donc le dossier porte la valeur et non une
    /// référence : `disease == null` de Java devient `None`.
    pub disease: Option<Disease>,
    /// `data != null && data.getEntity().isPresent()` (`:121`) : le citoyen est là.
    pub present: bool,
    /// `...getCitizenDiseaseHandler().isSick()` (`:121`).
    pub sick: bool,
    /// `citizen.getInventoryCitizen().hasSpace()` (`:149`, `:363`).
    pub has_space: bool,
    /// Les remèdes que **le patient** porte (`:361`).
    pub cures: Vec<CureStock>,
}

impl Default for Patient {
    /// Un dossier `NEW` d'un citoyen présent et malade, sans maladie connue.
    fn default() -> Patient {
        Patient {
            id: 0,
            state: PatientState::New,
            disease: None,
            present: true,
            sick: true,
            has_space: true,
            cures: Vec::new(),
        }
    }
}

impl Patient {
    /// Un patient malade à `state` de la maladie `disease`.
    pub fn sick_of(id: u32, state: PatientState, disease: Disease) -> Patient {
        Patient {
            id,
            state,
            disease: Some(disease),
            ..Patient::default()
        }
    }

    /// Le dossier désigne-t-il encore un citoyen soignable ? C'est le test de
    /// `:121`, `:249` et `:319` en une réponse.
    pub fn soignable(&self) -> bool {
        self.present && self.sick
    }
}

/// Un joueur blessé dans l'hôpital.
///
/// Référence Java : `WorldUtil.getEntitiesWithinBuilding(world, Player.class, building,
/// player -> player.getHealth() < player.getMaxHealth() - 10 - (2 *
/// building.getBuildingLevel()))` (`EntityAIWorkHealer.java:217-220`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InjuredPlayer {
    /// `player.getId()`.
    pub id: u32,
    /// `player.blockPosition()` (`:452`, `:458`).
    pub at: Pos,
    /// `player.getHealth()` (`:463`).
    pub health: f64,
    /// `player.getMaxHealth()`.
    pub max_health: f64,
}

impl InjuredPlayer {
    /// Le prédicat de `:220`, gardé ici pour être testable :
    /// `health < max - 10 - 2 * niveau`.
    pub fn wounded(&self, building_level: u8) -> bool {
        self.health < self.max_health - PLAYER_MIN_WOUND - 2.0 * f64::from(building_level)
    }

    /// `heal(maxHealth - health - 5 - buildingLevel)` (`:463`).
    pub fn healed_by(&self, building_level: u8) -> f64 {
        self.max_health - self.health - PLAYER_HEAL_MARGIN - f64::from(building_level)
    }
}

/// Le citoyen lointain que le guérisseur va trouver (`:226-232`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RemotePatient {
    /// `data.getId()`.
    pub id: u32,
    /// `data.getEntity().get().blockPosition()`.
    pub at: Pos,
    /// `...getHealth()` (`:227`).
    pub health: f64,
    /// `getMaxHealth()` (`:499`).
    pub max_health: f64,
}

impl RemotePatient {
    /// `getHealth() < 10.0` (`:227`).
    pub fn critical(&self) -> bool {
        self.health < REMOTE_HEALTH
    }

    /// `BlockPosUtil.getDistance2D(..., building.getPosition()) < niveau * 40`
    /// (`:228`).
    pub fn reachable(&self, hut: Pos, building_level: u8) -> bool {
        self.at.dist_2d(hut) < f64::from(building_level) * REMOTE_RANGE_PER_LEVEL
    }

    /// `heal(maxHealth - health - 5 - buildingLevel)` (`:499`).
    pub fn healed_by(&self, building_level: u8) -> f64 {
        self.max_health - self.health - PLAYER_HEAL_MARGIN - f64::from(building_level)
    }
}

/// Ce que le guérisseur lit du monde (`EntityAIWorkHealer.java:104-516`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HealerFacts {
    /// `walkToBuilding()` (`:106`).
    pub at_hospital: bool,
    /// Les citoyens malades **dans** le bâtiment (`:112-113`), dont Java crée le
    /// dossier (`:115`).
    pub sick_nearby: Vec<u32>,
    /// `hospital.getPatients()` (`:118`).
    pub patients: Vec<Patient>,
    /// Les remèdes du guérisseur (`:529` sur `worker.getInventoryCitizen()`).
    pub worker_cures: Vec<CureStock>,
    /// Les remèdes des coffres de l'hôpital (`:529` sur la capability de `building`).
    pub hut_cures: Vec<CureStock>,
    /// Les remèdes pour lesquels une requête `Stack` est **ouverte ou servie**
    /// (`:158-186`, `:269-293`) : `getOpenRequestsOfType` plus
    /// `getCompletedRequestsOfType`, réduits à l'identifiant de l'objet.
    pub requested_cures: Vec<&'static str>,
    /// Les joueurs dans l'hôpital (`:217`), le prédicat de `:220` appliqué par
    /// [`InjuredPlayer::wounded`].
    pub players: Vec<InjuredPlayer>,
    /// `building.getColony().getCitizenManager().getRandomCitizen()` (`:226`).
    pub remote: Option<RemotePatient>,
    /// `walkToSafePos` / `walkToUnSafePos` sur la cible de l'état courant
    /// (`:256`, `:326`, `:405`, `:458`, `:488`).
    pub at_target: bool,
    /// `getSecondarySkillLevel()` (`:515`) : le diviseur du tirage de guérison gratuite.
    ///
    /// Pour le guérisseur, la compétence **secondaire** est `Skill.Knowledge`, pas la mana
    /// (`BuildingModules.java:481-483` :
    /// `new HospitalAssignmentModule(ModJobs.healer.get(), Skill.Mana, Skill.Knowledge,
    /// true, (b) -> 1)` — la mana est la primaire).
    pub secondary_skill: i32,
    /// `building.getBuildingLevel()` (`:220`, `:228`, `:463`).
    pub building_level: u8,
    /// **Pas un appel Java.** `worker.getRandom().nextInt(60 * 60)` (`:515`).
    pub cure_roll: i32,
}

impl HealerFacts {
    /// Le dossier de `id`, qu'il soit soignable ou non : `cure` doit pouvoir constater
    /// qu'il ne l'est plus (`:248-253`).
    pub fn patient(&self, id: u32) -> Option<&Patient> {
        self.patients.iter().find(|patient| patient.id == id)
    }

    /// Le joueur de `id`.
    pub fn player(&self, id: u32) -> Option<&InjuredPlayer> {
        self.players.iter().find(|player| player.id == id)
    }

    /// Une requête de ce remède est-elle déjà partie ? (`:170-186`, `:278-293`).
    pub fn cure_requested(&self, item: &str) -> bool {
        self.requested_cures.iter().any(|known| *known == item)
    }

    /// Le premier joueur que le prédicat de `:220` retient.
    pub fn wounded_player(&self) -> Option<&InjuredPlayer> {
        self.players
            .iter()
            .find(|player| player.wounded(self.building_level))
    }

    /// Le citoyen lointain, s'il est sous dix points de vie et dans le rayon
    /// (`:227-228`).
    pub fn remote_in_reach(&self, hut: Pos) -> Option<&RemotePatient> {
        self.remote
            .as_ref()
            .filter(|remote| remote.critical() && remote.reachable(hut, self.building_level))
    }
}

// ------------------------------------------------------------------ croque-mort

/// Ce que le croque-mort lit du monde (`EntityAIWorkUndertaker.java:114-499`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UndertakerFacts {
    /// `module.getLastGraveData() != null` (`:121`, `:445`) : une inhumation
    /// interrompue par la nuit reprend en premier.
    pub last_grave_data: bool,
    /// `building.getGraveToWorkOn()` (`:127`, `:189`).
    pub grave_to_work_on: Option<Pos>,
    /// `world.getBlockEntity(currentGrave) instanceof TileEntityGrave` (`:136`).
    pub grave_is_grave: bool,
    /// `((TileEntityGrave) entity).isEmpty()` (`:200`).
    pub grave_empty: bool,
    /// `InventoryUtils.transferAllItemHandler(grave.getInventory(), worker.getInventoryCitizen())`
    /// (`:219`) : le transfert a réussi.
    pub grave_emptied: bool,
    /// `walkWithProxy(gravePos, 3)` a rendu faux (`:192`, `:253`, `:329`) : arrivé.
    pub at_grave: bool,
    /// `checkForToolOrWeapon(ModEquipmentTypes.shovel.get())` a rendu vrai (`:180`,
    /// `:237`, `:288`, `:313`, `:445`) : pas de pelle de niveau ≥
    /// `TOOL_LEVEL_WOOD_OR_GOLD`, une requête `Tool` est ouverte.
    pub shovel_missing: bool,
    /// `mineBlock(position)` (`:292`) : la tombe est cassée.
    pub dig_done: bool,
    /// `module.getRandomFreeVisualGravePos()` (`:453`) : une place libre, `None` quand le
    /// cimetière est plein (`:266-269` de `GraveyardManagementModule`).
    pub burial_search: Option<Pos>,
    /// `world.getBlockState(burialPos.getA()).canBeReplaced()` (`:451`).
    pub burial_replaceable: bool,
    /// `walkWithProxy(burialPos.getA(), 4)` a rendu faux (`:470`).
    pub at_burial: bool,
    /// `module.buryCitizenHere(burialPos, worker)` (`:485`).
    pub bury_succeeds: bool,
    /// `getPrimarySkillLevel()` (`:213`, `:479`) : les points d'effort par geste —
    /// `Skill.Strength` (`BuildingModules.java:614-616` :
    /// `new WorkerBuildingModule(ModJobs.undertaker.get(), Skill.Strength, Skill.Mana,
    /// false, (b) -> 1)`).
    pub primary_skill: i32,
    /// `getSecondarySkillLevel()` (`:343`, `:391`) : les points d'effort de la
    /// résurrection et le second terme de la chance. Pour le croque-mort, la compétence
    /// secondaire **est** `Skill.Mana` (`BuildingModules.java:614-616`).
    pub mana_level: i32,
    /// `building.getBuildingLevel()` (`:390`).
    pub building_level: u8,
    /// `getServerBuildingManager().getMysticalSiteMaxBuildingLevel()` (`:396`).
    pub mystical_max_level: u8,
    /// `getResearchEffects().getEffectStrength(RESURRECT_CHANCE)` (`:392`).
    pub resurrect_research: f64,
    /// `...getEffectStrength(USE_TOTEM) > 0` (`:412`).
    pub use_totem_research: bool,
    /// `InventoryUtils.getItemCountInItemHandler(worker.getInventoryCitizen(),
    /// Items.TOTEM_OF_UNDYING)` (`:414`).
    pub totems: u32,
    /// **Pas un appel Java.** Le `random.nextDouble()` du bris de totem (`:351`).
    pub totem_roll: f64,
    /// **Pas un appel Java.** Le `random.nextDouble()` de la chance (`:357`).
    pub resurrect_roll: f64,
    /// `building.isInBuilding(worker.blockPosition())` (`:157`).
    pub in_building: bool,
}

impl UndertakerFacts {
    /// Les trois efforts que Java compare, avec la ligne qui les déclare : un test les
    /// vérifie une fois pour toutes.
    pub fn efforts() -> [(&'static str, i32, &'static str); 3] {
        [
            ("EFFORT_EMPTY_GRAVE", EFFORT_EMPTY_GRAVE, "UndertakerConstants.java:61"),
            ("EFFORT_BURY", EFFORT_BURY, "UndertakerConstants.java:66"),
            ("EFFORT_RESURRECT", EFFORT_RESURRECT, "UndertakerConstants.java:71"),
        ]
    }

    /// `checkForToolOrWeapon(shovel)` plus `getGraveToWorkOn() == null`, la condition
    /// des quatre états (`:180`, `:237`, `:313`, `:445`).
    pub fn cannot_work(&self) -> bool {
        self.shovel_missing || self.grave_to_work_on.is_none()
    }

    /// `canBeReplaced()` + la recherche d'une place (`:451-454`), en une réponse : où le
    /// croque-mort va creuser.
    pub fn burial_spot(&self, remembered: Option<Pos>) -> Option<Pos> {
        match remembered {
            Some(pos) if self.burial_replaceable => Some(pos),
            _ => self.burial_search,
        }
    }

    /// Le rayon du `walkWithProxy(gravePos, 3)` (`:192`).
    pub fn grave_walk_range() -> i32 {
        WALK_RANGE_TO_GRAVE
    }

    /// Le `random.nextDouble() <= TOTEM_BREAK_CHANCE` (`:351`).
    pub fn totem_breaks(&self) -> bool {
        self.totem_roll <= TOTEM_BREAK_CHANCE
    }
}

// ----------------------------------------------------------------------- scène

/// La moitié métier des faits.
///
/// Un métier que ce module ne porte pas rend [`ServiceJob::Unported`], pas une variante
/// vide : « ce travailleur n'a pas de tombe aujourd'hui » et « ce port ne sait pas ce que
/// fait ce travailleur » ne doivent pas se lire pareil.
#[derive(Clone, Debug, PartialEq)]
// exhaustif : les trois métiers de cette tranche, plus « non porté »
pub enum ServiceJob {
    /// L'enchanteur (`EntityAIWorkEnchanter.java:53`).
    Enchanter(EnchanterFacts),
    /// Le guérisseur (`EntityAIWorkHealer.java:38`).
    Healer(HealerFacts),
    /// Le croque-mort (`EntityAIWorkUndertaker.java:54`).
    Undertaker(UndertakerFacts),
    /// Ce métier n'est pas dans ce module ; la table de base tourne quand même.
    Unported,
}

impl Default for ServiceJob {
    /// Aucun métier : une scène sans faits de métier est celle qu'on remplit après.
    fn default() -> ServiceJob {
        ServiceJob::Unported
    }
}

/// Ce que l'enchanteur retient entre deux ticks (`EntityAIWorkEnchanter.java:93-98`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnchanterMemory {
    /// `progressTicks` (`:98`) : où en est le drain ou l'enchantement.
    pub progress_ticks: i32,
    /// `JobEnchanter.waitingTicks` (`JobEnchanter.java:32`) : les ticks passés à
    /// attendre un citoyen trop loin.
    pub waiting_ticks: i32,
    /// `JobEnchanter.posToDrainFrom` (`JobEnchanter.java:27`) : l'état du **métier**,
    /// persisté, donc dans la mémoire et non dans les faits.
    pub drain_target: Option<Pos>,
    /// `citizenToGatherFrom` (`EntityAIWorkEnchanter.java:93`) : l'entité, réduite à son
    /// identifiant parce qu'une poignée d'entité n'est pas une donnée rejouable.
    pub drain_citizen: Option<u32>,
}

/// Ce que le guérisseur retient (`EntityAIWorkHealer.java:53-73`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HealerMemory {
    /// `currentPatient` (`:53`) : un patient à la fois, par identifiant.
    pub current_patient: Option<u32>,
    /// `progressTicks` (`:58`) : les ticks de la guérison gratuite.
    pub progress_ticks: i32,
    /// `playerToHeal` (`:73`).
    pub player_to_heal: Option<u32>,
    /// `remotePatient` (`:68`).
    pub remote_patient: Option<u32>,
}

/// Ce que le croque-mort retient (`EntityAIWorkUndertaker.java:64-79`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UndertakerMemory {
    /// `effortCounter` (`:64`) : les points d'effort du geste en cours.
    pub effort_counter: i32,
    /// `shouldDumpInventory` (`:69`), que `wantInventoryDumped` consomme (`:507-515`).
    pub should_dump_inventory: bool,
    /// `burialPos` (`:79`) : la place de tombe choisie, avec sa direction réduite à la
    /// position.
    pub burial_pos: Option<Pos>,
}

/// Toute la mémoire d'un de ces métiers. `base` est la mémoire de
/// `crate::ai::worker`, parce que `setDelay` et `hasNotDelayed` sont les mêmes deux
/// champs pour tous les métiers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ServiceMemory {
    /// `AbstractEntityAIBasic.delay` et `.hasDelayed` (`:121`, `:126`).
    pub base: Memory,
    /// L'enchanteur.
    pub enchanter: EnchanterMemory,
    /// Le guérisseur.
    pub healer: HealerMemory,
    /// Le croque-mort.
    pub undertaker: UndertakerMemory,
}

/// La version du compound écrit par [`ServiceMemory::to_compound`].
const SERVICE_MEMORY_VERSION: i32 = 1;

/// La clé de version du compound de mémoire de service.
const KEY_SERVICE_MEMORY_VERSION: &str = "version";

impl ServiceMemory {
    /// La mémoire de service en compound : une clé `version`, puis un
    /// sous-compound par métier (`enchanter`, `healer`, `undertaker`), chaque
    /// champ sous son nom de Java (`progressTicks`, `currentPatient`,
    /// `posToDrainFrom`, `burialPos`, …), une position en `{x, y, z}`
    /// ([`crate::hut::position`]), un `Option` écrit seulement quand il est
    /// `Some` — absent se relit `None`, comme `walkTo` de
    /// `crate::wire_tick::citizen`.
    ///
    /// **`base` n'est pas écrit.** La scène commune porte déjà la même
    /// [`Memory`] et `crate::wire_tick::citizen` la persiste sous `KEY_MEMORY` :
    /// l'écrire ici aussi créerait deux vérités. Un compound relu repart donc
    /// avec `base: Memory::default()`, à remplir par l'appelant depuis la
    /// mémoire commune — exactement comme un citoyen d'avant ce ticket.
    pub fn to_compound(&self) -> Compound {
        Compound::from([
            (
                KEY_SERVICE_MEMORY_VERSION.into(),
                Tag::Int(SERVICE_MEMORY_VERSION),
            ),
            (
                "enchanter".into(),
                Tag::Compound(enchanter_compound(&self.enchanter)),
            ),
            (
                "healer".into(),
                Tag::Compound(healer_compound(&self.healer)),
            ),
            (
                "undertaker".into(),
                Tag::Compound(undertaker_compound(&self.undertaker)),
            ),
        ])
    }

    /// La mémoire relue d'un compound de [`ServiceMemory::to_compound`], champ
    /// par champ et tolérant : une clé absente ou d'un tag du mauvais type
    /// laisse son champ au défaut et garde les autres — un compound d'avant ce
    /// ticket (ni version, ni sous-compound) rend les défauts, jamais un refus
    /// qui jetterait le patient. `base` repart à [`Memory::default()`] : elle
    /// n'est pas dans le compound (voir [`ServiceMemory::to_compound`]).
    ///
    /// `None` seulement si le compound porte une `version` lisible que ce
    /// codec ne sait pas lire (≠ 1) : il n'est alors pas exploitable comme
    /// compound de mémoire de service. Une version illisible (mauvais tag)
    /// vaut une version absente — tolérance comme les autres champs.
    pub fn from_compound(data: &Compound) -> Option<ServiceMemory> {
        if let Some(version) = service_int(data, KEY_SERVICE_MEMORY_VERSION) {
            if version != SERVICE_MEMORY_VERSION {
                return None;
            }
        }
        Some(ServiceMemory {
            base: Memory::default(),
            enchanter: enchanter_of(data),
            healer: healer_of(data),
            undertaker: undertaker_of(data),
        })
    }
}

/// L'enchanteur en compound : `progressTicks` et `waitingTicks` toujours,
/// `posToDrainFrom` et `citizenToGatherFrom` seulement quand ils sont là.
fn enchanter_compound(memory: &EnchanterMemory) -> Compound {
    let mut inner = Compound::from([
        ("progressTicks".into(), Tag::Int(memory.progress_ticks)),
        ("waitingTicks".into(), Tag::Int(memory.waiting_ticks)),
    ]);
    if let Some(pos) = memory.drain_target {
        inner.insert(
            "posToDrainFrom".into(),
            crate::hut::position([pos.x, pos.y, pos.z]),
        );
    }
    if let Some(id) = memory.drain_citizen {
        inner.insert(
            "citizenToGatherFrom".into(),
            Tag::Int(i32::try_from(id).unwrap_or(i32::MAX)),
        );
    }
    inner
}

/// Le guérisseur en compound : `progressTicks` toujours, `currentPatient`,
/// `playerToHeal` et `remotePatient` seulement quand ils sont là.
fn healer_compound(memory: &HealerMemory) -> Compound {
    let mut inner = Compound::from([(
        "progressTicks".into(),
        Tag::Int(memory.progress_ticks),
    )]);
    for (key, id) in [
        ("currentPatient", memory.current_patient),
        ("playerToHeal", memory.player_to_heal),
        ("remotePatient", memory.remote_patient),
    ] {
        if let Some(id) = id {
            inner.insert(
                key.into(),
                Tag::Int(i32::try_from(id).unwrap_or(i32::MAX)),
            );
        }
    }
    inner
}

/// Le croque-mort en compound : `effortCounter` et `shouldDumpInventory`
/// (un octet, comme les booléens de la mémoire commune) toujours,
/// `burialPos` seulement quand elle est là.
fn undertaker_compound(memory: &UndertakerMemory) -> Compound {
    let mut inner = Compound::from([
        ("effortCounter".into(), Tag::Int(memory.effort_counter)),
        (
            "shouldDumpInventory".into(),
            Tag::Byte(if memory.should_dump_inventory {
                1
            } else {
                0
            }),
        ),
    ]);
    if let Some(pos) = memory.burial_pos {
        inner.insert(
            "burialPos".into(),
            crate::hut::position([pos.x, pos.y, pos.z]),
        );
    }
    inner
}

/// Le sous-compound d'un métier, ou `None` — absent ou d'un autre tag, le
/// métier entier repart au défaut sans toucher les deux autres.
fn service_sub<'a>(data: &'a Compound, key: &str) -> Option<&'a Compound> {
    match data.get(&key.into()) {
        Some(Tag::Compound(inner)) => Some(inner),
        _ => None,
    }
}

/// L'enchanteur relu du compound : absent ou illisible, le défaut, champ par
/// champ — jamais un refus en bloc.
fn enchanter_of(data: &Compound) -> EnchanterMemory {
    let defaults = EnchanterMemory::default();
    let Some(inner) = service_sub(data, "enchanter") else {
        return defaults;
    };
    EnchanterMemory {
        progress_ticks: service_int(inner, "progressTicks").unwrap_or(defaults.progress_ticks),
        waiting_ticks: service_int(inner, "waitingTicks").unwrap_or(defaults.waiting_ticks),
        drain_target: service_pos(inner, "posToDrainFrom"),
        drain_citizen: service_id(inner, "citizenToGatherFrom"),
    }
}

/// Le guérisseur relu du compound : absent ou illisible, le défaut, champ par
/// champ — le patient survit à un `progressTicks` illisible.
fn healer_of(data: &Compound) -> HealerMemory {
    let defaults = HealerMemory::default();
    let Some(inner) = service_sub(data, "healer") else {
        return defaults;
    };
    HealerMemory {
        current_patient: service_id(inner, "currentPatient"),
        progress_ticks: service_int(inner, "progressTicks").unwrap_or(defaults.progress_ticks),
        player_to_heal: service_id(inner, "playerToHeal"),
        remote_patient: service_id(inner, "remotePatient"),
    }
}

/// Le croque-mort relu du compound : absent ou illisible, le défaut, champ par
/// champ — jamais un refus en bloc.
fn undertaker_of(data: &Compound) -> UndertakerMemory {
    let defaults = UndertakerMemory::default();
    let Some(inner) = service_sub(data, "undertaker") else {
        return defaults;
    };
    UndertakerMemory {
        effort_counter: service_int(inner, "effortCounter")
            .unwrap_or(defaults.effort_counter),
        should_dump_inventory: service_int(inner, "shouldDumpInventory")
            .map(|value| value != 0)
            .unwrap_or(defaults.should_dump_inventory),
        burial_pos: service_pos(inner, "burialPos"),
    }
}

/// Un entier relu du compound, dans la largeur où il a été écrit, comme
/// `CompoundTag.getInt` les accepte toutes ; un autre tag est illisible
/// (`None`), jamais une panique.
fn service_int(data: &Compound, key: &str) -> Option<i32> {
    match data.get(&key.into())? {
        Tag::Byte(value) => Some(i32::from(*value)),
        Tag::Short(value) => Some(i32::from(*value)),
        Tag::Int(value) => Some(*value),
        Tag::Long(value) => i32::try_from(*value).ok(),
        _ => None,
    }
}

/// Un identifiant d'entité relu du compound : absent, illisible ou négatif,
/// `None` — pas d'entité devinée.
fn service_id(data: &Compound, key: &str) -> Option<u32> {
    service_int(data, key).and_then(|value| u32::try_from(value).ok())
}

/// Une position relue du sous-compound ([`crate::hut::position_in`]) :
/// absente ou illisible, `None` — pas de position devinée.
fn service_pos(data: &Compound, key: &str) -> Option<Pos> {
    crate::hut::position_in(data, key).map(|[x, y, z]| Pos::new(x, y, z))
}

/// La scène qu'une décision lit : les faits de base, les faits du métier, la mémoire, et
/// les deux sorties.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServiceScene {
    /// Le citoyen, son inventaire, sa hutte et ses blocs : la **même** valeur que celle
    /// que prennent les tables de `crate::ai`.
    pub facts: WorldFacts,
    /// Les observations du métier.
    pub job: ServiceJob,
    /// Ce que l'IA retient entre deux ticks.
    pub memory: ServiceMemory,
    /// Le dernier refus, remis à zéro au début de chaque tick.
    pub refusal: Option<super::state::ServiceRefusal>,
    /// Ce que le tick demande à l'appelant, remis à zéro au début de chaque tick. Ni un
    /// fait ni une mémoire : un ordre.
    pub effects: Vec<super::Effect>,
}

impl ServiceScene {
    /// Une scène sur `facts` avec une mémoire vide et les faits `job`.
    pub fn new(facts: WorldFacts, job: ServiceJob) -> ServiceScene {
        ServiceScene {
            facts,
            job,
            memory: ServiceMemory::default(),
            refusal: None,
            effects: Vec::new(),
        }
    }

    /// Les faits de l'enchanteur, si c'en est un.
    pub fn enchanter(&self) -> Option<&EnchanterFacts> {
        match &self.job {
            ServiceJob::Enchanter(facts) => Some(facts),
            _ => None,
        }
    }

    /// Les faits du guérisseur, si c'en est un.
    pub fn healer(&self) -> Option<&HealerFacts> {
        match &self.job {
            ServiceJob::Healer(facts) => Some(facts),
            _ => None,
        }
    }

    /// Les faits du croque-mort, si c'en est un.
    pub fn undertaker(&self) -> Option<&UndertakerFacts> {
        match &self.job {
            ServiceJob::Undertaker(facts) => Some(facts),
            _ => None,
        }
    }

    /// L'expérience que les effets de ce tick portent, sommée.
    ///
    /// Cinq variants portent un `xp` : `Drained` (`XP_PER_DRAIN` =
    /// 10, `EntityAIWorkEnchanter.java:88`, payé à `:427`), les trois
    /// `Treated` du guérisseur (`BASE_XP_GAIN` = 2,
    /// `EntityAIWorkHealer.java:43`, payés à `:336`, `:379`, `:433`) et les
    /// deux soins à 1 (`addExperience(1)`, `:464` et `:501`) — soit
    /// `HealedPlayer` et `HealedRemote` — et `Dug` (`XP_PER_DIG` = 7,5,
    /// `UndertakerConstants.java:16`, accordé à
    /// `EntityAIWorkUndertaker.java:270`). Tous les autres effets rendent 0,
    /// et un `Drained` sans livre porte `xp: 0.0` (`:408-430`).
    ///
    /// `Dug` est sommé comme les autres parce que ce livre — « somme des
    /// `xp` portés par `effects` » — ne distingue pas ; en Java cet `xp`
    /// précis est un gain de Force (`addXpToSkill(getPrimarySkill(), …)`,
    /// `:270`), pas l'expérience de métier : un appelant qui sépare les
    /// deux doit le faire sur le variant, pas sur ce total.
    ///
    /// **Limite mesurée.** `ServiceAi::tick` prend les effets de la scène
    /// dans `ServiceOutcome` (`mod.rs`, `core::mem::take`) : lu après un
    /// tick complet, `awarded()` rend donc 0. Ce total se lit tant que les
    /// effets sont sur la scène — pendant le tick, ou sur une scène à
    /// laquelle une décision vient d'être posée.
    pub fn awarded(&self) -> f64 {
        self.effects
            .iter()
            .map(|effect| match effect {
                super::Effect::Drained { xp, .. }
                | super::Effect::Treated { xp, .. }
                | super::Effect::HealedPlayer { xp, .. }
                | super::Effect::HealedRemote { xp, .. }
                | super::Effect::Dug { xp, .. } => *xp,
                _ => 0.0,
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_work_12::undertaker::{resurrect_chance, totem_bonus};

    fn carrot_and_potato() -> Disease {
        Disease::INFLUENZA
    }

    #[test]
    fn the_default_scene_carries_no_trade_facts() {
        let scene = ServiceScene::default();
        assert_eq!(scene.job, ServiceJob::Unported);
        assert!(scene.enchanter().is_none());
        assert!(scene.healer().is_none());
        assert!(scene.undertaker().is_none());
        assert!(scene.effects.is_empty());
        assert_eq!(scene.memory, ServiceMemory::default());
    }

    #[test]
    fn awarded_sums_every_xp_the_effects_carry_and_nothing_else() {
        // Les cinq montants Java : drain 10 (`EntityAIWorkEnchanter.java:88`,
        // `:427`), `Treated` 2 (`EntityAIWorkHealer.java:43`, `:336`/`:379`/`:433`),
        // joueur soigné 1 (`:464`), distant soigné 1 (`:501`), creusage 7,5
        // (`UndertakerConstants.java:16`, `EntityAIWorkUndertaker.java:270`).
        use crate::ai_work_12::Effect;
        let mut scene = ServiceScene::default();
        assert_eq!(scene.awarded(), 0.0, "aucun effet, aucun XP");
        scene.effects = vec![
            Effect::Drained {
                xp: 10.0,
                mana_gain: 1,
                book_spent: true,
            },
            Effect::Treated {
                patient: 11,
                xp: 2.0,
            },
            Effect::HealedPlayer {
                player: 5,
                amount: 20.0,
                xp: 1.0,
            },
            Effect::HealedRemote {
                citizen: 9,
                amount: 20.0,
                xp: 1.0,
            },
            Effect::Dug {
                at: Pos::new(3, 64, 3),
                xp: 7.5,
            },
            // Sans livre le drain se termine à zéro (`:408-430`) ; les effets
            // sans `xp` ne comptent pas.
            Effect::Drained {
                xp: 0.0,
                mana_gain: 0,
                book_spent: false,
            },
            Effect::WalkToHut,
            Effect::HealedTen { patient: 11 },
        ];
        assert_eq!(scene.awarded(), 10.0 + 2.0 + 1.0 + 1.0 + 7.5);
    }

    #[test]
    fn a_drain_draw_wraps_over_the_drainable_list_and_an_empty_one_has_none() {
        // `EnchanterStationsModule.java:108-112` : `nextInt(size)` ne peut pas déborder,
        // un tirage périmé est ramené modulo.
        let facts = EnchanterFacts {
            drainable: vec![Pos::new(1, 64, 1), Pos::new(2, 64, 2)],
            drain_draw: 3,
            ..EnchanterFacts::default()
        };
        assert_eq!(facts.random_drain_building(), Some(Pos::new(2, 64, 2)));
        let all_gathered = EnchanterFacts {
            drainable: Vec::new(),
            ..EnchanterFacts::default()
        };
        assert_eq!(all_gathered.random_drain_building(), None);
        // Une liste vide de travailleurs n'a pas de « premier ».
        assert!(all_gathered.only_worker().is_none());
    }

    #[test]
    fn the_drain_branch_is_level_times_ten_mana() {
        // `EntityAIWorkEnchanter.java:141` : `MANA_REQ_PER_LEVEL` = 10 (`:83`).
        let mut facts = EnchanterFacts {
            building_level: 3,
            primary_skill: 29,
            ..EnchanterFacts::default()
        };
        assert!(facts.needs_drain(), "29 < 30");
        facts.primary_skill = 30;
        assert!(!facts.needs_drain(), "30 n'est pas < 30");
        facts.building_level = 0;
        assert!(!facts.needs_drain(), "un niveau 0 n'exige rien");
    }

    #[test]
    fn a_cure_needs_every_item_of_the_disease_and_enough_of_it() {
        // `EntityAIWorkHealer.java:525-535` : la boucle rend faux au premier remède
        // manquant, donc il faut tous les remèdes.
        let disease = carrot_and_potato();
        let complete = vec![CureStock::new("minecraft:carrot", 1), CureStock::new("minecraft:potato", 1)];
        assert!(holds(&complete, &disease));
        let missing = vec![CureStock::new("minecraft:carrot", 1)];
        assert!(!holds(&missing, &disease), "il manque la pomme de terre");
        let short = vec![CureStock::new("minecraft:carrot", 0), CureStock::new("minecraft:potato", 1)];
        assert!(!holds(&short, &disease), "zéro carotte ne suffit pas");
        assert_eq!(count_of(&short, "minecraft:kelp"), 0, "un objet absent compte zéro");
    }

    #[test]
    fn a_player_is_wounded_ten_points_below_its_max_minus_two_levels() {
        // `EntityAIWorkHealer.java:220`.
        let player = InjuredPlayer {
            id: 1,
            at: Pos::new(0, 64, 0),
            health: 9.0,
            max_health: 20.0,
        };
        // niveau 0 : le seuil est 10, donc 9 < 10 est blessé.
        assert!(player.wounded(0));
        // niveau 5 : le seuil est 0, donc 9 n'est plus blessé.
        assert!(!player.wounded(5));
        // `:463` : `max - health - 5 - niveau`.
        assert_eq!(player.healed_by(0), 6.0);
        assert_eq!(player.healed_by(2), 4.0);
    }

    #[test]
    fn a_remote_patient_must_be_under_ten_and_within_level_times_forty() {
        // `EntityAIWorkHealer.java:227-228`.
        let hut = Pos::new(0, 64, 0);
        let near = RemotePatient {
            id: 7,
            at: Pos::new(3, 64, 4), // 5 blocs
            health: 9.0,
            max_health: 20.0,
        };
        assert!(near.critical());
        assert!(near.reachable(hut, 1), "5 < 40");
        assert!(!near.reachable(hut, 0), "un niveau 0 ne voit personne");
        let healthy = RemotePatient { health: 10.0, ..near };
        assert!(!healthy.critical(), "10 n'est pas < 10");
        let far = RemotePatient {
            at: Pos::new(40, 64, 0),
            ..near
        };
        assert!(!far.reachable(hut, 1), "40 n'est pas < 40");
        // `:499` : la même formule de soin que pour un joueur.
        assert_eq!(near.healed_by(1), 20.0 - 9.0 - 5.0 - 1.0);
    }

    #[test]
    fn the_resurrection_chance_adds_three_terms_and_caps_them() {
        // `EntityAIWorkUndertaker.java:387-403`.
        let facts = UndertakerFacts {
            building_level: 2,   // 2 * 0.005  = 0.010
            mana_level: 8,       // 8 * 0.00125 = 0.010
            resurrect_research: 0.001,
            mystical_max_level: 1, // le plafond : 0.025 + 0.005 = 0.030
            ..UndertakerFacts::default()
        };
        assert!((resurrect_chance(&facts) - 0.021).abs() < 1e-9);
        // Un niveau de mana énorme dépasse le plafond, qui gagne.
        let huge = UndertakerFacts {
            mana_level: 500,
            ..facts
        };
        assert!((resurrect_chance(&huge) - 0.030).abs() < 1e-9);
        // Sans site mystique, le plafond est celui de base.
        let capped = UndertakerFacts {
            mana_level: 500,
            mystical_max_level: 0,
            ..facts
        };
        assert!((resurrect_chance(&capped) - 0.025).abs() < 1e-9);
    }

    #[test]
    fn the_totem_bonus_needs_the_research_and_counts_the_totems() {
        // `EntityAIWorkUndertaker.java:410-432`.
        let none = UndertakerFacts {
            use_totem_research: false,
            totems: 3,
            ..UndertakerFacts::default()
        };
        assert_eq!(totem_bonus(&none), 0.0, "sans la recherche, pas de bonus");
        let one = UndertakerFacts {
            use_totem_research: true,
            totems: 1,
            ..UndertakerFacts::default()
        };
        assert_eq!(totem_bonus(&one), 0.05);
        let two = UndertakerFacts { totems: 2, ..one };
        assert_eq!(totem_bonus(&two), 0.075);
        let research_only = UndertakerFacts { totems: 0, ..one };
        assert_eq!(totem_bonus(&research_only), 0.0, "aucun totem, aucun bonus");
    }

    #[test]
    fn a_remembered_burial_spot_is_kept_only_while_the_block_can_be_replaced() {
        // `EntityAIWorkUndertaker.java:451-454`.
        let remembered = Pos::new(4, 64, 4);
        let search = Pos::new(8, 64, 8);
        let facts = UndertakerFacts {
            burial_search: Some(search),
            burial_replaceable: true,
            ..UndertakerFacts::default()
        };
        assert_eq!(facts.burial_spot(Some(remembered)), Some(remembered));
        let blocked = UndertakerFacts {
            burial_replaceable: false,
            ..facts
        };
        assert_eq!(blocked.burial_spot(Some(remembered)), Some(search));
        let empty = UndertakerFacts {
            burial_search: None,
            ..blocked
        };
        assert_eq!(empty.burial_spot(Some(remembered)), None, "le cimetière est plein");
    }

    #[test]
    fn the_three_efforts_and_the_grave_walk_range_are_java_s_numbers() {
        // `UndertakerConstants.java:61-71` et `EntityAIWorkUndertaker.java:192`.
        assert_eq!(UndertakerFacts::efforts()[0].1, 100);
        assert_eq!(UndertakerFacts::efforts()[1].1, 400);
        assert_eq!(UndertakerFacts::efforts()[2].1, 400);
        assert_eq!(UndertakerFacts::grave_walk_range(), 3);
        assert_eq!(PLAYER_RANGE, 50);
    }

    #[test]
    fn service_memory_round_trips_every_trade_field() {
        // Patient 42, `progress_ticks` 7, une position de drain, une autre de
        // tombe — et, au-delà du minimum du ticket, chaque champ des trois
        // mémoires, les deux `progressTicks` à des valeurs distinctes.
        let memory = ServiceMemory {
            base: Memory::default(),
            enchanter: EnchanterMemory {
                progress_ticks: 7,
                waiting_ticks: 3,
                drain_target: Some(Pos::new(1, 64, -2)),
                drain_citizen: Some(9),
            },
            healer: HealerMemory {
                current_patient: Some(42),
                progress_ticks: 13,
                player_to_heal: Some(5),
                remote_patient: Some(11),
            },
            undertaker: UndertakerMemory {
                effort_counter: 100,
                should_dump_inventory: true,
                burial_pos: Some(Pos::new(4, 64, 4)),
            },
        };
        assert_eq!(
            ServiceMemory::from_compound(&memory.to_compound()),
            Some(memory),
        );
    }

    #[test]
    fn service_memory_reads_an_empty_compound_as_the_defaults() {
        assert_eq!(
            ServiceMemory::from_compound(&Compound::new()),
            Some(ServiceMemory::default()),
        );
    }

    #[test]
    fn an_unreadable_progress_ticks_leaves_the_patient_alive() {
        // Le test qui interdit la lecture en bloc : `progressTicks` en
        // `Tag::String` repart au défaut, le patient survit.
        let data = Compound::from([
            ("version".into(), Tag::Int(1)),
            (
                "healer".into(),
                Tag::Compound(Compound::from([
                    ("currentPatient".into(), Tag::Int(42)),
                    ("progressTicks".into(), Tag::String("seven".into())),
                ])),
            ),
        ]);
        let decoded = ServiceMemory::from_compound(&data).expect("un champ illisible ne refuse pas tout le compound");
        assert_eq!(decoded.healer.current_patient, Some(42), "le patient survit");
        assert_eq!(
            decoded.healer.progress_ticks, 0,
            "le champ illisible repart au défaut",
        );
    }

    #[test]
    fn service_memory_does_not_encode_the_shared_base() {
        // `base` est déjà persistée par la scène commune sous `KEY_MEMORY`
        // (`crate::wire_tick::citizen`) : l'écrire ici ferait deux vérités.
        let mut memory = ServiceMemory::default();
        memory.base.delay = 123;
        memory.healer.current_patient = Some(42);
        let data = memory.to_compound();
        assert!(data.get(&"base".into()).is_none());
        let decoded =
            ServiceMemory::from_compound(&data).expect("le compound écrit par to_compound se relit");
        assert_eq!(decoded.base, Memory::default());
        assert_eq!(decoded.healer.current_patient, Some(42));
    }

    #[test]
    fn a_service_memory_from_another_version_is_not_readable() {
        // Seul cas de `None` : une version lisible que ce codec ne sait pas lire.
        let data = Compound::from([("version".into(), Tag::Int(2))]);
        assert_eq!(ServiceMemory::from_compound(&data), None);
    }
}
