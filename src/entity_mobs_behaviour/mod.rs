//! Ce que font les entités hostiles de MineColonies : qui les appelle, ce qu'elles
//! poursuivent, et ce que la difficulté change à leurs coups.
//!
//! Java reference : `core/entity/mobs/` — 56 fichiers, 3 078 lignes — dont les six
//! `aitasks/` (672 lignes) portent presque tout le comportement. Les 36 classes
//! `raider/` et `camp/` n'ont que leur constructeur, leur `initStatsFor` et leur
//! équipement : les trois sont **déjà portés** par [`crate::entity_mobs`]
//! (`types`, `stats`, `equipment`), et ce module ne les refait pas.
//!
//! | Module | Java | Ce qu'il répond |
//! | --- | --- | --- |
//! | [`facts`] | — | le sujet, ses **deux** difficultés, et les constantes que les six `aitasks` déclarent elles-mêmes |
//! | [`goals`] | `registry/MobAIRegistry.java` | la table but → priorité → condition, et les quatre AI d'état par type |
//! | [`walk`] | `CampWalkAI.java`, `RaiderWalkAI.java` | la boîte du camp, les waypoints, le bâtiment, le campfire |
//! | [`fight`] | `RaiderMeleeAI.java`, `RaiderRangedAI.java` | les six crochets que le raider change dans `AttackMoveAI` |
//! | [`door`] | `EntityAIBreakDoor.java` | les quatre conditions, le compte de dureté, les gardes alertés |
//! | [`mercenary`] | `EntityMercenary.java`, `EntityMercenaryAI.java` | l'appel, les deux machines, la patrouille, le vol |
//! | [`invocation`] | `Horde.java`, les 8 événements, `AbstractShipRaidEvent` | la composition, l'arrivée, les quotas |
//! | [`animal`] | `AnimalColonyHandler.java` | l'enregistrement d'un animal de colonie |
//!
//! # Ce qui est déjà porté ailleurs, et n'est donc pas ici
//!
//! Rien de ce qui suit n'est dupliqué : chaque ligne renvoie au module qui le porte.
//!
//! | Question | Module |
//! | --- | --- |
//! | les 36 types, leur rôle, leur équipement, leur `initStatsFor` | `entity_mobs::types`, `entity_mobs::stats`, `entity_mobs::equipment` |
//! | faire apparaître un raider (la spirale, les attributs) | [`crate::entity_mobs::spawn`] |
//! | le tick, le despawn à 30 min, la mort, la sauvegarde | [`crate::entity_mobs::life`] |
//! | les dégâts entrants, le plancher environnemental, la menace | [`crate::entity_mobs::damage`] |
//! | la machine de combat partagée garde/raider (`TargetAI`, `AttackMoveAI`) | [`crate::entity_ai::combat`] |
//! | les tables de priorité des buts de citoyen et de garde | [`crate::entity_ai::goals`] |
//! | le nombre de raiders, la difficulté du raid, les nuits entre deux raids | [`crate::manager_03::raid`] |
//! | le cycle de vie d'un événement de raid | [`crate::events::raid`] |
//! | un bloc d'or de soute qui devient un spawner | [`crate::util::raider`] |
//! | les transitions d'état et leur horloge (`TickRateStateMachine`) | [`crate::ai::state`] |
//!
//! # Trois prémisses du brief sont fausses
//!
//! 1. **`RaiderMobSpawner` n'existe pas**, et aucune classe `*Spawner` non plus :
//!    `grep -rn RaiderMobSpawner` sur les 4 377 fichiers Java ne rend rien, et
//!    `find . -name "*Spawner*.java"` non plus. Les chiffres que le brief cherchait
//!    sont dans `barbarianEvent/Horde.java`, `HordeRaidEvent.java`,
//!    `AbstractShipRaidEvent.java` et `ColonyConstants.java` — tous portés dans
//!    [`invocation`]. Voir le tableau de [`invocation`] pour le détail.
//! 2. **Les « objectifs » ne sont pas dans `entity/mobs/`** : ce sont six fichiers
//!    d'`aitasks/` plus un registre. Les priorités n'existent que pour les cinq buts
//!    vanilla (0, 3, 3, 5, 6) ; les quatre AI d'état n'en ont aucune et se
//!    départagent à l'ordre d'enregistrement. [`goals::ordered`] le vérifie
//!    (`MobAIRegistry.java:46-58`).
//! 3. **Les dégâts ne se lisent pas par difficulté, mais par deux difficultés.**
//!    `getDifficulty()` — ce que les buts lisent — vaut `1.0` pour toute entité de
//!    camp (`AbstractEntityMinecoloniesMonster.java:407-410`) ; la difficulté passée
//!    à `initStatsFor` — ce que les PV et l'armure lisent — vaut
//!    `world.getDifficulty().getId() + 0.1` pour un camp
//!    (`AbstractEntityBarbarian.java:31`). Un barbare de camp en Hard a donc 31 PV
//!    et 6 de dégâts **sans** la portée étendue ni la vitesse de combat majorée.
//!    [`facts::Subject::effective_difficulty`] répond la première, et
//!    [`crate::entity_mobs::stats::camp_stats`] la seconde.
//!
//! # La table des buts, en une page
//!
//! Priorité = la clé du `goalSelector` vanilla, pas un rang. Les quatre AI d'état
//! n'y figurent pas : elles vont sur la machine de l'entité.
//!
//! | Priorité | But | Appliqué à | Sélecteur | Tique |
//! | --- | --- | --- | --- | --- |
//! | 0 | `FloatGoal` | tout sauf les pirates noyés de **raid** | goal | — |
//! | 3 | `EntityAIInteractToggleAble(FENCE_TOGGLE)` | tous | target | — |
//! | 3 | `EntityAIBreakDoor` | tous | target | — |
//! | 5 | `LookAtPlayerGoal(Player, 8)` | tous | goal | — |
//! | 6 | `LookAtPlayerGoal(EntityCitizen, 8)` | tous | goal | — |
//!
//! | AI d'état | Condition | Tique de sa transition |
//! | --- | --- | --- |
//! | `RaiderMeleeAI` | `!(IArcherMobEntity)` | hérite (5 et 10) |
//! | `RaiderRangedAI` | `IRangedMobEntity` (archer **ou lancier**) | hérite (5 et 10) |
//! | `RaiderWalkAI` | `AbstractEntityMinecoloniesRaider` | 80 |
//! | `CampWalkAI` | le reste | 600 |
//!
//! # Aucun `mod_api`
//!
//! Comme [`crate::entity_ai`], ce module décide et n'exécute pas : il rend des
//! [`facts::Walk`], des [`fight::Hooks`], des [`door::BreakRoll`], et l'appelant
//! marche, frappe, casse. Les primitives manquantes sont dans `MANQUANT.md`.

pub mod animal;
pub mod door;
pub mod facts;
pub mod fight;
pub mod goals;
pub mod invocation;
pub mod mercenary;
pub mod walk;

pub use facts::{manhattan, Decision, EnvImmunity, Subject, Walk};
pub use goals::{
    goals_for, ordered, tasks_for, ties, AttackState, MobGoal, Registration, Selector, StateTask,
    REGISTRY,
};
pub use walk::{camp_box, camp_walk, choose_waypoint_for, CampFacts, CampMemory, WalkMemory};

#[cfg(test)]
mod tests;
