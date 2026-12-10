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
        let at = [pos.0, pos.1, pos.2];
        // La règle du port, choisie sur le type enregistré du block entity : deux chaînes
        // comparées, aucune allocation. Le compound est copié pour que la lecture des autres
        // block entities (le magasin de la mairie, le record) ne se fasse pas sous son emprunt.
        let (rule, mut data) = {
            let Some(BlockEntity::Mod(entity)) = tick.block_entity() else {
                return LoopFlow::Continue;
            };
            let Some(rule) = ported_minecolonies::tile_entities::rule_for(entity.id()) else {
                return LoopFlow::Continue;
            };
            (rule, entity.nbt.clone())
        };
        self.dispatched += 1;
        ported_minecolonies::hut::note_mod_tick(self.dispatched);
        // La règle de conteneur écrit dans le compound, et rien d'autre : c'est ce compound que
        // le jeu sauvegarde avec le chunk. Elle n'y touche que si elle a quelque chose à écrire.
        let outcome = ported_minecolonies::tile_entities::tick(
            rule,
            at,
            &mut data,
            game_time,
            ported_minecolonies::tile_entities::DEFAULT_DRAW,
        );

        // **L'aiguillage de la hutte** (`TileEntityColonyBuilding.tick`, `:452-525`) : la règle
        // de conteneur ci-dessus ne fait que décider, les ordres sont ici. `wire_tick::hut::route`
        // rend les gestes du côté serveur ; `AdoptColony` et `ResolveColony` écrivent dans le
        // compound, comme la règle de conteneur, donc la sauvegarde du chunk les garde.
        if rule == ported_minecolonies::tile_entities::tick::Rule::Hut {
            let building =
                ported_minecolonies::tile_entities::BuildingEntity::from_compound(&data);
            // Les faits sont lus dans le compound seul, par la fonction que `cargo test` voit
            // (`ported_minecolonies::loops::facts_of`, testée dans `src/loops/tests.rs`).
            let facts = ported_minecolonies::loops::facts_of(&building);
            let time = u64::try_from(game_time).unwrap_or(0);
            let routed = ported_minecolonies::wire_tick::hut::route(
                &building,
                time,
                facts,
                ported_minecolonies::wire_tick::Side::Server,
            );
            if routed
                .iter()
                .any(|routed| routed.order != ported_minecolonies::wire_tick::HutOrder::InvalidateCombinedInventory)
            {
                // Le seul index des claims du port est le magasin de la mairie ; le record d'une
                // colonie est sur son bâtiment principal. Une passe les ramasse, une seule fois
                // par tick de hutte, et seulement si un ordre autre que l'invalidation est dû.
                let main = ported_minecolonies::hut::position_in(
                    &data,
                    ported_minecolonies::hut::KEY_MAIN,
                );
                let mut store = None;
                let mut record = None;
                for (other_pos, other) in tick.game.world.block_entities.iter_mut() {
                    let BlockEntity::Mod(other) = other else {
                        continue;
                    };
                    if store.is_none() {
                        store = ported_minecolonies::wire_tick::hut::store_in(&other.nbt)
                            .cloned();
                    }
                    if record.is_none()
                        && main == Some([other_pos.0, other_pos.1, other_pos.2])
                    {
                        record = ported_minecolonies::wire_tick::hut::record_in(&other.nbt)
                            .cloned();
                    }
                }
                for order in &routed {
                    match order.order {
                        ported_minecolonies::wire_tick::HutOrder::AdoptColony => {
                            if let Some(payload) = store
                                .as_ref()
                                .and_then(|store| {
                                    ported_minecolonies::wire_tick::hut::adopt_from_store(
                                        store, at,
                                    )
                                })
                            {
                                data.extend(payload);
                            }
                        }
                        ported_minecolonies::wire_tick::HutOrder::ResolveColony => {
                            if let (Some(record), Some(colony)) = (&record, building.colony()) {
                                if let Some(payload) =
                                    ported_minecolonies::wire_tick::hut::resolve_from_record(
                                        record, colony, at,
                                    )
                                {
                                    data.extend(payload);
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            // Le tick de la colonie, porté par la mairie seule : la garde
            // anti-double et l'horloge sont rangées dans son compound.
            data = ported_minecolonies::wire_tick::tick_town_hall(&data, time).0;
        }

        // `BlockEntity.setChanged` : le chunk est resauvegardé et les comparateurs relisent.
        // Seul un tick qui a **écrit** marque le bloc : une hutte qui refuse ses travaux et un
        // tonneau qui n'est pas plein ne touchent rien, et ne forcent donc aucune sauvegarde.
        let wrote = {
            let Some(BlockEntity::Mod(entity)) = tick.block_entity() else {
                return LoopFlow::Continue;
            };
            if entity.nbt == data {
                false
            } else {
                entity.nbt = data;
                true
            }
        };
        if wrote
            || matches!(
                outcome,
                ported_minecolonies::tile_entities::Outcome::Wrote { .. }
            )
        {
            tick.game.container_changed(pos);
        }
        // La resynchronisation du bloc (`updateBlock`, `TileEntityBarrel.java:106`) : la
        // règle dit quelle propriété poser, le slot la résout contre le registre — le même
        // motif que `tick_furnace` pour `lit`. Un état absent ou un `resolve` en erreur ne
        // casse pas le tick : le compound, lui, est déjà écrit.
        if let ported_minecolonies::tile_entities::Outcome::Wrote { resync: Some(resync) } =
            outcome
        {
            let state = tick.game.world.block(resync.at[0], resync.at[1], resync.at[2]);
            if let Some(mut state) = tick.game.pack.assets.registry.state(state).cloned() {
                state
                    .properties
                    .insert(resync.property.into(), resync.value.into());
                if let Ok(id) = tick.game.pack.assets.registry.resolve(&state) {
                    let _ = tick.game.level_set(resync.at, id);
                }
            }
        }
        LoopFlow::Continue
    }
}
