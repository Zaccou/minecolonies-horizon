//! Les trois entités d'effet du mod : la flèche personnalisée, la flèche enflammée et
//! la potion du druide.
//!
//! Java de référence : `core/entity/other/` — `CustomArrowEntity.java` (191 lignes),
//! `DruidPotionEntity.java` (177), `FireArrowEntity.java` (36). 404 lignes pour trois
//! classes, dont **aucun nom n'apparaissait dans le code du port** avant ce module
//! (`grep -rn "DruidPotion" src/` ne rendait qu'une ligne de
//! `crate::entity_ai/MANQUANT.md`).
//!
//! | Fichier | Java | Ce qu'il décide |
//! | --- | --- | --- |
//! | [`arrow`] | `CustomArrowEntity.java` | la durée de vol et de sol, la division qui annule la vitesse, le perce-armure, le rappel de touche, la non-persistance, la chute |
//! | [`fire_arrow`] | `FireArrowEntity.java` | où la flèche naît, et ce qu'elle laisse ramasser |
//! | [`potion`] | `DruidPotionEntity.java` | la trajectoire, la boîte, la portée, l'atténuation, les effets et leur ordre, les refus |
//!
//! # La résolution du toucher, qui est la question des trois
//!
//! Un projectile ne sert qu'à une chose : décider **qui** est touché, **avec quoi**, à
//! **quelle distance**, et **pourquoi pas** les autres. Les trois règles sont ici, et
//! elles ne se ressemblent pas :
//!
//! | Question | Où | Réponse |
//! | --- | --- | --- |
//! | qui touche une entité, et de quel coup ? | [`arrow::Arrow::on_hit_entity`] → [`arrow::Blow`] | la cible, le `hurt` perce-armure, le coup vanilla, la base restaurée |
//! | qui est touché dans la zone ? | [`potion::resolve`] → [`potion::Answer`] | chaque application ([`potion::Touch`]) et chaque écart ([`potion::Skip`]) |
//! | qui est touché par le feu ? | **nulle part** — voir ci-dessous | |
//!
//! Chaque refus porte un nom (`entity_other.arrow.*`, `entity_other.potion.*`,
//! `entity_other.fire_arrow.*`) et sa ligne Java. C'est ce qui rend un silence de Java
//! journalisable : la potion d'un non-druide, la cible morte, la cible hors portée,
//! l'effet qu'un prédicat refuse, la flèche sans lanceur.
//!
//! # Deux prémisses de la mission sont fausses, et le code le montre
//!
//! **1. « la flèche enflammée : la durée de feu, ce qu'elle allume, et le refus quand
//! la cible est immunisée. »** `FireArrowEntity` fait **36 lignes** et n'allume rien :
//! elle surcharge `setOwner` (position, `:27`) et `getPickupItem` (la pile laissée,
//! `:34`), et rien d'autre. La durée de feu est posée par les **appelants** —
//! `arrowEntity.setSecondsOnFire(10)` (`RaiderRangedAI.java:116`),
//! `arrow.setSecondsOnFire(...)` (`ItemPharaoScepter.java:142`) — et l'immunité est
//! celle du moteur (`entity_fire_immune`, `host/entities.rs:496`), pas une règle du
//! mod. Le port ne fabrique donc ni durée ni refus d'immunité : il nomme les deux
//! endroits où ils vivent, et [`fire_arrow`] ne décide que ce que Java lui confie.
//!
//! **2. « la flèche personnalisée : ce qu'elle emporte (effet, puissance, durée). »**
//! Elle n'emporte **aucun effet**. Ce qu'elle porte est une `baseDamage`, deux
//! drapeaux (perce-armure, inertie dans l'eau) et un rappel ; un effet sur une flèche
//! est celui d'une flèche trempée, que vanilla applique dans son propre
//! `onHitEntity`, hors de `CustomArrowEntity`. La « durée » de cette classe est celle
//! de **la flèche** (200 ticks de vol, 40 au sol), pas celle d'un effet. Le port garde
//! les deux durées et se tait sur l'effet, qui n'est pas là.
//!
//! # Ce que ce module est, et n'est pas
//!
//! Comme le reste du port, il **décide et n'exécute pas** : il rend des
//! [`arrow::Blow`], des [`arrow::Tick`], un [`potion::Shot`] et un
//! [`potion::Answer`]. L'appelant frappe (`entity_hurt`), allume
//! (`entity_set_remaining_fire_ticks`), ajoute l'effet (`living_add_effect`), lance la
//! potion (`spawn_projectile_from_rotation`) et joue le son. Aucun `mod_api` n'est
//! importé ici : rien de ce fichier ne touche un hôte, une horloge ou un fichier, ce
//! qui est la condition pour que chaque règle soit testable sans partie. Ce qui manque
//! à l'exécution est dans `MANQUANT.md`, avec ce qui était voulu.
//!
//! **Aucun aléa n'est tiré ici.** Java appelle `getRandom()` deux fois dans ces trois
//! classes — la hauteur du son de jet (`DruidPotionEntity.java:157`) et rien d'autre —
//! et les deux passages sont des faits : [`potion::throw_at`] reçoit `pitch_roll`.
//!
//! # Aucun site d'appel réel dans l'arbre — MANQUANT (M-8)
//!
//! Mesuré le 10/12/2026 : `grep -rn "crate::entity_other\|entity_other::" src/` ne
//! rend **aucun** match hors de ce dossier, et la seule mention externe du module est
//! sa déclaration (`src/lib.rs:194`). Les trois appelants Java existent, mais aucun
//! n'a d'équivalent exécutable dans le port : chacun y est réduit à des nombres purs,
//! et le seul hook de tick du mod (`src/lib.rs:519`, `entity_tick_pre`) ne route que
//! le citoyen (`src/wire_tick/citizen.rs:689`, filtré par `is_citizen` `:663`).
//! `spawn_projectile_from_rotation` n'est appelé nulle part dans `src/`.
//!
//! | Appelant Java | Ce qu'il exécute | Pendant actuel dans le port |
//! | --- | --- | --- |
//! | `DruidCombatAI.java:162` (`throwPotionAt`, effets `:56`/`:61` posés `:161`) | lance [`potion::throw_at`] | durée/inaccuracy seules (`src/entity_ai/combat.rs:624`, `:630`) |
//! | `RangeCombatAI.java:193`, `:218` (`createArrowForShooter` + `setBaseDamage`) | crée une `mcnormalarrow` (`CombatUtils.java:46-48`) et la tire | [`crate::entity_ai::combat::try_attack`] (`src/entity_ai/combat.rs:418`) décide et pose `swung`, ne tire rien |
//! | `RaiderRangedAI.java:106-126` (`setWaterInertia:109`, `setBaseDamage:112`, perce-armure et feu `:115-117`) | règle la flèche puis `shootArrow:126` | nombres purs (`src/entity_mobs_behaviour/fight.rs:131`, `:140`, `:146`, `:152`) ; son `MANQUANT.md` M-F : « Aucun projectile n'existe » |
//!
//! Brancher l'un d'eux demande ce qui manque déjà, et rien ici ne le fabrique :
//! une primitive de spawn acceptant les types-flèches (`MANQUANT.md` M-6 pour la
//! direction calculée de `throwPotionAt`, `src/entity_mobs/GAP_RAIDS.md` M-7 pour la
//! liste des types acceptés), le `leftOwner` (M-4), et un site d'appel dans un fichier
//! hors du périmètre de ce ticket (`src/lib.rs`, `src/wire_tick/`,
//! `src/render/entities.rs:169`, `:196`, `:206`, qui nomme encore les trois ids en
//! littéraux). Tant que ces trois conditions ne sont pas réunies, ce module reste
//! appelé uniquement par ses tests — c'est l'écart M-8, pas un branchement.

