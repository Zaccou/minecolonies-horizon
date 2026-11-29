//! Le tick d'une hutte : ce que le block entity fait à **chaque** tick de jeu, et
//! quel module du port répond à chaque geste.
//!
//! Référence Java : `TileEntityColonyBuilding.tick` (`core/tileentities/
//! TileEntityColonyBuilding.java:453-525`). Ce n'est pas la même horloge que la
//! colonie : une block entity est tickée par `Level.tickBlockEntities` à chaque
//! tick, la colonie une fois par tick de niveau aussi mais avec onze transitions à
//! décalage (`cadence.rs`). Les deux se rejoignent sur un point : la hutte est le
//! seul endroit où le port voit **une** hutte, alors que la colonie les voit
//! toutes.
//!
//! **La règle de Java, en clair, et le piège qu'elle contient.**
//!
//! | Ligne | Ce que Java fait | Où le port le fait |
//! | --- | --- | --- |
//! | `:455-459` | `combinedInv.invalidate()` puis `null` | [`HutOrder::InvalidateCombinedInventory`] |
//! | `:460-467` | pas de colonie connue : la chercher par la position | [`HutOrder::AdoptColony`] |
//! | `:470-505` | écrire nom et niveau sur les panneaux, **si `colony instanceof IColonyView`** | [`HutOrder::RefreshSigns`] |
//! | `:508-511` | colonie connue mais objet absent : la résoudre | [`HutOrder::ResolveColony`] |
//! | `:513-524` | schéma asynchrone terminé : l'appliquer | [`HutOrder::ApplyBlueprint`] |
//!
//! **Le piège est à `:470`.** `IColonyView` est la copie de **client** ; sur un
//! serveur dédié, `colony` est une `IColony` et la condition est fausse : le
//! serveur ne rafraîchit **jamais** les panneaux. Le port portait ce pas comme un
//! pas de serveur (`src/tile_entities/building.rs:66-67`, qui cite `:470-503`) ;
//! ici il est routé vers [`Side::Client`], et [`route`] le retire quand on lui dit
//! `Side::Server`. C'est une prémisse corrigée, pas un pas supprimé.
//!
//! **Ce fichier ne réécrit pas la table des travaux.** L'ordre et les conditions
//! sont `BuildingEntity::steps` (`src/tile_entities/building.rs:231-247`), déjà
//! testés là-bas ; ce fichier **route** ce que cette fonction rend, et ajoute les
//! deux gestes qu'elle ne porte pas : l'invalidation de l'inventaire combiné
//! (`:455-459`) et la distinction serveur/client (`:470`).

use mod_api::{Compound, Tag};

use crate::colony::Colony;
use crate::tile_entities::building::{BuildingEntity, Step};

/// Le côté logique sur lequel la block entity ticke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : `getLevel().isClientSide` a deux réponses
pub enum Side {
    /// `!getLevel().isClientSide` (`:460`) : le serveur, qui décide.
    Server,
    /// Le client, qui reçoit (`:470`, `IColonyView`).
    Client,
}

/// Un geste du tick d'une hutte, et le module du port qui le porte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les cinq gestes de TileEntityColonyBuilding.tick
pub enum HutOrder {
    /// `:455-459` — jeter l'inventaire combiné : il est recalculé à la demande.
    InvalidateCombinedInventory,
    /// `:460-467` — `getColonyByPosFromWorld` : adopter la colonie de la position.
    AdoptColony,
    /// `:508-511` — `updateColonyReferences` : relire l'objet colonie par le lien.
    ResolveColony,
    /// `:470-505` — `SignBlockEntity.setText` : le nom et le niveau. Client
    /// seulement, à cause de `IColonyView`.
    RefreshSigns,
    /// `:513-524` — `processBlueprint` : appliquer le schéma arrivé.
    ApplyBlueprint,
}

