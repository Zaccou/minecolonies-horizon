//! Ce que le slot décide d'une hutte, à partir de son seul compound : les faits
//! ([`super::facts_of`]) et l'ordre qu'ils produisent (`wire_tick::hut::route`).
//!
//! Le corps du slot (`src/loops/hut_tick.rs`) n'est pas compilé par `cargo test`
//! (module documenté dans `mod.rs`) : ces tests couvrent la dérivation qu'il
//! appelle, et la règle « aucun ordre ne part quand rien n'est dû » côté serveur.

use super::{facts_of, tavern_facts_of};
use crate::colony::Colony;
use crate::hut;
use crate::tile_entities::building::{BuildingEntity, KEY_BUILDING_TYPE};
use crate::wire_tick::hut::{route, HutOrder};
use crate::wire_tick::Side;
use mod_api::{Compound, Tag};

/// Une hutte posée, liée à la colonie 7 dont le bâtiment principal est à
/// `[10, 64, -10]`, sans la clé `type` : la résolution n'a pas encore eu lieu.
fn linked() -> BuildingEntity {
    let mut data = hut::initial_data();
    data.extend(hut::with_colony(7, [10, 64, -10]));
    BuildingEntity::from_compound(&data)
}

/// La même hutte, une fois `ResolveColony` appliqué : `type` porte le nom de
/// registre du bâtiment (`TileEntityColonyBuilding.java:508-511`).
fn resolved() -> BuildingEntity {
    let mut data = hut::initial_data();
    data.extend(hut::with_colony(7, [10, 64, -10]));
    data.insert(
        KEY_BUILDING_TYPE.into(),
        Tag::String("minecolonies:builder".into()),
    );
    BuildingEntity::from_compound(&data)
}

fn orders(list: &[crate::wire_tick::hut::Routed]) -> Vec<HutOrder> {
    list.iter().map(|routed| routed.order).collect()
}

/// Le compound d'une mairie portant `colony` en record, comme `wiring` l'écrit
/// sur le bâtiment principal.
fn town_hall_with_record(colony: &Colony) -> Compound {
    Compound::from([(
        crate::wiring::KEY_RECORD.into(),
        Tag::Compound(colony.to_compound()),
    )])
}

#[test]
fn les_faits_de_taverne_se_lisent_dans_le_record() {
    let mut colony = Colony::new(7, "Bridgewater", "minecraft:overworld", [10, 64, -10], 7);
    for id in 1..=5 {
        colony.citizens.push(crate::colony::Citizen::new(id, "Citoyen"));
    }
    // Le chemin d'entrée de Java (`ModBuildings.RESIDENCE_ID`) : deux
    // résidences de niveau 2, soit quatre places (`LivingBuildingModule`).
    let residence = crate::building::Kind::Residence.path();
    colony
        .buildings
        .push(crate::colony::Building::new(&residence, [0, 64, 0], 2));
    colony
        .buildings
        .push(crate::colony::Building::new(&residence, [10, 64, 0], 2));
    assert_eq!(
        tavern_facts_of(&town_hall_with_record(&colony)),
        (5, 4),
        "cinq citoyens dans le record, quatre places de logement"
    );
}

#[test]
fn sans_record_les_faits_de_taverne_sont_les_neutres() {
    assert_eq!(
        tavern_facts_of(&Compound::from([])),
        (0, 1),
        "sans enregistrement de colonie, les neutres d'hier, pas une panique"
    );
}

#[test]
fn une_hutte_sans_colonie_adopte() {
    let building = BuildingEntity::from_compound(&hut::initial_data());
    let facts = facts_of(&building);
    assert!(!facts.colony_resolved, "sans `colony`, rien n'est à jour");
    assert!(
        !facts.has_blueprint,
        "le port ne lance aucun chargement de schéma"
    );
    assert_eq!(
        orders(&route(&building, 20, facts, Side::Server)),
        vec![
            HutOrder::InvalidateCombinedInventory,
            HutOrder::AdoptColony
        ],
        ":460-467 : la hutte neuve cherche la colonie de sa position"
    );
}

#[test]
fn une_hutte_liee_sans_type_demande_sa_resolution() {
    let building = linked();
    let facts = facts_of(&building);
    assert_eq!(
        building.colony(),
        Some(7),
        "le compound porte le lien, la colonie n'est pas résolue pour autant"
    );
    assert!(
        !facts.colony_resolved,
        "la clé `type` est le seul témoin de la résolution (:508-511)"
    );
    assert_eq!(
        orders(&route(&building, 20, facts, Side::Server)),
        vec![
            HutOrder::InvalidateCombinedInventory,
            HutOrder::ResolveColony
        ],
        "la résolution part, la colonie est connue mais son objet absent"
    );
}

#[test]
fn une_hutte_a_jour_ne_demande_aucun_ordre() {
    let building = resolved();
    let facts = facts_of(&building);
    assert_eq!(building.colony(), Some(7));
    assert!(
        facts.colony_resolved,
        "`type` présent : `colony != null`, rien à résoudre"
    );
    // Au tick multiple de vingt, le seul pas que Java ferait encore est le
    // rafraîchissement des panneaux (`:470`), et il est de client (`IColonyView`) :
    // côté serveur, il ne reste rien d'autre que l'invalidation de l'inventaire
    // combiné, qui n'écrit pas de compound.
    assert_eq!(
        orders(&route(&building, 20, facts, Side::Server)),
        vec![HutOrder::InvalidateCombinedInventory],
        "aucun ordre ne part quand rien n'est dû"
    );
}
