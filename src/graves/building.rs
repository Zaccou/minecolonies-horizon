//! Le bâtiment qui enterre : quelle tombe le croque-mort va ouvrir, ce que la
//! hutte garde, et comment tout ça se relit d'une sauvegarde.
//!
//! Référence Java : `core/colony/buildings/workerbuildings/BuildingGraveyard.java`
//! (142 lignes), sur `core/colony/buildings/AbstractBuilding.java` pour la
//! répartition des modules (`:328-395`).
//!
//! **Ce que le bâtiment tient, et ce qu'il délègue.** Il tient une seule chose
//! lui-même : `currentGrave`, la tombe que le croque-mort a réservée (`:46`). Tout
//! le reste — l'inventaire des tombes, la réservation, la décomposition — est la
//! colonie, donc `crate::manager_05::graves`, et ce fichier l'appelle au lieu de
//! le refaire : `getGraveToWorkOn` (`:75-94`) est exactement
//! `Graves::unreserve` puis `Graves::reserve_next_free`, avec la même sonde de
//! chargement.
//!
//! **Le détail que la signature Java cache.** `getGraveToWorkOn` ne rend *pas*
//! une tombe non chargée : si `currentGrave` n'est pas chargée — ou si le bloc
//! n'est plus une `TileEntityGrave` — le `if` interne (`:79-86`) ne rend rien, et
//! le code **tombe** dans `unReserveGrave` + `currentGrave = null` (`:88-89`).
//! Une tombe perdue est donc libérée dans la carte de la colonie, pas seulement
//! oubliée par le bâtiment. C'est ce que [`Slot`] encode en trois valeurs, et ce
//! que le test vérifie sur les trois.
//!
//! **Les deux règles `keepX`** (`:57-58`) : une pelle de niveau au moins
//! `TOOL_LEVEL_WOOD_OR_GOLD` et au plus `getMaxEquipmentLevel()` — une seule, et
//! l'ouvrier doit la porter ; deux totems d'immortalité, quelle que soit leur
//! origine. Comme `keepX` n'est **jamais sauvé** (il est reconstruit au
//! constructeur, `AbstractBuildingContainer.java:51`), [`kept`] rend la table et
//! ne la persiste pas.
//!
//! **La répartition d'`AbstractBuilding`** (`:328-361`) que ce fichier reproduit
//! parce qu'elle décide où le module se relit : si `building_modules` existe et
//! porte la clé du module, le module lit **son** compound ; sinon il lit le
//! compound **entier du bâtiment** — un ancien sauvegarde écrivait les modules à
//! plat. [`module_compound`] est cette règle, en trois lignes.
//!
//! **Ce que ce fichier réutilise au lieu de le nommer une troisième fois.** La
//! clé `building_modules` est déjà écrite deux fois dans le port —
//! `building/instance.rs:56` (`pub`, mais `mod instance;` est privé à
//! `crate::building`, donc hors d'atteinte) et `persistence/format.rs:118`
//! (`pub`, joignable). C'est la seconde que ce module importe : une troisième
//! constante pour la même chaîne serait exactement le doublon que la consigne
//! interdit. La **règle** de répartition, elle, n'existe nulle part :
//! `building/instance.rs:471-481` lit les modules un niveau plus bas (la clé, puis
//! le `level` de chaque module) et ne garde que ces deux champs, donc il ne peut
//! pas servir à router le compound propre à un module.

use mod_api::{Compound, Tag};

use crate::buildings_core::Kept;
use crate::jobs::{ToolKind, TOOL_LEVEL_WOOD_OR_GOLD, max_equipment_level};
use crate::manager_05::graves::{Graves, Slot};
use crate::moduleviews::lists::Graveyard as WindowType;
use crate::persistence::format::KEY_BUILDING_MODULES;

use super::module::{GraveyardModule, Pos, module_key};
use super::nbt;

