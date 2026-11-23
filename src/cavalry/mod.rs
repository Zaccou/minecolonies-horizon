//! Le cheval de cavalerie des raids, porté **comme un état et des transitions**.
//!
//! Java référence : `core/entity/other/cavalry/CavalryHorseEntity.java` — **1 182
//! lignes, une classe**, `CavalryHorseEntity extends Horse implements
//! IManagedAnimal<CavalryHorseEntity>, ICitizenJobMount` (`:83`) — plus les six
//! fichiers qui la lisent ou la font vivre.
//!
//! ```text
//!   spec.rs         une quarantaine de nombres et douze formules, chacun avec sa
//!                   ligne, plus les valeurs déjà portées ailleurs et réutilisées
//!   state.rs        l'état : ce que le monde donne, ce que la classe décide,
//!                   et la phase dérivée des cinq gardes des buts
//!   transitions.rs  apparaître, s'enregistrer, monter, descendre, mourir,
//!                   encaisser, se préparer, rentrer, flâner — et leurs refus
//!   persistence.rs  les deux tags que la bête porte, les cinq faits que la colonie
//!                   garde (registre déjà porté), et ce qu'un rechargement perd
//!   MANQUANT.md     ce que le SDK ne sait pas exprimer, signature à l'appui
//!   RAPPORT.md      ce que la classe est vraiment, et les quatre prémisses du
//!                   briefing qu'elle refuse
//! ```
//!
//! # Pourquoi ce module existe alors que `src/ai_work_10` la citait déjà
//!
//! `src/jobs/kinds/militaire.rs` cite `CavalryHorseEntity` pour ses nombres de
//! combat (`CAVALRY_HP_BONUS`, `MOUNT_DAMAGE_SPLIT`) et `src/ai_work_10` pour ce
//! que l'**étable** lit d'elle (`PenAnimal::has_cavalry_rider`,
//! `combat_cooldown`, `needs_health_training`). Aucun des deux ne porte la bête :
//! l'un est la table du métier, l'autre les faits que le palefrenier observe.
//!
//! Ce module est le troisième côté du même objet, et il ne les double pas :
//!
//! | Ce que la bête est | Où c'est porté | Ce module en fait |
//! | --- | --- | --- |
//! | les 3 nombres de combat du cavalier | `crate::jobs::kinds::militaire` | **les réutilise** ([`MOUNT_DAMAGE_SPLIT`]) |
//! | le seuil `.66` et la récupération d'un objet de cuir | `crate::ai_work_10::stablemaster` | **les réutilise** ([`COMBAT_READINESS_THRESHOLD`]) |
//! | les modificateurs d'attribut | `crate::util::attributes` | **les réutilise** (`remove_named`, `clamped_health`, `add_modifier`) |
//! | le registre des animaux et les six clés d'`AnimalData` | `crate::manager_03::animal` | **les réutilise** (`Entry`, `KEY_OWNER`, `Uuid`) et lui demande l'enregistrement |
//! | l'enregistrement à la colonie des **raiders** | `crate::entity_mobs` | étendu ici à un animal géré, avec le même attachement |
//! | la bête elle-même | **ici** | l'état, les transitions, les refus, la sauvegarde |
//!
//! Le seul point où les deux se touchent sans se doubler :
//! `createFromVanilla` (`:660-756`) est *appelé* par le palefrenier
//! (`EntityAIWorkStablemaster.java:281`) et **défini** ici.
//!
//! # Les quatre prémisses du briefing que le Java refuse
//!
//! 1. **« ses attributs, son équipement, sa selle »** — les attributs sont bien
//!    là (santé × 1,25, vitesse × 1,25, saut 0,7, marche 1,1 : `:681-720`) mais
//!    **la selle et l'équipement ne sont pas dans cette classe**. Mesuré :
//!    `grep -rn "SADDLE\|isSaddled\|setSaddle"` sur `com/minecolonies` ne rend
//!    que deux générateurs de données (`DefaultItemTagsProvider.java:197`,
//!    `DefaultResearchProvider.java:902`). Ce que la classe ajoute à l'apparence
//!    n'est pas un équipement mais une **jauge** : `CavalryOverlayLayer.java:48-53`
//!    dessine `1 - cooldown/threshold` en cinq segments de texture, et c'est la
//!    seule « pièce d'équipement » du lot.
//! 2. **« un drapeau de monte »** — il n'y a pas de booléen « monté ». Ce qui
//!    existe est `getPassengers()` (`:341`, `:337`) et
//!    `getControllingPassenger()` (`:535`), deux réponses du monde, et
//!    `hasCavalryRider()` (`:339-354`) qui teste le **premier** passager contre
//!    `JobCavalry`. Aucune ligne n'écrit de drapeau.
//! 3. **« la fuite »** — il n'y en a pas. Voir `transitions.rs` : le seul
//!    « lâcher » est [`CavalryHorse::tick`] qui **désarçonne** quand la bête n'est
//!    pas prête (`:530-533`), et c'est l'inverse d'une fuite — elle reste.
//! 4. **« le retour à l'état sauvage après un délai »** — il n'existe pas :
//!    `shouldBeSaved()` rend **toujours** vrai (`:836-840`) et rien n'écrit
//!    `setTamed(false)`. Le délai réel est [`spec::LINGER_AFTER_DISMOUNT`] =
//!    6 000 ticks (`ReturnToStableGoal.java:47`) et il mène à l'**écurie** :
//!    [`CavalryHorse::wants_to_return_home`].
//!
//! Les quatre sont développées dans `RAPPORT.md`, avec la mesure de chacune.
//!
//! # Ce que ce module ne fait pas, et pourquoi
//!
//! **Aucun rendu.** `getStandingEyeHeight` (`:382-386`) et
//! `getPassengersRidingOffset` (`:444-451`) sont deux méthodes client : le port en
//! garde l'arithmétique ([`spec::riding_offset`]) et laisse le modèle au moteur.
//!
//! **Aucun `data/`.** Le type `minecolonies:cavalry_horse` est enregistré
//! `MobCategory.CREATURE`, `sized(0.70, 1.6)` (`EntityInitializer.java:147-151`) :
//! c'est une ligne de contenu, pas de code, et le port la consigne dans
//! `RAPPORT.md` §5 sans écrire le JSON.
//!
//! **Aucune IA de but.** `registerGoals` (`:186-200`) pose huit buts vanilla et
//! deux buts maison (`ReturnToStableGoal`, `CavalryStrollGoal`). Le SDK **sait** les
//! héberger — `EntityPart::register_goals`, le trait `Goal` et `GoalContext`
//! (`crates/horizon-mod-vocab/src/entity/goals.rs:1-80`, `:156-273`), plus
//! `mob_add_goal` / `mob_remove_goal` (`host/mobs.rs:273-304`) — donc ce n'est pas
//! une primitive manquante : c'est une tranche qui n'est pas faite. Ce module porte
//! les **décisions** des deux buts
//! ([`CavalryHorse::wants_to_return_home`], [`CavalryHorse::is_free_to_roam`],
//! [`upcoming_path_requires_climbing`]) et laisse les objets `Goal` à qui les écrira.
//!
//! **Aucun appel d'hôte.** Comme `crate::entity_mobs::state`, ce module ne connaît
//! ni `Host`, ni `LevelRef`, ni hook : il rend des valeurs que l'appelant traduit en
//! `entity_start_riding`, `entity_eject_passengers`, `entity_hurt` ou
//! `living_set_attribute_base`. Tout ce qui manquerait à cette traduction est dans
//! `MANQUANT.md`.

pub mod persistence;
pub mod spec;
pub mod state;
pub mod transitions;

#[cfg(test)]
mod tests;

pub use persistence::{
    Restored, Reload, Saved, ATTACHMENT_NAME, CAVALRY_HORSE, NAMESPACE,
};
pub use spec::{
    Blow, PathingProfile, CAVALRY_CORNER_PENALTY, CAVALRY_RANGED_DAMAGE_VULNERABILITY,
    COMBAT_READINESS_THRESHOLD, LINGER_AFTER_DISMOUNT, MOUNT_DAMAGE_SPLIT,
    RESERVATION_EXPIRATION_LIMIT,
};
pub use state::{CavalryHorse, Job, Phase, Reservation, Rider, Uuid};
pub use transitions::{
    from_vanilla, upcoming_path_requires_climbing, Blown, BlowRefusal, Discard, Enrolment,
    LadderNode, MateCandidate, MountRefusal, Registration, ReserveRefusal, ReturnRefusal,
    RiderDeath, RiderSplit, SpawnRefusal, SpawnedFlags, TickOutcome, Training, TrainingRefusal,
    VanillaHorse,
};
