//! Le cimetière comme bâtiment : sa liste de repos, ses places, la dernière
//! tombe creusée, et l'inhumation.
//!
//! Référence Java : `core/colony/buildings/modules/GraveyardManagementModule.java`
//! (370 lignes), lu par `core/entity/ai/workers/service/EntityAIWorkUndertaker.java`
//! (`:118-145`, `:291-297`, `:440-499`) et affiché par
//! `moduleviews/GraveyardManagementModuleView.java` (`:43-66`).
//!
//! **Ce que ce module ajoute au port, et ce qu'il ne refait pas.** La carte des
//! tombes d'une colonie — où elles sont, laquelle est réservée, ce qu'un mort y
//! laisse, quand elle pourrit — est `crate::manager_05::graves`, écrite avant
//! celle-ci et citée ici ligne par ligne. Ce fichier porte l'autre moitié : le
//! **bâtiment** qui les gère, avec ses quatre données propres.
//!
//! | Ce que le cimetière tient | Clé NBT | Java |
//! | --- | --- | --- |
//! | `restingCitizen` : les noms déjà enterrés ici | `ripCitizenList` | `:48`, `:73` |
//! | `gravePositions` : les places de tombe du schéma, avec leur orientation | `visualgraves` | `:58-68`, `:78` |
//! | `lastGraveData` : la tombe que le croque-mort vient de casser | `gravedata` | `:53`, `:84` |
//! | le compteur de salissure (`markDirty`) | — | `:182`, `:246`, `:353` |
//!
//! **Quatre choses qu'un port « propre » changerait, et que celui-ci garde.**
//!
//! 1. **Les places sont un `Set`, pas une `List`** (`:78`, `HashSet<Tuple<…>>`) :
//!    deux fois la même place et la même orientation est une place. Java l'itère
//!    dans l'ordre du hachage, donc **le paquet de vue n'est pas stable** d'un
//!    passage à l'autre ; le port garde un `BTreeSet`, donc le même ordre pour
//!    toujours. L'ensemble est identique, seule la séquence est fixée.
//! 2. **`migrateLegacyGravePositions` efface avant de relire** (`:179-184` →
//!    `:191-199`) : quand le compound du bâtiment porte encore l'ancienne liste,
//!    ce sont **elle** qui gagne, et les places lues dans la clé du module sont
//!    perdues. Le port reproduit l'effacement, et le test le dit.
//! 3. **`serializeNBT` écrit `ripCitizenList` même vide** (`:117-122`) : un
//!    cimetière neuf sauve une liste vide, pas rien.
//! 4. **`getRandomFreeVisualGravePos` mélange la liste puis prend la première**
//!    (`:257-272`) : une place uniformément tirée parmi les libres. Le port prend
//!    `roll % n`, ce qui est la même loi et se rejoue ; le tirage vient de
//!    l'appelant, comme partout dans ce port.
//!
//! **Ce qui n'est pas ici** : `serializeToView` écrit dans un `FriendlyByteBuf`
//! que le SDK n'a pas, et `IMinecoloniesAPI.getInstance().getEventBus()` n'existe
//! pas non plus. Le port livre la **décision** : [`GraveyardModule::view`] remplit
//! le type client qui existe déjà (`crate::moduleviews::lists::Graveyard`), et
//! [`GraveyardModule::bury`] rend l'événement `CitizenBuried` construit, à
//! `crate::events` de lui donner un id et de le poster. Détail : `MANQUANT.md`.

use std::collections::BTreeSet;

use mod_api::{Compound, Tag};

use crate::ai_work_09::plantation_specific::world::Direction;
use crate::events::payload::{ColonieEvent, EventId};
use crate::manager_05::graves::{Graves, Slot};
use crate::moduleviews::lists::Graveyard as WindowType;

use super::data::{GraveData, PlaqueRefusal};
use super::nbt;

/// La position d'un bloc, comme partout dans ce port (`crate::base::Pos`).
pub type Pos = [i32; 3];

/// La clé du module dans `building_modules` — `mod.getProducer().key`
/// (`AbstractBuilding.java:390`).
///
/// Elle est **déjà** nommée par le port : `ModuleKey::Graveyard.key()`
/// (`colony_buildings/key.rs:242`) rend `"graveyard"`, la chaîne que
/// `BuildingModules.java:603-612` déclare. Ce module ne la réécrit donc pas, il
/// la lit — et `nest_module` s'en sert pour la poser à la même place.
pub fn module_key() -> &'static str {
    crate::colony_buildings::key::ModuleKey::Graveyard.key()
}

