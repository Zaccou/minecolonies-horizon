//! Un raider complet, de sa ligne Java jusqu'aux objets de sa table de butin.
//!
//! C'est le seul endroit du port qui suit **un seul** raider à travers toutes les
//! tranches déjà écrites : quelle ligne de table c'est (`types`), ses cinq
//! attributs (`stats`), son arme (`equipment`), le coup de joueur qui le tue
//! (`damage`), la mort annoncée à la colonie (`life`), et la table de butin que le
//! moteur roulera sur son cadavre.
//!
//! # Ce que le test prouve, dans l'ordre où un raid le fait
//!
//! 1. **La ligne de table.** `minecolonies:barbarian` est la ligne que
//!    `EntityInitializer.java:99-103` enregistre avec `EntityBarbarianRaider`, et
//!    cette classe `implements IMeleeBarbarianEntity`
//!    (`EntityBarbarianRaider.java:11`).
//! 2. **Les cinq attributs**, recomposés depuis les constantes de
//!    `RaiderConstants.java` et les expressions de `RaiderMobUtils.java:68-85` et
//!    `AbstractEntityMinecoloniesMonster.java:243-252` — **jamais** recopiés de la
//!    sortie du port.
//! 3. **L'arme.** La décision (`equipment::equipment_of`) est comparée à la
//!    branche que Java prend pour cette classe :
//!    `IMeleeBarbarianEntity` → `EquipmentSlot.MAINHAND` = `Items.STONE_AXE`
//!    (`RaiderMobUtils.java:157-160`).
//! 4. **Le coup qui le tue**, par `damage::hurt` : la branche « joueur » de
//!    `AbstractEntityMinecoloniesRaider.java:451-475`, mise à l'échelle comprise
//!    (`:469-473`), et le refus d'un coup d'environnement par l'immunité de spawn
//!    (`:430-433`) — les deux sur le **même** `Environment`, puisque Java ne
//!    consulte pas l'immunité pour un joueur.
//! 5. **La mort.** `life::Life::die` dit à la colonie qu'un de ses raiders est mort
//!    (`:415-423`), une seule fois.
//! 6. **Le butin.** Le fichier `data/minecolonies/loot_table/entities/barbarian.json`
//!    est celui que le moteur roulera pour ce raider : son `random_sequence` est
//!    l'identifiant que le moteur dérive du kind (`crates/horizon-client/src/mobs/
//!    drops.rs:723-735`), et les six entrées avec leurs poids sont comparées une à
//!    une à `DefaultEntityLootProvider.java:59-65`.
//!
//! # Ce que ce test ne prouve **pas**, et où la chaîne s'arrête
//!
//! 1. **L'écriture de l'arme sur le mob.** Java écrit `mob.setItemSlot(...)`
//!    (`RaiderMobUtils.java:159`) ; le port écrit par `spawn::finalize` →
//!    `spawn::equip_unspawned`, qui a besoin de `Host::item_key`
//!    (`host/items.rs:22`) et de `UnspawnedMobEdits::set_equipment`
//!    (`entity/unspawned_mob.rs:56-61`). `FakeHost` (`src/harness/host.rs`)
//!    n'implémente ni `ItemsHost` ni `LivingHost` : c'est **M-11** de
//!    `MANQUANT.md`, un fichier d'un autre agent. Le test s'arrête donc au dernier
//!    appel qui ne demande pas d'hôte — la décision et le routage de `finalize`,
//!    qui sont purs — et `MANQUANT.md` §12 nomme le reste.
//! 2. **Le tirage de la table de butin.** Il n'appartient pas au port : Java le
//!    fait dans `LivingEntity.dropAllDeathLoot`, et le moteur le fait de même
//!    (`crates/horizon-client/src/mobs/drops.rs:512-560`, `:723-735`) — un mod qui
//!    le referait doublerait le butin. La primitive existe pourtant
//!    (`LevelRef::roll_loot`, `host/levels.rs:1129-1136`), mais `FakeHost` ne
//!    l'implémente pas plus qu'il n'implémente `item_key` : le test vérifie donc
//!    **la donnée** que le moteur lira et **la jointure** kind → chemin de table,
//!    puis rejoue le tirage avec la boucle exacte du moteur
//!    (`crates/horizon-items/src/items.rs:2291-2305`, poids absent = 1 à `:2200`)
//!    pour montrer ce que chaque bande rend. `MANQUANT.md` §12 nomme la méthode
//!    d'hôte qui remplacerait cette boucle le jour où le harnais l'aura.
//! 3. **L'apparition elle-même** (`spawn::spawn_raiders`) : elle écrit cinq
//!    attributs dont `minecolonies:mc_mob_damage`, qu'aucune déclaration
//!    n'enregistre encore (**M-9**), et elle passe par `Host::living`, absent du
//!    faux hôte. Le test part donc de `spawn::stats_for` + `spawn::attributes`,
//!    qui sont l'arithmétique de ce même appel, et le dit au lieu de le simuler.
//!
//! # D'où viennent les valeurs attendues
//!
//! Aucune n'est une copie de la sortie du port : les constantes sont relues dans
//! `RaiderConstants.java` (avec leur ligne), et les trois expressions sont
//! réécrites ici à partir du Java. Un `assert` qui échoue sur ce fichier dit donc
//! que le port s'écarte du Java, pas que le test a suivi le port.