/// La classe Java.
pub const JAVA: &str = "BuildingGraveyard";
/// Le nom du schéma (`:30`, rendu par `getSchematicName`, `:125-128`).
///
/// `GRAVEYARD = "graveyard"` est **la même chaîne** que le chemin
/// d'enregistrement du bâtiment (`colony_buildings/catalog.rs:137`), donc le port
/// la prend de [`Kind`] au lieu de l'écrire une troisième fois. Les deux méthodes
/// Java sont distinctes (`getSchematicName` s'écrase, le chemin vient du
/// registre) ; pour cette hutte elles répondent la même chose, et c'est ce que ce
/// module utilise.
pub fn schematic() -> &'static str {
    crate::building::Kind::Graveyard.name()
}

/// Le plafond de niveau (`:35`, rendu par `getMaxBuildingLevel`, `:130-134`).
///
/// La table des huttes le porte déjà (`HutSpec::max_level`,
/// `colony_buildings/catalog.rs:56`, la ligne `Graveyard: 5` à `:137`), avec la
/// même justification Java ; ce module lit la table.
pub fn max_level() -> i32 {
    crate::colony_buildings::catalog::spec_of(crate::building::Kind::Graveyard).max_level
}

/// La tombe que le croque-mort travaille (`:40`).
pub const KEY_CURRENT_GRAVE: &str = "currentGRAVE";

/// La règle `keepX` de la pelle (`:57`).
pub const KEEP_SHOVEL: &str = "shovel";
/// La règle `keepX` du totem (`:58`).
pub const KEEP_TOTEM: &str = "totem_of_undying";
/// Combien de pelles la hutte garde : une (`:57`, `new Tuple<>(1, true)`).
pub const SHOVEL_KEPT: i32 = 1;
/// Combien de totems : deux (`:58`, `new Tuple<>(2, true)`).
pub const TOTEM_KEPT: i32 = 2;
/// Le plancher d'équipement de la pelle : `TOOL_LEVEL_WOOD_OR_GOLD` (`:20`, `:57`).
pub const SHOVEL_FLOOR: i32 = TOOL_LEVEL_WOOD_OR_GOLD;
/// L'objet que la seconde règle reconnaît (`Items.TOTEM_OF_UNDYING`, `:58`).
pub const TOTEM_ITEM: &str = "minecraft:totem_of_undying";

/// Les deux règles `keepX` de la hutte (`:57-58`), dans l'ordre où Java les pose.
pub fn kept() -> Kept {
    let mut kept = Kept::new();
    kept.put(KEEP_SHOVEL, SHOVEL_KEPT, true);
    kept.put(KEEP_TOTEM, TOTEM_KEPT, true);
    kept
}

/// Le prédicat de la règle de la pelle (`:57`) : `hasEquipmentLevel(stack, shovel,
/// TOOL_LEVEL_WOOD_OR_GOLD, getMaxEquipmentLevel())`.
///
/// `shovel_level` est le niveau **effectif** de la pile — Java y ajoute le
/// meilleur enchantement avant de comparer (`ItemStackUtils.verifyEquipmentLevel`),
/// le port le reçoit du caller, comme `crate::plantation_specific::tool` le fait
/// déjà pour le planteur.
pub fn keeps_shovel(shovel_level: i32, building_level: i32) -> bool {
    ToolKind::Shovel.accepts(
        shovel_level,
        SHOVEL_FLOOR,
        max_equipment_level(building_level, max_level()),
    )
}

/// La seconde règle (`:58`) reconnaît-elle cet objet ?
pub fn keeps_item(item_id: &str) -> bool {
    item_id.trim() == TOTEM_ITEM
}

/// Le cimetière d'une colonie : une tombe courante, un module, et son compteur de
/// salissure.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustif : les deux champs du bâtiment Java (`:46`, plus le module)
pub struct GraveyardBuilding {
    current: Option<Pos>,
    module: GraveyardModule,
    writes: u32,
}