/// La liste des noms enterrés (`:48`).
pub const KEY_RIP_LIST: &str = "ripCitizenList";
/// La dernière tombe creusée (`:53`).
pub const KEY_GRAVE_DATA: &str = "gravedata";
/// La liste des places de tombe (`:58`).
pub const KEY_VISUAL_GRAVES: &str = "visualgraves";
/// La position d'une place (`:63`).
pub const KEY_VISUAL_POS: &str = "visualgravesblockpos";
/// Son orientation (`:68`).
pub const KEY_VISUAL_FACING: &str = "visualgravesfacing";

/// Les six noms de `Direction.getName()`, en minuscules — la forme que
/// `readGravePositions` écrit (`:218` : `gravePosition.getB().getName()`).
pub const FACINGS: [(&str, Direction); 6] = [
    ("down", Direction::Down),
    ("up", Direction::Up),
    ("north", Direction::North),
    ("south", Direction::South),
    ("west", Direction::West),
    ("east", Direction::East),
];

/// `Direction.getName()`.
pub fn facing_name(facing: Direction) -> &'static str {
    match facing {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}

/// `Direction.byName(name)` (`:198`), avec une tolérance déclarée.
///
/// **La source vanilla n'est pas dans l'arbre**, et ce module ne peut donc pas
/// prouver si `byName` compare à la casse près ou non. Le port accepte les six
/// noms **dans les deux casses** : un fichier écrit à la main avec `NORTH` garde
/// sa place ici, là où Java la perdrait peut-être. Un nom inconnu rend `None`,
/// et la place est ignorée — c'est le comportement de Java quand `byName` rend
/// `null` (`:198-202`), et c'est le cas qui compte.
pub fn facing_by_name(name: &str) -> Option<Direction> {
    let wanted = name.trim();
    FACINGS
        .into_iter()
        .find(|(java, _)| java.eq_ignore_ascii_case(wanted))
        .map(|(_, facing)| facing)
}

/// `Direction.UP` et `Direction.DOWN` ne sont pas des orientations de plaque :
/// `:324-327` les ramène à `NORTH` pour ne pas poser une direction verticale.
pub fn plaque_facing(facing: Direction) -> Direction {
    match facing {
        Direction::Up | Direction::Down => Direction::North,
        other => other,
    }
}

/// Une place de tombe : la position et l'orientation de la plaque (`:78`).
pub type Plot = (Pos, Direction);

/// Ce que l'inhumation a fait, dans l'ordre de Java (`:329-365`).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustif : les cinq écritures de `buryCitizenHere`, dans son ordre
pub enum Step {
    /// `:329` : `destroyBlock(pos, true, worker)`.
    BlockDestroyed { at: Pos },
    /// `:330-331` : la tombe nommée est posée, avec son orientation.
    NamedGravePlaced { at: Pos, facing: Direction },
    /// `:349` : les lignes de la plaque, quand la block entity est bien une
    /// `TileEntityNamedGrave` (`:336-337`).
    LinesSet { lines: Vec<String> },
    /// `:352` : le nom rejoint `restingCitizen`, et `:353` marque le module.
    RestingRecorded { name: String },
    /// `:358-364` : l'événement est posté — seulement si le NBT sauvé existe
    /// (`:355-356`).
    EventPosted { grave: Pos, name: String },
}

/// Pourquoi une inhumation n'a pas été jusqu'au bout.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustif : les quatre refus, tous de `buryCitizenHere`
pub enum Refusal {
    /// `:320` : `lastGraveData == null`, rien à enterrer.
    NoGraveToBury,
    /// `:320` : ce colon repose déjà ici.
    AlreadyResting { name: String },
    /// `:339-340` : son nom n'a pas un mot à graver — Java lève.
    Nameless,
    /// `:330-334` : `setBlockAndUpdate` a rendu faux.
    PlacementRefused { at: Pos },
}

impl Refusal {
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::NoGraveToBury => "no_grave_to_bury",
            Refusal::AlreadyResting { .. } => "already_resting",
            Refusal::Nameless => "nameless",
            Refusal::PlacementRefused { .. } => "placement_refused",
        }
    }
}

