// Le slot de la boucle publiée `block_entities.tick`, pour les block entities du port.
//
// Ce fichier est injecté comme module du crate du jeu : il voit ce que voit
// `horizon_client::game::block_entity_ticks`, sans aucune ligne `use`. Il peut appeler le crate du
// port par son nom Rust (`ported_minecolonies`).

/// Le slot : remet à chaque block entity **du port** son tick, avec sa position, son type et son
/// compound sauvé, et réécrit l'état que la règle du port a changé.
///
/// `BlockEntityTick` donne `pos`, `kind` et `block_entity()` ; **le type se lit sur l'entité
/// elle-même** (`ModBlockEntity::id()`), pas sur le bloc qui la porte — la boucle ne dit pas de
/// quel bloc il s'agit, et n'a pas à le dire : c'est le type qui décide de la règle
/// (`ported_minecolonies::tile_entities::rule_for`).
#[derive(Default)]
pub struct HutTick {
    /// Les ticks que le port a réellement reçus pour un de ses types : la preuve de chaîne.
    dispatched: u64,
}

impl BlockEntityTickSlot for HutTick {
    fn before(&mut self, tick: &mut BlockEntityTick<'_, '_>) -> LoopFlow {
        // `Mod` est le genre que le jeu donne à tout block entity d'un mod : les nôtres en sont.
        if tick.kind != TickedKind::Mod {
            return LoopFlow::Continue;
        }
        let pos = tick.pos;
        // Le temps du niveau, celui que Java lit dans son tick (`level.getGameTime()`).
        let game_time = tick.game.world.game_time;
        // La règle du port, choisie sur le type enregistré du block entity : deux chaînes
        // comparées, aucune allocation.
        let Some(BlockEntity::Mod(entity)) = tick.block_entity() else {
            return LoopFlow::Continue;
        };
        let Some(rule) = ported_minecolonies::tile_entities::rule_for(entity.id()) else {
            return LoopFlow::Continue;
        };
        self.dispatched += 1;
        ported_minecolonies::hut::note_mod_tick(self.dispatched);
        // La règle écrit dans le compound du block entity, et rien d'autre : c'est ce compound que
        // le jeu sauvegarde avec le chunk. Elle n'y touche que si elle a quelque chose à écrire.
        let outcome = ported_minecolonies::tile_entities::tick(
            rule,
            [pos.0, pos.1, pos.2],
            &mut entity.nbt,
            game_time,
            ported_minecolonies::tile_entities::DEFAULT_DRAW,
        );
        // `BlockEntity.setChanged` : le chunk est resauvegardé et les comparateurs relisent.
        // Seul un tick qui a **écrit** marque le bloc : une hutte qui refuse ses travaux et un
        // tonneau qui n'est pas plein ne touchent rien, et ne forcent donc aucune sauvegarde.
        // Le bloc que `Wrote::resync_at` demande (Java `updateBlock`) reste à faire :
        // `src/loops/MANQUANT.md`.
        if matches!(
            outcome,
            ported_minecolonies::tile_entities::Outcome::Wrote { .. }
        ) {
            tick.game.container_changed(pos);
        }
        LoopFlow::Continue
    }
}
