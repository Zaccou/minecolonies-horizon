//! Trois comportements isolés, chacun petit et sans voisin direct : la phrase de
//! mort d'un citoyen, la taille d'un navire pirate, et la boîte surlignée
//! temporaire.
//!
//! # Pourquoi un dossier à trois sujets
//!
//! Ce n'est pas un classement thématique, c'est une mesure : chacun des trois est
//! **orphelin** dans l'arbre actuel, et aucun des quatre endroits où l'on
//! l'attendrait ne le porte. Les voisins ont été lus avant d'écrire, et le tableau
//! ci-dessous dit ce qu'ils portent — pour que « pas de foyer » soit une
//! vérification et pas une impression.
//!
//! | Sujet | Fichier | Java | Les voisins lus, et ce qu'ils portent |
//! | --- | --- | --- | --- |
//! | [`death_message`] | la clé de la phrase de mort, l'ordre des branches, le tueur | `CitizenCombatTracker.java` (124) | `entity::visitor::lifecycle` porte la mort d'un **visiteur** (`VisitorCitizen.die:562-586`) et nomme `cause.getMsgId()` sans jamais choisir de clé ; `entity_mobs::damage` porte le **coup** (`hurt`), pas la phrase ; `graves` la tombe ; `citizens::state` le statut ; `manager_04::events` **range** le fait (`Description.cause`, `KEY_DEATH_CAUSE = "deathCause"`, `CitizenDiedEvent.java:23`, `:62`) mais reçoit la chaîne déjà faite — c'est précisément la chaîne que [`event_cause`] produit et que personne ne produisait |
//! | [`ship_size`] | les trois tailles, leurs cinq implications, le refus d'un ordinal inconnu | `ShipSize.java` (93) | `manager_03::raid` porte les seuils de `RaidManager` et déclare déjà `SMALL_HORDE_SIZE`/`BIG_HORDE_SIZE` ; `events::raid` la machine d'état d'un raid ; `camps` le raid de camp barbare ; `raider_models` les modèles clients. Aucun ne porte l'énumération du navire |
//! | [`timed_box`] | la charge utile de la boîte et son branchement au gestionnaire | `TimedBoxRenderData.java` (93) | `manager_01::highlight` porte `HighlightManager` (conteneur, durées, ordre des trois appels) ; `render::overlay` les règles des overlays ; `ui_window_03::inventory` la couleur de la loupe ; `ui_window_07::supplies` les fautes de placement. Les quatre existent, la boîte elle-même n'était nulle part |
//!
//! # Trois prémisses du brief, vérifiées
//!
//! 1. « aucune occurrence de ces noms dans le code » — vrai pour les trois noms de
//!    classe. Mais **`HighlightManager` est déjà porté** (`crate::manager_01::highlight`,
//!    13 tests) et **`HighlightManager`/`TimedBoxRenderData` sont déjà nommés comme
//!    manquants** dans `ui_window_03/MANQUANT.md:118-121` et `manager_01/MANQUANT.md`.
//!    Ce qui n'existait pas est la **charge utile** de la boîte, pas son
//!    gestionnaire : [`timed_box`] ne recopie donc ni les durées ni l'ordre du
//!    retrait, il s'y branche et le prouve par des tests qui traversent le vrai
//!    `Highlights::frame`.
//! 2. « la taille d'un navire pirate » — `ShipSize` est bien absent, mais deux de ses
//!    trois constantes de horde sont déjà déclarées par `manager_03::raid` et sont
//!    **réutilisées** ici : seule `MEDIUM_HORDE_SIZE` (10) manquait.
//! 3. « les messages de mort d'un citoyen » — il y a **deux** phrases, pas une : celle
//!    du traqueur, envoyée aux managers (`EntityCitizen.java:1591`), et celle du
//!    journal de l'hôtel de ville (`:1631`), qui passe par `DamageSource` et n'a pas
//!    la branche de chute. Elles divergent sur une chute mortelle, et c'est un test.
//!
//! # Ce que ces trois fichiers sont, et ne sont pas
//!
//! Des **règles et des données**, sans un seul appel à l'hôte : pas de
//! `LevelRef`, pas d'entité, pas de tampon de rendu, pas de fichier. C'est le même
//! contrat que `crate::colony`, `crate::inventory` et `crate::manager_01`, et ce qui
//! permet à chaque règle d'être tenue par un test sans jeu, sans wasm et sans
//! ressource préparée.
//!
//! Ce qui manque pour les *exécuter* est dans `MANQUANT.md` : aucune requête de tag
//! de type de dégâts pour la phrase de mort, pas de `GREATER` de profondeur pour la
//! passe fantôme de la boîte, pas de texte dans le monde du tout. Ce qui n'a pas pu
//! être vérifié est dans `RAPPORT.md`, y compris l'intérieur de
//! `CombatTracker.getMostSignificantFall` et la liste de `FallLocation`, deux
//! morceaux vanilla absents de cette machine.

pub mod death_message;
pub mod ship_size;
pub mod timed_box;

pub use death_message::{
    death_message as citizen_death_message, event_cause, localized_death_message, most_significant_fall,
    name_component, Arg, Blow, Entry, Kind, Line, Link,
};
pub use ship_size::{
    from_saved_ordinal, landing_allowed, ship_for_raider_amount, Refusal, ShipSize, Wave,
};
pub use timed_box::{
    fault_box, locate_box, locate_inventory, place_faults, pos_key, Pass, Segment, TimedBox,
};