impl HutOrder {
    /// Le module du port qui répond à ce geste, ou la raison de son absence.
    pub fn module(self) -> &'static str {
        match self {
            HutOrder::InvalidateCombinedInventory => {
                "tile_entities::building (aucun cache ici : voir MANQUANT.md §15)"
            }
            HutOrder::AdoptColony => "manager::index::Manager::owner_at",
            HutOrder::ResolveColony => "wiring::colony_of",
            HutOrder::RefreshSigns => "tile_entities::building + un panneau (API absente)",
            HutOrder::ApplyBlueprint => "colony_world::intent",
        }
    }

    /// La ligne Java, recopiée.
    pub fn source(self) -> &'static str {
        match self {
            HutOrder::InvalidateCombinedInventory => "TileEntityColonyBuilding.java:455-459",
            HutOrder::AdoptColony => "TileEntityColonyBuilding.java:460-467",
            HutOrder::ResolveColony => "TileEntityColonyBuilding.java:508-511",
            HutOrder::RefreshSigns => "TileEntityColonyBuilding.java:470-505",
            HutOrder::ApplyBlueprint => "TileEntityColonyBuilding.java:513-524",
        }
    }

    /// Le côté qui exécute ce geste **dans ce port**.
    ///
    /// Java ne met de garde qu'à un seul endroit (`:460`, `!isClientSide` pour
    /// l'adoption) et à un seul autre (`:470`, `IColonyView` pour les panneaux) ;
    /// l'invalidation de l'inventaire combiné (`:455-459`) et la résolution
    /// (`:508-511`) tournent des deux côtés. Le côté dit ici est celui des deux qui
    /// **peut** exécuter le geste avec ce que le port a : l'inventaire combiné et
    /// l'enregistrement de colonie sont des données de serveur (`MANQUANT.md` §15
    /// et §2), les panneaux n'existent que sur le client (`:470`).
    pub fn side(self) -> Side {
        match self {
            HutOrder::RefreshSigns => Side::Client,
            _ => Side::Server,
        }
    }
}

/// Un geste routé : l'ordre, son côté, et le module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : un ordre et son texte de source
pub struct Routed {
    pub order: HutOrder,
    pub side: Side,
    pub source: &'static str,
    pub module: &'static str,
}

/// Ce que l'appelant sait du monde et que la hutte ne peut pas deviner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
// exhaustif : les trois faits que BuildingEntity::steps prend
pub struct HutFacts {
    /// Un schéma asynchrone est arrivé (`pendingBlueprintFuture.isDone()`, `:513`).
    pub has_blueprint: bool,
    /// L'objet colonie est déjà en mémoire (`colony == null`, `:508`).
    pub colony_resolved: bool,
}

/// **L'aiguillage d'un tick de hutte** : les gestes de Java, dans son ordre, ceux
/// du côté demandé seulement.
///
/// `tick` est `level.getGameTime()` — l'horloge de `:470`, pas le compteur de la
/// colonie. Les conditions et l'ordre viennent de
/// [`BuildingEntity::steps`] (`src/tile_entities/building.rs:231-247`), qui cite
/// `:449-525` ; ce fichier ne fait qu'ajouter le geste de `:455-459` en tête et
/// filtrer par côté.
pub fn route(entity: &BuildingEntity, tick: u64, facts: HutFacts, side: Side) -> Vec<Routed> {
    let mut orders = vec![Routed {
        order: HutOrder::InvalidateCombinedInventory,
        side: Side::Server,
        source: HutOrder::InvalidateCombinedInventory.source(),
        module: HutOrder::InvalidateCombinedInventory.module(),
    }];
    for step in entity.steps(tick, facts.has_blueprint, facts.colony_resolved) {
        let order = match step {
            Step::AdoptColony => HutOrder::AdoptColony,
            Step::ResolveColony => HutOrder::ResolveColony,
            Step::RefreshSigns => HutOrder::RefreshSigns,
            Step::ApplyBlueprint => HutOrder::ApplyBlueprint,
        };
        let routed = Routed {
            order,
            side: order.side(),
            source: order.source(),
            module: order.module(),
        };
        if routed.side == side {
            orders.push(routed);
        }
    }
    orders
}

/// Le compound du magasin de colonies, quand le block entity en porte un : la
/// clé `colonyStore` que `wire_founding` écrit sur la mairie (`KEY_STORE`).
///
/// C'est le seul index des claims que le port ait aujourd'hui : `Manager::owner_at`
/// lit `chunkClaims`, que ce compound porte. Le slot natif le relit donc à
/// chaque adoption, et pas à chaque tick : une hutte qui a adopté porte son
/// `colony` et ne repasse plus par ici.
pub fn store_in(data: &Compound) -> Option<&Compound> {
    match data.get(&crate::wire_founding::KEY_STORE.into())? {
        Tag::Compound(store) => Some(store),
        _ => None,
    }
}

/// Le compound de colonie, quand ce block entity en porte un : la clé
/// `colonyRecord` de `wiring` sur le bâtiment principal.
pub fn record_in(data: &Compound) -> Option<&Compound> {
    match data.get(&crate::wiring::KEY_RECORD.into())? {
        Tag::Compound(record) => Some(record),
        _ => None,
    }
}

