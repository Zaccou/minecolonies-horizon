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
//! lit dans le seul compound de la hutte ([`facts_of`]). Le helper l'appelle
//! (`src/loops/hut_tick.rs`) et `cargo test` la voit, ce qui est la seule partie
//! du slot que la bibliothèque peut tenir sous test — le reste du corps de
//! `before` a besoin des types du jeu.
//!
//! Ce que le slot ne peut pas encore faire est nommé dans `MANQUANT.md`, à
//! côté du helper.

use crate::tile_entities::building::BuildingEntity;
use crate::wire_tick::HutFacts;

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

#[cfg(test)]
mod tests;