#[cfg(test)]
mod tests {
    use crate::ai::facts::Pos;
    use crate::entity_ai::threat::{EntityId, Moment, ThreatTable};
    use crate::entity_mobs::damage::{self, Attacker, Incoming};
    use crate::entity_mobs::equipment::{self, Equipped};
    use crate::entity_mobs::life::{Death, Life};
    use crate::entity_mobs::spawn::{self, RaidTarget};
    use crate::entity_mobs::state::Raider;
    use crate::entity_mobs::stats::{SpawnStats, Variant};
    use crate::entity_mobs::types::{self, Family, Kind, Role};
    use crate::manager_05::{Event, EventBook};
    use mod_api::serde_json::Value;
    use mod_api::{EquipmentSlot, Identifier};

    /// `colony.getID()` of the raider that walks: the colony of `RaidTarget`.
    const COLONY_ID: i32 = 7;
    /// `getAndTakeNextEventID()`'s answer for the raid this raider belongs to, and
    /// the event the book must hold for `onEntityDeath` to reach it
    /// (`EventManager.java:138-145`).
    const EVENT_ID: i32 = 7;
    /// `getEventTypeID().getPath()` of a raid that takes entities: every one of the
    /// eight registered types does (`manager_05/events.rs:97-105`).
    const EVENT_KIND: &str = "barbarian_raid";

    // -----------------------------------------------------------------------
    // 1. The Java oracle — numbers read from the Java, not from `super::constants`
    // -----------------------------------------------------------------------

    // `core/colony/events/raid/RaiderConstants.java`, one line each.
    /// `FOLLOW_RANGE = 35.0D` (`:80`).
    const JAVA_FOLLOW_RANGE: f64 = 35.0;
    /// `MOVEMENT_SPEED = 0.25D` (`:81`).
    const JAVA_MOVEMENT_SPEED: f64 = 0.25;
    /// `ARMOR = 1D` (`:82`).
    const JAVA_ARMOR: f64 = 1.0;
    /// `BARBARIAN_BASE_HEALTH = 10` (`:84`).
    const JAVA_BARBARIAN_BASE_HEALTH: f64 = 10.0;
    /// `BARBARIAN_HEALTH_MULTIPLIER = 0.025` (`:85`).
    const JAVA_BARBARIAN_HEALTH_MULTIPLIER: f64 = 0.025;
    /// `ATTACK_DAMAGE = 2.0D` (`:46`).
    const JAVA_ATTACK_DAMAGE: f64 = 2.0;
    /// `DAMAGE_PER_X_RAID_LEVEL = 400` (`:50`), an `int`.
    const JAVA_DAMAGE_PER_X_RAID_LEVEL: i32 = 400;
    /// `MAX_RAID_LEVEL_DAMAGE = 3` (`:55`), an `int`.
    const JAVA_MAX_RAID_LEVEL_DAMAGE: i32 = 3;
    /// The `2.4` of `difficultyModifier < 2.4` (`RaiderMobUtils.java:72`), a literal
    /// on that line and not a `RaiderConstants` field.
    const JAVA_SPEED_THRESHOLD: f64 = 2.4;
    /// The `1.2` of `MOVEMENT_SPEED * 1.2` (same line).
    const JAVA_SPEED_MULTIPLIER: f64 = 1.2;
    /// `MAX_SCALED_DAMAGE` (`AbstractEntityMinecoloniesRaider.java:54`, "the damage of
    /// a diamond sword").
    const JAVA_MAX_SCALED_DAMAGE: f64 = 7.0;
    /// `HP_PERCENT_PER_DMG` (`AbstractEntityMinecoloniesRaider.java:49`).
    const JAVA_HP_PERCENT_PER_DMG: f64 = 0.03;