/// Une inhumation qui s'arrête, **et ce qu'elle a déjà écrit**.
///
/// Les deux premiers refus (`:320`) arrêtent avant tout : `done` est vide. Les
/// deux autres arrivent après la casse du bloc (`:329`) et, pour `Nameless`,
/// après la pose de la plaque (`:330`) : Java lève là, laissant un trou et une
/// plaque sans nom. Le port rend ces pas plutôt que les oublier.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustif : un refus et le journal de ce qui est déjà fait
pub struct Stopped {
    pub why: Refusal,
    pub done: Vec<Step>,
}

impl Stopped {
    pub fn name(&self) -> &'static str {
        self.why.name()
    }
}

/// Ce qu'une inhumation réussie rend (`:318-369`).
#[derive(Clone, Debug, PartialEq)]
// exhaustif : le journal et l'événement, qui peut manquer
pub struct Journal {
    pub steps: Vec<Step>,
    /// `CitizenBuriedModEvent` (`:358-364`), construit avec un id non assigné :
    /// c'est `crate::events` qui le numérote en le postant (`payload.rs:31-57`).
    pub event: Option<ColonieEvent>,
}

/// Qui enterre, et dans quelle colonie — les quatre faits que Java lit hors du
/// module (`:329-364`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les quatre entrées de `buryCitizenHere` qui viennent du monde
pub struct Burial {
    pub colony: i32,
    /// `worker.getCitizenData()` (`:364`), réduit à son id.
    pub undertaker: i32,
    /// `colony.getDay()` (`CitizenBuriedModEvent.java:50`).
    pub day: i32,
    /// `world.setBlockAndUpdate(...)` a réussi (`:330-334`).
    pub placed: bool,
    /// `tileEntity instanceof TileEntityNamedGrave` (`:337`).
    pub named_grave_entity: bool,
}

impl Default for Burial {
    /// Une inhumation qui n'a rien posé : le refus le plus fréquent en test.
    fn default() -> Burial {
        Burial {
            colony: 0,
            undertaker: 0,
            day: 0,
            placed: false,
            named_grave_entity: false,
        }
    }
}

/// Les quatre données du cimetière (`:73-84`), plus le compteur de salissure.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustif : quatre champs de Java et le compteur que lit le test
pub struct GraveyardModule {
    resting: Vec<String>,
    plots: BTreeSet<Plot>,
    last: Option<GraveData>,
    writes: u32,
}

impl GraveyardModule {
    pub fn new() -> GraveyardModule {
        GraveyardModule::default()
    }

    /// Combien de fois Java aurait marqué le module sale.
    pub fn writes(&self) -> u32 {
        self.writes
    }

    /// `getRestingCitizen`, dans l'ordre d'arrivée (`:73`).
    pub fn resting(&self) -> &[String] {
        &self.resting
    }

    /// Les places, position **puis** orientation, dans un ordre stable.
    pub fn plots(&self) -> impl Iterator<Item = &Plot> {
        self.plots.iter()
    }

    /// Les positions des places, sans leur orientation — ce que
    /// `serializeToView` écrit (`:165-169`).
    pub fn plot_positions(&self) -> Vec<Pos> {
        self.plots.iter().map(|(at, _)| *at).collect()
    }

    pub fn plot_count(&self) -> usize {
        self.plots.len()
    }

    /// `getLastGraveData` (`:289-292`).
    pub fn last_grave(&self) -> Option<&GraveData> {
        self.last.as_ref()
    }

    /// `setLastGraveData` (`:279-283`) : **toujours** sale, même pour un `null`
    /// qui n'efface rien.
    pub fn set_last_grave(&mut self, grave: Option<GraveData>) {
        self.last = grave;
        self.writes += 1;
    }

    /// `deserializeNBT` (`:87-112`).
    ///
    /// Trois remarques d'ordre : `restingCitizen` est vidé **avant** la lecture
    /// (`:89`) ; `lastGraveData` est remis à `null` quand la clé manque
    /// (`:105`), ce qui n'est pas la même chose que « garder l'ancien » ; les
    /// places sont vidées même quand la clé manque (`:107`), puis relues.
    pub fn read(&mut self, data: &Compound) {
        self.resting = nbt::strings(data, KEY_RIP_LIST);
        self.last = nbt::compound_or_empty(data, KEY_GRAVE_DATA)
            .map(|nested| GraveData::from_compound(&nested));
        self.plots.clear();
        if nbt::holds_list(data, KEY_VISUAL_GRAVES) {
            self.read_plots(data);
        }
    }

