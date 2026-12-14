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
    /// L'état de caserne du tick lent : les espions armés et l'or du rack ne
    /// vivent dans aucun compound (Java : `RaidManager`, jamais sérialisé),
    /// donc le slot garde l'état d'un tick lent à l'autre. `None` tant
    /// qu'aucune caserne n'a été vue ; son fait « raid en cours » est
    /// recalculé au tick lent depuis le `Lifecycle` gardé ci-dessous, et
    /// son or du rack reste au neutre faute d'inventaire de hutte dans le port.
    barracks: Option<ported_minecolonies::ui_window_08::spies::State>,
    /// L'état des raids du tick lent : les événements en cours de
    /// l'`EventManager` ne vivent dans aucun compound en Java, donc le slot
    /// garde le `Lifecycle` d'un tick lent à l'autre et le repasse au tick
    /// suivant. `None` tant qu'aucune mairie n'a été vue ; un slot neuf
    /// (rechargement) repart vide, comme la caserne.
    raids: Option<ported_minecolonies::events::raid::Lifecycle>,
    /// L'état du gestionnaire de citoyens du tick lent : ses deux compteurs
    /// (`entities`, `spawn`) ne vivent dans aucun compound (`CitizenManager`
    /// ne sérialise que la liste des citoyens), donc le slot garde le
    /// `Manager` d'un tick lent à l'autre et le repasse au tick suivant.
    /// `None` tant qu'aucune mairie n'a été vue ; un slot neuf
    /// (rechargement) repart de `CitizenManager::new()`, comme la caserne.
    citizen_manager: Option<ported_minecolonies::manager_04::CitizenManager>,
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
            // Le tick lent de 500 (`Colony.worldTickSlow`), porté par la mairie
            // seule : `tile_entities::slow::tick_slow` avance la tranche de
            // `game_time` (sa garde anti-double est rangée dans le compound de
            // la mairie, donc une hutte visitée ensuite dans le même tick ne
            // rejoue rien) puis fait avancer les citoyens, les raids et
            // tourner taverne, caserne et tombes sur les tranches dues. Le slot ramasse les
            // compounds concernés dans le monde — comme le magasin et le
            // record ci-dessus —, appelle, et recopie les compounds rendus
            // dans les block entities.
            {
                let mut town_hall = None;
                let mut graves = Vec::new();
                let mut tavern = None;
                let mut barracks = None;
                for (other_pos, other) in tick.game.world.block_entities.iter_mut() {
                    let BlockEntity::Mod(other) = other else {
                        continue;
                    };
                    let other_at = [other_pos.0, other_pos.1, other_pos.2];
                    // L'entité courante a son compound vivant dans `data`
                    // (Adopt/Resolve ci-dessus), pas encore réécrit dans
                    // `other.nbt` : c'est `data` qu'on remet au tick lent.
                    let compound = if other_at == at { &data } else { &other.nbt };
                    if town_hall.is_none()
                        && ported_minecolonies::wire_tick::hut::store_in(compound).is_some()
                    {
                        town_hall = Some((other_at, compound.clone()));
                    }
                    if other.id() == ported_minecolonies::tile_entities::grave::TYPE_ID {
                        graves.push((other_at, compound.clone()));
                    }
                    match ported_minecolonies::tile_entities::BuildingEntity::from_compound(
                        compound,
                    )
                    .building_type()
                    {
                        Some("minecolonies:tavern") if tavern.is_none() => {
                            tavern = Some((other_at, compound.clone()));
                        }
                        Some("minecolonies:barracks") if barracks.is_none() => {
                            barracks = Some((other_at, compound.clone()));
                        }
                        _ => {}
                    }
                }
                // Sans mairie chargée, pas de tranche à tirer : la porte vit
                // dans son compound, et une mairie hors des chunks chargés
                // n'est pas vue (même limite que le magasin ci-dessus).
                if let Some((town_hall_at, town_hall_data)) = &town_hall {
                    let grave_compounds: Vec<_> =
                        graves.iter().map(|(_, compound)| compound.clone()).collect();
                    // La caserne ramassée comme la taverne : sa position et
                    // son compound partent au tick lent avec l'état gardé
                    // (neuf au neutre à la première vue — son `raiding` sera
                    // recalculé là-bas depuis le `Lifecycle` ci-dessous).
                    let barracks_pass = match &barracks {
                        Some((barracks_at, barracks_data)) => {
                            Some(ported_minecolonies::tile_entities::slow::BarracksInput {
                                state: self.barracks.take().unwrap_or_else(|| {
                                    ported_minecolonies::ui_window_08::spies::State::new(
                                        false, false, 0, 0,
                                    )
                                }),
                                at: *barracks_at,
                                compound: barracks_data.clone(),
                            })
                        }
                        None => None,
                    };
                    // Même copie de secours que les raids ci-dessous : sur
                    // un refus de la taverne, l'état repris doit être celui
                    // d'avant les tranches dues.
                    let barracks_backup =
                        barracks_pass.as_ref().map(|input| input.state);
                    // Les raids vivent chez la mairie comme la caserne vit
                    // chez la sienne : la mairie vue suffit à ouvrir un
                    // `Lifecycle` vide, gardé ensuite d'un tick à l'autre.
                    let raids_state = Some(
                        self.raids
                            .take()
                            .unwrap_or_else(ported_minecolonies::events::raid::Lifecycle::new),
                    );
                    // Copie de secours : sur un refus de la taverne, rien
                    // n'est réputé écrit (ci-dessous), donc l'état repris
                    // doit être celui d'avant les tranches dues — les mêmes
                    // tranches rejoueront au passage suivant.
                    let raids_backup = raids_state.clone();
                    // Même patron pour le gestionnaire de citoyens : la
                    // mairie vue suffit à ouvrir un `CitizenManager` neuf,
                    // gardé ensuite d'un tick lent à l'autre.
                    let mut citizen_manager_state = Some(
                        self.citizen_manager
                            .take()
                            .unwrap_or_else(ported_minecolonies::manager_04::CitizenManager::new),
                    );
                    // Peuplement depuis le record de la mairie : sans
                    // citoyens dans `heads`, `jobless()` ne rend jamais
                    // d'id et ni l'embauche, ni le courrier, ni la
                    // carrière ne peuvent designer personne. Le record lu
                    // est le même que celui que les tranches liront, et le
                    // peuplement précède la copie de secours ci-dessous
                    // pour que le refus de la taverne le garde aussi.
                    if let Some(manager) = citizen_manager_state.as_mut() {
                        if let Some(record) =
                            ported_minecolonies::wire_tick::hut::record_in(town_hall_data)
                        {
                            manager.populate_from_record(
                                &ported_minecolonies::colony::Colony::from_compound(record),
                            );
                        }
                    }
                    let citizen_manager_backup = citizen_manager_state.clone();
                    // Citoyens et plafond lus du record de la mairie
                    // (`loops::tavern_facts_of`, la dérivation que `cargo
                    // test` voit). Visiteurs vivants et or du rack restent
                    // neutres — `alive` répond toujours vrai, le tirage
                    // `draw` vaut 0 comme `DEFAULT_DRAW` pour le tonneau :
                    // aucun lecteur dans le slot ne les voit, leurs entrées
                    // attendent leur source.
                    let (citizens, cap) =
                        ported_minecolonies::loops::tavern_facts_of(town_hall_data);
                    // Le regard de la colonie : `gate::watch_of` relève les
                    // joueurs en ligne du niveau que le record nomme et les
                    // classe (proches = dans le territoire du centre, rayon
                    // par défaut faute de rayon dans le record ;
                    // importants = gestionnaires, où qu'ils soient).
                    // Record absent : `Watch::none()` — même repli que la
                    // taverne et les citoyens ci-dessus.
                    let watch = match ported_minecolonies::wire_tick::hut::record_in(
                        town_hall_data,
                    ) {
                        Some(record) => ported_minecolonies::wire_tick::gate::watch_of(
                            record, tick.game,
                        ),
                        None => ported_minecolonies::wire_tick::Watch::none(),
                    };
                    // La sonde du balayage `CleanUpBuildings`
                    // (`Colony.java:488`) : le bloc est-il encore là ?
                    // Elle se construit dans le crate du port
                    // (`wire_tick::building_present_probe`), qui lit le
                    // niveau que le record nomme ; sans record, elle
                    // répond toujours vrai — on ne retire que ce qu'on
                    // peut lire. Les bâtiments retirés reviennent dans
                    // `written.buildings_removed`, à réinjecter par
                    // l'appelant (le registre de bâtiments, notamment).
                    let building_present: Box<dyn Fn([i32; 3]) -> bool + '_> =
                        match ported_minecolonies::wire_tick::hut::record_in(
                            town_hall_data,
                        ) {
                            Some(record) => {
                                ported_minecolonies::wire_tick::building_present_probe(
                                    record, tick.game,
                                )
                            }
                            None => Box::new(|_: [i32; 3]| true),
                        };
                    let mut draw = || 0;
                    let written = ported_minecolonies::tile_entities::slow::tick_slow_with(
                        town_hall_data,
                        time,
                        &watch,
                        &grave_compounds,
                        tavern.as_ref().map(|(_, compound)| compound),
                        barracks_pass,
                        raids_state,
                        citizen_manager_state,
                        citizens,
                        cap,
                        &|_| true,
                        &*building_present,
                        &mut draw,
                    );
                    // La sonde emprunte `tick.game` ; elle a fini de servir, on la
                    // rend avant que la boucle n ecrive dans les block entities.
                    drop(building_present);
                    // Refus de la taverne : rien n'est réputé écrit, le monde
                    // garde ses compounds et les mêmes tranches seront dues
                    // au passage suivant.
                    if let Ok(written) = written {
                        self.barracks = written.barracks;
                        self.raids = written.raids;
                        self.citizen_manager = written.citizen_manager;
                        let mut writes = Vec::new();
                        if *town_hall_at == at {
                            data = written.town_hall.clone();
                        } else if written.town_hall != *town_hall_data {
                            writes.push((*town_hall_at, written.town_hall.clone()));
                        }
                        if let Some((tavern_at, tavern_data)) = &tavern {
                            if *tavern_at == at {
                                if let Some(compound) = &written.tavern {
                                    data = compound.clone();
                                }
                            } else if let Some(compound) = &written.tavern
                                && compound != tavern_data
                            {
                                writes.push((*tavern_at, compound.clone()));
                            }
                        }
                        if let Some(barracks_at) = written.barracks_at {
                            if let Some(compound) = &written.barracks_compound {
                                if barracks_at == at {
                                    data = compound.clone();
                                } else if let Some((_, barracks_data)) = &barracks
                                    && compound != barracks_data
                                {
                                    writes.push((barracks_at, compound.clone()));
                                }
                            }
                        }
                        for ((grave_at, grave_data), compound) in
                            graves.iter().zip(written.graves.iter())
                        {
                            if compound != grave_data {
                                writes.push((*grave_at, compound.clone()));
                            }
                        }
                        // Recopie dans les block entities du monde ;
                        // `container_changed` attend la fin de l'itération.
                        let mut changed = Vec::new();
                        for (other_pos, other) in tick.game.world.block_entities.iter_mut() {
                            let BlockEntity::Mod(other) = other else {
                                continue;
                            };
                            let other_at = [other_pos.0, other_pos.1, other_pos.2];
                            for (write_at, compound) in &writes {
                                if *write_at == other_at && other.nbt != *compound {
                                    other.nbt = compound.clone();
                                    changed.push(*other_pos);
                                }
                            }
                        }
                        for changed_pos in changed {
                            tick.game.container_changed(changed_pos);
                        }
                    } else {
                        if let Some(state) = barracks_backup {
                            self.barracks = Some(state);
                        }
                        self.raids = raids_backup;
                        self.citizen_manager = citizen_manager_backup;
                    }
                }
            }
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