    /// The five attribute base values Java leaves on a raider that overrides no
    /// `initStatsFor`, recomputed from the Java in Java's own order:
    /// `RaiderMobUtils.java:71-72` then `AbstractEntityMinecoloniesMonster.java:245`,
    /// `:247-248`, `:250`.
    ///
    /// Returned in the order [`spawn::attributes`] writes them — follow range, speed,
    /// `mc_mob_damage`, armour, max health — because the order is the only thing a
    /// caller can observe.
    fn java_attribute_values(raid_level: i32, difficulty: f64) -> [f64; 5] {
        // `:71` `setBaseValue(FOLLOW_RANGE * 2)`.
        let follow_range = JAVA_FOLLOW_RANGE * 2.0;
        // `:72` `difficultyModifier < 2.4 ? MOVEMENT_SPEED : MOVEMENT_SPEED * 1.2`,
        // and the threshold is strict: 2.4 is already the fast case.
        let movement_speed = if difficulty < JAVA_SPEED_THRESHOLD {
            JAVA_MOVEMENT_SPEED
        } else {
            JAVA_MOVEMENT_SPEED * JAVA_SPEED_MULTIPLIER
        };
        // `:76-79` `ATTACK_DAMAGE + difficultyModifier *
        // Math.min(raidLevel / DAMAGE_PER_X_RAID_LEVEL, MAX_RAID_LEVEL_DAMAGE)`.
        // `raidLevel` and the divisor are both `int`, so the division truncates:
        // 399 raid levels are worth nothing, not 0.9975.
        let step = (raid_level / JAVA_DAMAGE_PER_X_RAID_LEVEL).min(JAVA_MAX_RAID_LEVEL_DAMAGE);
        let attack_damage = JAVA_ATTACK_DAMAGE + difficulty * step as f64;
        // `:247` `final double armor = difficulty * ARMOR`.
        let armor = difficulty * JAVA_ARMOR;
        // `:82` `baseHealth = getHealthBasedOnRaidLevel(raidLevel) * difficultyModifier`
        // with `:93-96` `max(BARBARIAN_BASE_HEALTH, BARBARIAN_BASE_HEALTH +
        // raidLevel * BARBARIAN_HEALTH_MULTIPLIER)`. The floor is on the raid level,
        // not on the product: at difficulty 0.5 a level-0 raider is handed 5.
        let health_for_level = JAVA_BARBARIAN_BASE_HEALTH
            .max(JAVA_BARBARIAN_BASE_HEALTH + raid_level as f64 * JAVA_BARBARIAN_HEALTH_MULTIPLIER);
        let max_health = health_for_level * difficulty;
        [
            follow_range,
            movement_speed,
            attack_damage,
            armor,
            max_health,
        ]
    }

    /// The blow a **player** really deals, from
    /// `AbstractEntityMinecoloniesRaider.java:469-473`:
    ///
    /// ```text
    /// baseScalingDamage = min(damage, MAX_SCALED_DAMAGE)          // :470
    /// totalWithScaled   = max(damage, (damage - baseScalingDamage)
    ///                       + baseScalingDamage * HP_PERCENT_PER_DMG
    ///                         * getMaxHealth() * (1 + level / 5))  // :471-472
    /// ```
    ///
    /// `level / 5` is an `int` division in Java (`raiderDamageEnchantLevel` is an
    /// `int`), so a level below 5 contributes `0` and the factor is exactly 1.
    fn java_player_blow(damage: f64, max_health: f64, enchant_level: i32) -> f64 {
        let base_scaling = damage.min(JAVA_MAX_SCALED_DAMAGE);
        let total = (damage - base_scaling)
            + base_scaling
                * JAVA_HP_PERCENT_PER_DMG
                * max_health
                * (1.0 + (enchant_level / 5) as f64);
        damage.max(total)
    }

    // -----------------------------------------------------------------------
    // 2. One raider, walked once through every stage
    // -----------------------------------------------------------------------

    /// What one raider is after [`walk`] has taken it through the port.
    ///
    /// Everything here is data: no handle, no level, no host. That is what makes
    /// the walk possible without a game, and it is also what bounds it — the two
    /// things a raider does that need a world (the weapon write, the loot roll) are
    /// named in the module note and in `MANQUANT.md` §12.
    struct Walk {
        /// The row of `types::KINDS` the id names.
        kind: &'static Kind,
        /// The five attribute base values, from `spawn::stats_for`.
        stats: SpawnStats,
        /// The items `spawn::finalize` would write, from `equipment::equipment_of`.
        kit: Vec<Equipped>,
        /// What `damage::hurt` says a player's lethal blow really deals.
        lands: f64,
        /// What `life::Life::die` told the colony's book.
        death: Death,
    }

    /// The book of the colony the raider raids: one event of a type that takes
    /// entities, so `onEntityDeath` reaches it and does not stay silent
    /// (`EventBook::entity_died` → `unregister_entity`, `events.rs:372-379`).
    fn raid_book() -> EventBook {
        let mut book = EventBook::new();
        book.add_event(Event::new(EVENT_ID, EVENT_KIND))
            .expect("a non-zero id is a valid event");
        book
    }

