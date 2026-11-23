//! Les tombes des colons : ce qui les crée, ce qu'elles gardent, qui les lit, et
//! ce qui les détruit.
//!
//! Référence Java, et la mesure de ce qui manquait au port le 23/11/2026 :
//! `api/colony/GraveData.java` (114 lignes) + `IGraveData.java` (55),
//! `core/colony/buildings/modules/GraveyardManagementModule.java` (370),
//! `core/colony/buildings/workerbuildings/BuildingGraveyard.java` (142) et
//! `core/colony/GraveManagerView.java` (99) — **780 lignes** dont ce module porte
//! les règles, et rien du monde.
//!
//! | Fichier | Question | Java |
//! | --- | --- | --- |
//! | [`data`] | ce qu'une tombe sait d'un mort : son nom, son métier, son NBT | `GraveData.java:10-113` |
//! | [`module`] | qui repose ici, quelles places le schéma donne, où creuser, et comment inhumer | `GraveyardManagementModule.java:43-369` |
//! | [`building`] | quelle tombe le croque-mort ouvre, ce que la hutte garde, où le module se relit | `BuildingGraveyard.java:25-141` |
//! | [`view`] | la copie client, et les huit méthodes qui n'y écrivent rien | `GraveManagerView.java:22-98` |
//! | [`nbt`] | les lectures de tags partagées, avec les deux tolérances de Java | `CompoundTag` |
//!
//! **La prémisse du brief était fausse, et c'est la première chose à lire.** Les
//! trois morceaux annoncés « jamais cités » le sont tous les trois, et une grande
//! partie du cycle est déjà portée ailleurs — ce module ne la récrit pas, il s'y
//! raccorde :
//!
//! | Déjà là | Où | Ce que ce module en fait |
//! | --- | --- | --- |
//! | la carte `pos → réservé`, `reserveNextFreeGrave`, `createCitizenGrave` | `crate::manager_05::graves` | [`building::GraveyardBuilding::grave_to_work_on`] l'appelle ; [`view::GraveView::read`] réutilise son lecteur |
//! | la décomposition d'une tombe | `crate::manager_05::graves::Decay`, `crate::tile_entities::grave::Grave` | rien : [`module::GraveyardModule`] ne fait que retirer une place de sa liste quand la colonie retire la tombe |
//! | les trois lignes d'une tombe nommée | `crate::tile_entities::named_grave` | [`module::Step::LinesSet`] porte les lignes, la block entity les écrit |
//! | la fenêtre du cimetière | `crate::moduleviews::lists::Graveyard` | [`module::GraveyardModule::view`] la **remplit** — c'est la décision de `serializeToView` |
//! | les six états du croque-mort, ses efforts, sa chance | `crate::ai_work_12` | rien : ce module fournit `lastGraveData`, `free_plot` et `bury`, que le croque-mort consomme |
//! | la mort d'un colon (`grave`, `drops`, `mourns`) | `crate::entity::death` | rien |
//! | le deuil | `crate::manager_04::citizens` | rien |
//! | `graves_dug`, `citizens_resurrected` | `crate::util_api::stats` | rien |
//! | l'événement `CitizenBuried` | `crate::events::payload` | [`module::GraveyardModule::bury`] le **construit**, `crate::events` le poste |
//! | les waypoints JourneyMap sur les tombes | `crate::compat_journeymap::deathpoints` | rien |
//! | `/minecolonies citizens kill` | `crate::commands::citizen_admin` | rien : la commande appelle `die`, donc la règle de `entity::death` |
//!
//! **Le cycle, dans l'ordre où Java l'exécute.**
//!
//! 1. **La création.** Un colon meurt (`EntityCitizen.java:1548`). S'il est dans
//!    sa colonie et visible, `createCitizenGrave` cherche une place
//!    (`GraveManager.java:254-289`), pose le bloc, y verse l'inventaire et
//!    l'armure (`:294-308`), recule la décomposition du bonus de recherche
//!    (`:311`) et pose le [`data::GraveData`] (`:313-321`). Hors colonie ou
//!    invisible, l'inventaire tombe par terre et il n'y a pas de tombe
//!    (`EntityCitizen.java:1578-1587`, `crate::entity::death`).
//! 2. **Ce qu'elle garde.** L'inventaire est au **block entity** (54 slots,
//!    `AbstractTileEntityGrave.java:42`), le nom, le métier et le NBT du citoyen
//!    sont au [`data::GraveData`], la position est la clé de la carte de la
//!    colonie. Trois endroits, pas un.
//! 3. **Qui la lit.** Le croque-mort, par la hutte :
//!    [`building::GraveyardBuilding::grave_to_work_on`] réserve, le croque-mort
//!    vide puis casse (`EntityAIWorkUndertaker.java:176-301`), et
//!    [`module::GraveyardModule::set_last_grave`] garde le `GraveData` pour
//!    l'inhumation. La fenêtre lit
//!    [`module::GraveyardModule::view`] ; JourneyMap lit `getGraveData` par
//!    `crate::compat_journeymap`.
//! 4. **Ce qui la détruit.** L'inhumation ([`module::GraveyardModule::bury`])
//!    casse le bloc et pose une tombe nommée ; la décomposition la fait
//!    disparaître (`TileEntityGrave.java:228-251`) ; `/kill` n'ajoute **aucune**
//!    règle, il passe par `die` ; et un rechargement du monde relit tout —
//!    [`building::GraveyardBuilding::read`] pour la hutte,
//!    `GraveManager::read` pour la colonie.
//! 5. **Les refus.** Une tombe déjà vide ne se vide pas deux fois
//!    (`EntityAIWorkUndertaker.java:200-203` → `crate::ai_work_12`) ; une tombe
//!    hors des chunks chargés est **libérée**, pas oubliée
//!    (`building.rs`, `GraveManager.java:114-117`, `:223-226`) ; un colon
//!    ressuscité efface sa tombe (`EntityAIWorkUndertaker.java:357-374`) et
//!    [`module::Refusal::AlreadyResting`] empêche de l'enterrer deux fois.
//!
//! **Ce qui n'est pas dans ce module, et pourquoi** (détail et coût dans
//! [`MANQUANT.md`](MANQUANT)) : le `FriendlyByteBuf` de `serializeToView`, le bus
//! d'événements, les blocs, le NBT du citoyen (transporté, jamais interprété) et
//! la comparaison exacte de `Direction.byName`, dont la source vanilla n'est pas
//! dans l'arbre.
//!
//! **Données pures, règles pures** : aucun appel à l'hôte, aucune horloge, aucun
//! fil, aucun fichier. Ce que les règles doivent au monde revient à l'appelant
//! sous forme de valeur — le journal d'une inhumation ([`module::Step`]), un
//! événement construit, une place à poser — et ce qu'elles attendent du monde
//! arrive en paramètre : une sonde `Slot`, un booléen `placed`, un tirage.

