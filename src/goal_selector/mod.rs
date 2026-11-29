//! Le sélecteur de buts : la règle qui décide **quels buts tournent**, et pourquoi.
//!
//! Java référence : `api/entity/CustomGoalSelector.java`, **292 lignes**, un
//! remplacement du `GoalSelector` vanilla pour la performance (« about 6 times
//! faster », `:195-197`). Son nom n'apparaissait nulle part dans le port avant ce
//! module, alors que chaque module d'IA en dépend : `src/entity_ai`, `src/ai`,
//! `src/ai_work_01`..`src/ai_work_12`, `src/pathfinding`.
//!
//! | Fichier | Ce qu'il porte | Tests |
//! | --- | --- | --- |
//! | [`flags`] | les quatre `Goal.Flag`, le masque, le calcul d'incompatibilité | 11 |
//! | [`table`] | la table mesurée : citoyen, visiteur, cheval, cibles hostiles | 12 |
//! | [`selector`] | `tick`, démarrage, arrêt, refus nommés, `importFrom` | — (dans `tests`) |
//! | [`part`] | la part d'entité qui remet la table du citoyen au sélecteur du jeu | 3 |
//! | `tests` | les 20 scénarios de bout en bout, chacun citant sa ligne | 20 |
//!
//! ## La règle en quatre phrases
//!
//! 1. **Un but par drapeau** (`:40`). Un but réclame des drapeaux ; le sélecteur
//!    retient qui tient chaque drapeau (`:42`). Deux buts qui réclament le même
//!    drapeau ne peuvent pas tourner ensemble.
//! 2. **La priorité est un entier, plus petit = plus fort** (`:186`,
//!    `canBeReplacedBy` strict). Un but qui démarre arrête les détenteurs de ses
//!    drapeaux s'il est plus fort qu'eux ; s'il est de force égale ou moindre, il
//!    attend.
//! 3. **Le démarrage est échantillonné, l'arrêt non** : `counter == 1` (`:217`),
//!    donc une tique sur quatre, alors que l'arrêt (`:211`) et la tique des buts en
//!    cours (`:229`) sont vérifiés à chaque tique. C'est tout le gain de vitesse.
//! 4. **Les drapeaux désactivés** (`:57`, `:160-173`, `:258-292`) empêchent un but
//!    de démarrer et arrêtent celui qui tourne — mais **pas** un but sans drapeau,
//!    qui ne consulte jamais le tableau (`:218`).
//!
//! ## Ce qui est déjà porté ailleurs, et pourquoi ce n'est pas recopié ici
//!
//! - [`crate::entity_ai::goals`] porte les **priorités internes à un but**, c'est-à-dire
//!   l'ordre des transitions d'une machine à états (`goals.rs:29-44`, et sa doctrine
//!   `goals.rs:4-8` : « Java's priority is *registration order* »). C'est un autre
//!   axe : le sélecteur choisit *quel* but tourne, la table d'états choisit *quelle
//!   transition* part. Aucun des deux ne peut remplacer l'autre, et ce module ne
//!   redéclare aucune de ses tables.
//! - [`crate::ai::state::Machine`] est la machine d'un métier, un cran plus bas.
//! - [`crate::entity_mobs_behaviour::goals`] est le **seul** module qui modélisait
//!   déjà la clé du sélecteur (`goals.rs:8-13` : « une priorité Java n'est pas un
//!   rang, c'est une clé »), avec `ordered`, `ties` et `goals_for` pour les
//!   monstres. Il porte l'**enregistrement**, pas la **sélection** : ni drapeaux, ni
//!   préemption, ni compteur, ni arrêt. C'est exactement le trou que comble ce
//!   module ; [`table::ambiguities`] généralise son [`ties`] aux drapeaux, et les
//!   lignes de `MobAIRegistry` pourraient s'y brancher (voir `MANQUANT.md`).
//! - [`crate::entity_ai::avoid`] porte le **comportement** d'`EntityAIFloat` ; ce
//!   module ne dit que *quand* il a le droit de tourner.
//!
//! ## Ce que ce module ne fait pas
//!
//! Aucun `mod_api` : comme [`crate::entity_ai`], ce sont des décisions et leurs
//! raisons. Ce qu'il faudrait pour *exécuter* un but (faire marcher, regarder,
//! sauter) est nommé dans `MANQUANT.md` avec la primitive qui manque.

pub mod flags;
pub mod part;
pub mod selector;
pub mod table;

#[cfg(test)]
mod tests;

pub use flags::{Flag, Flags, RepeatedFlag, FLAG_COUNT};
pub use part::{citizen_goals, CitizenPart, CITIZEN_ENTITY};
pub use selector::{
    can_be_replaced_by, Entry, EntryId, Event, GoalId, Refusal, Report, Row, Selector, StopReason,
    Trace, Use,
};
pub use table::{
    ambiguities, in_lane, Ambiguity, GoalKind, Lane, Registration, Table, CAVALRY_HORSE, CITIZEN,
    HOSTILE_TARGETS, TABLES, VISITOR,
};