    /// One raider of `kind_path`, in a colony of raid level `raid_level` and raid
    /// difficulty `difficulty`, killed by a player's blow.
    ///
    /// The blow is the raider's own max health: Java's `hurt` hands the total to
    /// `super.hurt`, which takes the health to zero, and `LivingEntity.die` runs at
    /// zero. That way the scaling of `:469-473` is exercised (a 100-health raider
    /// takes more than 100) without inventing a damage number.
    fn walk(kind_path: &str, raid_level: i32, difficulty: f64) -> Walk {
        let kind = types::from_path(kind_path).expect("the path is one of the 36 rows");
        let book = raid_book();
        let target = RaidTarget {
            colony: COLONY_ID,
            main_pos: [0, 64, 0],
            difficulty,
            raid_level,
            events: &book,
        };
        let stats = spawn::stats_for(kind, &target);
        // The raid path draws the pirate captain's coin from the level; a barbarian
        // has no captain's set, so the `false` branch is the one Java's constructor
        // leaves (`RaiderMobUtils.java:184` never runs for it).
        let kit = equipment::equipment_of(kind, false);

        let max_health = stats.init.max_health;
        let incoming = Incoming {
            // `:451` — `damageSource.getEntity() instanceof Player`.
            attacker: Attacker::Player,
            attacker_id: EntityId(42),
            damage: max_health,
            // The raider is at full health: `setHealth(getMaxHealth())` ran at
            // `Monster:251` and nothing has hit it yet.
            health: max_health,
            max_health,
            difficulty,
            // `:467` — an unenchanted main hand, so `1 + 0/5` is 1.
            enchant_level: 0,
            // `:462` — `random.nextInt(THORNS_CHANCE)`: the losing side of the draw,
            // so a thorns reply is about the threshold and not about the roll.
            thorns_roll: 1,
            attacker_pos: Pos::new(10, 64, 20),
            attacker_health: 20.0,
            attacker_max_health: 20.0,
        };
        // `Environment::new()` is the state at spawn: immune (`:124`), no cooldown
        // (`:119`). A player's blow does not consult either (`:428` is false), which
        // is exactly what the test below also checks.
        let mut environment = damage::Environment::new();
        let mut table = ThreatTable::new(EntityId(1));
        let moment = Moment::new(Pos::new(0, 64, 0), 500);
        let lands = damage::hurt(&mut environment, &incoming, &mut table, &moment)
            .amount()
            .expect("a player's blow is never refused by Raider.hurt");

        let mut life = Life::new(Raider::spawned(
            COLONY_ID,
            [0, 64, 0],
            EVENT_ID,
            difficulty,
        ));
        let death = life.die(&book);

        Walk {
            kind,
            stats,
            kit,
            lands,
            death,
        }
    }

    /// `a` and `b` within `tolerance`. The walk crosses products of decimals
    /// (`0.025`, `0.03`, `1.2`), none of which is exact in binary; everywhere else
    /// the assertions stay exact so that a change of one bit fails.
    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    // -----------------------------------------------------------------------
    // 3. The loot table, as the engine reads it
    // -----------------------------------------------------------------------

    /// The three data files this test reads at **compile** time: a rename or a
    /// deletion breaks the build here instead of a raider dying for nothing.
    const BARBARIAN_LOOT: &str =
        include_str!("../../data/minecolonies/loot_table/entities/barbarian.json");
    const ARCHER_BARBARIAN_LOOT: &str =
        include_str!("../../data/minecolonies/loot_table/entities/archerbarbarian.json");
    /// The entity type the engine registers for `minecolonies:barbarian` — a copy of
    /// a vanilla mob's shape (`data/minecolonies/horizon/entity_type/`), which is
    /// what makes `is_monster` true and the table rollable (`drops.rs:723-735`).
    const BARBARIAN_ENTITY_TYPE: &str =
        include_str!("../../data/minecolonies/horizon/entity_type/barbarian.json");
    /// The damage type of `minecolonies:barbarian`, which
    /// `RaiderMeleeAI.java:42-50` derives from the entity's translation key.
    const BARBARIAN_DAMAGE_TYPE: &str = include_str!("../../data/minecolonies/damage_type/barbarian.json");
    /// The one mod item the barbarian's table can yield, read so that a missing
    /// content file is a build error and not an empty drop.
    const ANCIENT_TOME: &str = include_str!("../../data/minecolonies/horizon/item/ancienttome.json");

    /// The table id the **engine** derives for a mob of this kind
    /// (`crates/horizon-client/src/mobs/drops.rs:723-735`: `entities/` before the
    /// kind's path, in its namespace), which is the same id Java builds for the
    /// generated file (`DefaultEntityLootProvider.java:169-170`).
    fn loot_table_id(kind: &Kind) -> String {
        let id = kind.identifier();
        format!("{}:entities/{}", id.namespace(), id.path())
    }