    /// `serializeNBT` (`:114-130`) : la liste des noms **toujours** (vide
    /// comprise), la dernière tombe si elle existe, les places toujours.
    ///
    /// Java remplit un tag neuf pour ce module (`AbstractBuilding.java:387-390`) ;
    /// ce port écrit dans le compound qu'on lui donne, donc il **retire** la clé
    /// `gravedata` quand il n'y a rien à écrire, au lieu de laisser celle d'un
    /// appel précédent.
    pub fn write(&self, data: &mut Compound) {
        data.insert(KEY_RIP_LIST.into(), nbt::string_list(&self.resting));
        match &self.last {
            Some(grave) => {
                data.insert(KEY_GRAVE_DATA.into(), Tag::Compound(grave.write()));
            }
            None => {
                data.remove(&KEY_GRAVE_DATA.into());
            }
        }
        let records: Vec<Compound> = self
            .plots
            .iter()
            .map(|(at, facing)| {
                Compound::from([
                    (KEY_VISUAL_POS.into(), nbt::position(*at)),
                    (
                        KEY_VISUAL_FACING.into(),
                        Tag::String(facing_name(*facing).into()),
                    ),
                ])
            })
            .collect();
        data.insert(KEY_VISUAL_GRAVES.into(), nbt::compound_list(records));
    }

    /// `migrateLegacyGravePositions` (`:177-184`), appelée par
    /// `BuildingGraveyard.deserializeNBT` (`:107`) avec le compound du
    /// **bâtiment**, pas celui du module.
    ///
    /// Rend `true` quand une ancienne liste était là et a été relue — donc quand
    /// Java appelle `markDirty` (`:182`).
    pub fn migrate_legacy(&mut self, building: &Compound) -> bool {
        if !nbt::holds_list(building, KEY_VISUAL_GRAVES) {
            return false;
        }
        self.read_plots(building);
        self.writes += 1;
        true
    }

    /// `readGravePositions` (`:191-204`) : **vide d'abord** (`:193`), puis une
    /// place par compound qui porte une orientation connue et une position
    /// complète.
    fn read_plots(&mut self, data: &Compound) {
        self.plots.clear();
        for record in nbt::compounds(data, KEY_VISUAL_GRAVES) {
            let Some(facing) = nbt::text(record, KEY_VISUAL_FACING)
                .and_then(|name| facing_by_name(&name))
            else {
                continue; // :198-202 : un nom inconnu fait perdre la place
            };
            let Some(at) = nbt::position_in(record, KEY_VISUAL_POS) else {
                continue; // le port refuse une position tronquée (nbt.rs)
            };
            self.plots.insert((at, facing));
        }
    }

    /// `registerGravePosition` (`:240-247`) : seule une **tombe nommée** est une
    /// place, et seule une place neuve salit le module.
    ///
    /// `is_named_grave` est `state.getBlock() == ModBlocks.blockNamedGrave`
    /// (`:242`), que `crate::placement::kind::is_named_grave` sait déjà lire.
    pub fn register_plot(&mut self, is_named_grave: bool, at: Pos, facing: Direction) -> bool {
        if !is_named_grave {
            return false;
        }
        if self.plots.insert((at, facing)) {
            self.writes += 1;
            true
        } else {
            false
        }
    }