/// **`AdoptColony`, appliqué** : le lien que la hutte doit écrire, ou `None` si
/// aucune colonie ne claim sa position.
///
/// `store` est le compound `colonyStore` d'une mairie. La question est celle de
/// Java (`IColonyManager.getColonyByPosFromWorld`, `:460-467`) : le claim de la
/// **position**, puis le record de la colonie. Le port n'a pas de carte des
/// claims en mémoire ; il relit celle du magasin, et rend les deux clés que
/// `hut::with_colony` écrit (`colony`, `main`), pour que l'appelant les fusionne
/// dans le compound du block entity.
pub fn adopt_from_store(store: &Compound, at: [i32; 3]) -> Option<Compound> {
    let loaded = crate::manager::persist::read(store, false).ok()?;
    let chunk = crate::founding::Rules::chunk(at);
    for (_, claimed, claims) in loaded.manager.claims().chunks() {
        if claimed != chunk {
            continue;
        }
        let Some(id) = claims.owner() else {
            continue;
        };
        let Ok(colony) = loaded.manager.record(id) else {
            continue;
        };
        return Some(crate::hut::with_colony(id, colony.center));
    }
    None
}

/// **`ResolveColony`, appliqué** : le nom de registre que la hutte doit écrire,
/// ou `None` quand le record ne liste pas de bâtiment à cette position.
///
/// `record` est le compound `colonyRecord` du bâtiment principal, `colony` l'id
/// que la hutte croit suivre. Java écrit `registryName` depuis
/// `buildingManager.getBuilding(getPosition())` (`:508-511` puis `:195-206`) ;
/// le port n'a que la clé `type` à poser (`tile_entities::building::KEY_BUILDING_TYPE`).
/// Un record dont l'id ne correspond pas est un lien mort et ne résout rien.
pub fn resolve_from_record(record: &Compound, colony: i32, at: [i32; 3]) -> Option<Compound> {
    let found = Colony::from_compound(record);
    if found.id != colony {
        return None;
    }
    let building = found.building_at(at)?;
    Some(Compound::from([(
        crate::tile_entities::building::KEY_BUILDING_TYPE.into(),
        Tag::String(building.kind.as_str().into()),
    )]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hut;

    /// Une hutte qui vient d'être posée : le compound de `hut::initial_data`, sans
    /// lien de colonie.
    fn fresh() -> BuildingEntity {
        BuildingEntity::from_compound(&hut::initial_data())
    }

    /// Une hutte liée à la colonie 7, dont le bâtiment principal est à `[10, 64, -10]`.
    fn linked() -> BuildingEntity {
        let mut data = hut::initial_data();
        data.extend(hut::with_colony(7, [10, 64, -10]));
        BuildingEntity::from_compound(&data)
    }

    fn orders(list: &[Routed]) -> Vec<HutOrder> {
        list.iter().map(|routed| routed.order).collect()
    }

    #[test]
    fn une_hutte_sans_colonie_adopte_et_ne_rafraichit_rien() {
        let routed = route(&fresh(), 20, HutFacts::default(), Side::Server);
        assert_eq!(
            orders(&routed),
            vec![
                HutOrder::InvalidateCombinedInventory,
                HutOrder::AdoptColony
            ],
            ":460-467 est un if/else avec :470-505, jamais les deux"
        );
    }

    #[test]
    fn le_rafraichissement_des_panneaux_est_un_geste_de_client() {
        let client = route(&linked(), 20, HutFacts::default(), Side::Client);
        assert!(
            orders(&client).contains(&HutOrder::RefreshSigns),
            "IColonyView est vrai sur le client (:470)"
        );
        assert_eq!(HutOrder::RefreshSigns.side(), Side::Client);

        let server = route(&linked(), 20, HutFacts::default(), Side::Server);
        assert!(
            !orders(&server).contains(&HutOrder::RefreshSigns),
            "sur un serveur, colony n'est pas une IColonyView : le serveur n'écrit jamais les panneaux"
        );
    }

    #[test]
    fn les_panneaux_tombent_au_tick_multiple_de_vingt_seulement() {
        let at_twenty = route(&linked(), 20, HutFacts::default(), Side::Client);
        assert!(orders(&at_twenty).contains(&HutOrder::RefreshSigns));
        for tick in [19, 21, 39, 41] {
            let other = route(&linked(), tick, HutFacts::default(), Side::Client);
            assert!(
                !orders(&other).contains(&HutOrder::RefreshSigns),
                "tick {tick} : `level.getGameTime() % 20 == 0` est faux (:470)"
            );
        }
    }

    #[test]
    fn une_colonie_deja_resolue_n_est_pas_resolue_de_nouveau() {
        let resolved = HutFacts {
            colony_resolved: true,
            ..HutFacts::default()
        };
        let routed = route(&linked(), 20, resolved, Side::Client);
        assert_eq!(
            orders(&routed),
            vec![
                HutOrder::InvalidateCombinedInventory,
                HutOrder::RefreshSigns
            ],
            "`colony == null` est faux (:508)"
        );

        // La résolution est un geste de serveur : `wiring::colony_of` lit le bloc
        // qui porte l'enregistrement, et le client d'Horizon n'a pas de paquet de
        // vue pour le nourrir.
        let pending = route(&linked(), 20, HutFacts::default(), Side::Server);
        assert_eq!(
            orders(&pending),
            vec![
                HutOrder::InvalidateCombinedInventory,
                HutOrder::ResolveColony
            ],
            "la résolution est le dernier geste de :508-511, après les panneaux de :470"
        );
    }

    #[test]
    fn un_schema_arrive_est_applique_en_dernier() {
        let facts = HutFacts {
            has_blueprint: true,
            colony_resolved: true,
        };
        let routed = route(&linked(), 7, facts, Side::Server);
        assert_eq!(
            orders(&routed),
            vec![
                HutOrder::InvalidateCombinedInventory,
                HutOrder::ApplyBlueprint
            ],
            "tick 7 : pas de panneaux ; le schéma est le dernier geste (:513-524)"
        );
    }

    #[test]
    fn chaque_geste_nomme_sa_ligne_et_son_module() {
        for order in [
            HutOrder::InvalidateCombinedInventory,
            HutOrder::AdoptColony,
            HutOrder::ResolveColony,
            HutOrder::RefreshSigns,
            HutOrder::ApplyBlueprint,
        ] {
            assert!(
                order.source().starts_with("TileEntityColonyBuilding.java:"),
                "{order:?}"
            );
            assert!(!order.module().is_empty(), "{order:?}");
        }
        assert_eq!(HutOrder::AdoptColony.module(), "manager::index::Manager::owner_at");
    }

    /// Le magasin d'une mairie (`wire_founding::KEY_STORE`) qui claim le chunk
    /// de `at` pour la colonie `id`, dont le centre est `center`.
    fn store_with_claim(id: i32, center: [i32; 3], at: [i32; 3]) -> Compound {
        let mut manager = crate::manager::Manager::new();
        manager
            .insert(Colony::new(id, "Bridgewater", "minecraft:overworld", center, 7))
            .expect("un id libre");
        let mut claims = crate::manager::claims::ChunkClaims::new();
        claims.add_static_claim(id, true);
        manager.insert_claims(
            "minecraft:overworld",
            crate::founding::Rules::chunk(at),
            claims,
        );
        crate::manager::persist::write(&manager)
    }

    #[test]
    fn le_magasin_se_lit_sous_la_cle_de_la_mairie() {
        let store = store_with_claim(7, [10, 64, -10], [4, 64, -2]);
        let data = Compound::from([(
            crate::wire_founding::KEY_STORE.into(),
            Tag::Compound(store),
        )]);
        let read = store_in(&data).expect("la mairie porte colonyStore");
        assert!(
            read.get(&"chunkClaims".into()).is_some(),
            "le compound rendu est celui que persist::read relit"
        );

        let empty = Compound::from([(
            crate::wire_founding::KEY_STORE.into(),
            Tag::String("pas un compound".into()),
        )]);
        assert!(store_in(&empty).is_none(), "une autre étiquette ne lit rien");
        assert!(store_in(&Compound::from([])).is_none(), "sans clé, rien");
    }

    #[test]
    fn le_record_se_lit_sous_la_cle_du_batiment_principal() {
        let mut colony = Colony::new(7, "Bridgewater", "minecraft:overworld", [10, 64, -10], 7);
        colony.buildings.push(crate::colony::Building::new(
            "minecolonies:blockhutbuilder",
            [4, 64, -2],
            1,
        ));
        let data = Compound::from([(
            crate::wiring::KEY_RECORD.into(),
            Tag::Compound(colony.to_compound()),
        )]);
        let record = record_in(&data).expect("le bâtiment principal porte colonyRecord");
        assert_eq!(
            resolve_from_record(record, 7, [4, 64, -2])
                .expect("le record lu résout le bâtiment")
                .get(&crate::tile_entities::building::KEY_BUILDING_TYPE.into()),
            Some(&Tag::String("minecolonies:blockhutbuilder".into()))
        );

        let empty = Compound::from([(
            crate::wiring::KEY_RECORD.into(),
            Tag::String("pas un compound".into()),
        )]);
        assert!(record_in(&empty).is_none(), "une autre étiquette ne lit rien");
        assert!(record_in(&Compound::from([])).is_none(), "sans clé, rien");
    }

    #[test]
    fn une_hutte_adopte_la_colonie_qui_claim_sa_position() {
        let store = store_with_claim(7, [10, 64, -10], [4, 64, -2]);
        let link = adopt_from_store(&store, [4, 64, -2]).expect("le claim est dans le magasin");
        assert_eq!(crate::hut::colony_of(&link), Some(7));
        assert_eq!(
            crate::hut::position_in(&link, crate::hut::KEY_MAIN),
            Some([10, 64, -10]),
            "le lien pointe la mairie, pas la hutte"
        );

        let mut data = crate::hut::initial_data();
        data.extend(link);
        let building = BuildingEntity::from_compound(&data);
        assert_eq!(building.colony(), Some(7), "l'écriture est restée dans le compound");
    }

    #[test]
    fn la_resolution_ecrit_le_type_du_batiment_liste() {
        let mut colony = Colony::new(7, "Bridgewater", "minecraft:overworld", [10, 64, -10], 7);
        colony.buildings.push(crate::colony::Building::new(
            "minecolonies:blockhutbuilder",
            [4, 64, -2],
            1,
        ));
        let record = colony.to_compound();

        let payload = resolve_from_record(&record, 7, [4, 64, -2]).expect("le bâtiment est listé");
        let mut data = crate::hut::initial_data();
        data.extend(crate::hut::with_colony(7, [10, 64, -10]));
        data.extend(payload);
        let building = BuildingEntity::from_compound(&data);
        assert_eq!(
            building.building_type(),
            Some("minecolonies:blockhutbuilder"),
            "Java écrit registryName à :508-511"
        );

        assert!(
            resolve_from_record(&record, 9, [4, 64, -2]).is_none(),
            "un lien qui ne correspond pas à l'id du record ne résout rien"
        );
    }

    #[test]
    fn un_tick_applique_adoption_puis_resolution_et_se_tait_ensuite() {
        let at = [4, 64, -2];
        let store = store_with_claim(7, [10, 64, -10], at);

        // Tick 1 : la hutte n'a pas de colonie, l'ordre est AdoptColony.
        let mut data = crate::hut::initial_data();
        let building = BuildingEntity::from_compound(&data);
        let routed = route(&building, 20, HutFacts::default(), Side::Server);
        assert!(orders(&routed).contains(&HutOrder::AdoptColony));
        data.extend(adopt_from_store(&store, at).expect("le claim est dans le magasin"));

        // Tick 2 : la colonie est liée, le type manque encore -> ResolveColony.
        let building = BuildingEntity::from_compound(&data);
        let facts = HutFacts {
            has_blueprint: false,
            colony_resolved: building.building_type().is_some(),
        };
        let routed = route(&building, 20, facts, Side::Server);
        assert!(orders(&routed).contains(&HutOrder::ResolveColony));

        let mut colony = Colony::new(7, "Bridgewater", "minecraft:overworld", [10, 64, -10], 7);
        colony.buildings.push(crate::colony::Building::new(
            "minecolonies:blockhutbuilder",
            at,
            1,
        ));
        data.extend(
            resolve_from_record(&colony.to_compound(), 7, at).expect("le bâtiment est listé"),
        );

        // Tick 3 : plus rien n'est dû ; seul l'ordre sans effet de
        // `:455-459` reste routé, et il n'écrit rien.
        let building = BuildingEntity::from_compound(&data);
        let facts = HutFacts {
            has_blueprint: false,
            colony_resolved: building.building_type().is_some(),
        };
        let routed = route(&building, 20, facts, Side::Server);
        assert_eq!(
            orders(&routed),
            vec![HutOrder::InvalidateCombinedInventory],
            "aucun ordre ne part quand rien n'est dû"
        );
        assert_eq!(
            BuildingEntity::from_compound(&data),
            building,
            "un tick à jour ne réécrit pas le compound"
        );
    }
}