    /// The entries of a one-pool table, normalised to `(item or empty, weight)`, in
    /// the order the pool rolls them.
    ///
    /// An absent `weight` is `1`: that is the engine's reading
    /// (`crates/horizon-items/src/items.rs:2200`, `e["weight"].as_i64().unwrap_or(1)`),
    /// and it is why `"weight": 1` is absent from the generated JSON.
    fn entries(table: &Value) -> Vec<(Option<String>, i64)> {
        table["pools"][0]["entries"]
            .as_array()
            .expect("the pool has an entries array")
            .iter()
            .map(|entry| {
                let weight = entry["weight"].as_i64().unwrap_or(1);
                match entry["type"].as_str() {
                    Some("minecraft:empty") => (None, weight),
                    Some("minecraft:item") => (
                        Some(
                            entry["name"]
                                .as_str()
                                .expect("a minecraft:item entry has a name")
                                .to_owned(),
                        ),
                        weight,
                    ),
                    other => panic!("the pool holds an entry type the engine cannot roll: {other:?}"),
                }
            })
            .collect()
    }

    /// One weighted draw over the pool, with the engine's own loop
    /// (`crates/horizon-items/src/items.rs:2291-2305`): the total, a draw in
    /// `[0, total)`, then a subtraction in entry order — the first entry that takes
    /// the running value below zero is the one chosen. A draw that lands on
    /// `minecraft:empty` yields nothing, which is what `EmptyLootItem` means
    /// (`DefaultEntityLootProvider.java:60`).
    ///
    /// **This is a stand-in, not a port function.** The real primitive is
    /// `LevelRef::roll_loot(host, level, table, origin, tool, entity)`
    /// (`host/levels.rs:1129-1136`), which would draw from the table's random
    /// sequence exactly as `/loot` does; `FakeHost` does not implement it, so the
    /// test replays the loop the engine runs on the same JSON instead of pretending
    /// to roll.
    fn roll<'a>(table: &'a Value, draw: i64) -> Option<&'a str> {
        let mut rest = draw;
        for entry in table["pools"][0]["entries"]
            .as_array()
            .expect("the pool has an entries array")
        {
            rest -= entry["weight"].as_i64().unwrap_or(1);
            if rest < 0 {
                return match entry["type"].as_str() {
                    Some("minecraft:empty") => None,
                    Some("minecraft:item") => Some(
                        entry["name"]
                            .as_str()
                            .expect("a minecraft:item entry has a name"),
                    ),
                    other => panic!("the pool holds an entry type the engine cannot roll: {other:?}"),
                };
            }
        }
        panic!("a draw at or past the total weight is not a draw the engine makes");
    }

    /// The sum of the pool's weights: the bound of [`roll`]'s draw.
    fn total_weight(table: &Value) -> i64 {
        entries(table).iter().map(|(_, weight)| *weight).sum()
    }

    fn json(text: &str) -> Value {
        mod_api::serde_json::from_str(text).expect("a data file in this repo is valid JSON")
    }

    // -----------------------------------------------------------------------
    // 4. The two tests
    // -----------------------------------------------------------------------

    /// **Le test demandé** : un barbare, du premier champ de sa ligne Java jusqu'aux
    /// objets que sa table de butin rend.
    #[test]
    fn a_barbarian_walks_from_its_java_row_to_its_loot_table() {
        // -- Étape 1 : la ligne de table (EntityInitializer.java:99-103) ---------
        let barbarian = walk("barbarian", 0, 1.0);
        assert_eq!(barbarian.kind.path, "barbarian");
        assert_eq!(barbarian.kind.java_class, "EntityBarbarianRaider");
        assert_eq!(
            barbarian.kind.registered,
            "apiimp/initializer/EntityInitializer.java:99-103"
        );
        assert_eq!(barbarian.kind.family(), Family::Barbarian);
        assert_eq!(barbarian.kind.role, Role::Melee);
        // `AbstractEntityBarbarianRaider.java:44-48` answers `RaiderType.BARBARIAN`,
        // and the class overrides no `initStatsFor`: the base rule is the whole rule.
        assert_eq!(barbarian.kind.variant, Variant::None);
        // A raid type, not a camp one: `EntityBarbarianRaider` extends
        // `AbstractEntityMinecoloniesRaider` (`:11`).
        assert!(!barbarian.kind.camp);
        assert_eq!(barbarian.kind.identifier().to_string(), "minecolonies:barbarian");

        // `spawn::finalize`'s first two statements are host-free: it parses
        // `event.kind` and looks the row up. That routing is what the test can prove
        // without a world, and it lands on the same row the raid spawn uses.
        let parsed = Identifier::parse("minecolonies:barbarian").expect("a namespaced id");
        assert_eq!(
            types::from_identifier(&parsed).map(|kind| kind.path),
            Some("barbarian")
        );
        // `DefaultDamageTypeProvider.java:51` registers a damage type whose path is
        // this type's path, so a melee blow carries `minecolonies:barbarian`
        // (`RaiderMeleeAI.java:42-50`). The file exists and names the key Java's
        // `getDescriptionId()` produces (`entity.minecolonies.barbarian`).
        assert_eq!(
            barbarian.kind.damage_registered,
            Some("core/generation/defaults/DefaultDamageTypeProvider.java:51")
        );
        assert_eq!(
            json(BARBARIAN_DAMAGE_TYPE)["message_id"].as_str(),
            Some("entity.minecolonies.barbarian")
        );

        // -- Étape 2 : les cinq attributs, contre le Java -------------------------
        // Difficulty 1.0, raid level 0: no scaling, no floor, no override.
        let written = spawn::attributes(&barbarian.stats);
        // The ids and their order are `setMobAttributes` then `initStatsFor`
        // (`RaiderMobUtils.java:71-72`, `Monster:245`, `:247-248`, `:250`).
        assert_eq!(
            written.map(|(id, _)| id),
            [
                "minecraft:follow_range",
                "minecraft:movement_speed",
                "minecolonies:mc_mob_damage",
                "minecraft:armor",
                "minecraft:max_health",
            ]
        );
        let actual = written.map(|(_, value)| value);
        let expected = java_attribute_values(0, 1.0);
        // 35 * 2 = 70 (`:80`, `:71`), 0.25 (`:81`), 2.0 + 1.0 * 0 (`:46`, `:79`),
        // 1.0 * 1 (`:82`), max(10, 10 + 0) * 1 = 10 (`:84`, `:85`, `:95`).
        assert_eq!(expected, [70.0, 0.25, 2.0, 1.0, 10.0]);
        for (index, (got, want)) in actual.iter().zip(expected.iter()).enumerate() {
            assert!(
                close(*got, *want, 1e-12),
                "attribute {index}: the port wrote {got}, the Java says {want}"
            );
        }

        // -- Étape 3 : l'arme (RaiderMobUtils.java:157-160) -----------------------
        // `EntityBarbarianRaider implements IMeleeBarbarianEntity`
        // (`EntityBarbarianRaider.java:11`), which is the first branch: a stone axe
        // in the main hand, and nothing else — no armour travels with the axe.
        assert_eq!(barbarian.kit.len(), 1);
        assert_eq!(barbarian.kit[0].slot, EquipmentSlot::MainHand);
        assert_eq!(barbarian.kit[0].item, "minecraft:stone_axe");
        assert_eq!(
            barbarian.kit[0].source,
            "api/entity/mobs/RaiderMobUtils.java:159"
        );
        // The id is a real `Identifier`, which is what `Host::item_key` takes.
        assert_eq!(barbarian.kit[0].item_id().to_string(), "minecraft:stone_axe");
        // **Arrêt de la chaîne** : l'écriture de cette arme dans la main du mob est
        // `spawn::equip_unspawned`, qui appelle `Host::item_key` puis
        // `UnspawnedMobEdits::set_equipment`. `FakeHost` ne les implémente pas
        // (M-11) : le test ne peut pas la déclencher, et il ne l'invente pas.

        // -- Étape 4 : le coup qui le tue (Raider:451-475) -----------------------
        // Java's `hurt` takes the player branch at `:451` and **never** consults
        // `tempEnvDamageImmunity` (`:428`, which is false for a player), so a
        // freshly spawned raider does take the blow.
        let incoming = Incoming {
            attacker: Attacker::Player,
            attacker_id: EntityId(42),
            damage: 10.0,
            health: 10.0,
            max_health: 10.0,
            difficulty: 1.0,
            enchant_level: 0,
            thorns_roll: 1,
            attacker_pos: Pos::new(10, 64, 20),
            attacker_health: 20.0,
            attacker_max_health: 20.0,
        };
        let mut environment = damage::Environment::new();
        let mut table = ThreatTable::new(EntityId(1));
        let moment = Moment::new(Pos::new(0, 64, 0), 500);
        // The same blow with **no** attacker is environmental, and it is refused:
        // `:430-433` returns false while `tempEnvDamageImmunity` is set.
        let environmental = Incoming {
            attacker: Attacker::Nobody,
            attacker_id: EntityId(0),
            ..incoming
        };
        assert_eq!(
            damage::hurt(&mut environment, &environmental, &mut table, &moment).refusal(),
            Some(damage::Refusal::TempImmunity)
        );
        // The player's blow, on the same environment, lands: `:451` is an `else if`.
        let outcome = damage::hurt(&mut environment, &incoming, &mut table, &moment);
        let landed = outcome.amount().expect("the player's blow lands");
        // `:470-472`: min(10, 7) = 7, so 3 points pass through untouched and 7 are
        // scaled to 7 * 0.03 * 10 = 2.1, which is below 10 — the `Math.max` keeps 10.
        assert_eq!(java_player_blow(10.0, 10.0, 0), 10.0);
        assert!(close(landed, 10.0, 1e-12), "the port landed {landed}");
        // Exactly what the independent walk computed.
        assert!(close(barbarian.lands, 10.0, 1e-12));
        // `Monster:304` `addThreat(attacker, (int) damage)` — the int of the amount
        // the raider was actually hurt by, which is `totalWithScaled` (`:473`).
        match outcome {
            damage::Outcome::Lands {
                threat,
                thorns,
                campfire,
                ..
            } => {
                assert_eq!(threat, 10);
                // 10 is not above `MIN_THORNS_DAMAGE` (`:462`), so no reply.
                assert_eq!(thorns, None);
                // `:453-457` — a living attacker puts the campfire raid out; the port
                // says the rule applies, M-16 says nobody consumes it yet.
                assert!(campfire);
            }
            other => panic!("a player's blow does not land: {other:?}"),
        }
        // 10 damage on 10 health is exactly zero: `LivingEntity` dies at zero, and
        // that is where the walk's next stage begins.

        // -- Étape 5 : la mort (Raider:415-423) ----------------------------------
        // `getColony() != null` → `onEntityDeath(this, eventID)`, and the book has
        // the event, so the colony hears it.
        assert_eq!(
            barbarian.death,
            Death::Notified {
                event_id: EVENT_ID,
                reached: true
            }
        );
        // Java's `isDeadOrDying` is what keeps it to once; the port names the second
        // answer instead of writing the book twice.
        let book = raid_book();
        let mut life = Life::new(Raider::spawned(COLONY_ID, [0, 64, 0], EVENT_ID, 1.0));
        assert!(matches!(life.die(&book), Death::Notified { .. }));
        assert_eq!(life.die(&book), Death::AlreadyNotified);
        // `:419` `getColony() != null` — a raider with no colony tells nobody.
        let mut orphan = Life::new(Raider::spawned(0, [0, 64, 0], EVENT_ID, 1.0));
        assert_eq!(orphan.die(&book), Death::NoColony);

        // -- Étape 6 : le butin ---------------------------------------------------
        // The engine rolls `{namespace}:entities/{path}` for a mob of this kind
        // (`drops.rs:723-735`), which is the id Java builds at
        // `DefaultEntityLootProvider.java:169-170`.
        let table_id = loot_table_id(barbarian.kind);
        assert_eq!(table_id, "minecolonies:entities/barbarian");
        let loot = json(BARBARIAN_LOOT);
        // The file says which table it is, and it is that one.
        assert_eq!(loot["random_sequence"].as_str(), Some(table_id.as_str()));
        // One pool, one roll, no bonus rolls
        // (`DefaultEntityLootProvider.java:172-173`; the file has no `setBonusRolls`
        // call — measured, `grep -c setBonusRolls` = 0).
        assert_eq!(loot["pools"].as_array().map(Vec::len), Some(1));
        assert_eq!(loot["pools"][0]["rolls"].as_f64(), Some(1.0));
        assert_eq!(loot["pools"][0]["bonus_rolls"].as_f64(), Some(0.0));
        // The six entries and their weights, one by one against
        // `DefaultEntityLootProvider.java:59-65`.
        assert_eq!(
            entries(&loot),
            vec![
                (None, 80),                                        // :60 empty, 80
                (Some("minecraft:diamond_axe".to_owned()), 1),      // :61
                (Some("minecraft:golden_axe".to_owned()), 2),       // :62
                (Some("minecraft:iron_axe".to_owned()), 5),         // :63
                (Some("minecraft:stone_axe".to_owned()), 6),        // :64
                (Some("minecolonies:ancienttome".to_owned()), 3),   // :65
            ]
        );
        // 80 + 1 + 2 + 5 + 6 + 3
        assert_eq!(total_weight(&loot), 97);
        // What each band of the draw yields, with the engine's loop: 80 of 97 draws
        // drop nothing, and the other 17 drop one of the five items.
        assert_eq!(roll(&loot, 0), None);
        assert_eq!(roll(&loot, 79), None);
        assert_eq!(roll(&loot, 80), Some("minecraft:diamond_axe"));
        assert_eq!(roll(&loot, 81), Some("minecraft:golden_axe"));
        assert_eq!(roll(&loot, 82), Some("minecraft:golden_axe"));
        assert_eq!(roll(&loot, 83), Some("minecraft:iron_axe"));
        assert_eq!(roll(&loot, 87), Some("minecraft:iron_axe"));
        assert_eq!(roll(&loot, 88), Some("minecraft:stone_axe"));
        assert_eq!(roll(&loot, 93), Some("minecraft:stone_axe"));
        assert_eq!(roll(&loot, 94), Some("minecolonies:ancienttome"));
        assert_eq!(roll(&loot, 96), Some("minecolonies:ancienttome"));
        // The one mod item the table can yield exists in the content, and it is the
        // file the id names: without it the engine would have nothing to give.
        assert_eq!(json(ANCIENT_TOME)["template"].as_str(), Some("minecraft:paper"));
        // The registered kind is a vanilla monster's shape, which is what makes the
        // engine consider the table rollable at all (`drops.rs:725` `is_monster`).
        assert_eq!(
            json(BARBARIAN_ENTITY_TYPE)["template"].as_str(),
            Some(barbarian.kind.template)
        );
        let kind_id = barbarian.kind.identifier();
        assert_eq!(
            json(BARBARIAN_ENTITY_TYPE)["template"].as_str(),
            Some("minecraft:zombie")
        );
        assert_eq!(kind_id.path(), "barbarian");
    }

    /// The same walk on the other real weapon branch of the same family
    /// (`RaiderMobUtils.java:165-167`), and at a difficulty and raid level where
    /// every one of the five attributes is non-trivial.
    #[test]
    fn an_archer_barbarian_takes_the_bow_branch_and_scales_the_players_blow() {
        // Raid level 1200 is `min(1200 / 400, 3)` = 3 (`RaiderMobUtils.java:79`), and
        // difficulty 2.5 is above the `2.4` threshold, so the speed is the fast one.
        let archer = walk("archerbarbarian", 1200, 2.5);

        // `EntityArcherBarbarianRaider implements IArcherBarbarianEntity`
        // (`EntityArcherBarbarianRaider.java:11`), and that interface extends
        // `IArcherMobEntity` (`IArcherBarbarianEntity.java:5`), which is the branch at
        // `RaiderMobUtils.java:165-167`: a bow, not an axe.
        assert_eq!(archer.kind.java_class, "EntityArcherBarbarianRaider");
        assert_eq!(archer.kind.role, Role::Archer);
        assert_eq!(archer.kit.len(), 1);
        assert_eq!(archer.kit[0].slot, EquipmentSlot::MainHand);
        assert_eq!(archer.kit[0].item, "minecraft:bow");
        assert_eq!(archer.kit[0].source, "api/entity/mobs/RaiderMobUtils.java:167");

        // The five attributes, against the Java at a non-trivial point:
        // 70, 0.25 * 1.2 = 0.3, 2.0 + 2.5 * 3 = 9.5, 2.5 * 1, (10 + 1200 * 0.025) * 2.5.
        let expected = java_attribute_values(1200, 2.5);
        assert!(close(expected[0], 70.0, 1e-12));
        assert!(close(expected[1], 0.3, 1e-12));
        assert!(close(expected[2], 9.5, 1e-12));
        assert!(close(expected[3], 2.5, 1e-12));
        assert!(close(expected[4], 100.0, 1e-12));
        let actual = spawn::attributes(&archer.stats).map(|(_, value)| value);
        for (index, (got, want)) in actual.iter().zip(expected.iter()).enumerate() {
            assert!(
                close(*got, *want, 1e-12),
                "attribute {index}: the port wrote {got}, the Java says {want}"
            );
        }
        // The justice of the integer division, on the Java's side: 399 raid levels are
        // worth no damage step at all, because `raidLevel / 400` is an `int` division.
        assert_eq!(java_attribute_values(399, 1.0)[2], 2.0);
        assert_eq!(java_attribute_values(400, 1.0)[2], 3.0);

        // **Prouvé au passage par le walk** : l'immunité de spawn ne retient pas un
        // joueur, et la mise à l'échelle de `:469-473` fait plus que le coup reçu —
        // un raider de 100 PV encaisse plus de 100.
        assert!(
            archer.lands > archer.stats.init.max_health,
            "100 damage on 100 health should scale above 100, got {}",
            archer.lands
        );
        let expected_blow = java_player_blow(100.0, 100.0, 0);
        // min(100, 7) = 7: 93 pass through, 7 scale to 7 * 0.03 * 100 = 21, so 114.
        assert!(close(expected_blow, 114.0, 1e-9));
        assert!(close(archer.lands, expected_blow, 1e-9));
        // `Monster:304` files `(int) 114`.
        assert_eq!(archer.lands as i32, 114);
        assert_eq!(
            archer.death,
            Death::Notified {
                event_id: EVENT_ID,
                reached: true
            }
        );

        // Its own table, with its own three entries
        // (`DefaultEntityLootProvider.java:67-70`).
        let loot = json(ARCHER_BARBARIAN_LOOT);
        let table_id = loot_table_id(archer.kind);
        assert_eq!(loot["random_sequence"].as_str(), Some(table_id.as_str()));
        assert_eq!(
            entries(&loot),
            vec![
                (None, 80),                                      // :68
                (Some("minecraft:bow".to_owned()), 10),           // :69
                (Some("minecolonies:ancienttome".to_owned()), 5), // :70
            ]
        );
        // 80 + 10 + 5: the archer's table can yield the bow it already holds, and 80
        // of its 95 draws yield nothing.
        assert_eq!(total_weight(&loot), 95);
        assert_eq!(roll(&loot, 79), None);
        assert_eq!(roll(&loot, 80), Some("minecraft:bow"));
        assert_eq!(roll(&loot, 89), Some("minecraft:bow"));
        assert_eq!(roll(&loot, 90), Some("minecolonies:ancienttome"));
        assert_eq!(roll(&loot, 94), Some("minecolonies:ancienttome"));
    }
}