impl GraveyardBuilding {
    /// Une hutte posée, sans tombe réservée.
    pub fn new() -> GraveyardBuilding {
        GraveyardBuilding::default()
    }

    pub fn current_grave(&self) -> Option<Pos> {
        self.current
    }

    /// `getModule(GraveyardManagementModule.class)` (`:107`, `:140`).
    pub fn module(&self) -> &GraveyardModule {
        &self.module
    }

    pub fn module_mut(&mut self) -> &mut GraveyardModule {
        &mut self.module
    }

    /// Combien de fois Java aurait marqué le bâtiment sale.
    pub fn writes(&self) -> u32 {
        self.writes
    }

    /// `ClearCurrentGrave` (`:64-67`) : oublier la tombe courante, **sans** la
    /// libérer dans la carte de la colonie — c'est
    /// `EntityAIWorkUndertaker.digIfAble` (`:295`) qui le fait après avoir cassé le
    /// bloc, ou `startWorking` (`:141`) quand la block entity n'est plus une tombe.
    pub fn clear_current_grave(&mut self) {
        self.current = None;
    }

    /// `getGraveToWorkOn` (`:75-94`).
    ///
    /// Trois chemins, dans l'ordre de Java :
    ///
    /// 1. une tombe courante qui est **chargée et encore une tombe** est rendue
    ///    telle quelle (`:79-86`) ;
    /// 2. sinon elle est **libérée** dans la carte de la colonie (`:88`) et
    ///    oubliée (`:89`) — que la position soit hors des chunks chargés ou que
    ///    le bloc ne soit plus une tombe ;
    /// 3. une nouvelle tombe libre est réservée (`:92`), et c'est elle que la
    ///    hutte retient, `null` compris.
    ///
    /// La sonde est celle de `crate::manager_05::graves::Slot`, donc
    /// `reserve_next_free` fait ici **exactement** ce que fait
    /// `reserveNextFreeGrave` : une tombe non chargée est sautée et gardée, une
    /// tombe cassée est retirée de la carte sans sauvegarde (`:231`).
    pub fn grave_to_work_on(
        &mut self,
        graves: &mut Graves,
        probe: impl Fn(Pos) -> Slot,
    ) -> Option<Pos> {
        if let Some(at) = self.current {
            if probe(at) == Slot::Grave {
                return Some(at);
            }
            // `:88` : `unReserveGrave` ne sauve que si la tombe était réservée
            // (`GraveManager.java:206-210`), donc le compteur suit sa réponse.
            if graves.unreserve(at) {
                self.writes += 1;
            }
            self.current = None; // :89
        }
        self.current = graves.reserve_next_free(probe); // :92
        self.current
    }

    /// `deserializeNBT` (`:96-108`) : `super` (le bâtiment lui-même) est le
    /// sujet de `crate::buildings_core`, puis la tombe courante, puis le module —
    /// lu au compound que [`module_compound`] désigne —, puis la migration
    /// d'anciennes places (`:107`).
    ///
    /// **L'ordre compte** : la migration lit le compound **du bâtiment**, même
    /// quand le module vient de lire le sien, et elle efface ce qu'elle trouve
    /// (`GraveyardManagementModule.java:193`). C'est Java, et c'est testé.
    ///
    /// Une position tronquée n'est pas lue : Java lirait `(x, 0, z)`
    /// (`BlockPosUtil.read`), le port préfère ne pas retenir de tombe — la note
    /// de `nbt.rs` porte la raison.
    pub fn read(&mut self, building: &Compound) {
        self.current = nbt::position_in(building, KEY_CURRENT_GRAVE);
        self.module.read(module_compound(building));
        self.module.migrate_legacy(building);
    }