mod nbt;

pub mod building;
pub mod data;
pub mod module;
pub mod view;

pub use building::{GraveyardBuilding, kept, keeps_shovel, max_level, module_compound, schematic};
pub use data::{GraveData, PlaqueRefusal};
pub use module::{
    Burial, GraveyardModule, Journal, Pos, Refusal, Step, Stopped, facing_by_name, facing_name,
    module_key, plaque_facing,
};
pub use view::GraveView;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_work_09::plantation_specific::world::Direction;
    use crate::manager_05::graves::{Graves, Slot};
    use mod_api::{Compound, Tag};

    const HUT: Pos = [8, 70, 8];
    const GRAVE: Pos = [9, 70, 8];
    const PLOT: Pos = [10, 70, 8];

    /// Une colonie qui a perdu un colon : une tombe remplie par
    /// `createCitizenGrave` (`GraveManager.java:294-323`), telle que
    /// `crate::manager_05::graves::Graves::fill` la décrit.
    fn colony_with_one_grave() -> (Graves, GraveData) {
        let mut graves = Graves::new();
        let load = crate::manager_05::graves::Load {
            stacks: 4,
            armour: vec![crate::manager_05::graves::Armour { slot: 2, fits: true }],
        };
        let (log, added) = graves.fill(HUT, GRAVE, &load, true, 2.0, true);
        assert_eq!(added, crate::manager_05::graves::Added::Yes);
        assert_eq!(
            log.last(),
            Some(&crate::manager_05::graves::Deposit::Registered { at: GRAVE }),
            "la tombe n'entre dans la carte qu'en dernier (GraveManager.java:323)"
        );
        let dead = GraveData::of_dead_citizen(
            Some("Ada Lovelace"),
            Some("farmer"),
            Some(Compound::from([("id".into(), Tag::Int(11))])),
        );
        (graves, dead)
    }

    /// Le compound d'une sauvegarde : le bâtiment du cimetière, tel
    /// qu'`AbstractBuilding.serializeNBT` l'écrit, plus la colonie à côté.
    fn saved_graveyard(hut: &GraveyardBuilding) -> Compound {
        let mut building = Compound::new();
        hut.write_current(&mut building);
        hut.nest_module(&mut building);
        building
    }

    #[test]
    fn le_cycle_complet_d_un_colon_mort_se_relit_apres_une_sauvegarde() {
        let (mut graves, dead) = colony_with_one_grave();
        let mut hut = GraveyardBuilding::new();

        // Le gardien réserve la tombe (`BuildingGraveyard.java:92`).
        assert_eq!(
            hut.grave_to_work_on(&mut graves, |_| Slot::Grave),
            Some(GRAVE)
        );

        // Il la vide, la casse, et garde le `GraveData` pour l'inhumation
        // (`EntityAIWorkUndertaker.java:291-297`).
        hut.clear_current_grave();
        hut.module_mut().set_last_grave(Some(dead));
        assert!(hut.module().last_grave().is_some());

        // Il trouve une place libre et enterre (`:440-499`).
        hut.register_block_position(true, PLOT, Direction::North);
        let plot = hut.module().free_plot(0, |_| true).expect("une place vide");
        assert_eq!(plot, (PLOT, Direction::North));
        let journal = hut
            .module_mut()
            .bury(
                plot,
                Burial {
                    colony: 1,
                    undertaker: 9,
                    day: 30,
                    placed: true,
                    named_grave_entity: true,
                },
            )
            .expect("un nom, une place, un NBT");
        assert!(journal.event.is_some(), "le NBT sauvé permet la résurrection");

        // La sauvegarde, puis la relecture : rien n'est perdu.
        let building = saved_graveyard(&hut);
        let mut reloaded = GraveyardBuilding::new();
        reloaded.read(&building);
        assert_eq!(reloaded.module().resting().to_vec(), vec!["Ada Lovelace".to_owned()]);
        assert_eq!(reloaded.module().plot_positions(), vec![PLOT]);
        assert!(
            reloaded.module().last_grave().is_some(),
            "la dernière tombe survit : c'est elle que le croque-mort reprend après une nuit (:121-125)"
        );
        assert_eq!(reloaded.current_grave(), None, "la tombe a été libérée en la cassant");

        // Et la colonie, elle, garde la sienne : c'est `manager_05` qui la tient.
        let mut colony = Compound::new();
        let mut inner = Compound::new();
        graves.write(&mut inner);
        colony.insert(
            crate::manager_05::graves::KEY_GRAVE_MANAGER.into(),
            Tag::Compound(inner),
        );
        let mut reread = Graves::new();
        let Some(Tag::Compound(nested)) = colony.get(&crate::manager_05::graves::KEY_GRAVE_MANAGER.into())
        else {
            panic!("la colonie range ses tombes sous graveManager (Colony.java:945)");
        };
        reread.read(nested);
        assert_eq!(reread.is_reserved(GRAVE), Some(true), "la réservation a été sauvée");
    }

    #[test]
    fn les_deux_faces_de_la_meme_sauvegarde_disent_la_meme_chose() {
        let (mut graves, _) = colony_with_one_grave();
        let mut inner = Compound::new();
        graves.write(&mut inner);

        let server = GraveView::read(&inner);
        let mut colony = Graves::new();
        colony.read(&inner);
        assert_eq!(
            server.graves().keys().copied().collect::<Vec<_>>(),
            colony.positions(),
            "le client ne voit que ce que le serveur a écrit"
        );
        assert_eq!(server.is_reserved(GRAVE), colony.is_reserved(GRAVE));

        // Et la fenêtre du cimetière ne montre que la tombe encore là.
        let hut = GraveyardBuilding::new();
        let window = hut.view(&colony, |at| {
            if at == GRAVE {
                Slot::Grave
            } else {
                Slot::NotAGrave
            }
        });
        assert_eq!(window.graves, vec![GRAVE]);
        assert!(window.resting.is_empty(), "personne n'est encore enterré ici");
    }
}
