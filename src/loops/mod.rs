//! Les boucles natives du port — et ce qui n'est **pas** un module de ce crate.
//!
//! `hut_tick.rs` remplit le slot publié `block_entities.tick` : c'est le
//! **helper** de la ligne `[[native.loop]]` de `horizon-mod.toml`, pas un
//! sous-module. Le lanceur lit ce fichier et le compile dans le crate de patch
//! du jeu, à côté de la boucle, où il voit `BlockEntityTickSlot`,
//! `BlockEntityTick`, `LoopFlow` et `TickedKind` sans une seule ligne `use`
//! (`crates/horizon-mod-package/src/manifest/loops.rs:2-3` ;
//! `docs/modding/src/concepts/native-route/3-loops.md:52-53`).
//!
//! Le déclarer ici (`pub mod hut_tick;`) compilerait du code de jeu dans le
//! crate du mod, qui ne dépend que de `horizon-mod-api` : `cargo check`
//! échouerait sur des types absents, et le patch natif verrait deux `HutTick`.
//! Ce module existe donc pour que `pub mod loops;` (`src/lib.rs:452`) ait un
//! fichier, et laisse le helper au build natif.
//!
//! Ce que le module porte quand même : la **dérivation des faits** que le slot
//! lit dans le seul compound de la hutte ([`facts_of`], [`tavern_facts_of`]). Le helper l'appelle
//! (`src/loops/hut_tick.rs`) et `cargo test` la voit, ce qui est la seule partie
//! du slot que la bibliothèque peut tenir sous test — le reste du corps de
//! `before` a besoin des types du jeu.
//!
//! Ce que le slot ne peut pas encore faire est nommé dans `MANQUANT.md`, à
//! côté du helper.

use crate::building::Kind;
use crate::colony::Colony;
use crate::colony_buildings::housing::{self, CountedBuilding, MAX_CITIZEN_PER_COLONY_DEFAULT};
use crate::network::buildings::HiringMode;
use crate::tile_entities::building::BuildingEntity;
use crate::wire_tick::HutFacts;
use mod_api::Compound;

/// Les faits du tick d'une hutte, lus dans son compound et nulle part ailleurs.
///
/// Java les lit sur l'objet (`pendingBlueprintFuture.isDone()` à
/// `TileEntityColonyBuilding.java:513`, `colony == null` à `:508`) ; le slot n'a
/// que le compound sauvé, et le port n'a pas de chargement asynchrone de schéma
/// (`src/wire_tick/MANQUANT.md`) : `has_blueprint` est donc toujours faux, dit
/// ici plutôt que supposé à chaque appel. `colony_resolved` est la clé `type`
/// que Java écrit à `:508-511` (`tile_entities::building::KEY_BUILDING_TYPE`),
/// absente tant que la résolution n'a pas eu lieu.
pub fn facts_of(building: &BuildingEntity) -> HutFacts {
    HutFacts {
        has_blueprint: false,
        colony_resolved: building.building_type().is_some(),
    }
}

/// Les deux faits de colonie que le tick lent passe à la taverne, lus dans le
/// compound de la mairie : le nombre de citoyens du record, et le plafond de
/// logements — la borne de [`housing::max_citizens`] appliquée à ses bâtiments.
///
/// Ni la recherche ni la configuration ne sont dans le record : la borne
/// reçoit donc `None` (aucun effet `CITIZEN_CAP` lu) et
/// [`MAX_CITIZEN_PER_COLONY_DEFAULT`], le défaut Java de
/// `maxCitizenPerColony` (`ServerConfiguration.java:129`, 250). Le record ne
/// porte pas non plus l'effectif assigné ni le mode d'embauche d'un bâtiment :
/// `0` et [`HiringMode::Default`], soit la capacité pleine côté logement. Le
/// genre d'un bâtiment se lit en chemin d'entrée ([`Kind::from_path`]), à
/// défaut en nom de bloc de hutte (`kind_of_block`) : les deux formes
/// circulent dans les records du port. Sans enregistrement de colonie
/// ([`crate::wire_tick::hut::record_in`]), les neutres d'hier : `(0, 1)`.
pub fn tavern_facts_of(town_hall: &Compound) -> (i32, i32) {
    let Some(record) = crate::wire_tick::hut::record_in(town_hall) else {
        return (0, 1);
    };
    let colony = Colony::from_compound(record);
    let citizens = i32::try_from(colony.citizens.len()).unwrap_or(i32::MAX);
    let buildings: Vec<CountedBuilding> = colony
        .buildings
        .iter()
        .filter_map(|building| {
            let kind = Kind::from_path(&building.kind)
                .or_else(|| crate::building::behaviour::kind_of_block(&building.kind))?;
            Some(CountedBuilding {
                kind,
                level: building.level,
                assigned: 0,
                hiring_mode: HiringMode::Default,
            })
        })
        .collect();
    let raw = housing::calculate_max_citizens(&buildings);
    let cap = housing::max_citizens(
        raw.max_citizens,
        None,
        MAX_CITIZEN_PER_COLONY_DEFAULT,
    );
    (citizens, cap)
}

#[cfg(test)]
mod tests;