    /// La clé `currentGRAVE` (`:110-121`) : présente seulement quand une tombe
    /// est réservée. Le port la retire quand il n'y en a pas, parce qu'il écrit
    /// dans un compound réutilisé là où Java part d'un compound neuf.
    pub fn write_current(&self, building: &mut Compound) {
        match self.current {
            Some(at) => {
                building.insert(KEY_CURRENT_GRAVE.into(), nbt::position(at));
            }
            None => {
                building.remove(&KEY_CURRENT_GRAVE.into());
            }
        }
    }

    /// Le compound du module, tel qu'`AbstractBuilding.serializeNBT` le pose sous
    /// `building_modules[graveyard]` (`:385-393`).
    pub fn module_tag(&self) -> Compound {
        let mut tag = Compound::new();
        self.module.write(&mut tag);
        tag
    }

    /// Pose [`Self::module_tag`] sous `building_modules[graveyard]`, **en
    /// gardant les autres modules déjà écrits**.
    ///
    /// Divergence déclarée : Java construit une carte neuve parce qu'il écrit
    /// **tous** les modules d'un coup (`:385-393`) ; un port qui remplacerait la
    /// carte effacerait les modules qu'un autre fichier vient d'écrire.
    pub fn nest_module(&self, building: &mut Compound) {
        let mut modules = match building.get(&KEY_BUILDING_MODULES.into()) {
            Some(Tag::Compound(held)) => held.clone(),
            _ => Compound::new(),
        };
        modules.insert(module_key().into(), Tag::Compound(self.module_tag()));
        building.insert(KEY_BUILDING_MODULES.into(), Tag::Compound(modules));
    }

    /// `registerBlockPosition` (`:136-141`) : la hutte enregistre d'abord la
    /// position (son affaire), puis la **délègue au module**, qui ne retient
    /// qu'une tombe nommée (`GraveyardManagementModule.java:242`).
    pub fn register_block_position(
        &mut self,
        is_named_grave: bool,
        at: Pos,
        facing: crate::ai_work_09::plantation_specific::world::Direction,
    ) -> bool {
        self.module.register_plot(is_named_grave, at, facing)
    }

    /// Le module tel que la fenêtre le reçoit — la décision de
    /// `GraveyardManagementModule.serializeToView`, l'encodage étant dehors.
    pub fn view(&self, colony: &Graves, probe: impl Fn(Pos) -> Slot) -> WindowType {
        self.module.view(colony, probe)
    }
}