    /// `hasRestingCitizen` (`:299-309`).
    pub fn has_resting_citizen<'a>(&self, names: impl IntoIterator<Item = &'a str>) -> bool {
        names
            .into_iter()
            .any(|name| self.resting.iter().any(|held| held == name))
    }

    /// `getRandomFreeVisualGravePos` (`:254-273`) : une place libre, ou rien.
    ///
    /// Libre veut dire `canBeReplaced()` sur le bloc qui l'occupe (`:260`) — une
    /// place vide, de l'herbe, de l'eau : le monde le dit, l'appelant le passe.
    /// `roll` remplace le `Collections.shuffle` (`:271`) : Java mélange puis
    /// prend la première, ce qui est un tirage uniforme ; `roll % n` l'est aussi,
    /// et se rejoue.
    pub fn free_plot(
        &self,
        roll: usize,
        replaceable: impl Fn(Pos) -> bool,
    ) -> Option<Plot> {
        let free: Vec<&Plot> = self
            .plots
            .iter()
            .filter(|plot| replaceable(plot.0))
            .collect();
        if free.is_empty() {
            return None;
        }
        let index = roll % free.len();
        free.get(index).copied().copied()
    }

    /// `buryCitizenHere` (`:318-369`).
    ///
    /// L'ordre est la règle, et le journal le rend lisible : refus, casse, pose,
    /// lignes, inscription, événement. Le cas `Nameless` s'arrête **après** la
    /// pose, comme Java qui lève au `:339` après le `:329-331`.
    pub fn bury(&mut self, plot: Plot, burial: Burial) -> Result<Journal, Stopped> {
        let (at, facing) = plot;
        let Some(grave) = self.last.clone() else {
            return Err(Stopped {
                why: Refusal::NoGraveToBury,
                done: Vec::new(),
            });
        };
        // `!restingCitizen.contains(lastGraveData.getCitizenName())` (`:320`) :
        // `contains(null)` est faux, donc un nom nul passe cette porte et casse
        // plus loin — c'est ce que `Nameless` nomme.
        if let Some(name) = grave.name() {
            if self.resting.iter().any(|held| held == name) {
                return Err(Stopped {
                    why: Refusal::AlreadyResting {
                        name: name.to_owned(),
                    },
                    done: Vec::new(),
                });
            }
        }

        let mut steps = vec![Step::BlockDestroyed { at }]; // :329
        if !burial.placed {
            return Err(Stopped {
                why: Refusal::PlacementRefused { at },
                done: steps,
            });
        }
        let facing = plaque_facing(facing); // :324-327
        steps.push(Step::NamedGravePlaced { at, facing }); // :330-331

        if burial.named_grave_entity {
            // :336-350 : les lignes, et l'exception de Java au :339.
            match grave.plaque() {
                Ok(lines) => steps.push(Step::LinesSet { lines }),
                Err(PlaqueRefusal::Nameless) => {
                    return Err(Stopped {
                        why: Refusal::Nameless,
                        done: steps,
                    })
                }
            }
        }

        let Some(name) = grave.name() else {
            // La plaque n'est pas une tombe nommée et le nom manque : Java ajoute
            // un `null` à une `List<String>` (`:352`), que la vue écrirait ensuite
            // en `writeUtf(null)`. Le port refuse au lieu de le transporter.
            return Err(Stopped {
                why: Refusal::Nameless,
                done: steps,
            });
        };

        self.resting.push(name.to_owned()); // :352
        self.writes += 1; // :353
        steps.push(Step::RestingRecorded {
            name: name.to_owned(),
        });

        let event = grave.citizen().map(|saved| {
            // :355-364 : posté seulement quand le NBT sauvé est là.
            steps.push(Step::EventPosted {
                grave: at,
                name: name.to_owned(),
            });
            ColonieEvent::CitizenBuried {
                id: EventId::UNASSIGNED,
                colony: burial.colony,
                grave: at,
                saved: saved.clone(),
                citizen_name: name.to_owned(),
                citizen_job: grave.job().map(str::to_owned),
                undertaker: burial.undertaker,
                day: burial.day,
            }
        });

        Ok(Journal { steps, event })
    }

    /// `serializeToView` (`:132-170`), réduit à sa décision.
    ///
    /// Java écrit trois listes dans un `FriendlyByteBuf` : les tombes de la
    /// **colonie** encore présentes (chargées et `TileEntityGrave`, `:136-149`),
    /// les noms enterrés, et les positions des places. Le port remplit le type
    /// que la fenêtre cliente désérialise déjà
    /// (`crate::moduleviews::lists::Graveyard`, `GraveyardManagementModuleView.java:43-66`).
    ///
    /// `probe` répond [`Slot::Grave`] pour « chargée et c'est une tombe », ce qui
    /// est exactement la condition de `:141-147` — et exactement ce que
    /// `Graves::reserve_next_free` attend d'elle.
    pub fn view(&self, colony: &Graves, probe: impl Fn(Pos) -> Slot) -> WindowType {
        WindowType {
            graves: colony
                .positions()
                .into_iter()
                .filter(|at| probe(*at) == Slot::Grave)
                .collect(),
            resting: self.resting.clone(),
            plots: self.plot_positions(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: Pos = [10, 70, 10];

    fn dead(name: Option<&str>, job: Option<&str>, saved: bool) -> GraveData {
        let nbt = saved.then(|| Compound::from([("id".into(), Tag::Int(5))]));
        GraveData::of_dead_citizen(name, job, nbt)
    }

    fn burial(named: bool) -> Burial {
        Burial {
            colony: 3,
            undertaker: 42,
            day: 12,
            placed: true,
            named_grave_entity: named,
        }
    }

    #[test]
    fn les_quatre_donnees_font_l_aller_retour_par_les_cles_de_java() {
        let mut module = GraveyardModule::new();
        assert!(module.register_plot(true, AT, Direction::North));
        module.set_last_grave(Some(dead(Some("Ada Lovelace"), Some("farmer"), true)));
        assert!(!module.register_plot(true, AT, Direction::North), ":243 un doublon ne salit pas");

        let mut tag = Compound::new();
        module.write(&mut tag);
        assert_eq!(
            nbt::strings(&tag, KEY_RIP_LIST),
            Vec::<String>::new(),
            "serializeNBT écrit ripCitizenList même vide (:117-122)"
        );
        assert!(nbt::holds(&tag, KEY_GRAVE_DATA));
        assert!(nbt::holds_list(&tag, KEY_VISUAL_GRAVES));

        let mut read = GraveyardModule::new();
        read.read(&tag);
        assert_eq!(read.resting(), module.resting());
        assert_eq!(read.plot_positions(), module.plot_positions());
        assert_eq!(read.last_grave(), module.last_grave());
        assert_eq!(read.writes(), 0, "un read ne salit pas (Java ne markDirty pas)");
    }

    #[test]
    fn une_absence_de_cle_grave_data_efface_la_derniere_tombe() {
        let mut module = GraveyardModule::new();
        module.set_last_grave(Some(dead(Some("Ada"), None, true)));
        module.read(&Compound::new());
        assert!(
            module.last_grave().is_none(),
            "GraveyardManagementModule.java:105 remet `null` au lieu de garder"
        );
    }

    #[test]
    fn une_place_sans_orientation_connue_ou_sans_position_complete_est_perdue() {
        let data = Compound::from([(
            KEY_VISUAL_GRAVES.into(),
            nbt::compound_list(vec![
                Compound::from([
                    (KEY_VISUAL_POS.into(), nbt::position([1, 64, 1])),
                    (KEY_VISUAL_FACING.into(), Tag::String("north".into())),
                ]),
                Compound::from([
                    (KEY_VISUAL_POS.into(), nbt::position([2, 64, 2])),
                    (KEY_VISUAL_FACING.into(), Tag::String("sideways".into())),
                ]),
                Compound::from([
                    (KEY_VISUAL_POS.into(), Tag::compound([("x", Tag::Int(3))])),
                    (KEY_VISUAL_FACING.into(), Tag::String("east".into())),
                ]),
            ]),
        )]);
        let mut module = GraveyardModule::new();
        module.read(&data);
        assert_eq!(
            module.plot_positions(),
            vec![[1, 64, 1]],
            ":198-202 perd l'orientation inconnue ; le port perd la position tronquée"
        );
    }

    #[test]
    fn une_place_est_un_ensemble_de_position_et_d_orientation() {
        let mut module = GraveyardModule::new();
        module.register_plot(true, AT, Direction::North);
        assert!(
            module.register_plot(true, AT, Direction::South),
            "même position, autre orientation : deux places (:78)"
        );
        assert!(!module.register_plot(false, [9, 70, 9], Direction::North));
        assert_eq!(module.plot_count(), 2);
        assert_eq!(module.writes(), 2);
    }

    #[test]
    fn la_migration_ancienne_efface_et_relit_dans_le_compound_du_batiment() {
        let legacy = Compound::from([(
            KEY_VISUAL_GRAVES.into(),
            nbt::compound_list(vec![Compound::from([
                (KEY_VISUAL_POS.into(), nbt::position([7, 70, 7])),
                (KEY_VISUAL_FACING.into(), Tag::String("west".into())),
            ])]),
        )]);
        let mut module = GraveyardModule::new();
        module.register_plot(true, AT, Direction::North);
        assert!(module.migrate_legacy(&legacy), ":179-184 avec une liste");
        assert_eq!(
            module.plot_positions(),
            vec![[7, 70, 7]],
            ":193 efface avant de relire : l'ancienne liste gagne"
        );
        assert!(!module.migrate_legacy(&Compound::new()), "sans liste, rien à migrer");
    }

    #[test]
    fn une_place_libre_se_tire_parmi_les_remplacables_seulement() {
        let mut module = GraveyardModule::new();
        for at in [[0, 70, 0], [1, 70, 0], [2, 70, 0]] {
            module.register_plot(true, at, Direction::North);
        }
        let free = module.free_plot(0, |at| at != [0, 70, 0]);
        assert_eq!(free, Some(([1, 70, 0], Direction::North)), ":260 filtre canBeReplaced");
        assert_eq!(module.free_plot(1, |at| at != [0, 70, 0]), Some(([2, 70, 0], Direction::North)));
        assert_eq!(
            module.free_plot(1, |_| false),
            None,
            ":266-269 rend null quand le cimetière est plein"
        );
    }

    #[test]
    fn une_absence_de_tombe_a_enterrer_refuse_sans_rien_ecrire() {
        let mut module = GraveyardModule::new();
        let refused = module.bury((AT, Direction::North), burial(true));
        assert_eq!(
            refused,
            Err(Stopped {
                why: Refusal::NoGraveToBury,
                done: Vec::new()
            }),
            "GraveyardManagementModule.java:320"
        );
        assert_eq!(module.writes(), 0);
        assert!(module.resting().is_empty());
    }

    #[test]
    fn un_colon_deja_entere_refuse_avant_la_casse_du_bloc() {
        let mut module = GraveyardModule::new();
        module.set_last_grave(Some(dead(Some("Ada"), None, true)));
        let first = module.bury((AT, Direction::North), burial(true)).expect("la première passe");
        assert_eq!(module.resting().to_vec(), vec!["Ada".to_owned()]);
        let again = module.bury((AT, Direction::North), burial(true)).expect_err("la seconde non");
        assert_eq!(again.done, Vec::new(), ":320 refuse avant le :329");
        assert_eq!(again.name(), "already_resting");
        // La dernière tombe est toujours là : Java ne l'efface qu'après coup, par
        // `setLastGraveData(null)` de l'appelant (`EntityAIWorkUndertaker.java:494`).
        assert!(module.last_grave().is_some());
        assert_eq!(
            first.steps.len(),
            5,
            "casse, pose, lignes, inscription, événement (`:329-358`)"
        );
    }

    #[test]
    fn l_ordre_de_l_inhumation_est_celui_du_java_et_l_evenement_porte_le_nbt() {
        let mut module = GraveyardModule::new();
        module.set_last_grave(Some(dead(Some("Ada Lovelace"), Some("farmer"), true)));
        let journal = module
            .bury((AT, Direction::Up), burial(true))
            .expect("une tombe prête et un nom");
        assert_eq!(
            journal.steps,
            vec![
                Step::BlockDestroyed { at: AT },
                Step::NamedGravePlaced {
                    at: AT,
                    facing: Direction::North,
                },
                Step::LinesSet {
                    lines: vec!["Ada".to_owned(), " Lovelace".to_owned(), "farmer".to_owned()],
                },
                Step::RestingRecorded {
                    name: "Ada Lovelace".to_owned()
                },
                Step::EventPosted {
                    grave: AT,
                    name: "Ada Lovelace".to_owned()
                },
            ],
            ":329, :330-331, :349, :352, :358"
        );
        let Some(ColonieEvent::CitizenBuried {
            id,
            colony,
            grave,
            saved,
            citizen_name,
            citizen_job,
            undertaker,
            day,
        }) = journal.event
        else {
            panic!("un NBT sauvé poste l'événement (:355-356)");
        };
        assert!(id.is_unassigned(), "l'id est donné au post, pas ici");
        assert_eq!((colony, grave, undertaker, day), (3, AT, 42, 12));
        assert_eq!(citizen_name, "Ada Lovelace");
        assert_eq!(citizen_job, Some("farmer".to_owned()));
        assert_eq!(nbt::int(&saved, "id"), Some(5));
    }

    #[test]
    fn une_resurrection_sans_nbt_ne_poste_rien_et_une_plaque_ratee_ne_s_inscrit_pas() {
        let mut module = GraveyardModule::new();
        module.set_last_grave(Some(dead(Some("Bo"), None, false)));
        let journal = module.bury((AT, Direction::East), burial(true)).expect("un nom suffit");
        assert!(journal.event.is_none(), ":355-356 sans NBT, pas d'événement");
        assert_eq!(journal.steps.len(), 4, "pas de EventPosted");

        let mut refused = GraveyardModule::new();
        refused.set_last_grave(Some(dead(Some("Bo"), None, true)));
        let stopped = refused
            .bury((AT, Direction::East), Burial::default())
            .expect_err("rien n'a été posé");
        assert_eq!(
            stopped,
            Stopped {
                why: Refusal::PlacementRefused { at: AT },
                done: vec![Step::BlockDestroyed { at: AT }]
            },
            ":330-334 rend faux après le :329 : le bloc est déjà cassé"
        );
        assert!(refused.resting().is_empty(), ":352 n'est jamais atteint");
    }

    #[test]
    fn un_nom_sans_mot_s_arrete_apres_la_casse_et_la_pose_comme_java_leve() {
        let mut module = GraveyardModule::new();
        module.set_last_grave(Some(dead(Some("   "), None, true)));
        let stopped = module
            .bury((AT, Direction::North), burial(true))
            .expect_err("aucun mot à graver");
        assert_eq!(stopped.name(), "nameless");
        assert_eq!(
            stopped.done,
            vec![
                Step::BlockDestroyed { at: AT },
                Step::NamedGravePlaced {
                    at: AT,
                    facing: Direction::North
                }
            ],
            ":339 lève après le :329-331"
        );
        assert!(module.resting().is_empty());
    }

    #[test]
    fn la_question_du_deuil_est_celle_du_java_sur_les_noms_donnes() {
        // `EntityAIMournCitizen.java:300-301` : « un cimetière dont la liste
        // contient un des morts du citoyen ». C'est cette règle que
        // `entity_ai/facts.rs:523` reçoit déjà filtrée.
        let mut module = GraveyardModule::new();
        module.set_last_grave(Some(dead(Some("Ada Lovelace"), None, true)));
        let _ = module.bury((AT, Direction::North), burial(true));
        assert!(module.has_resting_citizen(["Ada Lovelace"]));
        assert!(module.has_resting_citizen(["Bo", "Ada Lovelace", "Cy"]));
        assert!(!module.has_resting_citizen(["Bo", "Cy"]));
        assert!(!module.has_resting_citizen(std::iter::empty()));
        assert!(
            !module.has_resting_citizen(["Ada"]),
            "la comparaison est sur le nom entier, pas sur un préfixe"
        );
    }

    #[test]
    fn la_vue_ne_porte_que_les_tombes_encore_la_et_dans_l_ordre_du_port() {
        let mut colony = Graves::new();
        for at in [[0, 70, 0], [1, 70, 0], [2, 70, 0]] {
            let _ = colony.add(at, true);
        }
        let mut module = GraveyardModule::new();
        module.set_last_grave(Some(dead(Some("Ada"), None, true)));
        let _ = module.bury((AT, Direction::North), burial(true));
        module.register_plot(true, AT, Direction::West);

        let view = module.view(&colony, |at| match at {
            [1, 70, 0] => Slot::Unloaded,
            [2, 70, 0] => Slot::NotAGrave,
            _ => Slot::Grave,
        });
        assert_eq!(view.graves, vec![[0, 70, 0]], ":141-147 garde les deux conditions");
        assert_eq!(view.resting, vec!["Ada".to_owned()]);
        assert_eq!(view.plots, vec![AT], ":165-169 n'écrit que la position");
    }

    #[test]
    fn le_nom_d_un_metier_se_relit_avec_et_sans_casse_dans_le_fichier() {
        assert_eq!(facing_name(Direction::North), "north");
        assert_eq!(facing_by_name("north"), Some(Direction::North));
        assert_eq!(
            facing_by_name("NORTH"),
            Some(Direction::North),
            "tolérance déclarée : byName n'est pas dans l'arbre"
        );
        assert_eq!(facing_by_name(" sideways "), None);
        assert_eq!(plaque_facing(Direction::Up), Direction::North, ":324-327");
        assert_eq!(plaque_facing(Direction::Down), Direction::North);
        assert_eq!(plaque_facing(Direction::East), Direction::East);
    }
}
