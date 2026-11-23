//! Le PvP d'une colonie : qui l'attaque, ce que la colonie enregistre, et ce
//! qu'elle répond — posé **entre** la table de menace et le livre des attaquants.
//!
//! Java de référence : `api/entity/ai/combat/threat/` (390 lignes, trois classes),
//! `core/colony/pvp/AttackingPlayer.java` (154), `core/enchants/RaiderDamageEnchant.java`
//! (41) et `api/enchants/ModEnchants.java` (66). Ce module ne rejoue pas la moitié
//! déjà portée de ce lot : il porte ce qui **manquait**, et il le dit ligne par ligne.
//!
//! # Ce qui était déjà là, et où (la prémisse du brief est fausse)
//!
//! Le brief demande de « porter la règle de menace » et signale que `ThreatTable`
//! apparaît dans `entity_mobs/life.rs`. **`life.rs` ne la porte pas** : sa ligne 36
//! dit exactement l'inverse — « No `ThreatTable` (`src/entity_ai/threat.rs` carries
//! it) ». **Cinq des six classes du lot** étaient déjà portées ; la sixième,
//! `IThreatTableEntity`, l'est ici :
//!
//! | Classe Java | Lignes | Où elle est portée | Ce qu'elle porte |
//! | --- | --- | --- | --- |
//! | `ThreatTable.java` | 280 | [`crate::entity_ai::threat`] (1 368 L, 30 tests) | la table, les cadeaux distance/PV, la marge de 10 %/30 %, l'oubli à 2 400 ticks |
//! | `ThreatTableEntry.java` | 96 | `crate::entity_ai::threat::Entry` | `threat`, `entity`, `lastSeen`, `BASE_THREAT = 10` |
//! | `IThreatTableEntity.java` | 14 | **ici**, [`carrier`] | le crochet, et le refus nommé quand l'entité n'a pas de table |
//! | `AttackingPlayer.java` | 154 | [`crate::game_events::attacking_player`] (941 L) | `isValidAttack`, les gardes, `removeGuard` qui ajoute (bug Java conservé) |
//! | `RaiderDamageEnchant.java` + `ModEnchants.java` | 41 + 66 | [`crate::items::enchant`] | les quatre littéraux, `1 + niveau / 5`, `VERY_RARE` |
//!
//! Restait **la moitié « colonie »**, celle que `attacking_player.rs` nomme
//! explicitement comme le travail d'un autre module (« the colony half … is
//! `Colony.java:660-685` and `:1699-1768`, and it is **not** here »). Elle n'existait
//! nulle part : `src/wire_tick/mod.rs:122` la déclare « absent : visitingPlayers n'est
//! pas porté », et aucun `attacking_players` n'apparaît dans `src/`. C'est elle que ce
//! module porte, plus les cinq sites d'appel qui la lisent.
//!
//! # La carte
//!
//! | Module | Java | Ce qu'il répond |
//! | --- | --- | --- |
//! | [`carrier`] | `IThreatTableEntity.java:6-14`, `ThreatTable.java:14`, `:194-197` | qui porte une table, et l'écriture que `:196` demande |
//! | [`registry`] | `Colony.java:277`, `:660-685`, `:1699-1713`, `:1722-1726`, `:1737-1768`, `:1775-1778` | le livre des attaquants, l'oubli des visiteurs, les trois messages |
//! | [`gate`] | `ColonyPermissionEventHandler.java:457-477`, `:606-625`, `AbstractEntityAIGuard.java:807-847`, `EntityCitizen.java:1303-1344`, `IGuardBuilding.java:24-36` | ce qu'un attaquant déclenche, et ce que la colonie répond |
//!
//! # Ce que le module est, et n'est pas
//!
//! Comme le reste de ce port, il **décide et n'exécute pas** : il rend des
//! [`gate::Protection`], des [`registry::Notice`], des [`registry::Sweep`], et
//! l'appelant envoie le message, annule l'événement, retire le visiteur. Aucun
//! `mod_api` n'est importé ; ce qui manque à l'exécution est dans `MANQUANT.md`.
//!
//! **Une prémisse de plus est fausse**, et le code le montre : `removeGuard` n'ajoute
//! pas seulement, il est le seul endroit du Java qui grandit la liste sans test —
//! [`crate::game_events::attacking_player`] le conserve déjà tel quel. Et
//! `isColonyUnderAttack` reste vrai après une défense (voir
//! [`registry::AttackingPlayers::is_colony_under_attack`]).

pub mod carrier;
pub mod gate;
pub mod registry;

pub use carrier::{register_owner, Holder, NoTable, Subject, ThreatCarrier};
pub use gate::{
    attack_citizen_outcome, citizen_takes_player_damage, citizen_versus_citizen, guard_attackable,
    guard_takes_damage, protection, AttackSubject, CitizenHit, CitizenOnCitizen, DamageAnswer,
    DamageRefusal, HitReason, PlayerHit, Protection, ProtectionFacts,
};
pub use registry::{
    is_valid_attacking_guard, is_away, AttackingPlayers, Notice, Refusal, Sweep, AWAY_LIMIT,
    DEFENDED_MESSAGE, GUARD_GROUP_SIZE_MESSAGE, ATTACK_START_MESSAGE,
};

#[cfg(test)]
mod tests;
