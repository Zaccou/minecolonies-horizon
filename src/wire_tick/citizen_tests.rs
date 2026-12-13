    use super::*;

    use mod_api::__private::game::{BackendMutRefOf, BackendRefOf};
    use mod_api::__private::parts_installation;
    use mod_api::__private::resolved_entity_type_key;
    use mod_api::{
        Backend, BackendMut, BackendMutRef, BackendRef, BlockEntityRef, EntityRef,
        EntityTypeKey, Host, ItemStack, LevelRef, LivingRef, MobRef, PlayerRef,
        StackWriteError, WorldEpoch,
    };

    /// Un hôte de test pour les lectures de santé : `FakeHost` n'implémente ni
    /// `LivingHost` ni `LivingBackend`/`LivingBackendMut` (le manque M-11,
    /// `src/entity_mobs/e2e.rs:43`) —
    /// `impl_host_areas!` y génère des impls vides dont les défauts sont des
    /// `unimplemented!` (`world/phase.rs:247`), pas des `None`. Le périmètre de
    /// ce ticket interdit `src/harness/` : ce double délègue donc tout au
    /// `FakeHost` intérieur (journal des appels compris) et ne répond que
    /// `living`/`living_health`, sans rien enregistrer — aucun `Call` ne nomme
    /// cet appel (`src/harness/calls.rs:10-57`), les séquences `tags()` des
    /// tests consommateurs restent celles du faux monde. Il note aussi les
    /// blocs détruits (`destroyed`, position et les deux drapeaux `drop`/
    /// `collect`) : aucun `Call` ne nomme `level_destroy_block` non plus, et
    /// le périmètre de ce ticket interdit toujours `src/harness/`. Même
    /// geste pour `mob_is_done` (`navigation_done`) : aucun `Call` ne nomme
    /// cette lecture, le double répond son champ sans rien enregistrer —
    /// mais le `mob()` qui le précède reste celui du faux monde, journalisé.
    struct SanteHost {
        inner: crate::harness::FakeHost,
        health: Option<f32>,
        /// La santé maximale rendue par `living_max_health` (20 par défaut,
        /// la valeur des défauts du port) : un champ, pour que l'attendu d'un
        /// test se lie à la variable de sa fixture, jamais recopiée.
        max_health: f32,
        /// Le nombre de lectures des joueurs en ligne (`level_online_players`)
        /// déjà rendues : aucun `Call` ne nomme cet appel, le compteur est
        /// propre au double — il prouve qu'un passage a relevé la liste.
        online_players_reads: std::sync::atomic::AtomicUsize,
        navigation_done: Option<bool>,
        destroyed: Vec<([i32; 3], bool, bool)>,
        /// Les soins reçus (`living_heal`) : entité soignée et montant, dans
        /// l'ordre des appels — le journal propre au double de
        /// `Effect::HealedPlayer`, aucun `Call` nouveau (liste fermée).
        healed: Vec<(u32, f32)>,
        /// Force `block_entity_data` à `None` : le `FakeHost` ne rend une
        /// block entity que là où un compound est posé, donc il ne peut pas
        /// produire une entité présente au compound illisible (T-0332).
        data_none: bool,
    }

    impl SanteHost {
        fn new(health: Option<f32>) -> SanteHost {
            SanteHost {
                inner: crate::harness::FakeHost::new(),
                health,
                max_health: 20.0,
                online_players_reads: std::sync::atomic::AtomicUsize::new(0),
                navigation_done: None,
                destroyed: Vec::new(),
                healed: Vec::new(),
                data_none: false,
            }
        }

        /// Les lectures des joueurs en ligne déjà rendues par ce double.
        fn online_players_reads(&self) -> usize {
            self.online_players_reads
                .load(std::sync::atomic::Ordering::Relaxed)
        }
    }

    /// Les types d'entités que le double nomme au slot (l'enclos de
    /// T-0345) : la table résolue est globale au binaire de test et se
    /// fige au premier appel (`resolve_entity_types` ignore les appels
    /// suivants, SDK `registry_keys.rs:191-199`). `ClaimHost`
    /// (`src/permissions_api/explosion_hook.rs:61-71`) résout les mêmes
    /// six noms, donc la table gelée est leur union quel que soit le
    /// premier appelant.
    fn resolve_pen_kinds() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            mod_api::__private::resolve_entity_types([
                "minecraft:player",
                "minecraft:zombie",
                "minecraft:cow",
                "minecraft:sheep",
                "minecraft:rabbit",
                "minecraft:horse",
            ])
            .expect("the fixture's entity types resolve");
        });
    }

    /// Le jeton de genre d'une bête du faux monde : d'abord la table
    /// résolue ci-dessus, et pour les trois genres que T-0346 ajoute au
    /// monde (`donkey`, `cavalry_horse`, `item`) un jeton synthétique du
    /// double — le même geste que `block_key` du harness
    /// (`src/harness/level.rs:27`, un slot que le double choisit). La
    /// table résolue se fige au premier appelant et `ClaimHost`
    /// (`explosion_hook.rs`) ne résout que les six noms ci-dessus : sans
    /// ce repli, `entity_kind` rendrait `None` pour ces trois genres dès
    /// que la suite les fait passer après lui. Les slots restent loin des
    /// indices de la table résolue (0..), donc aucun jeton ne collisionne.
    fn pen_entity_type_key(kind: &str) -> Option<EntityTypeKey> {
        if let Some(key) = resolved_entity_type_key(kind) {
            return Some(key);
        }
        let slot = match kind {
            "minecraft:item" => 0x100_0001,
            "minecraft:donkey" => 0x100_0002,
            "minecraft:cavalry_horse" => 0x100_0003,
            _ => return None,
        };
        Some(parts_installation::entity_type_key(slot))
    }

    impl std::ops::Deref for SanteHost {
        type Target = crate::harness::FakeHost;

        fn deref(&self) -> &crate::harness::FakeHost {
            &self.inner
        }
    }

    impl std::ops::DerefMut for SanteHost {
        fn deref_mut(&mut self) -> &mut crate::harness::FakeHost {
            &mut self.inner
        }
    }

    impl mod_api::prelude::EntitiesHost for SanteHost {
        fn entity(&self, id: u32) -> Option<EntityRef> {
            <crate::harness::FakeHost as mod_api::prelude::EntitiesHost>::entity(&self.inner, id)
        }

        fn level(&self, dimension: &str) -> Option<LevelRef> {
            <crate::harness::FakeHost as mod_api::prelude::EntitiesHost>::level(
                &self.inner, dimension,
            )
        }
    }

    impl mod_api::prelude::LivingHost for SanteHost {
        fn living(&self, entity: EntityRef) -> Option<LivingRef> {
            self.inner
                .level
                .mob(entity.id())
                .map(|_| LivingRef::new(entity))
        }
    }

    impl mod_api::prelude::MobsHost for SanteHost {
        fn mob(&self, entity: EntityRef) -> Option<MobRef> {
            <crate::harness::FakeHost as mod_api::prelude::MobsHost>::mob(&self.inner, entity)
        }
    }

    impl mod_api::prelude::ModStateHost for SanteHost {
        fn attachments(&mut self) -> &mut dyn mod_api::AttachmentStore {
            <crate::harness::FakeHost as mod_api::prelude::ModStateHost>::attachments(
                &mut self.inner,
            )
        }
    }

    /// Le baril du composteur se lit dans le faux monde : comme les autres
    /// lectures, `block_entity` et `block_entity_data` délèguent au `FakeHost`
    /// intérieur, journal compris — aucun `Call` nouveau n'est inventé ici.
    impl mod_api::prelude::BlockEntitiesHost for SanteHost {
        fn block_entity(&self, level: LevelRef, pos: [i32; 3]) -> Option<BlockEntityRef> {
            <crate::harness::FakeHost as mod_api::prelude::BlockEntitiesHost>::block_entity(
                &self.inner, level, pos,
            )
        }
    }

    impl mod_api::prelude::BlockEntitiesBackend for SanteHost {
        fn block_entity_data(&self, entity: BlockEntityRef) -> Option<Compound> {
            if self.data_none {
                return None;
            }
            <crate::harness::FakeHost as mod_api::prelude::BlockEntitiesBackend>::block_entity_data(
                &self.inner, entity,
            )
        }
    }

    impl mod_api::prelude::EntitiesBackend for SanteHost {
        fn entity_block_position(&self, entity: EntityRef) -> Option<[i32; 3]> {
            <crate::harness::FakeHost as mod_api::prelude::EntitiesBackend>::entity_block_position(
                &self.inner, entity,
            )
        }

        /// Le genre d'une bête du faux monde (`FakeMob::kind`), pour que
        /// la conversion d'enclos du slot (`pen_animal`) nomme l'espèce
        /// comme le ferait le jeu (`entity_kind`, `host/entities.rs`) —
        /// le faux hôte du port ne le rend pas (`explosion_hook.rs:13-18`).
        fn entity_kind(&self, entity: EntityRef) -> Option<EntityTypeKey> {
            resolve_pen_kinds();
            let mob = self.inner.level.mob(entity.id())?;
            pen_entity_type_key(&mob.kind)
        }
    }

    /// Le nom canonique du genre (`entity_type_key_id`, `host/keys.rs:130`),
    /// retrouvé sur les bêtes du faux monde — le pendant de
    /// `ClaimHost` (`explosion_hook.rs:162-171`), sans registre propre.
    impl mod_api::prelude::KeysBackend for SanteHost {
        fn entity_type_key_id(&self, key: EntityTypeKey) -> String {
            resolve_pen_kinds();
            self.inner
                .level
                .entity_ids()
                .iter()
                .find_map(|id| {
                    let mob = self.inner.level.mob(*id)?;
                    (pen_entity_type_key(&mob.kind) == Some(key)).then(|| mob.kind.clone())
                })
                .expect("the test names a type it spawned")
        }
    }

    impl mod_api::prelude::LevelsBackend for SanteHost {
        fn level_day_time(&self, level: LevelRef) -> Option<i64> {
            <crate::harness::FakeHost as mod_api::prelude::LevelsBackend>::level_day_time(
                &self.inner, level,
            )
        }

        fn level_is_raining_at(&self, level: LevelRef, pos: [i32; 3]) -> Option<bool> {
            <crate::harness::FakeHost as mod_api::prelude::LevelsBackend>::level_is_raining_at(
                &self.inner, level, pos,
            )
        }

        /// Les joueurs en ligne du faux monde (`level_online_players`,
        /// `host/levels.rs:322`) : le guérisseur les lit près de sa hutte
        /// (`injured_players_near`, T-0354) — sans cette délégation, le
        /// défaut généré panique au premier passage.
        fn level_online_players(&self, level: LevelRef) -> Option<Vec<PlayerRef>> {
            self.online_players_reads
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            <crate::harness::FakeHost as mod_api::prelude::LevelsBackend>::level_online_players(
                &self.inner, level,
            )
        }

        fn level_block_property(
            &self,
            level: LevelRef,
            pos: [i32; 3],
            key: &str,
        ) -> Option<String> {
            <crate::harness::FakeHost as mod_api::prelude::LevelsBackend>::level_block_property(
                &self.inner, level, pos, key,
            )
        }

        /// Les bêtes du faux monde dans la boîte (`level_entities_in`,
        /// `host/levels.rs:308`) : celles dont `FakeMob::at` tombe entre
        /// `min` et `max` inclus, dans l'ordre des ids du faux monde
        /// (`entity_ids`) — le faux hôte du port ne rend pas cette
        /// lecture, l'enclos du slot (T-0345) en a besoin.
        fn level_entities_in(
            &self,
            _level: LevelRef,
            min: [f64; 3],
            max: [f64; 3],
        ) -> Option<Vec<EntityRef>> {
            let epoch = WorldEpoch::new(crate::harness::EPOCH);
            Some(
                self.inner
                    .level
                    .entity_ids()
                    .into_iter()
                    .filter_map(|id| {
                        let mob = self.inner.level.mob(id)?;
                        let inside = (0..3).all(|axis| {
                            let at = f64::from(mob.at[axis]);
                            min[axis] <= at && at <= max[axis]
                        });
                        inside.then_some(EntityRef::new(epoch, id))
                    })
                    .collect(),
            )
        }
    }

    impl mod_api::prelude::LivingBackend for SanteHost {
        fn living_health(&self, _living: LivingRef) -> Option<f32> {
            self.health
        }

        /// L'enclos du slot lit aussi `baby`/`alive`/`max_health`
        /// (`pen_animal`) : sans ces réponses, le défaut généré panique.
        /// Une bête présente est adulte et vivante, à 20 points — les
        /// défauts de `PenAnimal::bare`, donc rien ne change pour elle ;
        /// une entité absente du faux monde ne se lit pas.
        fn living_baby(&self, living: LivingRef) -> Option<bool> {
            self.inner
                .level
                .mob(living.entity().id())
                .map(|_| false)
        }

        fn living_alive(&self, living: LivingRef) -> Option<bool> {
            self.inner.level.mob(living.entity().id()).map(|_| true)
        }

        fn living_max_health(&self, living: LivingRef) -> Option<f32> {
            self.inner.level.mob(living.entity().id()).map(|_| self.max_health)
        }
    }

    /// La marche en cours du citoyen : sans cette implémentation, le défaut
    /// généré de `mob_is_done` panique (`unprovided`, `world/phase.rs`) —
    /// `host_facts` appelle `MobRef::is_done` dès qu'un `MobRef` existe.
    /// `None` (le champ par défaut) rend « illisible », comme un client ou
    /// une poignée périmée côté jeu.
    impl mod_api::prelude::MobsBackend for SanteHost {
        fn mob_is_done(&self, _mob: MobRef) -> Option<bool> {
            self.navigation_done
        }
    }

    /// Le soin n'était pas couvert par le `impl_backend_mut_areas!` global : sans
    /// `except(living)` il générait un `living_heal` au corps par défaut, qui panique
    /// `mod API living_heal is unavailable during Packages` (`world/phase.rs:258`) —
    /// mesuré le 11/12/2026 sur le test du centième tick, alors que les douze tests de
    /// `citizens::needs` passaient. Le double applique le soin à sa propre santé,
    /// plafonné comme `LivingEntity.heal`, et refuse une entité sans santé.
    impl mod_api::prelude::LivingBackendMut for SanteHost {
        fn living_heal(&mut self, living: LivingRef, amount: f32) -> bool {
            self.healed.push((living.entity().id(), amount));
            match self.health {
                Some(health) if amount.is_finite() => {
                    self.health = Some((health + amount).min(MAX_HEALTH));
                    true
                }
                _ => false,
            }
        }
    }

    /// La marche du tick délègue au faux monde : elle y est journalisée
    /// (`Call::MoveTo`, `src/harness/host.rs:350`), comme les lectures ci-dessus.
    impl mod_api::prelude::MobsBackendMut for SanteHost {
        fn mob_move_to(&mut self, mob: MobRef, at: [f64; 3], speed: f64) -> bool {
            <crate::harness::FakeHost as mod_api::prelude::MobsBackendMut>::mob_move_to(
                &mut self.inner, mob, at, speed,
            )
        }
    }

    /// Le bloc cassé du tick : le faux monde n'a pas de `Call` pour
    /// `level_destroy_block` (`src/harness/calls.rs` est fermé, et hors
    /// périmètre), le double note donc la position et les drapeaux dans
    /// [`SanteHost::destroyed`] et rend « cassé, rien lâché » — ce que le
    /// faux monde rendrait pour un bloc sans butin.
    impl mod_api::prelude::LevelsBackendMut for SanteHost {
        fn level_destroy_block(
            &mut self,
            _level: LevelRef,
            pos: [i32; 3],
            drop: bool,
            _tool: Option<&ItemStack>,
            collect: bool,
        ) -> Result<Option<Vec<ItemStack>>, StackWriteError> {
            self.destroyed.push((pos, drop, collect));
            Ok(Some(Vec::new()))
        }
    }

    /// Vide : le `except(living)` de `impl_backend_areas!` ci-dessous saute aussi
    /// `LivingClientBackend`, que le trait composé `Backend` exige quand même —
    /// le même geste que `PlayersClientBackend` dans `src/harness/host.rs:289-292`.
    impl mod_api::prelude::LivingClientBackend for SanteHost {}

    impl mod_api::LevelHost for SanteHost {}

    impl Host for SanteHost {
        fn backend(&self) -> Option<BackendRef<'_>> {
            Some(<BackendRef<'_> as BackendRefOf<'_>>::of(self))
        }
    }

    impl ServerHost for SanteHost {
        fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
            Some(<BackendMutRef<'_> as BackendMutRefOf<'_>>::of(self))
        }
    }

    impl Backend for SanteHost {}
    impl BackendMut for SanteHost {}

    mod_api::impl_host_areas!(SanteHost, except(block_entities, entities, living, mobs, mod_state));
    mod_api::impl_server_host_areas!(SanteHost);
    mod_api::impl_backend_areas!(
        SanteHost,
        except(block_entities, entities, keys, levels, living, mobs)
    );
    mod_api::impl_backend_mut_areas!(SanteHost, except(levels, living, mobs));

    /// Un citoyen embauché à la maison, à midi, en pleine forme : sa décision est
    /// `WORK` (`CitizenAI.java:250-257`).
    fn worker() -> Situation {
        Situation {
            world: crate::citizens::World::at_day_time(crate::citizens::NOON),
            ..Situation::worker([0, 64, 0])
        }
    }

    /// **La santé lue décide.** Un citoyen à 4 PV — sous `SEEK_DOCTOR_HEALTH`
    /// (`src/citizens/needs.rs:44`) — et 5 de saturation — sous
    /// `LOW_SATURATION` (`:36`) — mange (`CitizenAI.java:297`, `shouldEat`
    /// `needs.rs:283`) là où le même citoyen en pleine forme travaille : le
    /// `MAX_HEALTH` des défauts, que `host_facts` remplace par la vraie santé.
    #[test]
    fn blesse_et_affame_il_mange_plutot_que_travailler() {
        let mut blesse = worker();
        blesse.needs.health = 4.0;
        blesse.needs.saturation = 5.0;
        assert_eq!(
            blesse.first_rung(CitizenState::Idle),
            crate::citizens::Rung::Eat,
            "CitizenAI.java:297 — blessé et affamé, il s'arrête pour manger"
        );

        let mut frais = worker();
        frais.needs.saturation = 5.0;
        assert_eq!(
            frais.needs.health, MAX_HEALTH,
            "le point de départ du fixture : pleine santé"
        );
        assert_eq!(
            frais.first_rung(CitizenState::Idle),
            crate::citizens::Rung::Work,
            "même saturation, pleine santé : il travaille"
        );
    }

    /// Un citoyen mené jusqu'à `WORKING`, par le chemin de Java.
    fn working() -> (CitizenCadence, Citizen) {
        let mut cadence = CitizenCadence::first_of_each();
        let mut citizen = Citizen::new();
        let situation = worker();
        tick(&mut cadence, &mut citizen, &situation, Some(Job::Builder)).expect("légal");
        tick(&mut cadence, &mut citizen, &situation, Some(Job::Builder)).expect("légal");
        assert_eq!(citizen.state(), CitizenState::Working);
        (cadence, citizen)
    }

    #[test]
    fn la_decision_tire_un_tick_sur_dix_et_donne_le_travail() {
        let mut cadence = CitizenCadence::first_of_each();
        let mut citizen = Citizen::new();
        let situation = worker();
        let step = tick(&mut cadence, &mut citizen, &situation, Some(Job::Builder))
            .expect("Idle -> Work est une transition légale");
        match step {
            Some(CitizenStep::Decide(decision)) => assert_eq!(decision.state, CitizenState::Work),
            other => panic!("attendu Decide, obtenu {other:?}"),
        }
        assert_eq!(citizen.state(), CitizenState::Work);
        assert_eq!(citizen.last(), CitizenState::Work, ":125 écrit lastState");
        assert_eq!(cadence.decide_left(), DECIDE_TICKRATE as i32);
        let mut decides = 0;
        for _ in 0..9 {
            if let Some(CitizenStep::Decide(_)) =
                tick(&mut cadence, &mut citizen, &situation, Some(Job::Builder)).expect("légal")
            {
                decides += 1;
            }
        }
        assert_eq!(decides, 0, "le compteur repart à dix : aucune décision avant");
    }

    #[test]
    fn du_travail_a_la_tache_sans_toucher_a_last_state() {
        let (_, citizen) = working();
        assert_eq!(citizen.state(), CitizenState::Working);
        assert_eq!(
            citizen.last(),
            CitizenState::Work,
            ":81-90 écrit l'état et pas lastState : c'est ce qui empêche le rebond"
        );
    }

    /// **Le rejeu qui compte.** Une fois en `WORKING`, la décision rend encore
    /// `WORK` mais `next == lastState` (`:115`), donc rien ne change et l'IA du
    /// métier tique un tick sur cinq : **vingt fois sur cent ticks**.
    #[test]
    fn cent_ticks_en_working_donnent_vingt_tics_d_ia_et_aucun_rebond() {
        let (mut cadence, mut citizen) = working();
        let situation = worker();
        let job = Some(Job::Builder);
        let mut job_ticks = 0;
        let mut decides = 0;
        let mut starts = 0;
        for _ in 0..100 {
            match tick(&mut cadence, &mut citizen, &situation, job).expect("légal") {
                Some(CitizenStep::JobAi) => job_ticks += 1,
                Some(CitizenStep::Decide(_)) => decides += 1,
                Some(CitizenStep::StartWorking) => starts += 1,
                None => {}
            }
        }
        assert_eq!(job_ticks, 20, "100 / 5 : ENTITY_AI_TICKRATE");
        assert_eq!(decides, 0, "next == lastState (:115) : la décision ne change rien");
        assert_eq!(starts, 0, "le citoyen n'est jamais repassé par WORK");
        assert_eq!(citizen.state(), CitizenState::Working);
        assert_eq!(citizen.last(), CitizenState::Work);
    }

    #[test]
    fn une_decision_sans_changement_laisse_passer_le_pas_suivant_dans_le_meme_tick() {
        // Un citoyen sans métier ni besoin : `calculateNextState` rend `IDLE` deux
        // fois de suite, donc `decideAiTask` rend `null` — et la machine continue
        // (`BasicStateMachine.java:213-245`).
        let mut cadence = CitizenCadence::first_of_each();
        let mut citizen = Citizen::new();
        let situation = Situation::default();
        let first =
            tick(&mut cadence, &mut citizen, &situation, None).expect("Idle -> Idle est légal");
        assert_eq!(first, None, "aucun changement d'état, donc rien de visible");
        assert_eq!(citizen.state(), CitizenState::Idle);
        assert_eq!(
            cadence.job_left(),
            0,
            "la machine a bien continué jusqu'à la liste de l'état, sans y rien trouver"
        );
    }

    #[test]
    fn le_compteur_de_l_ia_du_metier_ne_bouge_pas_hors_de_working() {
        let mut cadence = CitizenCadence::first_of_each();
        let mut citizen = Citizen::new();
        let situation = Situation::default(); // IDLE
        for _ in 0..30 {
            let _ = tick(&mut cadence, &mut citizen, &situation, None);
        }
        assert_eq!(
            cadence.job_left(),
            0,
            "jamais visité, jamais décrémenté : c'est la règle de TickRateStateMachine"
        );
        assert_eq!(
            cadence.start_working_left(),
            0,
            "la transition WORK -> WORKING n'est pas dans la liste de IDLE"
        );
    }

    #[test]
    fn les_trois_pas_nomment_leur_ligne_et_leur_module() {
        for step in [
            CitizenStep::Decide(Decision::bare(CitizenState::Idle)),
            CitizenStep::StartWorking,
            CitizenStep::JobAi,
        ] {
            assert!(step.source().starts_with("CitizenAI.java:"), "{step:?}");
            assert!(!step.module().is_empty(), "{step:?}");
        }
        assert_eq!(JOB_TICKRATE, 5, "ENTITY_AI_TICKRATE, src/ai/state.rs:50");
    }

    /// **Le chemin branché, pas seulement la machine.** Le citoyen embauché avance
    /// de tick en tick avec ses trois cadences : la décision (`CitizenAI.java:65`),
    /// `WORK -> WORKING` (`:81-90`), l'IA du métier (`:92-104`).
    #[test]
    fn un_citoyen_embauche_avance_a_ses_trois_cadences() {
        let situation = worker();
        let mut saved = Saved::new();

        // :65 — la première visite décide, et le compteur repart à dix.
        let first = saved.advance(&situation, None).expect("Idle -> Work est légal");
        assert_eq!(
            first.map(CitizenStep::source),
            Some("CitizenAI.java:65"),
            "la décision tombe au premier tick"
        );
        assert_eq!(saved.state, CitizenState::Work);
        assert_eq!(saved.last, CitizenState::Work);
        assert_eq!(saved.cadence.decide_left(), DECIDE_TICKRATE as i32);

        // :81-90 — le métier démarre au tick suivant, sans toucher `lastState`.
        let second = saved.advance(&situation, None).expect("Work -> Working est légal");
        assert_eq!(second.map(CitizenStep::source), Some("CitizenAI.java:81-90"));
        assert_eq!(saved.state, CitizenState::Working);
        assert_eq!(saved.last, CitizenState::Work);

        // :65 — dix ticks entre deux décisions : `WORK -> WORKING` a consommé une
        // visite du compteur, donc huit ticks plus tard il en reste un, et le
        // neuvième le ramène à dix.
        assert_eq!(saved.cadence.decide_left(), 9, "le tick de :81-90 compte aussi");
        for _ in 0..8 {
            saved.advance(&situation, None).expect("légal");
        }
        assert_eq!(saved.cadence.decide_left(), 1, "neuf ticks après la décision");
        saved.advance(&situation, None).expect("légal");
        assert_eq!(
            saved.cadence.decide_left(),
            DECIDE_TICKRATE as i32,
            "le dixième tick est la décision (CitizenAI.java:65)"
        );

        // :92-104 — l'IA du métier tique un tick sur cinq : deux fois sur dix.
        let mut job_ticks = 0;
        for _ in 0..10 {
            if let Some(CitizenStep::JobAi) = saved.advance(&situation, None).expect("légal") {
                job_ticks += 1;
            }
        }
        assert_eq!(job_ticks, 2, "10 / JOB_TICKRATE (CitizenAI.java:92-104)");
        assert_eq!(
            saved.state,
            CitizenState::Working,
            "le citoyen reste en WORKING : c'est la décision répétée qui le tient là"
        );
    }

    /// **La survie.** Écrit dans le compound, relu depuis le compound, même
    /// citoyen — état et compteurs.
    #[test]
    fn l_etat_du_citoyen_survit_a_une_relecture_du_compound() {
        let situation = worker();
        let mut saved = Saved::new();
        saved.advance(&situation, None).expect("légal"); // Work
        saved.advance(&situation, None).expect("légal"); // Working
        saved.advance(&situation, None).expect("légal"); // un tic d'IA

        let data = to_compound(&saved);
        let back = from_compound(&data);
        assert_eq!(back, saved, "même état, mêmes compteurs");
        assert_eq!(back.state, CitizenState::Working);
        assert_eq!(back.last, CitizenState::Work);
        assert_eq!(back.cadence.job_left(), JOB_TICKRATE as i32);

        // Un compound vide est une machine neuve, jamais un refus.
        assert_eq!(from_compound(&Compound::default()), Saved::new());
    }

    #[test]
    fn l_attachement_porte_un_codec_et_ni_copie_a_la_mort_ni_sync() {
        assert_eq!(CITIZEN.namespace, NAMESPACE);
        assert_eq!(CITIZEN.name, ATTACHMENT_NAME);
        assert!(
            CITIZEN.codec.is_some(),
            "sans codec, rien ne survit à une sauvegarde"
        );
        assert!(!CITIZEN.copy_on_death, "le citoyen est l'entité");
        assert!(!CITIZEN.sync, "aucun client ne lit cet état");
        assert_eq!((CITIZEN.default)(), Saved::new());
    }

    /// **Le filtre du hook.** `entity_tick_pre` est appelé pour chaque entité qui
    /// tique ; un marchand errant ordinaire ne doit rien coûter. Le faux hôte
    /// panique sur tout appel non prévu (`harness/host.rs:1-10`) : s'il était
    /// touché, ce test tomberait.
    #[test]
    fn un_marchand_errant_qui_n_est_pas_un_citoyen_n_est_pas_ticke() {
        assert!(is_citizen(crate::citizen::KIND));
        assert!(
            !is_citizen("minecraft:wandering_trader"),
            "le modèle n'est pas le type : `src/citizen.rs:14`"
        );

        let mut host = crate::harness::FakeHost::new();
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 42,
            kind: "minecraft:wandering_trader",
            cancelled: false,
        };
        entity_tick(&mut host, &event);
        assert!(host.calls().is_empty(), "aucun appel pour un marchand errant");
    }

    /// **Les faits du monde nourrissent la situation et la scène.** Un citoyen
    /// en `(12, 64, -3)`, de nuit sous la pluie : `Situation::at`, l'heure et la
    /// pluie sont ceux du faux monde, pas les défauts, et la scène du métier
    /// porte la même position (`WorkerFacts::at`). L'heure et la pluie n'ont
    /// pas de champ dans `WorldFacts` (`ai/facts.rs:994-1005`) : elles sont
    /// prouvées sur `Situation::world`, que la décision lit.
    #[test]
    fn les_faits_du_monde_nourrissent_la_situation_et_la_scene() {
        let mut host = SanteHost::new(Some(4.0));
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        let nuit = crate::citizens::NIGHT + 400;
        host.level.set_day_time(nuit);
        host.level.set_raining(true);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        let (situation, facts) = host_facts(&host, &event);
        assert_eq!(situation.at, [12, 64, -3]);
        assert_eq!(
            situation.home, None,
            "sans résidence portée, la situation du tick ne donne pas la position \
             du citoyen comme maison"
        );
        assert!(
            !crate::citizens::should_go_sleep(
                situation.home,
                situation.at,
                &situation.world,
                situation.work_longer,
                situation.invisible
            ),
            "de nuit (`NIGHT + 400`), sans maison `should_go_sleep` est faux \
             (`CitizenSleepHandler.java` : `homePos == null` → `return false`) : \
             le citoyen reste sur son métier au lieu de coucher en plein champ"
        );
        assert_eq!(situation.world.day_time, nuit);
        assert_ne!(
            situation.world.day_time,
            crate::citizens::World::default().day_time,
            "l'heure lue n'est pas le défaut"
        );
        assert!(situation.world.raining, "la pluie lue n'est pas le défaut sec");
        assert_eq!(
            situation.needs.health, 4.0,
            "la santé lue sur l'entité vivante, pas le défaut MAX_HEALTH"
        );
        assert_eq!(
            facts.worker.at,
            crate::ai::Pos::new(12, 64, -3),
            "la scène du métier porte la position du citoyen"
        );
        assert_eq!(
            host.tags(),
            [
                "entity",
                "entity_block_position",
                "level",
                "level_day_time",
                "level_is_raining_at",
                "mob"
            ],
            "les lectures, dans l'ordre — le `mob` de `mob_is_done` en dernier"
        );
    }

    /// **La marche en cours atteint la scène.** L'hôte répond « en marche »
    /// (`PathNavigation.isDone` faux) : `host_facts` pose
    /// `WorkerFacts::navigation_done` à faux, pas le défaut vrai
    /// (`ai/facts.rs:296`) sur lequel `be_paused` (`ai/worker.rs:3075`)
    /// redécidait une flânerie à chaque tick.
    #[test]
    fn citoyen_en_marche_sa_navigation_n_est_pas_terminee() {
        let mut host = SanteHost::new(Some(MAX_HEALTH));
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        host.navigation_done = Some(false);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        let (_, facts) = host_facts(&host, &event);
        assert!(
            !facts.worker.navigation_done,
            "l'hôte répond « en marche » : la scène le dit, pas le défaut"
        );
    }

    /// **Arrivé, la marche est terminée.** Même chemin, réponse inverse de
    /// l'hôte : `navigation_done` vaut vrai — posé par la lecture, pas
    /// seulement hérité du défaut.
    #[test]
    fn citoyen_arrive_sa_navigation_est_terminee() {
        let mut host = SanteHost::new(Some(MAX_HEALTH));
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        host.navigation_done = Some(true);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        let (_, facts) = host_facts(&host, &event);
        assert!(
            facts.worker.navigation_done,
            "l'hôte répond « arrivé » : la scène le dit"
        );
    }

    /// **Sans `MobRef`, le défaut tient, sans panique.** Entité inconnue du
    /// faux monde : aucun mob à lire, `host_facts` ne devine pas — la scène
    /// reste celle des défauts, `navigation_done` compris.
    #[test]
    fn sans_mobref_la_navigation_reste_au_defaut() {
        let host = SanteHost::new(Some(MAX_HEALTH));
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 99,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        let (_, facts) = host_facts(&host, &event);
        assert_eq!(facts, WorldFacts::default());
        assert!(facts.worker.navigation_done, "le défaut vrai, rien inventé");
    }

    /// **Mob présent, réponse illisible : le défaut tient aussi.** Le double
    /// ne répond rien (`navigation_done: None`, cas client ou poignée
    /// périmée côté jeu) : `host_facts` laisse le défaut vrai au lieu de
    /// paniquer sur le défaut généré de `mob_is_done`.
    #[test]
    fn mob_present_sans_reponse_la_navigation_reste_au_defaut() {
        let mut host = SanteHost::new(Some(MAX_HEALTH));
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        let (_, facts) = host_facts(&host, &event);
        assert!(
            facts.worker.navigation_done,
            "`None` de l'hôte : le défaut vrai, pas une valeur inventée"
        );
    }

    /// **Le tick du hook lit le monde, pas les défauts.** Le même citoyen, de
    /// nuit sans résidence portée : pas de sommeil (`homePos == null` →
    /// `return false`, `CitizenSleepHandler.java`), la première décision est
    /// la pluie (`CitizenAI.java:232-241`, état `IDLE`), là où les défauts
    /// (jour 0, sec) répondaient le travail (`:250-257`).
    #[test]
    fn un_citoyen_ticke_de_nuit_sous_la_pluie_sans_residence_ne_dort_pas() {
        use mod_api::prelude::ModStateHost;

        let mut host = SanteHost::new(Some(MAX_HEALTH));
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        host.level.set_day_time(crate::citizens::NIGHT + 400);
        host.level.set_raining(true);
        assert!(enrol(&mut host, 7, crate::citizen::KIND));
        let mut saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("enrol a écrit l'état par défaut");
        saved.job = Some(Job::Builder);
        let _ = CITIZEN.set(host.attachments(), Holder::Entity(7), saved);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        entity_tick(&mut host, &event);
        let saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("l'état reste sur l'entité après le tick");
        assert_ne!(
            saved.state,
            CitizenState::Sleep,
            "de nuit sans résidence, le citoyen ne va pas dormir en plein champ"
        );
        assert_eq!(
            saved.state,
            CitizenState::Idle,
            "sous la pluie lue par le hook, la décision est `IDLE` \
             (mauvais temps, CitizenAI.java:232-241), pas le travail que \
             répondaient les défauts (jour 0, sec)"
        );
        assert_eq!(
            host.tags(),
            [
                "entity",
                "entity_block_position",
                "level",
                "level_day_time",
                "level_is_raining_at",
                "mob"
            ]
        );
    }

    /// **Le soin du tick.** Un citoyen à 1 PV (`SanteHost`, saturation au
    /// défaut plein : `heal_amount` = 2) ne regagne rien pendant 99 ticks, puis
    /// la passe du 100e (`HEAL_CITIZENS_AFTER`, `EntityCitizen.java:279`)
    /// lui rend 2 PV dans l'état persisté et remet le compteur à cent. Le
    /// gain est aussi écrit sur l'hôte (`LivingRef::heal`) : sans cette écriture
    /// l'état persisté grandirait seul et le tick suivant relirait 1 PV — le
    /// second passage le prouve en montant à 5 PV, pas en repartant de 1.
    /// Le compteur survit à un aller-retour compound (un rechargement de chunk ne
    /// rejoue pas cent ticks), la santé non — elle repart à `MAX_HEALTH` et se
    /// relit sur l'entité, comme Java (attribut d'entité, pas de compound).
    #[test]
    fn un_citoyen_blesse_regagne_des_points_de_vie_au_centieme_tick() {
        use mod_api::prelude::ModStateHost;

        let mut host = SanteHost::new(Some(1.0));
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        assert!(enrol(&mut host, 7, crate::citizen::KIND));
        let mut saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("enrol a écrit l'état par défaut");
        saved.job = Some(Job::Builder);
        saved.state = CitizenState::Working;
        saved.last = CitizenState::Work;
        let _ = CITIZEN.set(host.attachments(), Holder::Entity(7), saved);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        for _ in 0..99 {
            entity_tick(&mut host, &event);
        }
        let saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("l'état reste sur l'entité après le tick");
        assert_eq!(saved.health, 1.0, "aucun soin avant le passage des cent ticks");
        assert_eq!(host.health, Some(1.0), "rien d'écrit sur l'entité avant le passage");
        assert_eq!(saved.until_heal_check, 1, "le compteur a descendu de 99");
        let halfway = from_compound(&to_compound(&saved));
        assert_eq!(
            halfway.until_heal_check, 1,
            "le compteur survit au compound : pas de soin rejoué au rechargement"
        );
        assert_eq!(
            halfway.health, MAX_HEALTH,
            "la santé n'est pas dans le compound (Java : attribut d'entité)"
        );

        entity_tick(&mut host, &event);
        let saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("l'état reste sur l'entité après le tick");
        assert_eq!(saved.health, 3.0, "1 PV + le soin plein (saturation pleine)");
        assert_eq!(saved.until_heal_check, HEAL_CITIZENS_AFTER, "le compteur repart");
        assert_eq!(
            host.health,
            Some(3.0),
            "le gain est écrit sur l'entité (`getEntity().heal`, `EntityCitizen.java:897`), \
             pas seulement dans l'état persisté"
        );

        for _ in 0..HEAL_CITIZENS_AFTER {
            entity_tick(&mut host, &event);
        }
        let saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("l'état reste sur l'entité après le tick");
        assert_eq!(saved.health, 5.0, "3 PV + le soin plein du second passage");
        assert_eq!(
            host.health,
            Some(5.0),
            "le soin s'accumule sur l'entité : relu à 3 PV au second passage, \
             pas reparti du 1 PV initial"
        );
    }

    /// **La marche posée par la scène est jouée une fois.** Le citoyen
    /// embauché sans hutte (donc `facing` « north » par défaut) porte une
    /// cible neuve dans sa mémoire : le tick la pousse au moteur à
    /// [`crate::hut::walk_to`] à [`crate::citizen::SPEED`], et le tick
    /// suivant, sur la même cible, ne la repousse pas — un `move_to` par
    /// tick écraserait le chemin (`hire.rs:193` est la forme copiée).
    #[test]
    fn une_cible_de_marche_nouvelle_emet_un_seul_move_to() {
        use crate::harness::Call;
        use mod_api::prelude::ModStateHost;

        let mut host = SanteHost::new(Some(MAX_HEALTH));
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        assert!(enrol(&mut host, 7, crate::citizen::KIND));
        let mut saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("enrol a écrit l'état par défaut");
        saved.job = Some(Job::Builder);
        saved.memory.walk_to = Some(crate::ai::Pos::new(3, 64, -7));
        let _ = CITIZEN.set(host.attachments(), Holder::Entity(7), saved);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        entity_tick(&mut host, &event);
        entity_tick(&mut host, &event);
        let moves: Vec<([f64; 3], f64)> = host
            .calls()
            .iter()
            .filter_map(|call| match call {
                Call::MoveTo { at, speed } => Some((*at, *speed)),
                _ => None,
            })
            .collect();
        assert_eq!(
            moves,
            vec![(
                crate::hut::walk_to([3, 64, -7], crate::hire::FACING_DEFAULT),
                crate::citizen::SPEED,
            )],
            "un seul `move_to`, à la cible de la mémoire et à la vitesse du citoyen"
        );
    }

    /// **Sans cible, la dernière poussée est vidée sans appeler l'hôte.**
    /// Quand `walk_to` devient `None`, le marqueur ne doit pas survivre :
    /// un retour ultérieur à la même cible réémettra.
    #[test]
    fn walk_to_absente_vide_la_cible_poussee_sans_appeler_l_hote() {
        let mut host = crate::harness::FakeHost::new();
        let mut saved = Saved::new();
        saved.last_walk_to = Some(crate::ai::Pos::new(1, 64, 1));
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        assert!(play_memory_orders(&mut host, &event, &mut saved));
        assert_eq!(saved.last_walk_to, None);
        assert!(host.calls().is_empty(), "aucun ordre, aucun appel");
    }

    /// **Le bloc nommé par la mémoire est cassé une fois.** Les items sont
    /// lâchés au sol (`drop: true`, pas de collecte) et la cible effacée de
    /// la mémoire réécrite : le tick suivant ne casse pas deux fois.
    #[test]
    fn une_cible_de_bloc_est_detruite_une_seule_fois() {
        use mod_api::prelude::ModStateHost;

        let mut host = SanteHost::new(Some(MAX_HEALTH));
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        assert!(enrol(&mut host, 7, crate::citizen::KIND));
        let mut saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("enrol a écrit l'état par défaut");
        saved.job = Some(Job::Builder);
        saved.memory.block_to_mine = Some(crate::ai::Pos::new(5, 64, 5));
        let _ = CITIZEN.set(host.attachments(), Holder::Entity(7), saved);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        entity_tick(&mut host, &event);
        entity_tick(&mut host, &event);
        assert_eq!(
            host.destroyed,
            vec![([5, 64, 5], true, false)],
            "un destroy de la position de la mémoire, items lâchés, une fois pour deux ticks"
        );
        let saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("l'état reste sur l'entité après le tick");
        assert_eq!(
            saved.memory.block_to_mine, None,
            "la cible est effacée de la mémoire réécrite"
        );
    }

    /// **Mémoire vide, aucun des deux ordres.** Ni marche ni bloc à casser :
    /// le tick ne pousse rien et ne casse rien (les lectures de faits du
    /// tick restent celles d'avant — `host_facts`).
    #[test]
    fn memoire_vide_n_emet_ni_marche_ni_destroy() {
        use crate::harness::Call;
        use mod_api::prelude::ModStateHost;

        let mut host = SanteHost::new(Some(MAX_HEALTH));
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        assert!(enrol(&mut host, 7, crate::citizen::KIND));
        let mut saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("enrol a écrit l'état par défaut");
        saved.job = Some(Job::Builder);
        let _ = CITIZEN.set(host.attachments(), Holder::Entity(7), saved);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        entity_tick(&mut host, &event);
        assert!(
            host.calls()
                .iter()
                .all(|call| !matches!(call, Call::MoveTo { .. })),
            "aucun `move_to` sur une mémoire vide"
        );
        assert!(host.destroyed.is_empty(), "aucun bloc cassé sur une mémoire vide");
    }

    /// **Le repli.** Entité introuvable et niveau absent : les défauts actuels,
    /// sans panique. Niveau absent seul : l'heure et la pluie restent aux
    /// défauts, la position relue est acquise.
    #[test]
    fn sans_entite_ni_niveau_les_defauts_restent_sans_panique() {
        let host = crate::harness::FakeHost::new();
        let event = EntityTickPreEvent {
            dimension: "minecraft:the_end",
            entity: 99,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        let (situation, facts) = host_facts(&host, &event);
        let mut expected = Situation::worker([0, 0, 0]);
        expected.home = None;
        assert_eq!(situation, expected);
        assert_eq!(facts, WorldFacts::default());
        assert_eq!(host.tags(), ["entity", "level"]);

        let mut host = SanteHost::new(None);
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        host.level.set_day_time(crate::citizens::NIGHT + 400);
        host.level.set_raining(true);
        let event = EntityTickPreEvent {
            dimension: "minecraft:the_end",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        let (situation, facts) = host_facts(&host, &event);
        assert_eq!(situation.at, [12, 64, -3]);
        assert_eq!(
            situation.world,
            crate::citizens::World::default(),
            "sans niveau, l'heure et la pluie restent aux défauts"
        );
        assert_eq!(facts.worker.at, crate::ai::Pos::new(12, 64, -3));
        assert_eq!(
            situation.needs.health, MAX_HEALTH,
            "santé illisible : le repli MAX_HEALTH, pas une panique"
        );
        assert_eq!(
            host.tags(),
            ["entity", "entity_block_position", "level", "mob"]
        );
    }

    /// **Le métier d'un citoyen embauché.** `Saved::with_job` l'écrit, le
    /// compound le relit sous [`KEY_JOB_TYPE`], et un compound d'avant la clé
    /// rend `None` sans panique.
    #[test]
    fn le_metier_survit_a_une_relecture_du_compound() {
        let saved = Saved::with_job(Job::Builder);
        let data = to_compound(&saved);
        assert_eq!(
            data.get(&KEY_JOB_TYPE.into()),
            Some(&Tag::String("minecolonies:builder".into())),
            "la clé de registre de `AbstractJob.serializeNBT`"
        );
        let back = from_compound(&data);
        assert_eq!(back, saved, "même métier, même machine");
        assert_eq!(back.job, Some(Job::Builder));

        // Un citoyen d'avant ce ticket : sa clé n'existe pas.
        let old = Compound::from([(KEY_STATE.into(), Tag::String("IDLE".into()))]);
        assert_eq!(from_compound(&old).job, None, "pas de clé, pas de métier");
        assert_eq!(from_compound(&Compound::default()).job, None);

        // Un métier que ce port ne connaît pas, ou d'un autre namespace.
        for name in ["minecolonies:nosuchjob", "othermod:builder"] {
            let data = Compound::from([(KEY_JOB_TYPE.into(), Tag::String(name.into()))]);
            assert_eq!(from_compound(&data).job, None, "{name}");
        }
    }

    /// **La hutte d'un citoyen embauché survit au compound, et l'ancien save
    /// garde son sens.** `Saved::with_hut` écrit la position sous [`KEY_HUT`]
    /// (le sous-compound `{x, y, z}` de `hut::position`) et le niveau sous
    /// [`KEY_HUT_LEVEL`] ; un compound sans ces clés se relit sans hutte, comme
    /// le citoyen d'avant ce ticket — jamais un refus, jamais une hutte devinée.
    #[test]
    fn la_hutte_survit_a_une_relecture_du_compound() {
        let saved = Saved::with_hut(Job::Builder, [10, 64, -10], 3);
        let data = to_compound(&saved);
        assert_eq!(
            data.get(&KEY_HUT.into()),
            Some(&crate::hut::position([10, 64, -10])),
            "la position, dans le format `BlockPosUtil` des autres liens du port"
        );
        assert_eq!(
            data.get(&KEY_HUT_LEVEL.into()),
            Some(&Tag::Int(3)),
            "le niveau lu dans le compound de la hutte à l'embauche"
        );
        assert_eq!(from_compound(&data), saved, "même hutte, même machine");

        // Un citoyen d'avant ce ticket : aucune des deux clés.
        let old = Compound::from([(KEY_STATE.into(), Tag::String("IDLE".into()))]);
        let back = from_compound(&old);
        assert_eq!(back.hut_pos, None, "pas de clé, pas de hutte");
        assert_eq!(back.hut_level, None);
        let back = from_compound(&Compound::default());
        assert_eq!((back.hut_pos, back.hut_level), (None, None));

        // Des valeurs illisibles rendent l'absence, pas une panique.
        let broken = Compound::from([
            (KEY_HUT.into(), Tag::compound([("x", Tag::Int(10))])),
            (KEY_HUT_LEVEL.into(), Tag::String("trois".into())),
        ]);
        let back = from_compound(&broken);
        assert_eq!((back.hut_pos, back.hut_level), (None, None));
    }

    /// **L'embauche retient sa hutte, et le tick la rend au métier.** Une vraie
    /// embauche (`Scenario::hire`, le chemin de `src/hire.rs`) sur une hutte à
    /// `[10, 64, -10]` de niveau 3 : le `Saved` écrit sur le citoyen porte la
    /// position et le niveau, et la scène que le tick passe à l'IA du métier
    /// (`hut_facts`, via `job_ai_reporting`) les porte — position dans
    /// `building.position`, niveau dans le plafond d'équipement qu'il dérive.
    #[test]
    fn un_citoyen_embauche_rend_sa_hutte_a_la_scene_du_metier() {
        use mod_api::Flow;
        use mod_api::prelude::ModStateHost;

        const HUT3: [i32; 3] = [10, 64, -10];
        let mut world = crate::harness::Scenario::place(HUT3, "north").with_player(7);
        assert!(
            world.host.level.merge_at(
                HUT3,
                Compound::from([(crate::hut::KEY_LEVEL.into(), Tag::Int(3))]),
            ),
            "le niveau 3 est écrit dans le compound de la hutte avant l'embauche"
        );
        assert_eq!(world.hire(), Flow::Cancel);
        let saved = CITIZEN
            .get_existing(world.host.attachments(), Holder::Entity(1))
            .expect("le store répond")
            .expect("le citoyen embauché porte sa machine");
        assert_eq!(saved.job, Some(Job::Builder));
        assert_eq!(
            saved.hut_pos,
            Some(HUT3),
            "la hutte qui l'a embauché, écrite par `hire`"
        );
        assert_eq!(saved.hut_level, Some(3), "son niveau, lu à l'embauche");

        let facts = saved.hut_facts(WorldFacts::default(), None, "");
        assert_eq!(
            facts.building.position,
            crate::ai::Pos::new(10, 64, -10),
            "la scène du métier sait où est la hutte"
        );
        assert_eq!(
            facts.building.max_equipment_level, 3,
            "le niveau rendu : plafond d'équipement d'une hutte de niveau 3"
        );
    }

    /// **Sans hutte, le tick rend l'absence et ne panique pas.** Un citoyen
    /// embauché avant ce ticket (`with_job`, aucune hutte) : ni embauché ni
    /// hutte dans les faits (`hired` et `building.exists` faux, le reste de la
    /// hutte aux défauts), et un tick du hook le laisse sans hutte
    /// — l'état qu'il réécrit ne gagne pas une hutte devinée. Seuls les
    /// niveaux voyagent (`hut_facts` les pose sans condition) : la feuille
    /// neuve de `with_job` rend 1 partout, pas le zéro du défaut.
    #[test]
    fn un_citoyen_sans_hutte_rend_l_absence_sans_panique() {
        use mod_api::prelude::ModStateHost;

        let saved = Saved::with_job(Job::Builder);
        let facts = saved.hut_facts(WorldFacts::default(), None, "");
        assert!(!facts.worker.hired, "sans hutte, pas embauché");
        let mut expected_building = WorldFacts::default().building;
        expected_building.exists = false;
        assert_eq!(
            facts.building, expected_building,
            "aucune hutte à rendre : seul `exists` quitte le défaut"
        );
        assert_eq!(
            facts.worker.skill_levels,
            [1; 11],
            "les niveaux de la feuille neuve voyagent même sans hutte"
        );

        let mut host = SanteHost::new(None);
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        assert!(enrol(&mut host, 7, crate::citizen::KIND));
        let mut saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("enrol a écrit l'état par défaut");
        saved.job = Some(Job::Builder);
        let _ = CITIZEN.set(host.attachments(), Holder::Entity(7), saved);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        entity_tick(&mut host, &event);
        let saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("l'état reste sur l'entité après le tick");
        assert_eq!(
            (saved.hut_pos, saved.hut_level),
            (None, None),
            "le tick n'invente pas une hutte à un citoyen qui n'en a pas"
        );
    }

    /// **Le livreur est exempté du vidage, les autres métiers non.**
    /// `inventory_needs_dump` exige `!worker.deliveryman`
    /// (`AbstractEntityAIBasic.java:415`) : un `Saved` livreur rend le fait
    /// vrai, un autre métier le rend faux — avant, le défaut `false` rendait
    /// la garde morte pour tous.
    #[test]
    fn le_livreur_voyage_comme_exempte_du_vidage() {
        let livreur = Saved::with_hut(Job::Deliveryman, [0, 64, 0], 1);
        assert!(
            livreur.hut_facts(WorldFacts::default(), None, "").worker.deliveryman,
            "un livreur rend deliveryman == true"
        );
        let autre = Saved::with_hut(Job::Builder, [0, 64, 0], 1);
        assert!(
            !autre.hut_facts(WorldFacts::default(), None, "").worker.deliveryman,
            "un constructeur rend deliveryman == false"
        );
    }

    /// **Le composteur trouve son baril.** Un `Saved` composteur avec une
    /// hutte rend des faits de composteur : un seul baril, à la position de
    /// la hutte, ni mûr ni en fermentation (sans hôte, `hut_facts` les pose à
    /// faux), et
    /// `primary_skill` au niveau Stamina de sa feuille — posé à 20 pendant
    /// que l'Intelligence vaut 30, pour que ce soit bien Stamina qui parle.
    /// Avant, les faits restaient `Unported`, la liste de barils lue par
    /// `decide_action` était vide et le composteur refusait tous ses barils.
    #[test]
    fn le_composteur_avec_hutte_trouve_son_baril_dans_ses_faits() {
        let mut saved = Saved::with_hut(Job::Composter, [10, 64, -10], 1);
        saved
            .skills
            .set(Skill::Stamina, 20, 0.0)
            .expect("une expérience positive se pose sur la feuille");
        saved
            .skills
            .set(Skill::Intelligence, 30, 0.0)
            .expect("une expérience positive se pose sur la feuille");
        let facts = saved.hut_facts(WorldFacts::default(), None, "");
        assert_eq!(
            facts.composter(),
            Some(&ComposterFacts {
                barrels: vec![Barrel {
                    at: crate::ai::Pos::new(10, 64, -10),
                    done: false,
                    working: false,
                }],
                compostable_list_empty: false,
                has_worker_open_requests: false,
                primary_skill: 20,
            }),
            "un baril à la hutte, et le niveau Stamina de la feuille"
        );
    }

    /// **Le baril mûr se lit dans son compound.** Un compound de baril à la
    /// hutte avec `done` vrai rend un baril mûr dans les faits du composteur
    /// (`TileEntityBarrel.isDone()`, `:216-218`) : c'est ce fait qui fait
    /// récolter avant de remplir (`decide_what_to_do`). Le compound est celui
    /// que `saveAdditional` écrit : `items`, `timer`, `done`.
    #[test]
    fn le_baril_mur_du_compound_est_recolte_dans_les_faits() {
        use crate::tile_entities::barrel::{KEY_DONE, KEY_ITEMS, KEY_TIMER};

        let saved = Saved::with_hut(Job::Composter, [10, 64, -10], 1);
        let mut host = SanteHost::new(None);
        host.inner.level.put_data(
            [10, 64, -10],
            Compound::from([
                (KEY_ITEMS.into(), Tag::Int(0)),
                (KEY_TIMER.into(), Tag::Int(0)),
                (KEY_DONE.into(), Tag::Byte(1)),
            ]),
        );
        let facts = saved.hut_facts(
            WorldFacts::default(),
            Some(&host),
            host.inner.level.dimension(),
        );
        let barrel = &facts
            .composter()
            .expect("un composteur avec hutte rend ses faits")
            .barrels[0];
        assert!(barrel.done, "le compound dit mûr : le baril est à récolter");
        assert!(!barrel.working, "items vidés par la fin de fermentation");
    }

    /// **Le baril plein fermente, lu dans son compound.** `items` à
    /// `MAX_ITEMS` (64, `AbstractTileEntityBarrel.java:14`) rend `working`
    /// vrai (`checkIfWorking()`, `items == MAX_ITEMS`) et `done` faux : le
    /// composteur ne remplit pas un baril déjà en fermentation.
    #[test]
    fn le_baril_plein_du_compound_fermente_dans_les_faits() {
        use crate::tile_entities::barrel::{KEY_DONE, KEY_ITEMS, KEY_TIMER, MAX_ITEMS};

        assert_eq!(MAX_ITEMS, 64, "le plein du Java, pas un second nombre");
        let saved = Saved::with_hut(Job::Composter, [10, 64, -10], 1);
        let mut host = SanteHost::new(None);
        host.inner.level.put_data(
            [10, 64, -10],
            Compound::from([
                (KEY_ITEMS.into(), Tag::Int(MAX_ITEMS)),
                (KEY_TIMER.into(), Tag::Int(3)),
                (KEY_DONE.into(), Tag::Byte(0)),
            ]),
        );
        let facts = saved.hut_facts(
            WorldFacts::default(),
            Some(&host),
            host.inner.level.dimension(),
        );
        let barrel = &facts
            .composter()
            .expect("un composteur avec hutte rend ses faits")
            .barrels[0];
        assert!(barrel.working, "items == MAX_ITEMS : le baril fermente");
        assert!(!barrel.done, "la fermentation n'est pas finie");
    }

    /// **Sans block entity à la hutte, ni mûr ni en fermentation.** L'hôte
    /// est là mais rien n'a été posé au compound de la hutte : le repli est
    /// faux/faux, sans panique et sans baril mûr inventé — le baril reste
    /// présent à la hutte, simplement lu comme non mûr.
    #[test]
    fn sans_block_entity_a_la_hutte_le_baril_reste_faux_faux() {
        let saved = Saved::with_hut(Job::Composter, [10, 64, -10], 1);
        let host = SanteHost::new(None);
        let facts = saved.hut_facts(
            WorldFacts::default(),
            Some(&host),
            host.inner.level.dimension(),
        );
        let barrel = &facts
            .composter()
            .expect("un composteur avec hutte rend ses faits")
            .barrels[0];
        assert_eq!(barrel.at, crate::ai::Pos::new(10, 64, -10));
        assert!(!barrel.done && !barrel.working, "rien à lire : faux/faux");
    }

    /// Mène `saved` (déjà `WORKING` après deux `advance`) au prochain
    /// passage de l'IA du métier, par le chemin du hook
    /// (`advance_with_facts` avec hôte) — celui qui fabrique les faits de
    /// hutte et appelle `constructor_check`.
    fn passage_ia(saved: &mut Saved, mut host: Option<&mut dyn ServerHost>, dimension: &str) {
        let situation = worker();
        let job = saved.job;
        saved.advance(&situation, job).expect("Idle -> Work est légal");
        saved
            .advance(&situation, job)
            .expect("Work -> Working est légal");
        assert_eq!(saved.state, CitizenState::Working);
        let mut ticked = false;
        for _ in 0..JOB_TICKRATE {
            // Reborrow manuel plutôt que `as_deref_mut` : ce dernier lie la
            // durée de vie du `dyn` prêté à celle reçue en paramètre, et le
            // vérificateur refuse alors de réemprunter `host` à la boucle
            // suivante.
            let host_arg: Option<&mut dyn ServerHost> = match host.as_mut() {
                Some(h) => Some(&mut **h),
                None => None,
            };
            let (step, _ai) = saved
                .advance_with_facts(
                    &situation,
                    job,
                    WorldFacts::default(),
                    host_arg,
                    dimension,
                )
                .expect("légal");
            if step == Some(CitizenStep::JobAi) {
                ticked = true;
                break;
            }
        }
        assert!(ticked, "le passage de l'IA du métier a eu lieu");
    }

    /// Un repli de la concordance métier/hutte : le fait reste au défaut
    /// vrai, et un vrai passage de l'IA ne vide pas le métier.
    fn affirme_repli(saved: &mut Saved, host: Option<&mut dyn ServerHost>, dimension: &str) {
        assert!(
            saved
                .hut_facts(WorldFacts::default(), host.as_deref(), dimension)
                .worker
                .job_matches_building,
            "en repli, job_matches_building reste au défaut vrai"
        );
        passage_ia(saved, host, dimension);
        assert_eq!(saved.job, Some(Job::Farmer), "en repli, rien n'est vidé");
    }

    /// **Métier étranger à sa hutte : le métier est vidé.** Un fermier dans
    /// une hutte de constructeur (`builder`, qui ne porte que les modules
    /// `builder_work`/`builder_craft`) rend `job_matches_building == false`,
    /// et le passage de son IA vide `Saved.job` — `AbstractEntityAIBasic.java:191-197`,
    /// le vidage à `:194` (`setJob(null)`).
    #[test]
    fn un_metier_etranger_a_sa_hutte_vide_le_metier() {
        let mut saved = Saved::with_hut(Job::Farmer, [10, 64, -10], 1);
        let mut host = SanteHost::new(None);
        host.inner
            .level
            .put_data([10, 64, -10], crate::hut::initial_data_for("builder"));
        let dimension = host.inner.level.dimension();
        assert!(
            !saved
                .hut_facts(WorldFacts::default(), Some(&host), dimension)
                .worker
                .job_matches_building,
            "Farmer n'est pas un métier des modules du builder"
        );
        passage_ia(&mut saved, Some(&mut host), dimension);
        assert_eq!(
            saved.job, None,
            "WrongBuilding vide le métier, comme Java à :194"
        );
    }

    /// **Métier concordant : rien ne change.** Un fermier dans une hutte de
    /// fermier (`farmer`, module worker `farmer_craft` → `Job::Farmer`) rend
    /// `job_matches_building == true` et garde son métier après le passage.
    #[test]
    fn un_metier_concordant_garde_son_metier() {
        let mut saved = Saved::with_hut(Job::Farmer, [10, 64, -10], 1);
        let mut host = SanteHost::new(None);
        host.inner
            .level
            .put_data([10, 64, -10], crate::hut::initial_data_for("farmer"));
        let dimension = host.inner.level.dimension();
        assert!(
            saved
                .hut_facts(WorldFacts::default(), Some(&host), dimension)
                .worker
                .job_matches_building,
            "Farmer est le métier du module farmer_craft"
        );
        passage_ia(&mut saved, Some(&mut host), dimension);
        assert_eq!(saved.job, Some(Job::Farmer), "le métier concordant reste");
    }

    /// **Repli sans hôte.** Hors hook, pas de lecture possible : le fait
    /// reste vrai et le passage ne vide rien.
    #[test]
    fn sans_hote_la_concordance_reste_vraie() {
        let mut saved = Saved::with_hut(Job::Farmer, [10, 64, -10], 1);
        affirme_repli(&mut saved, None, "");
    }

    /// **Repli sans niveau pour `dimension`.** L'hôte ne charge pas ce
    /// niveau : même repli, sans lecture de block entity.
    #[test]
    fn sans_niveau_la_concordance_reste_vraie() {
        let mut saved = Saved::with_hut(Job::Farmer, [10, 64, -10], 1);
        let mut host = SanteHost::new(None);
        affirme_repli(&mut saved, Some(&mut host), "minecraft:the_nether");
    }

    /// **Repli sans block entity à la hutte.** Rien n'a été posé au compound
    /// de la hutte : on n'invente pas un refus.
    #[test]
    fn sans_block_entity_la_concordance_reste_vraie() {
        let mut saved = Saved::with_hut(Job::Farmer, [10, 64, -10], 1);
        let mut host = SanteHost::new(None);
        let dimension = host.inner.level.dimension();
        affirme_repli(&mut saved, Some(&mut host), dimension);
    }

    /// **Repli sans compound lisible.** La block entity est présente, mais
    /// son compound ne se lit pas (`block_entity_data == None`, forcé par
    /// [`SanteHost::data_none`], le `FakeHost` ne pouvant pas le produire).
    #[test]
    fn sans_compound_lisible_la_concordance_reste_vraie() {
        let mut saved = Saved::with_hut(Job::Farmer, [10, 64, -10], 1);
        let mut host = SanteHost::new(None);
        host.inner
            .level
            .put_data([10, 64, -10], crate::hut::initial_data_for("builder"));
        host.data_none = true;
        let dimension = host.inner.level.dimension();
        affirme_repli(&mut saved, Some(&mut host), dimension);
    }

    /// **Repli sans `KEY_BLUEPRINT`.** Le compound se lit, mais ne nomme
    /// aucun blueprint : le fait reste vrai même si le niveau est là.
    #[test]
    fn sans_blueprint_la_concordance_reste_vraie() {
        let mut saved = Saved::with_hut(Job::Farmer, [10, 64, -10], 1);
        let mut host = SanteHost::new(None);
        host.inner.level.put_data(
            [10, 64, -10],
            Compound::from([(crate::hut::KEY_LEVEL.into(), Tag::Int(1))]),
        );
        let dimension = host.inner.level.dimension();
        affirme_repli(&mut saved, Some(&mut host), dimension);
    }

    /// **Repli blueprint non-texte.** Un `blueprint` entier ne nomme aucun
    /// kind : même repli que sans clé.
    #[test]
    fn blueprint_non_texte_la_concordance_reste_vraie() {
        let mut saved = Saved::with_hut(Job::Farmer, [10, 64, -10], 1);
        let mut host = SanteHost::new(None);
        host.inner.level.put_data(
            [10, 64, -10],
            Compound::from([(crate::hut::KEY_BLUEPRINT.into(), Tag::Int(3))]),
        );
        let dimension = host.inner.level.dimension();
        affirme_repli(&mut saved, Some(&mut host), dimension);
    }

    /// **Repli blueprint irrésoluble.** Le blueprint nomme un kind que le
    /// registre ne connaît pas : `Kind::from_name` rend `None`, le fait
    /// reste vrai.
    #[test]
    fn blueprint_irresoluble_la_concordance_reste_vraie() {
        let mut saved = Saved::with_hut(Job::Farmer, [10, 64, -10], 1);
        let mut host = SanteHost::new(None);
        host.inner.level.put_data(
            [10, 64, -10],
            crate::hut::initial_data_for("pas_un_kind"),
        );
        let dimension = host.inner.level.dimension();
        affirme_repli(&mut saved, Some(&mut host), dimension);
    }

    /// **Le composteur sans hutte ne trouve pas de baril inventé.** Sans
    /// position de hutte, `hut_facts` laisse les faits `Unported` : pas de
    /// baril deviné à l'origine.
    #[test]
    fn le_composteur_sans_hutte_laisse_les_faits_non_portes() {
        let saved = Saved::with_job(Job::Composter);
        assert_eq!(
            saved.hut_facts(WorldFacts::default(), None, "").job,
            JobFacts::Unported,
            "sans hutte, aucun baril n'est inventé"
        );
    }

    /// **Le crible trouve ses faits, avec sa secondaire.** Un `Saved`
    /// crible avec une hutte rend `JobFacts::Sifter` dont
    /// `secondary_skill_level` est le niveau Strength de sa feuille
    /// (`EntityAIWorkSifter.java:188`, la secondaire de `skills_of`) —
    /// posé à 42 pendant que la primaire Focus vaut 7, pour que ce soit
    /// bien la secondaire qui parle. À la hutte, `at_building` est mesuré
    /// vrai, pas hérité du défaut `true` de `CraftFacts`.
    #[test]
    fn le_crible_avec_hutte_lit_sa_competence_secondaire_dans_ses_faits() {
        let mut saved = Saved::with_hut(Job::Sifter, [10, 64, -10], 1);
        saved
            .skills
            .set(Skill::Strength, 42, 0.0)
            .expect("une expérience positive se pose sur la feuille");
        saved
            .skills
            .set(Skill::Focus, 7, 0.0)
            .expect("une expérience positive se pose sur la feuille");
        let mut at_hut = WorldFacts::default();
        at_hut.worker.at = crate::ai::Pos::new(10, 64, -10);
        let facts = saved.hut_facts(at_hut, None, "");
        let sift = facts
            .sifter()
            .expect("un crible avec hutte rend JobFacts::Sifter, pas Unported");
        assert_eq!(
            sift.secondary_skill_level, 42,
            "le niveau Strength de la feuille, pas la primaire Focus"
        );
        assert!(sift.craft.at_building, "à la hutte : arrivée mesurée vraie");
    }

    /// **Le fondeur trouve ses faits, sans four inventé.** Un `Saved`
    /// fondeur avec une hutte rend `JobFacts::Smelter` parti de
    /// `SmelterFacts::default()` : `furnaces` vide, aucun four à (1, 65, 1)
    /// de `SmelterFacts::new()`. Seul `primary_skill_level` est posé, au
    /// niveau Athletics de sa feuille (`AbstractEntityAIRequestSmelter
    /// .java:122`, la primaire de `skills_of`) — 33 pendant que la
    /// secondaire Strength vaut 9.
    #[test]
    fn le_fondeur_avec_hutte_n_invente_aucun_four_et_lit_sa_primaire() {
        let mut saved = Saved::with_hut(Job::Smelter, [10, 64, -10], 1);
        saved
            .skills
            .set(Skill::Athletics, 33, 0.0)
            .expect("une expérience positive se pose sur la feuille");
        saved
            .skills
            .set(Skill::Strength, 9, 0.0)
            .expect("une expérience positive se pose sur la feuille");
        let mut at_hut = WorldFacts::default();
        at_hut.worker.at = crate::ai::Pos::new(10, 64, -10);
        let facts = saved.hut_facts(at_hut, None, "");
        let smelt = facts
            .smelter()
            .expect("un fondeur avec hutte rend JobFacts::Smelter, pas Unported");
        assert!(
            smelt.furnaces.is_empty(),
            "aucun four inventé : pas de four à (1, 65, 1)"
        );
        assert_eq!(
            smelt.primary_skill_level, 33,
            "le niveau Athletics de la feuille, pas la secondaire Strength"
        );
        assert!(smelt.at_building, "à la hutte : arrivée mesurée vraie");
    }

    /// **Les trois éleveurs avec hutte trouvent leur enclos dans le monde.**
    /// Les brebis du faux monde dans la boîte de la hutte (`[10, 64, -10]`,
    /// rayon `BUILDING_REACH_DIST`) deviennent `JobFacts::Pen` au slot,
    /// dans l'ordre du monde — `searchForAnimals`
    /// (`AbstractEntityAIHerder.java:596-599`). La vache dans la boîte est
    /// écartée (espèce que `AnimalKind` ne nomme pas, le filtre Java
    /// `module::isCompatible`, `:210`), la brebis lointaine n'entre pas
    /// dans la boîte, et ni cheval ni item au sol ne peuplent les deux
    /// autres listes (les requêtes voisines ont leur test dédié).
    #[test]
    fn les_trois_eleveurs_avec_hutte_trouvent_leur_enclos_dans_le_monde() {
        for job in [Job::Shepherd, Job::RabbitHerder, Job::Stablemaster] {
            let saved = Saved::with_hut(job, [10, 64, -10], 1);
            let mut host = SanteHost::new(None);
            host.inner.level.spawn(21, "minecraft:sheep", Vec::new()).at = [11, 64, -9];
            host.inner.level.spawn(22, "minecraft:sheep", Vec::new()).at = [12, 64, -10];
            host.inner.level.spawn(23, "minecraft:cow", Vec::new()).at = [10, 64, -10];
            host.inner.level.spawn(24, "minecraft:sheep", Vec::new()).at = [100, 64, 100];
            let dimension = host.inner.level.dimension();
            let facts = saved.hut_facts(WorldFacts::default(), Some(&host), dimension);
            let pen = facts
                .pen()
                .expect("un éleveur avec hutte rend JobFacts::Pen, pas Unported");
            let ids: Vec<u32> = pen.animals.iter().map(|animal| animal.id).collect();
            assert_eq!(
                ids,
                vec![21, 22],
                "{job:?} : les brebis de la boîte, dans l'ordre du monde \
                 (ni la vache écartée, ni la brebis lointaine)"
            );
            assert!(
                pen.animals
                    .iter()
                    .all(|animal| animal.kind == crate::ai_work_10::AnimalKind::Sheep),
                "{job:?} : deux brebis (`AnimalKind::Sheep`)"
            );
            assert_eq!(
                pen.animals[0].at,
                crate::ai::Pos::new(11, 64, -9),
                "{job:?} : la position de la bête vient du monde"
            );
            assert_eq!(
                pen.shearable_sheep().map(|sheep| sheep.id),
                Some(21),
                "{job:?} : la première brebis lisible par la règle du berger"
            );
            assert!(
                pen.nearby_horses.is_empty() && pen.ground_items.is_empty(),
                "{job:?} : ni cheval à moins de trente blocs, ni item au sol \
                 dans la boîte — les deux autres listes restent vides"
            );
        }
    }

    /// **Le cheval errant entre dans `nearby_horses`, pas dans `animals`,
    /// et l'item au sol dans `ground_items`.** Le faux monde porte, autour
    /// de la hutte `[10, 64, -10]` : une brebis et un item dans la boîte de
    /// l'enclos, un cheval à +20 blocs (hors boîte, dans les trente —
    /// `findNearbyUnstabledHorses`, `EntityAIWorkStablemaster.java:746-754`),
    /// un âne et une monture de cavalerie à moins de trente (même classe
    /// `AbstractHorse`), un cheval à exactement trente (borne incluse,
    /// `:754`), un cheval dans le coin du cube à (+30, +30) (distance
    /// sphérique > 30 : écarté), un cheval à +31 (hors boîte : écarté) et
    /// un item lointain (hors enclos : écarté).
    #[test]
    fn un_cheval_errant_rejoint_nearby_horses_pas_les_animaux() {
        let saved = Saved::with_hut(Job::Stablemaster, [10, 64, -10], 1);
        let mut host = SanteHost::new(None);
        host.inner.level.spawn(21, "minecraft:sheep", Vec::new()).at = [11, 64, -9];
        host.inner.level.spawn(31, "minecraft:horse", Vec::new()).at = [30, 64, -10];
        host.inner.level.spawn(32, "minecraft:horse", Vec::new()).at = [41, 64, -10];
        host.inner.level.spawn(33, "minecraft:horse", Vec::new()).at = [40, 64, 20];
        host.inner.level.spawn(34, "minecraft:horse", Vec::new()).at = [40, 64, -10];
        host.inner.level.spawn(35, "minecraft:donkey", Vec::new()).at = [10, 64, 20];
        host.inner
            .level
            .spawn(36, "minecraft:cavalry_horse", Vec::new())
            .at = [25, 64, -10];
        host.inner.level.spawn(41, "minecraft:item", Vec::new()).at = [12, 64, -10];
        host.inner.level.spawn(42, "minecraft:item", Vec::new()).at = [100, 64, 100];
        let dimension = host.inner.level.dimension();
        let facts = saved.hut_facts(WorldFacts::default(), Some(&host), dimension);
        let pen = facts
            .pen()
            .expect("un palefrenier avec hutte rend JobFacts::Pen, pas Unported");
        let animal_ids: Vec<u32> = pen.animals.iter().map(|animal| animal.id).collect();
        assert_eq!(
            animal_ids,
            vec![21],
            "seule la brebis de la boîte de l'enclos est dans `animals`"
        );
        let nearby_ids: Vec<u32> = pen
            .nearby_horses
            .iter()
            .map(|animal| animal.id)
            .collect();
        assert_eq!(
            nearby_ids,
            vec![31, 34, 35, 36],
            "les chevaux des environs dans l'ordre du monde : celui de +20, \
             celui de la borne +30, l'âne et la monture de cavalerie — ni le \
             coin du cube (+30, +30), ni celui de +31"
        );
        assert!(
            pen.nearby_horses
                .iter()
                .all(|animal| animal.kind.is_horse()),
            "que des `AbstractHorse` (`VanillaHorse`/`CavalryMount`)"
        );
        assert_eq!(
            pen.by_id(31).map(|animal| animal.at),
            Some(crate::ai::Pos::new(30, 64, -10)),
            "la bête errante se retrouve par `by_id`, comme `horseToRetrieve`"
        );
        assert_eq!(
            pen.ground_items,
            vec![crate::ai::Pos::new(12, 64, -10)],
            "l'item au sol de l'enclos, à sa position ; l'item lointain est écarté"
        );
    }

    /// **Le berger sans hutte ne trouve aucun enclos.** Sans position de
    /// hutte, `hut_facts` ne pose pas de `JobFacts::Pen` même quand le
    /// monde a des brebis : les faits restent `Unported`, pas un troupeau
    /// inventé à l'origine.
    #[test]
    fn le_berger_sans_hutte_ne_trouve_aucun_enclos() {
        let saved = Saved::with_job(Job::Shepherd);
        let mut host = SanteHost::new(None);
        host.inner.level.spawn(21, "minecraft:sheep", Vec::new()).at = [0, 64, 0];
        let dimension = host.inner.level.dimension();
        let facts = saved.hut_facts(WorldFacts::default(), Some(&host), dimension);
        assert_eq!(facts.job, JobFacts::Unported, "sans hutte, aucun enclos posé");
        assert!(facts.pen().is_none(), "sans hutte, `pen()` ne rend rien");
    }

    /// **Le scieur trouve ses faits.** Un `Saved` scieur avec une hutte
    /// rend `JobFacts::Sawmill` (les `CraftFacts` que sa table lit
    /// directement), et non plus `Unported` ; à la hutte, `at_building`
    /// est mesuré vrai.
    #[test]
    fn le_scieur_avec_hutte_trouve_ses_faits() {
        let saved = Saved::with_hut(Job::Sawmill, [10, 64, -10], 1);
        let mut at_hut = WorldFacts::default();
        at_hut.worker.at = crate::ai::Pos::new(10, 64, -10);
        let facts = saved.hut_facts(at_hut, None, "");
        let craft = facts
            .sawmill()
            .expect("un scieur avec hutte rend JobFacts::Sawmill, pas Unported");
        assert!(craft.at_building, "à la hutte : arrivée mesurée vraie");
    }

    /// **Le crible loin de sa hutte marche vers elle, puis arrive.** À
    /// 10 blocs, `at_building` est faux et le tick pose
    /// `memory.walk_to` sur la hutte (après la recopie de la mémoire,
    /// sinon elle l'écraserait) ; à 3 blocs, `at_building` est vrai et
    /// la cible de hutte du passage précédent est effacée.
    #[test]
    fn un_crible_loin_de_sa_hutte_marche_vers_elle_puis_arrive_a_portee() {
        let hut = crate::ai::Pos::new(10, 64, -10);
        let mut saved = Saved::with_hut(Job::Sifter, [10, 64, -10], 1);

        let mut far = WorldFacts::default();
        far.worker.at = crate::ai::Pos::new(20, 64, -10);
        let probe = saved.hut_facts(far, None, "");
        assert!(
            !probe
                .sifter()
                .expect("un crible avec hutte rend ses faits")
                .craft
                .at_building,
            "à 10 blocs de sa hutte : pas arrivé"
        );
        let mut far = WorldFacts::default();
        far.worker.at = crate::ai::Pos::new(20, 64, -10);
        saved.job_ai_reporting(saved.job, far, &Situation::default(), None, "");
        assert_eq!(
            saved.memory.walk_to,
            Some(hut),
            "à 10 blocs : la marche vers la hutte est posée"
        );

        let mut near = WorldFacts::default();
        near.worker.at = crate::ai::Pos::new(13, 64, -10);
        let probe = saved.hut_facts(near, None, "");
        assert!(
            probe
                .sifter()
                .expect("un crible avec hutte rend ses faits")
                .craft
                .at_building,
            "à 3 blocs de sa hutte : arrivé"
        );
        let mut near = WorldFacts::default();
        near.worker.at = crate::ai::Pos::new(13, 64, -10);
        saved.job_ai_reporting(saved.job, near, &Situation::default(), None, "");
        assert_eq!(
            saved.memory.walk_to, None,
            "à 3 blocs : la cible de marche de la hutte est effacée"
        );
    }

    /// **Un autre métier laisse les faits non portés.** Un constructeur
    /// avec une hutte ne construit ni les faits du composteur, ni ceux
    /// du scieur, du crible ou du fondeur : hors ces quatre métiers, les
    /// faits restent `Unported`.
    #[test]
    fn un_constructeur_avec_hutte_laisse_les_faits_non_portes() {
        let saved = Saved::with_hut(Job::Builder, [10, 64, -10], 1);
        assert_eq!(
            saved.hut_facts(WorldFacts::default(), None, "").job,
            JobFacts::Unported,
            "un métier hors composteur, scieur, crible et fondeur laisse Unported"
        );
    }

    /// **Le compteur d'actions traverse le compound.** Écrit sous le nom du
    /// Java, `actionsDone` (`AbstractJob.java:198`), il se relit à l'identique ;
    /// absent (citoyen d'avant ce ticket) ou illisible, il repart à zéro.
    #[test]
    fn le_compteur_d_actions_survit_a_un_aller_retour_dans_le_compound() {
        assert_eq!(
            KEY_ACTIONS_DONE, crate::jobs::nbt::TAG_ACTIONS_DONE,
            "le nom du tag est celui du Java, pas un second"
        );
        let mut saved = Saved::with_job(Job::Builder);
        saved.actions_done = 7;
        let data = to_compound(&saved);
        assert_eq!(
            data.get(&KEY_ACTIONS_DONE.into()),
            Some(&Tag::Int(7)),
            "le compteur s'écrit sous actionsDone"
        );
        assert_eq!(
            from_compound(&data).actions_done, 7,
            "le compteur relu du compound vaut ce qui a été écrit"
        );

        let old = Compound::from([(KEY_STATE.into(), Tag::String("IDLE".into()))]);
        assert_eq!(
            from_compound(&old).actions_done, 0,
            "sans la clé, un citoyen d'avant ce ticket repart à zéro"
        );
        let broken = Compound::from([(KEY_ACTIONS_DONE.into(), Tag::String("oui".into()))]);
        assert_eq!(
            from_compound(&broken).actions_done, 0,
            "une valeur illisible repart à zéro, sans refus"
        );
    }

    /// **L'aller-retour du compteur, mesuré sur deux passages réels.** Un
    /// constructeur en `COMPLETE_BUILD` incrémente le compteur à chaque
    /// passage (`completeBuild`, `ai/builder.rs:610`) : le premier passage
    /// le passe de 0 à 1 et le relit dans `Saved` ; le second repart de ce
    /// 1 — il rend 2, pas 1. Sans la recopie dans les faits
    /// (`hut_facts`) ou sans la relecture après le tick
    /// (`job_ai_reporting`), le second passage repartirait à zéro et
    /// rendrait 1 : c'est l'aller-retour qui est prouvé, pas la valeur 1.
    #[test]
    fn le_compteur_d_actions_vit_d_un_passage_a_l_autre() {
        let situation = worker();
        let mut saved = Saved::with_hut(Job::Builder, [0, 64, 0], 1);
        saved.advance(&situation, saved.job).expect("Idle -> Work est légal");
        saved
            .advance(&situation, saved.job)
            .expect("Work -> Working est légal");
        assert_eq!(saved.state, CitizenState::Working);
        let job = saved.job;

        for expected in [1u32, 2] {
            // Un nouveau bâtiment à achever : même état de départ, compteur
            // porté par Saved entre les deux passages.
            saved.worker = WorkerState::CompleteBuild;
            let mut ticked = false;
            for _ in 0..JOB_TICKRATE {
                let (step, _ai) = saved
                    .advance_with_facts(&situation, job, WorldFacts::default(), None, "")
                    .expect("légal");
                if step == Some(CitizenStep::JobAi) {
                    ticked = true;
                    break;
                }
            }
            assert!(ticked, "le passage de l'IA du métier a eu lieu");
            assert_eq!(
                saved.worker,
                WorkerState::Idle,
                "completeBuild rend l'IDLE : l'incrément a bien tiré"
            );
            assert_eq!(
                saved.actions_done, expected,
                "le compteur relu après le passage vaut {expected} — \
                 le second passage contient l'incrément du premier"
            );
        }
    }

    /// **Les onze niveaux du colon voyagent avec ses faits.** Un `Saved`
    /// dont l'Intelligence vaut 20 rend, après le passage unique du tick
    /// (`hut_facts`, `job_ai_reporting:785`), des faits dont le niveau
    /// d'Intelligence vaut 20 — les dix autres suivent la feuille ;
    /// et un `Saved::new()` rend 1, pas 0 : le niveau plancher de la
    /// feuille (`Skills::new`), pas le zéro « aucune feuille rapportée »
    /// du défaut de `WorkerFacts`. C'est le canal que les règles liront
    /// (`getCitizenSkillHandler().getLevel(skill)`,
    /// `AbstractEntityAICrafting.java:736`).
    #[test]
    fn les_niveaux_du_citoyen_voyagent_avec_ses_faits() {
        let mut saved = Saved::new();
        saved
            .skills
            .set(Skill::Intelligence, 20, 0.0)
            .expect("une expérience positive se pose sur la feuille");
        let facts = saved.hut_facts(WorldFacts::default(), None, "");
        assert_eq!(
            facts.worker.skill_levels[Skills::index(Skill::Intelligence)],
            20,
            "l'Intelligence 20 de la feuille arrive dans les faits"
        );
        for skill in Skill::ALL {
            assert_eq!(
                facts.worker.skill_levels[Skills::index(skill)],
                saved.skills.level(skill),
                "les onze niveaux suivent la feuille, {skill:?} compris"
            );
        }
        let neuf = Saved::new().hut_facts(WorldFacts::default(), None, "");
        assert_eq!(
            neuf.worker.skill_levels[Skills::index(Skill::Intelligence)],
            1,
            "un citoyen neuf rend le plancher de sa feuille, pas zéro"
        );
    }

    /// **Le niveau de la hutte voyage avec ses faits, sans toucher au plafond.**
    /// Une hutte de niveau 4 rend `building.level == 4` et garde le plafond
    /// d'équipement d'aujourd'hui — 4 pour un niveau 4 sous le plafond 5
    /// (`jobs::tool::max_equipment_level`). Au niveau maximal, le plafond
    /// sature à `u8::MAX` (« tout outil accepté ») pendant que le niveau
    /// reste 5 : la conversion n'est pas injective, le niveau ne se perd pas
    /// dans le plafond.
    #[test]
    fn le_niveau_de_la_hutte_voyage_avec_ses_faits() {
        let saved = Saved::with_hut(Job::Builder, [10, 64, -10], 4);
        let facts = saved.hut_facts(WorldFacts::default(), None, "");
        assert_eq!(
            facts.building.level, 4,
            "le niveau 4 de la hutte arrive dans les faits"
        );
        assert_eq!(
            facts.building.max_equipment_level, 4,
            "le plafond d'équipement d'une hutte de niveau 4, inchangé"
        );

        let saved = Saved::with_hut(Job::Builder, [10, 64, -10], 5);
        let facts = saved.hut_facts(WorldFacts::default(), None, "");
        assert_eq!(
            facts.building.level, 5,
            "au niveau maximal, le niveau reste 5, pas le plafond saturé"
        );
        assert_eq!(
            facts.building.max_equipment_level,
            u8::MAX,
            "le plafond saturé au niveau maximal, comme avant ce ticket"
        );
    }

    /// **Sans hutte rapportée, le niveau rendu est 0.** Un `Saved::new()`
    /// (aucune hutte, `hut_level == None`) ne devine pas une hutte de niveau
    /// 1 : `building.level` garde son défaut 0, et le plafond garde le sien.
    #[test]
    fn sans_hutte_le_niveau_rendu_est_zero() {
        let facts = Saved::new().hut_facts(WorldFacts::default(), None, "");
        assert_eq!(
            facts.building.level, 0,
            "aucune hutte rapportée : pas un niveau deviné"
        );
        assert_eq!(
            facts.building.max_equipment_level, 1,
            "le plafond par défaut, inchangé sans hutte"
        );
    }

    /// **La pause et le redémarrage demandé survivent au compound.** Posés par
    /// les deux règles (`set_paused`, `schedule_restart` — les sites de
    /// `CitizenData.java:830` et `:1265`), ils s'écrivent sous [`KEY_PAUSED`] et
    /// [`KEY_SHOULD_RESTART`] en octets et se relisent à l'identique ; un
    /// compound d'avant ces clés rend `false`/`false`, jamais un refus.
    #[test]
    fn la_pause_et_le_redemarrage_survivent_a_une_relecture_du_compound() {
        let mut saved = Saved::new();
        assert!(!saved.paused && !saved.should_restart, "neuf : ni pause ni restart");
        saved.set_paused(true);
        saved.schedule_restart();
        assert!(saved.paused && saved.should_restart, "les règles posent les champs");

        let data = to_compound(&saved);
        assert_eq!(data.get(&KEY_PAUSED.into()), Some(&Tag::Byte(1)));
        assert_eq!(data.get(&KEY_SHOULD_RESTART.into()), Some(&Tag::Byte(1)));
        let back = from_compound(&data);
        assert_eq!(back, saved, "même pause, même redémarrage demandé");
        assert!(back.paused && back.should_restart);

        saved.set_paused(false);
        let data = to_compound(&saved);
        assert_eq!(data.get(&KEY_PAUSED.into()), Some(&Tag::Byte(0)));
        let back = from_compound(&data);
        assert!(!back.paused, "lever la pause s'écrit aussi");
        assert!(back.should_restart, "lever la pause ne désarme pas le restart posé");

        // Un citoyen d'avant ces clés, ou des valeurs illisibles : faux, sans refus.
        let old = Compound::from([(KEY_STATE.into(), Tag::String("IDLE".into()))]);
        let back = from_compound(&old);
        assert!(!back.paused && !back.should_restart, "pas de clé, pas de pause");
        let broken = Compound::from([
            (KEY_PAUSED.into(), Tag::String("oui".into())),
            (KEY_SHOULD_RESTART.into(), Tag::String("oui".into())),
        ]);
        let back = from_compound(&broken);
        assert!(!back.paused && !back.should_restart, "illisible, faux");
    }

    /// **Les faits du tick portent la pause et le redémarrage, hutte ou non.**
    /// `hut_facts` les recopie dans `facts.worker` sans condition — ce sont des
    /// faits du citoyen (`isPaused`, `AbstractEntityAIBasic.java:1833`) — et ils
    /// écrasent ce que la scène d'entrée portait : un `Saved` non en pause rend
    /// `false` même sur des faits qui disaient le contraire.
    #[test]
    fn les_faits_renvoient_la_pause_et_le_redemarrage_du_citoyen() {
        let mut saved = Saved::new();
        saved.set_paused(true);
        saved.schedule_restart();
        let mut entered = WorldFacts::default();
        entered.worker.paused = false;
        entered.worker.should_restart = false;
        let facts = saved.hut_facts(entered, None, "");
        assert!(facts.worker.paused, "la pause du Saved arrive dans les faits");
        assert!(facts.worker.should_restart, "le restart demandé aussi");

        let mut entered = WorldFacts::default();
        entered.worker.paused = true;
        entered.worker.should_restart = true;
        let facts = Saved::new().hut_facts(entered, None, "");
        assert!(!facts.worker.paused, "un Saved non en pause rend faux, hutte ou non");
        assert!(!facts.worker.should_restart);
    }

    /// **En jeu : en pause, la table de base rend `PAUSED` au lieu de travailler.**
    /// Le compound dit `paused = true` (relu par [`from_compound`], comme après
    /// un rechargement) : la scène du passage porte le fait, et les passages
    /// suivants rendent [`WorkerState::Paused`] — par `afterDump`
    /// (`ai/worker.rs:2743`, `PAUSED` avant `IDLE`). Le même citoyen compound
    /// `paused = false` ne la rend jamais sur les mêmes passages. Le métier est
    /// le composteur, dont le profil est celui de la base (`..BASE`,
    /// `after_dump: None`, `ai/worker.rs:445-448`) : celui du constructeur force
    /// `PICK_UP` après chaque vidage (`:455`) et masquerait la branche `2743`.
    #[test]
    fn un_citoyen_en_pause_rend_paused_au_lieu_de_travailler() {
        let mut paused = Saved::with_hut(Job::Composter, [0, 64, 0], 1);
        paused.set_paused(true);
        let mut paused = from_compound(&to_compound(&paused));
        assert!(paused.paused, "le compound relu dit la pause");
        paused.worker = WorkerState::Idle;
        let mut seen_paused = Vec::new();
        for _ in 0..4 {
            seen_paused.push(paused.job_ai(paused.job));
            if paused.worker == WorkerState::Paused {
                break;
            }
        }
        assert!(
            seen_paused.contains(&JobAiStep::Ticked(WorkerState::Paused)),
            "en pause, la table de base rend PAUSED : {seen_paused:?}"
        );

        let mut awake = Saved::with_hut(Job::Composter, [0, 64, 0], 1);
        awake.set_paused(false);
        let mut awake = from_compound(&to_compound(&awake));
        assert!(!awake.paused, "le compound relu dit l'absence de pause");
        awake.worker = WorkerState::Idle;
        for _ in 0..4 {
            assert_ne!(
                awake.job_ai(awake.job),
                JobAiStep::Ticked(WorkerState::Paused),
                "sans pause, la table ne rend pas PAUSED"
            );
        }
    }

    /// **Le tick du hook ne perd pas la hutte.** `entity_tick` lit le `Saved`,
    /// tique, le réécrit sur l'entité : la hutte y est toujours, position et
    /// niveau — c'est elle que le tick suivant rendra à la scène.
    #[test]
    fn le_tick_du_hook_conserve_la_hutte_du_citoyen() {
        use mod_api::prelude::ModStateHost;

        let mut host = SanteHost::new(None);
        host.level.spawn(7, crate::citizen::KIND, Vec::new()).at = [12, 64, -3];
        assert!(enrol(&mut host, 7, crate::citizen::KIND));
        let mut saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("enrol a écrit l'état par défaut");
        saved.job = Some(Job::Builder);
        saved.hut_pos = Some([10, 64, -10]);
        saved.hut_level = Some(3);
        let _ = CITIZEN.set(host.attachments(), Holder::Entity(7), saved);
        let event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        entity_tick(&mut host, &event);
        let saved = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("l'état reste sur l'entité après le tick");
        assert_eq!(saved.hut_pos, Some([10, 64, -10]));
        assert_eq!(saved.hut_level, Some(3));
    }

    /// **L'état de l'IA du métier traverse un compound.** `to_compound` l'écrit
    /// sous [`KEY_WORKER`], `from_compound` le relit : sans cette clé, un
    /// rechargement de chunk rejouerait `INIT` et la reprise ne vaudrait que dans
    /// une session.
    #[test]
    fn l_etat_de_l_ia_du_metier_survit_a_une_relecture_du_compound() {
        let mut saved = Saved::with_job(Job::Builder);
        saved.worker = WorkerState::StartWorking;
        let data = to_compound(&saved);
        assert_eq!(
            data.get(&KEY_WORKER.into()),
            Some(&Tag::String("START_WORKING".into())),
            "le nom de Java, comme les deux états du citoyen"
        );
        assert_eq!(
            from_compound(&data).worker,
            WorkerState::StartWorking,
            "le rechargement reprend au lieu de rejouer INIT"
        );

        // Un citoyen d'avant la clé : la machine repart à son entrée.
        let old = Compound::from([(KEY_STATE.into(), Tag::String("IDLE".into()))]);
        assert_eq!(from_compound(&old).worker, WorkerState::Init);
    }

    /// **Le `delay` survit au passage.** Vingt ticks posés dans
    /// [`Saved::memory`] avant un passage du constructeur en `IDLE` sont
    /// décomptés par `waitingForSomething` (la cible 4 de `register_base`,
    /// `ai/worker.rs:2662`) : il reste `20 - ENTITY_AI_TICKRATE`, pas zéro —
    /// sans la recopie dans la scène, le compte repartait de zéro à chaque fois.
    #[test]
    fn le_delai_pose_avant_un_passage_est_decompte_au_passage_suivant() {
        let mut saved = Saved::with_hut(Job::Builder, [0, 64, 0], 1);
        saved.worker = WorkerState::Idle;
        saved.memory.delay = 20;

        assert_eq!(
            saved.job_ai(saved.job),
            JobAiStep::Ticked(WorkerState::Idle),
            "en attente, la table rend son état courant"
        );
        assert_eq!(
            saved.memory.delay,
            20 - ENTITY_AI_TICKRATE as i32,
            "`waitingForSomething` retire un tick d'IA (5) au délai recopié"
        );
        assert_ne!(saved.memory.delay, 0, "le délai survit, il n'est pas jeté");
    }

    /// **`walk_to` et `need` survivent à un passage qui ne conclut pas.** Posés
    /// avant le passage, ils se retrouvent identiques après : l'attente du
    /// `delay` arrête le tick avant toute règle qui les consommerait, et la
    /// mémoire est recopiée telle quelle de la scène vers [`Saved::memory`].
    #[test]
    fn walk_to_et_need_survivent_a_un_passage_qui_attend() {
        let mut saved = Saved::with_job(Job::Builder);
        saved.worker = WorkerState::Idle;
        saved.memory.delay = 20;
        saved.memory.walk_to = Some(crate::ai::Pos::new(3, 64, -7));
        saved.memory.need = Some(4);

        saved.job_ai(saved.job);

        assert_eq!(
            saved.memory.walk_to,
            Some(crate::ai::Pos::new(3, 64, -7)),
            "la destination posée avant le passage est celle d'après"
        );
        assert_eq!(
            saved.memory.need,
            Some(4),
            "le besoin en cours survit au passage"
        );
    }

    /// **La mémoire traverse un compound.** Tous les champs sauf `refusal`
    /// reviennent à l'identique : `refusal` posé avant l'écriture n'est jamais
    /// persisté et se relit à `None` ([`Saved::memory`]).
    #[test]
    fn la_memoire_survit_a_un_aller_retour_dans_le_compound() {
        let mut saved = Saved::with_job(Job::Builder);
        saved.memory = Memory {
            delay: 21,
            has_delayed: true,
            exception_timer: 2,
            slot_at: 3,
            dumped_items: 4,
            walk_to: Some(crate::ai::Pos::new(1, 2, 3)),
            need: Some(5),
            kept: 6,
            pickup_counter: 7,
            work_pos_index: 8,
            refusal: Some(crate::ai::worker::Refusal::Paused),
            picked: 9,
            limit_reached: true,
            work_from: Some(crate::ai::Pos::new(4, 5, 6)),
            ticks_to_complain: 10,
            target: Some(crate::ai::Pos::new(7, 8, 9)),
            block_to_mine: Some(crate::ai::Pos::new(10, 11, 12)),
        };
        let mut expected = saved.memory;
        expected.refusal = None;

        let data = to_compound(&saved);
        assert!(
            matches!(data.get(&KEY_MEMORY.into()), Some(Tag::Compound(_))),
            "la mémoire tient dans le sous-compound de {KEY_MEMORY}"
        );
        assert_eq!(
            from_compound(&data).memory,
            expected,
            "tout revient à l'identique, sauf le refus jamais persisté"
        );
    }

    /// **Un compound d'avant ce ticket.** Sans [`KEY_MEMORY`] — ou avec une
    /// valeur d'une autre forme — la mémoire repart à [`Memory::default()`],
    /// sans panique : c'est le citoyen d'avant le ticket.
    #[test]
    fn un_compound_sans_la_cle_memoire_rend_la_memoire_par_defaut() {
        let old = Compound::from([(KEY_STATE.into(), Tag::String("IDLE".into()))]);
        assert_eq!(from_compound(&old).memory, Memory::default());

        let broken = Compound::from([(KEY_MEMORY.into(), Tag::Int(3))]);
        assert_eq!(
            from_compound(&broken).memory,
            Memory::default(),
            "illisible, la mémoire repart au défaut, jamais un refus"
        );
    }

    /// **Le refus posé pendant un passage ne survit pas.** Un ouvrier non
    /// embauché est refusé par `initSafetyChecks` (`Refusal::NotHired`) :
    /// l'appelant le reçoit par [`Outcome::refusal`], mais [`Saved::memory`] ne
    /// le garde pas — le passage suivant ne doit pas faire remonter un refus
    /// qui n'existe plus.
    #[test]
    fn un_refus_pose_pendant_un_passage_ne_reste_pas_dans_la_memoire() {
        let mut saved = Saved::with_job(Job::Builder);
        saved.worker = WorkerState::Idle;
        let mut facts = WorldFacts::default();
        facts.worker.hired = false;

        let outcome = saved
            .job_ai_reporting(saved.job, facts, &Situation::default(), None, "")
            .1
            .expect("le passage a tiqué");
        assert_eq!(
            outcome.refusal,
            Some(crate::ai::worker::Refusal::NotHired),
            "le refus est rendu à l'appelant de ce passage"
        );
        assert_eq!(
            saved.memory.refusal, None,
            "mais il n'est pas recopié dans la mémoire persistée"
        );
    }

    /// **Un métier sans table ne touche pas la mémoire.** `JobAi::at` rend
    /// `Err(Unported)` : le métier n'a pas tiqué, la mémoire n'est ni lue ni
    /// écrite.
    #[test]
    fn un_metier_sans_table_ne_touche_pas_la_memoire() {
        let mut saved = Saved::with_job(Job::Placeholder);
        saved.memory.delay = 20;
        saved.memory.walk_to = Some(crate::ai::Pos::new(1, 64, 1));
        saved.memory.need = Some(3);
        let before = saved.memory;

        assert_eq!(
            saved.job_ai(saved.job),
            JobAiStep::Unported(Job::Placeholder)
        );
        assert_eq!(saved.memory, before, "aucune recopie sans tick");
    }

    /// L'index, dans la table de `job`, de la cible cadencée de la table de
    /// base (`updateVisualState`, taux 20, `ai/worker.rs`) — celle dont ces
    /// tests suivent le compteur.
    fn index_update_visual_state(job: Job) -> usize {
        JobAi::for_job(job)
            .expect("le métier a une table")
            .machine()
            .transitions()
            .iter()
            .position(|transition| transition.rule == "updateVisualState")
            .expect("la table de base contient updateVisualState")
    }

    /// **Une cible cadencée ne se rejoue pas au passage suivant.** La table
    /// est reconstruite à chaque passage, mais son compteur
    /// (`ticksToUpdate`) est persisté ([`Saved::delays`]) : la cible de taux
    /// 20 tire au premier passage (`waitingForSomething` arrête chaque
    /// passage, `delay > 0`), descend ensuite de 5 (le `ENTITY_AI_TICKRATE`
    /// de la machine) par passage, et ne tire à nouveau qu'à échéance —
    /// 20, 15, 10, 5, 20 — au lieu de repartir de son compte plein à chaque
    /// reconstruction.
    #[test]
    fn une_cible_cadencee_ne_se_rejoue_pas_au_passage_suivant() {
        let index = index_update_visual_state(Job::Builder);
        let table = JobAi::for_job(Job::Builder).expect("le constructeur a une table");
        assert_eq!(
            table.machine().transitions()[index].tick_rate, 20,
            "la cible suivie est bien celle de AbstractEntityAIBasic.java:211"
        );
        let mut saved = Saved::with_hut(Job::Builder, [0, 64, 0], 1);
        saved.worker = WorkerState::Idle;
        saved.memory.delay = 100;

        let mut seen = Vec::new();
        for _ in 0..5 {
            assert_eq!(
                saved.job_ai(saved.job),
                JobAiStep::Ticked(WorkerState::Idle),
                "waitingForSomething arrête chaque passage"
            );
            seen.push(saved.delays.as_slice()[index]);
        }
        assert_eq!(
            seen,
            vec![20, 15, 10, 5, 20],
            "tir au 1er passage, descente sans rejouer, nouveau tir à échéance"
        );
    }

    /// **Les compteurs de transition survivent à un aller-retour dans le
    /// compound.** `to_compound` les écrit sous [`KEY_TRANSITION_DELAYS`]
    /// (un `IntArray` par transition), `from_compound` les relit à
    /// l'identique.
    #[test]
    fn les_compteurs_de_transition_survivent_a_un_aller_retour_dans_le_compound() {
        let mut saved = Saved::with_job(Job::Builder);
        let values: Vec<i32> = (0..23).map(|i| i * 3 - 5).collect();
        saved.delays =
            TransitionDelays::from_slice(&values).expect("23 compteurs tiennent dans la borne");
        assert_eq!(saved.delays.as_slice(), values.as_slice());

        let data = to_compound(&saved);
        assert_eq!(
            data.get(&KEY_TRANSITION_DELAYS.into()),
            Some(&Tag::IntArray(values.clone())),
            "un IntArray, comme les positions"
        );
        let back = from_compound(&data);
        assert_eq!(back.delays, saved.delays, "les compteurs reviennent à l'identique");
        assert_eq!(back.delays.as_slice(), values.as_slice());
    }

    /// **Un compound d'avant ce ticket.** Sans [`KEY_TRANSITION_DELAYS`] — ou
    /// avec une valeur d'une autre forme — les compteurs repartent vides
    /// (donc à zéro une fois la table reconstruite), sans panique, et le
    /// passage suivant tique normalement : la cible cadencée tire depuis
    /// zéro, comme avant ce ticket.
    #[test]
    fn un_compound_sans_les_compteurs_rend_des_compteurs_vides_et_tique() {
        let old = Compound::from([(KEY_STATE.into(), Tag::String("IDLE".into()))]);
        let mut saved = from_compound(&old);
        assert_eq!(saved.delays, TransitionDelays::default());
        assert!(saved.delays.is_empty(), "aucun compteur porté : repartir de zéro");

        let broken = Compound::from([(KEY_TRANSITION_DELAYS.into(), Tag::Int(3))]);
        assert_eq!(
            from_compound(&broken).delays,
            TransitionDelays::default(),
            "illisible, les compteurs repartent vides, jamais un refus"
        );

        let index = index_update_visual_state(Job::Builder);
        saved.job = Some(Job::Builder);
        saved.hut_pos = Some([0, 64, 0]);
        saved.hut_level = Some(1);
        saved.worker = WorkerState::Idle;
        saved.memory.delay = 100;
        assert_eq!(
            saved.job_ai(saved.job),
            JobAiStep::Ticked(WorkerState::Idle),
            "le passage tique malgré l'absence de la clé"
        );
        assert_eq!(
            saved.delays.as_slice()[index], 20,
            "depuis zéro, la cible à 20 tire au premier passage"
        );
    }

    /// **Un changement de métier ignore les compteurs d'une autre table.**
    /// Les compteurs sont indexés par transition : ceux du constructeur
    /// (23) ont une autre longueur que la table du composteur (20) — ils
    /// sont ignorés entiers, jamais appliqués en préfixe, sans panique. La
    /// cible cadencée du composteur repart donc de zéro (20 après le
    /// passage), pas de 15 décompté à 10.
    #[test]
    fn un_changement_de_metier_ignore_les_compteurs_d_une_autre_table() {
        let index_builder = index_update_visual_state(Job::Builder);
        let index_composter = index_update_visual_state(Job::Composter);
        let mut saved = Saved::with_hut(Job::Builder, [0, 64, 0], 1);
        saved.worker = WorkerState::Idle;
        saved.memory.delay = 100;
        saved.job_ai(saved.job);
        saved.job_ai(saved.job);
        assert_eq!(saved.delays.len(), 23, "la table du constructeur : 14 + 9");
        assert_eq!(
            saved.delays.as_slice()[index_builder], 15,
            "le compteur descendu par deux passages"
        );

        assert_eq!(
            saved.job_ai(Some(Job::Composter)),
            JobAiStep::Ticked(WorkerState::Idle),
            "le nouveau métier tique, sans panique sur la longueur"
        );
        assert_eq!(saved.delays.len(), 20, "la table du composteur : 14 + 6");
        assert_eq!(
            saved.delays.as_slice()[index_composter], 20,
            "ignorés entiers : la cible repart de zéro, pas du préfixe 15"
        );
    }

    /// **Le chemin branché jusqu'à l'IA du métier.** Un citoyen `WORKING` et
    /// `Builder` : aux passages de [`JOB_TICKRATE`], `JobAi::tick` fait sortir
    /// `Saved::worker` de son état d'entrée — et pas avant le premier passage.
    #[test]
    fn un_citoyen_en_working_fait_avancer_l_ia_de_son_metier() {
        let situation = worker();
        let mut saved = Saved::with_hut(Job::Builder, [0, 64, 0], 1);
        let job = saved.job;

        // `:65` puis `:81-90` : la décision, puis `WORK -> WORKING`.
        saved.advance(&situation, job).expect("Idle -> Work est légal");
        saved.advance(&situation, job).expect("Work -> Working est légal");
        assert_eq!(saved.state, CitizenState::Working);
        assert_eq!(
            saved.worker,
            WorkerState::Init,
            "le premier tick d'un citoyen ne tique pas l'IA du métier"
        );

        // Cinq visites de `WORKING` (`:92-104`), soit une passe d'IA.
        let mut job_steps = 0;
        for _ in 0..JOB_TICKRATE {
            if let Some(CitizenStep::JobAi) = saved.advance(&situation, job).expect("légal") {
                job_steps += 1;
            }
        }
        assert_eq!(job_steps, 1, "une passe d'IA par JOB_TICKRATE visites");
        assert_ne!(
            saved.worker,
            WorkerState::Init,
            "la table du métier a tiqué et son état est remis dans Saved"
        );
        assert_eq!(
            saved.worker,
            WorkerState::Idle,
            "`initSafetyChecks` sort de INIT quand l'ouvrier est embauché (ai/worker.rs:1012-1024)"
        );
    }

    /// **La reprise, mesurée sur deux passages réels.** Le premier passage de l'IA
    /// du constructeur part d'`INIT` et s'arrête en `IDLE` ; le second reprend à cet
    /// `IDLE` sauvegardé et va jusqu'à `START_WORKING`. Sans [`JobAi::at`], il
    /// rejouerait `initSafetyChecks` et resterait en `IDLE`.
    #[test]
    fn le_second_passage_de_l_ia_reprend_a_l_etat_sauve() {
        let situation = worker();
        let mut saved = Saved::with_hut(Job::Builder, [0, 64, 0], 1);
        let job = saved.job;

        saved.advance(&situation, job).expect("Idle -> Work est légal");
        saved.advance(&situation, job).expect("Work -> Working est légal");
        assert_eq!(saved.state, CitizenState::Working);

        let first = next_ai_pass(&mut saved, &situation).expect("premier passage");
        assert_eq!(
            first.fired.map(|fired| (fired.from, fired.to)),
            Some((WorkerState::Init, WorkerState::Idle)),
            "le premier passage part bien d'INIT"
        );
        assert_eq!(first.state, WorkerState::Idle);
        assert_eq!(saved.worker, WorkerState::Idle, "l'état est sauvegardé");

        let second = next_ai_pass(&mut saved, &situation).expect("second passage");
        let fired = second.fired.expect("le second passage tique une transition");
        assert_ne!(
            (fired.from, fired.to),
            (WorkerState::Init, WorkerState::StartWorking),
            "la table n'est pas repartie d'INIT"
        );
        assert_eq!(
            (fired.from, fired.to),
            (WorkerState::Idle, WorkerState::StartWorking),
            "elle reprend à l'IDLE sauvegardé (ai/builder.rs:381-387)"
        );
        assert_ne!(second.state, first.state, "le second passage avance d'un état");
        assert_eq!(second.state, WorkerState::StartWorking);
        assert_eq!(saved.worker, WorkerState::StartWorking);
    }

    /// Fait avancer `saved` jusqu'au prochain passage réel de l'IA du métier et rend
    /// son [`Outcome`] — la cadence visitée est celle de [`Saved::advance`].
    fn next_ai_pass(saved: &mut Saved, situation: &Situation) -> Option<Outcome> {
        let job = saved.job;
        for _ in 0..JOB_TICKRATE {
            let (step, ai) = saved.advance_reporting(situation, job).expect("légal");
            if step == Some(CitizenStep::JobAi) {
                return Some(ai.expect("un passage de l'IA du métier tique"));
            }
        }
        None
    }

    /// **Un métier sans table.** `Job::Placeholder` n'a pas d'IA dans ce port
    /// (le seul métier sans table depuis que Druid et Cavalry sont câblés) :
    /// `JobAi::for_job` tombe sur `other => Err(Unported)`
    /// (`src/ai/worker.rs:891`). Le refus est marqué au premier passage, et le
    /// suivant ne reconstruit plus rien.
    #[test]
    fn un_metier_sans_table_est_marque_une_fois_et_plus_reconstruit() {
        assert_eq!(
            JobAi::for_job(Job::Placeholder).err(),
            Some(Unported { job: Job::Placeholder }),
            "précondition : Placeholder n'a toujours pas de table en propre \
             (`ai/worker.rs:891`) ; s'il en gagne une, choisir un métier \
             réellement sans table au lieu de réécrire cette attente"
        );
        let mut saved = Saved::with_job(Job::Placeholder);
        let job = saved.job;

        assert_eq!(saved.job_ai(job), JobAiStep::Unported(Job::Placeholder));
        assert_eq!(saved.unported, Some(Job::Placeholder));
        assert_eq!(
            saved.worker,
            WorkerState::Init,
            "un marquage n'est pas un tick : aucun état n'a été atteint"
        );

        assert_eq!(
            saved.job_ai(job),
            JobAiStep::AlreadyUnported(Job::Placeholder),
            "le second passage ne reconstruit rien"
        );
        assert_eq!(saved.worker, WorkerState::Init);
    }

    /// **Les trois métiers agricoles tiquent au lieu d'être marqués.** Même point
    /// d'appel que Java (`CitizenAI.java:92-104`) : `Saved::job_ai` construit
    /// `JobAi::for_job`, qui rend maintenant `Ok` (`crate::ai_work_08`), tique une
    /// passe sur la scène des défauts et écrit [`Saved::worker`].
    fn un_metier_agricole_tique(job: Job) {
        let mut saved = Saved::with_job(job);
        let step = saved.job_ai(saved.job);
        assert!(
            matches!(step, JobAiStep::Ticked(_)),
            "{job:?} doit tiquer, pas être marqué : {step:?}"
        );
        assert_eq!(saved.unported, None, "{job:?} a une table");
        assert_ne!(
            saved.worker,
            WorkerState::Init,
            "la table du métier a tiqué et son état est remis dans Saved"
        );
    }

    #[test]
    fn un_fermier_tique_son_ia() {
        un_metier_agricole_tique(Job::Farmer);
    }

    #[test]
    fn un_pecheur_tique_son_ia() {
        un_metier_agricole_tique(Job::Fisherman);
    }

    #[test]
    fn un_fleuriste_tique_son_ia() {
        un_metier_agricole_tique(Job::Florist);
    }

    /// **Les trois métiers de `ai_work_11` tiquent au lieu d'être marqués.** Même
    /// point d'appel que Java (`CitizenAI.java:92-104`) : `Saved::job_ai` construit
    /// `JobAi::for_job`, qui rend maintenant `Ok` (`crate::ai_work_11`), tique une
    /// passe sur la scène des défauts et écrit [`Saved::worker`].
    fn un_metier_de_trade_tique(job: Job) {
        let mut saved = Saved::with_job(job);
        let step = saved.job_ai(saved.job);
        assert!(
            matches!(step, JobAiStep::Ticked(_)),
            "{job:?} doit tiquer, pas être marqué : {step:?}"
        );
        assert_eq!(saved.unported, None, "{job:?} a une table");
        assert_ne!(
            saved.worker,
            WorkerState::Init,
            "la table du métier a tiqué et son état est remis dans Saved"
        );
        assert_eq!(
            saved.worker,
            WorkerState::StartWorking,
            "{job:?} sort de IDLE pour START_WORKING au premier tick"
        );
    }

    #[test]
    fn un_eleveur_de_porcs_tique_son_ia() {
        un_metier_de_trade_tique(Job::SwineHerder);
    }

    #[test]
    fn un_cuisinier_tique_son_ia() {
        un_metier_de_trade_tique(Job::Cook);
    }

    #[test]
    fn un_livreur_tique_son_ia() {
        un_metier_de_trade_tique(Job::Deliveryman);
    }

    /// **Les trois métiers de `ai_work_01` tiquent au lieu d'être marqués.** Même
    /// point d'appel que Java (`CitizenAI.java:92-104`) : `Saved::job_ai` construit
    /// `JobAi::for_job`, qui rend maintenant `Ok` (`crate::ai_work_01`), tique une
    /// passe sur la scène des défauts et écrit [`Saved::worker`].
    fn un_metier_d_atelier_tique(job: Job) {
        let mut saved = Saved::with_job(job);
        let step = saved.job_ai(saved.job);
        assert!(
            matches!(step, JobAiStep::Ticked(_)),
            "{job:?} doit tiquer, pas être marqué : {step:?}"
        );
        assert_eq!(saved.unported, None, "{job:?} a une table");
        assert_ne!(
            saved.worker,
            WorkerState::Init,
            "la table du métier a tiqué et son état est remis dans Saved"
        );
    }

    #[test]
    fn un_alchimiste_tique_son_ia() {
        un_metier_d_atelier_tique(Job::Alchemist);
    }

    #[test]
    fn un_boulanger_tique_son_ia() {
        un_metier_d_atelier_tique(Job::Baker);
    }

    #[test]
    fn un_forgeron_tique_son_ia() {
        un_metier_d_atelier_tique(Job::Blacksmith);
    }

    /// **Les trois métiers de `ai_work_02` tiquent au lieu d'être marqués.** Même
    /// point d'appel que Java (`CitizenAI.java:92-104`) : `Saved::job_ai` construit
    /// `JobAi::for_job`, qui rend maintenant `Ok` (`crate::ai_work_02`), tique une
    /// passe sur la scène du module et écrit [`Saved::worker`].
    fn un_metier_de_smelter_tique(job: Job) {
        let mut saved = Saved::with_job(job);
        let step = saved.job_ai(saved.job);
        assert!(
            matches!(step, JobAiStep::Ticked(_)),
            "{job:?} doit tiquer, pas être marqué : {step:?}"
        );
        assert_eq!(saved.unported, None, "{job:?} a une table");
        assert_ne!(
            saved.worker,
            WorkerState::Init,
            "la table du métier a tiqué et son état est remis dans Saved"
        );
    }

    #[test]
    fn un_chef_tique_son_ia() {
        un_metier_de_smelter_tique(Job::Chef);
    }

    #[test]
    fn un_teinturier_tique_son_ia() {
        un_metier_de_smelter_tique(Job::Dyer);
    }

    #[test]
    fn un_concasseur_tique_son_ia() {
        un_metier_de_smelter_tique(Job::Crusher);
    }

    /// **Une scène à 5.0 crédite la primaire, et le compound la relit.** Le test
    /// pilote la valeur de la scène directement (`JobAi::tick` ne la remplit pas
    /// encore) : `credit_scene_experience` est le point où le tick la rend à la
    /// feuille. Le brut est `5.0` ; ce qui s'écrit sur la primaire est le
    /// `localXp` de `xp_grant` — sans hutte le terme de bâtiment vaut 1, et
    /// l'Intelligence au plancher de [`Skills::new()`] (niveau 1) ajoute son
    /// pourcent : `5.0 × 1.01 = 5.05`. C'est le montant que Java écrirait avec
    /// ces mêmes faits, pas un arrondi du test.
    #[test]
    fn une_scene_a_cinq_credite_la_primaire_et_survit_au_compound() {
        let primary = crate::jobs::kinds::skills_of(Job::Builder)
            .expect("un métier embauché")
            .0;
        let mut saved = Saved::with_job(Job::Builder);
        saved.credit_scene_experience(Some(Job::Builder), 5.0, &worker());
        let gained = saved.skills.experience(primary);
        assert!(
            (gained - 5.05).abs() < 1e-9,
            "la primaire reçoit le localXp du brut 5.0 (intelligence 1) : {gained}"
        );

        let back = from_compound(&to_compound(&saved));
        assert_eq!(back.skills, saved.skills, "les compétences survivent");
        assert!(
            (back.skills.experience(primary) - 5.05).abs() < 1e-9,
            "l'expérience relue est celle créditée"
        );
    }

    /// **Une scène à 0.0 n'écrit rien.** Les onze expériences restent à zéro —
    /// et les niveaux au plancher de [`Skills::new()`].
    #[test]
    fn une_scene_a_zero_ne_credite_rien() {
        let mut saved = Saved::with_job(Job::Builder);
        saved.credit_scene_experience(Some(Job::Builder), 0.0, &worker());
        assert_eq!(saved.skills, Skills::new());
        assert!(
            Skill::ALL.iter().all(|skill| saved.skills.experience(*skill) == 0.0),
            "aucune expérience portée"
        );
    }

    /// **Une saturation nulle ferme la porte de `xp_grant`.** Le refus est avalé
    /// par le tick (`credit_scene_experience` ne rend rien) : aucun niveau, aucune
    /// expérience, aucune erreur remontée.
    #[test]
    fn une_saturation_nulle_ne_credite_rien() {
        let mut situation = worker();
        situation.needs.saturation = 0.0;
        let mut saved = Saved::with_job(Job::Builder);
        saved.credit_scene_experience(Some(Job::Builder), 5.0, &situation);
        assert_eq!(saved.skills, Skills::new(), "la porte de saturation a tenu");
    }

    /// **Un citoyen sans métier ne crédite rien** — ni panique, ni écriture.
    #[test]
    fn un_citoyen_sans_metier_ne_credite_rien() {
        let mut saved = Saved::new();
        saved.credit_scene_experience(None, 5.0, &worker());
        assert_eq!(saved.skills, Skills::new());
    }

    /// **Compétences absentes ou illisibles : le plancher, jamais un refus.** La
    /// clé absente est le compound d'avant ce ticket ; une valeur qui n'est pas
    /// un sous-compound est une sauvegarde abîmée — même relecture.
    #[test]
    fn les_competences_absentes_ou_illisibles_repartent_a_neuf() {
        assert_eq!(
            from_compound(&Compound::default()).skills,
            Skills::new(),
            "pas de clé, feuille neuve"
        );
        let broken = Compound::from([(KEY_SKILLS.into(), Tag::Int(3))]);
        assert_eq!(
            from_compound(&broken).skills,
            Skills::new(),
            "une étiquette illisible ne refuse pas le citoyen"
        );
    }

    /// **Le guérisseur voit le joueur blessé de sa hutte et le soigne.**
    /// La lecture des joueurs près de la hutte (`injured_players_near`,
    /// `EntityAIWorkHealer.java:217-220`) était livrée sans jamais être
    /// compilée ni testée (T-0354) : ce test la prouve bout en bout, maillon
    /// par maillon, sans réinjection manuelle de la liste :
    ///
    /// 1. le passage du citoyen guérisseur, par le chemin du hook, relève
    ///    les joueurs en ligne sur l'hôte — compté sur le double, donc
    ///    couper le bloc de relevé `citizen.rs` fait échouer l'assertion
    ///    (delta de lectures dedans le passage) ;
    /// 2. un `JobAi` du guérisseur gardée en vie reçoit la liste relevée par
    ///    `set_service_players` et la tique jusqu'à l'effet
    ///    (`JobAi::tick_service`, la branche de tick de production) —
    ///    couper son application à la scène (`scene_with_players`,
    ///    `worker.rs`) laisse les faits vides et aucun soin ne sort.
    ///
    /// Le passage seul ne peut pas montrer l'effet : il reconstruit la
    /// table (`JobAi::at`, la machine de service repart à `IDLE`) et ne
    /// la tique qu'une fois. La table gardée en vie rejoue ce que Java
    /// garde sur l'entité d'IA entre les ticks.
    #[test]
    fn le_guerisseur_soigne_le_joueur_blesse_pres_de_sa_hutte() {
        // Les variables de la fixture : c'est à elles, jamais à des
        // littéraux recopiés, que l'attendu se lie — santé lue sur l'hôte,
        // santé maximale rendue par le double, niveau de la hutte.
        let hut_level: u8 = 2;
        let health: f32 = 4.0;
        let max_health: f32 = 20.0;
        let hut = crate::ai::Pos::new(10, 64, -10);
        let player_at = crate::ai::Pos::new(12, 64, -8);
        let mut host = SanteHost::new(Some(health));
        host.max_health = max_health;
        host.join(1_337);
        host.level
            .spawn(crate::harness::PLAYER_ENTITY, "minecraft:player", Vec::new()).at =
            [player_at.x, player_at.y, player_at.z];

        // Le passage du citoyen guérisseur, par le chemin du hook : il
        // relève les joueurs en ligne sur l'hôte et les tend à sa table.
        // Le compteur du double rend le relevé observable : sans lui,
        // couper le bloc du hand-in ne changerait rien au reste du test.
        let mut saved =
            Saved::with_hut(Job::Healer, [hut.x, hut.y, hut.z], i32::from(hut_level));
        let reads_before = host.online_players_reads();
        passage_ia(&mut saved, Some(&mut host), "minecraft:overworld");
        assert_eq!(
            host.online_players_reads() - reads_before,
            1,
            "le passage du guérisseur relève les joueurs en ligne sur l'hôte \
             exactement une fois (`injured_players_near`, hand-in \
             `set_service_players`)"
        );

        // La liste relevée sur l'hôte : le joueur joint, à sa position,
        // à la santé rendue par le double.
        let players = injured_players_near(&host, "minecraft:overworld", hut);
        assert_eq!(
            players,
            vec![crate::ai_work_12::InjuredPlayer {
                id: crate::harness::PLAYER_ENTITY,
                at: player_at,
                health: f64::from(health),
                max_health: f64::from(max_health),
            }],
            "le joueur en ligne près de la hutte, lisible et blessé, entre dans la liste"
        );

        // La décision, sur le `JobAi` gardé en vie après le hand-in :
        // hutte au niveau de la fixture au pied du guérisseur, joueurs
        // relevés ci-dessus. C'est la branche de tick de production qui
        // applique la liste à la scène, puis tique la machine.
        let mut world = WorldFacts::new();
        world.worker.at = hut;
        world.worker.hired = true;
        world.building.position = hut;
        world.building.exists = true;
        world.building.level = hut_level;
        let mut ai = JobAi::for_job(Job::Healer).expect("le guérisseur est porté");
        ai.set_service_players(players);
        let mut scene = ai.scene(world);
        let mut healed = None;
        for _ in 0..500 {
            let outcome = ai
                .tick_service(&mut scene)
                .expect("le guérisseur est un métier de service");
            // `at_target` : fait de fixture, dit comme tel. La production
            // ne le pose jamais (`scene_from` ne le touche pas ; Java le
            // mesure par `walkToUnSafePos(player.blockPosition())`,
            // `curePlayer:458`) — la mesure d'arrivée au chevet est un
            // ticket de suivi, pas un maillon de cette chaîne. Sans lui,
            // `cure_player` refuse `NotAtPatient`.
            if let Some(kept) = ai.service_scene_mut() {
                if let crate::ai_work_12::ServiceJob::Healer(facts) = &mut kept.job {
                    facts.at_target = true;
                }
            }
            if let Some(effect) = outcome.effects.iter().find(|effect| {
                matches!(effect, crate::ai_work_12::Effect::HealedPlayer { .. })
            }) {
                healed = Some(effect.clone());
                break;
            }
        }
        assert_eq!(
            healed,
            Some(crate::ai_work_12::Effect::HealedPlayer {
                player: crate::harness::PLAYER_ENTITY,
                // `heal(max - health - 5 - niveau)` (`:463`), chaque terme
                // lié à sa variable de fixture : santé maximale et santé
                // lues sur l'hôte, marge `PLAYER_HEAL_MARGIN`, niveau de
                // hutte posé ci-dessus.
                amount: f64::from(max_health) - f64::from(health)
                    - crate::ai_work_12::healer::PLAYER_HEAL_MARGIN
                    - f64::from(hut_level),
                xp: crate::ai_work_12::healer::XP_PER_PLAYER_HEAL,
            }),
            "le joueur blessé relevé près de la hutte est soigné du montant de Java"
        );
    }

    /// **Sans joueur en ligne autour de la hutte, aucun soin de joueur.**
    /// La branche vide de `injured_players_near` : la liste est vide, le
    /// passage du guérisseur relève quand même les joueurs en ligne
    /// (compté sur le double, comme dans le test du soin), et la machine
    /// de service gardée en vie après le hand-in de la liste vide ne rend
    /// jamais `HealedPlayer`. Le refus observé est `NoPatient`
    /// (`healer.rs:233`, `decide` sans personne à soigner) — pas
    /// `NoPlayerToHeal`, qui n'arrive que si `CurePlayer` est atteint
    /// sans joueur désigné, ce que la garde de `decide` empêche.
    /// `at_target` n'est pas posé ici : `decide` refuse avant
    /// `CurePlayer`, le fait d'arrivée n'intervient pas.
    #[test]
    fn sans_joueur_en_ligne_autour_de_la_hutte_aucun_soin_de_joueur() {
        let hut_level: u8 = 2;
        let hut = crate::ai::Pos::new(10, 64, -10);
        let mut host = SanteHost::new(Some(4.0));
        // Un corps « joueur » traîne près de la hutte, mais personne n'a
        // rejoint : `level_online_players` est vide, rien n'est relevé.
        host.level
            .spawn(crate::harness::PLAYER_ENTITY, "minecraft:player", Vec::new()).at =
            [12, 64, -8];

        let mut saved =
            Saved::with_hut(Job::Healer, [hut.x, hut.y, hut.z], i32::from(hut_level));
        let reads_before = host.online_players_reads();
        passage_ia(&mut saved, Some(&mut host), "minecraft:overworld");
        assert_eq!(
            host.online_players_reads() - reads_before,
            1,
            "le passage du guérisseur relève les joueurs en ligne sur l'hôte \
             exactement une fois, même quand la liste est vide"
        );

        let players = injured_players_near(&host, "minecraft:overworld", hut);
        assert!(
            players.is_empty(),
            "aucun joueur en ligne : la liste relevée est vide"
        );

        let mut world = WorldFacts::new();
        world.worker.at = hut;
        world.worker.hired = true;
        world.building.position = hut;
        world.building.exists = true;
        world.building.level = hut_level;
        let mut ai = JobAi::for_job(Job::Healer).expect("le guérisseur est porté");
        ai.set_service_players(players);
        let mut scene = ai.scene(world);
        let mut refused_without_patient = false;
        for _ in 0..100 {
            let outcome = ai
                .tick_service(&mut scene)
                .expect("le guérisseur est un métier de service");
            assert!(
                !outcome.effects.iter().any(|effect| matches!(
                    effect,
                    crate::ai_work_12::Effect::HealedPlayer { .. }
                )),
                "liste vide : aucun joueur n'est soigné"
            );
            if outcome.why_not() == Some(crate::ai_work_12::ServiceRefusal::NoPatient) {
                refused_without_patient = true;
            }
        }
        assert!(
            refused_without_patient,
            "`decide` (`EntityAIWorkHealer.java:233`) refuse faute de patient"
        );
    }

    /// **Le `HealedPlayer` drainé de la table est joué sur l'hôte, au montant
    /// de l'effet.** Le pendant exécuteur du test de T-0360 ci-dessus : la
    /// même fixture (santé et santé maximale lues sur le double, hutte au
    /// niveau `hut_level`) laisse la table émettre son `HealedPlayer` ;
    /// drainé par `take_service_heals` comme le fait le site de production
    /// (`job_ai_reporting`, après le tick), il est passé à `heal_players` —
    /// et le double enregistre l'entité soignée et le montant, liés aux
    /// variables de la fixture (`max - health - marge - niveau`, `:463`),
    /// jamais recopiés en constante. `at_target` reste un fait de fixture :
    /// la production ne le mesure pas encore (suivi au rapport du ticket).
    #[test]
    fn le_guerisseur_rend_les_points_de_vie_au_joueur_blesse() {
        let hut_level: u8 = 2;
        let health: f32 = 4.0;
        let max_health: f32 = 20.0;
        let hut = crate::ai::Pos::new(10, 64, -10);
        let player_at = crate::ai::Pos::new(12, 64, -8);
        let mut host = SanteHost::new(Some(health));
        host.max_health = max_health;
        host.join(1_337);
        host.level
            .spawn(crate::harness::PLAYER_ENTITY, "minecraft:player", Vec::new()).at =
            [player_at.x, player_at.y, player_at.z];

        let players = injured_players_near(&host, "minecraft:overworld", hut);
        assert_eq!(
            players,
            vec![crate::ai_work_12::InjuredPlayer {
                id: crate::harness::PLAYER_ENTITY,
                at: player_at,
                health: f64::from(health),
                max_health: f64::from(max_health),
            }],
            "le joueur relevé près de la hutte porte l'id que l'effet rendra"
        );

        let mut world = WorldFacts::new();
        world.worker.at = hut;
        world.worker.hired = true;
        world.building.position = hut;
        world.building.exists = true;
        world.building.level = hut_level;
        let mut ai = JobAi::for_job(Job::Healer).expect("le guérisseur est porté");
        ai.set_service_players(players);
        let mut scene = ai.scene(world);
        let expected_amount = f64::from(max_health) - f64::from(health)
            - crate::ai_work_12::healer::PLAYER_HEAL_MARGIN
            - f64::from(hut_level);
        let mut heals = Vec::new();
        for _ in 0..500 {
            ai.tick_service(&mut scene)
                .expect("le guérisseur est un métier de service");
            if let Some(kept) = ai.service_scene_mut() {
                if let crate::ai_work_12::ServiceJob::Healer(facts) = &mut kept.job {
                    facts.at_target = true;
                }
            }
            heals = ai.take_service_heals();
            if !heals.is_empty() {
                break;
            }
        }
        assert_eq!(
            heals,
            vec![(crate::harness::PLAYER_ENTITY, expected_amount)],
            "le payload drainé est celui de l'effet `HealedPlayer` émis par la table"
        );

        heal_players(&mut host, &heals);
        assert_eq!(
            host.healed,
            vec![(crate::harness::PLAYER_ENTITY, expected_amount as f32)],
            "le joueur désigné reçoit le montant de l'effet, une fois"
        );
        assert!(
            ai.take_service_heals().is_empty(),
            "le drain a vidé la table : rejouer ne soigne pas une seconde fois"
        );
    }

    /// **Entité introuvable : ni panique ni soin.** Le payload désigne un id
    /// absent du faux monde (`host.entity` rend `None`) — un joueur parti
    /// entre la décision du tick et son exécution : `heal_players` passe le
    /// payload sous silence et le double n'enregistre aucun appel.
    #[test]
    fn un_joueur_introuvable_ne_recoit_aucun_soin() {
        let absent_id: u32 = 777_777;
        let mut host = SanteHost::new(Some(4.0));
        heal_players(&mut host, &[(absent_id, 9.0)]);
        assert!(
            host.healed.is_empty(),
            "entité absente : zéro appel de soin, zéro panique"
        );
    }