pub mod arrow;
pub mod fire_arrow;
pub mod potion;

/// Les trois types d'entité que `EntityInitializer` enregistre, dans l'ordre du
/// fichier : `minecolonies:firearrow` (`:189`), `minecolonies:mcnormalarrow`
/// (`:196`), `minecolonies:druidpotion` (`:203`).
///
/// **Les trois ids existent déjà ailleurs dans le port** — `render/entities.rs:169`,
/// `:196` et `:206` les nomment pour choisir un rendu — et ce module ne les réécrit
/// pas comme une vérité neuve : un test vérifie que [`crate::render::entities`]
/// connaît les trois, ce qui fait qu'une faute de frappe ici échoue au test au lieu de
/// produire une entité que le client ne dessine pas.
pub const FIRE_ARROW_TYPE: &str = "minecolonies:firearrow";

/// Le type de la flèche personnalisée (`EntityInitializer.java:196`).
pub const NORMAL_ARROW_TYPE: &str = "minecolonies:mcnormalarrow";

/// Le type de la potion du druide (`EntityInitializer.java:203`).
pub const DRUID_POTION_TYPE: &str = "minecolonies:druidpotion";

/// Les trois types, dans l'ordre du fichier d'enregistrement.
pub const ENTITY_TYPES: [&str; 3] = [FIRE_ARROW_TYPE, NORMAL_ARROW_TYPE, DRUID_POTION_TYPE];

pub use arrow::{
    Arrow, ArrowSource, Blow, Callback, Expiry, Pierce, Target, Tick, DEFAULT_WATER_INERTIA,
    GROUND_LIVE_TIME, MAX_LIVE_TIME,
};
pub use fire_arrow::{
    FireArrow, Refusal as FireArrowRefusal, Shooter, Stack as PickupStack, EYE_DROP,
};
pub use potion::{
    Answer, Candidate, Carried, EffectKind, Owner, Refusal as PotionRefusal, Shot, Skip, Splash,
    Touch, ADVERSE_EFFECTS, SUPPORT_EFFECTS,
};

#[cfg(test)]
mod tests;