/// Où le module se relit dans le compound d'un bâtiment (`AbstractBuilding.java:349-361`).
///
/// - pas de `building_modules` → le compound **entier** (une sauvegarde d'avant
///   les modules y écrivait les clés à plat) ;
/// - `building_modules` sans la clé du module → le compound **entier** aussi
///   (`:357`) ;
/// - la clé est là mais n'est pas un compound → `getCompound` rend un compound
///   vide, qui ne « contient » donc pas la clé → le compound entier encore.
pub fn module_compound(building: &Compound) -> &Compound {
    let Some(Tag::Compound(modules)) = building.get(&KEY_BUILDING_MODULES.into()) else {
        return building;
    };
    match modules.get(&module_key().into()) {
        Some(Tag::Compound(own)) => own,
        _ => building,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_work_09::plantation_specific::world::Direction;
    use crate::manager_05::graves::Added;

    const AT: Pos = [12, 70, 12];

    /// Une colonie qui connaît deux tombes et dont une seule est encore là.
    fn colony() -> Graves {
        let mut graves = Graves::new();
        assert_eq!(graves.add([0, 70, 0], true), Added::Yes);
        assert_eq!(graves.add([1, 70, 0], true), Added::Yes);
        graves
    }

    fn probe(at: Pos) -> Slot {
        match at {
            [0, 70, 0] => Slot::Grave,
            [1, 70, 0] => Slot::Unloaded,
            _ => Slot::NotAGrave,
        }
    }

    #[test]
    fn une_hutte_sans_tombe_en_reserve_une_et_la_retient() {
        let mut graves = colony();
        let mut hut = GraveyardBuilding::new();
        assert_eq!(hut.grave_to_work_on(&mut graves, probe), Some([0, 70, 0]), ":92");
        assert_eq!(hut.current_grave(), Some([0, 70, 0]));
        assert_eq!(graves.is_reserved([0, 70, 0]), Some(true));
        // La deuxième demande rend la même, sans rien réserver de plus.
        assert_eq!(hut.grave_to_work_on(&mut graves, probe), Some([0, 70, 0]), ":79-86");
        assert_eq!(hut.writes(), 0, "aucune réservation perdue");
    }

    #[test]
    fn une_tombe_hors_des_chunks_charges_est_liberee_puis_remplacee() {
        let mut graves = colony();
        let mut hut = GraveyardBuilding::new();
        assert_eq!(hut.grave_to_work_on(&mut graves, probe), Some([0, 70, 0]));
        // La tombe courante devient non chargée : la hutte la libère (`:88-89`) et
        // en cherche une autre, qui est elle aussi non chargée.
        let unloaded_only = |at: Pos| match at {
            [0, 70, 0] | [1, 70, 0] => Slot::Unloaded,
            _ => Slot::NotAGrave,
        };
        assert_eq!(hut.grave_to_work_on(&mut graves, unloaded_only), None, ":231 saute les non chargées");
        assert_eq!(
            graves.is_reserved([0, 70, 0]),
            Some(false),
            ":88 libère la tombe courante au lieu de l'oublier"
        );
        assert_eq!(hut.current_grave(), None, ":89 puis `currentGrave = null`");
    }

    #[test]
    fn une_tombe_dont_le_bloc_n_est_plus_une_tombe_est_liberee_aussi() {
        let mut graves = colony();
        let mut hut = GraveyardBuilding::new();
        assert_eq!(hut.grave_to_work_on(&mut graves, probe), Some([0, 70, 0]));
        let broken = |at: Pos| match at {
            [0, 70, 0] => Slot::NotAGrave,
            _ => Slot::Grave,
        };
        assert_eq!(
            hut.grave_to_work_on(&mut graves, broken),
            Some([1, 70, 0]),
            "la tombe cassée sort de la carte, l'autre est réservée"
        );
        assert_eq!(graves.is_reserved([0, 70, 0]), None, ":231 retire sans sauver");
        assert_eq!(graves.is_reserved([1, 70, 0]), Some(true));
    }

    #[test]
    fn une_tombe_courante_oubliee_a_la_main_ne_laisse_rien_traine() {
        let mut hut = GraveyardBuilding::new();
        hut.clear_current_grave();
        assert_eq!(hut.current_grave(), None);
        let mut graves = colony();
        assert_eq!(hut.grave_to_work_on(&mut graves, probe), Some([0, 70, 0]));
        hut.clear_current_grave();
        assert_eq!(hut.current_grave(), None, "EntityAIWorkUndertaker.java:141, :295");
    }

    #[test]
    fn la_tombe_courante_s_ecrit_seule_et_se_relit() {
        let mut graves = colony();
        let mut hut = GraveyardBuilding::new();
        assert_eq!(hut.grave_to_work_on(&mut graves, probe), Some([0, 70, 0]));

        let mut building = Compound::new();
        hut.write_current(&mut building);
        assert!(nbt::holds(&building, KEY_CURRENT_GRAVE), ":115-118");
        hut.nest_module(&mut building);

        let mut read = GraveyardBuilding::new();
        read.read(&building);
        assert_eq!(read.current_grave(), Some([0, 70, 0]));
        assert_eq!(read.module(), hut.module());

        // Sans tombe, la clé n'est pas écrite (`:115`), et une vieille valeur est
        // retirée au lieu d'être laissée.
        let mut empty = GraveyardBuilding::new();
        let mut other = Compound::from([(KEY_CURRENT_GRAVE.into(), nbt::position(AT))]);
        empty.write_current(&mut other);
        assert!(!nbt::holds(&other, KEY_CURRENT_GRAVE));
    }

    #[test]
    fn le_module_se_relit_dans_sa_cle_et_a_defaut_a_plat() {
        let mut hut = GraveyardBuilding::new();
        hut.register_block_position(true, AT, Direction::North);
        let mut nested = Compound::new();
        hut.nest_module(&mut nested);

        let mut read = GraveyardBuilding::new();
        read.read(&nested);
        assert_eq!(read.module().plot_positions(), vec![AT], "AbstractBuilding.java:355");

        // Une sauvegarde d'avant `building_modules` : les clés sont à plat.
        let mut flat = Compound::new();
        hut.module().write(&mut flat);
        let mut legacy = GraveyardBuilding::new();
        legacy.read(&flat);
        assert_eq!(legacy.module().plot_positions(), vec![AT], "AbstractBuilding.java:359-361");

        // `building_modules` présent sans notre clé : le compound entier encore.
        let mut partial = Compound::from([(
            KEY_BUILDING_MODULES.into(),
            Tag::compound([("graveyard_work", Tag::Compound(Compound::new()))]),
        )]);
        hut.module().write(&mut partial);
        let mut other = GraveyardBuilding::new();
        other.read(&partial);
        assert_eq!(other.module().plot_positions(), vec![AT], "AbstractBuilding.java:357");
    }

    #[test]
    fn la_migration_ancienne_est_lue_apres_le_module_et_l_emporte() {
        let mut hut = GraveyardBuilding::new();
        hut.register_block_position(true, AT, Direction::North);
        let mut building = Compound::new();
        hut.nest_module(&mut building);
        // Un vestige d'avant la migration, à plat dans le compound du bâtiment.
        building.insert(
            super::super::module::KEY_VISUAL_GRAVES.into(),
            nbt::compound_list(vec![Compound::from([
                (super::super::module::KEY_VISUAL_POS.into(), nbt::position([9, 70, 9])),
                (
                    super::super::module::KEY_VISUAL_FACING.into(),
                    Tag::String("west".into()),
                ),
            ])]),
        );

        let mut read = GraveyardBuilding::new();
        read.read(&building);
        assert_eq!(
            read.module().plot_positions(),
            vec![[9, 70, 9]],
            "BuildingGraveyard.java:107 : la migration efface la place du module"
        );
    }

    #[test]
    fn la_hutte_garde_une_pelle_et_deux_totems_sans_jamais_les_sauver() {
        let kept = kept();
        assert_eq!(kept.len(), 2, "BuildingGraveyard.java:57-58");
        let shovel = kept.get(KEEP_SHOVEL).expect("la pelle");
        assert_eq!((shovel.count, shovel.in_inventory), (1, true));
        let totem = kept.get(KEEP_TOTEM).expect("le totem");
        assert_eq!((totem.count, totem.in_inventory), (2, true));

        assert!(keeps_item("minecraft:totem_of_undying"));
        assert!(keeps_item(" minecraft:totem_of_undying "));
        assert!(!keeps_item("minecraft:totem_of_undying2"));

        // Une pelle de bois (niveau 0) passe, une main (niveau -1) non, et le
        // plafond monte avec la hutte (`:57`, `getMaxEquipmentLevel`).
        assert!(keeps_shovel(0, 1), "une pelle en bois est un outil");
        assert!(!keeps_shovel(-1, 5), "une main n'est pas une pelle");
        assert!(!keeps_shovel(9, 1), "au-delà du plafond de la hutte");
        assert!(keeps_shovel(9, 5), "une hutte de niveau 5 accepte mieux");

        assert_eq!(max_level(), 5, "BuildingGraveyard.java:35, via catalog.rs:137");
        assert_eq!(schematic(), "graveyard", ":30, et le chemin de catalogue");
        assert_eq!(JAVA, "BuildingGraveyard");
    }
}
