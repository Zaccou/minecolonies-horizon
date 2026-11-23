//! Les camps de raid et leurs peuples : la table que six dossiers Java écrivent
//! et qu'aucune de leurs 36 classes ne dit.
//!
//! Portée Java : `core/entity/mobs/camp/` (22 fichiers, 570 lignes) et
//! `core/entity/mobs/raider/` (22 fichiers, 591 lignes) — **1 161 lignes**, dont
//! 8 `package-info` et **36 classes concrètes** (`Entity*.java`), 18 de chaque côté.
//! La plus longue fait 44 lignes (`raider/norsemen/EntityNorsemenChiefRaider.java`)
//! et aucune ne fait autre chose que : un constructeur, parfois `initStatsFor`,
//! parfois un `MovementHandler`, et trois lignes de fantaisie (le `2` des archères
//! amazones, le `penetrateFluids` des noyés, le nom « Davy Jones »).
//!
//! # Ce que cette tranche apporte : la jointure, pas une deuxième copie
//!
//! **Trois modules portaient déjà ces 36 classes avant moi**, et je ne les rejoue
//! pas. Le tableau ci-dessous est le contrat de ce module : tout ce qui est à
//! droite existe, et `src/camps` ne fait que le répondre par *peuple et classe*.
//!
//! | Question | Module qui la porte | Depuis quand |
//! | --- | --- | --- |
//! | les 36 id de registre, la classe Java, le rôle, `archer`, `variant`, l'équipement | [`crate::entity_mobs::types`] (`KINDS`), [`crate::entity_mobs::equipment`] | T2 |
//! | la vie, l'armure, les dégâts, `camp_stats` | [`crate::entity_mobs::stats`] (T1) | T1 |
//! | la portée de tir, la cadence, le percement, le compteur de vol | [`crate::entity_mobs_behaviour::fight`] (T5) | T5 |
//! | la boîte du camp, la marche, les buts | [`crate::entity_mobs_behaviour::walk`], [`crate::entity_mobs_behaviour::goals`] | T5 |
//! | les neuf maillages, les quatre animations | [`crate::raider_models`] | T6 |
//! | la texture et le renderer des 36 ids | `crate::render::entities::RENDERERS` | — |
//! | faire apparaître, équiper, ticker, tuer | [`crate::entity_mobs::spawn`], [`crate::entity_mobs::life`] | T3, T4 |
//!
//! Ce module ajoute **trois choses qu'aucun des trois ne pouvait porter** :
//!
//! 1. **la clé `(peuple, classe)`** — six peuples × trois classes = 18 cellules,
//!    chacune avec deux types de registre. Java n'a ni enum de peuple ni enum de
//!    classe ; il a six dossiers et cinq `RaiderType`. [`peuples::Troupe`] ;
//! 2. **les 36 fichiers de classe avec leur plage de lignes** — la demande du
//!    brief, et la seule donnée qui n'existait nulle part :
//!    [`peuples::FICHIERS`] ;
//! 3. **le côté camp** : ses stats ([`camp::camp_stats_pour`], qui donne enfin un
//!    appelant à une fonction qui attendait cette tranche), son absence de
//!    despawn ([`camp::despawn_ticks`]), son unique porte d'entrée
//!    ([`camp::OEUFS`]), et ses 15 types de dégâts sur 18.
//!
//! # « Le camp auquel il appartient » : il n'y en a pas
//!
//! Le brief demande le camp **auquel** chaque classe appartient, comme s'il
//! existait un objet camp. Mesure, trois fois :
//!
//! - **aucune classe de camp** : `find . -iname '*camp*' -name '*.java'` rend
//!   `ItemSupplyCampDeployer` (le camp du **joueur**), `CampWalkAI` (le but de
//!   marche) et `IColonyCampFireRaidEvent` (l'événement du feu de camp). Aucun
//!   n'est un objet que possède un raider ;
//! - **aucun champ de camp** sur l'entité : les trois champs qui attachent un mob
//!   à quelque chose (`colony`, `eventID`, `spawnPos`) sont sur
//!   `AbstractEntityMinecoloniesRaider.java:84`, `:104`, `:86`, donc **raid
//!   seulement**. `AbstractEntityMinecoloniesMonster` n'a que `spawnPos`
//!   (`:86`) ;
//! - **aucun spawn par du code** : les 18 types de camp ne sont pas dans
//!   `ModEntities.getRaiders()` (`:125-148`, 18 entrées, toutes de raid), aucun
//!   événement ne les nomme, aucune structure JSON ne les nomme.
//!
//! **Le camp, c'est la boîte de 21 × 11 × 21 blocs autour de `spawnPos`** que
//! `CampWalkAI.java:48-54` fait arpenter toutes les 600 tiques. Tout le reste du
//! « camp » est un œuf créatif. [`camp`] le détaille, et le `RAPPORT.md` le chiffre.
//!
//! # Les trois vraies différences entre un camp et son raid jumeau
//!
//! Sur 18 paires, **trois** divergent, et ce sont **les trois classes d'un seul
//! peuple** : les nordiques. Les deux constantes qui font la différence
//! (`BASE_NORSE_ARMOR = 15`, `NORSE_HEALTH_REDUCTION_FACTOR = 1.25`) sont
//! déclarées **dans la classe de raid du chef**
//! (`raider/norsemen/EntityNorsemenChiefRaider.java:20-21`) et importées par les
//! deux autres classes de raid ; **aucune classe de camp ne les importe**.
//!
//! | Cellule | Raid | Camp | Pourquoi |
//! | --- | --- | --- | --- |
//! | chef nordique (`norsemenchief`) | armure `difficulty * 2 + 15`, vie inchangée | armure `difficulty * 2`, vie × 1,5 | `EntityNorsemenChiefRaider.java:38-41` contre `EntityNorsemenChief.java:32-35` |
//! | combattant nordique (`shieldmaiden`) | vie ÷ 1,25 puis armure 15 | rien : la règle de base | `EntityShieldmaidenRaider.java:31-32` contre `EntityShieldmaiden.java` (aucun `initStatsFor`) |
//! | archer nordique (`norsemenarcher`) | vie ÷ 1,25 | rien | `EntityNorsemenArcherRaider.java:30` contre `EntityNorsemenArcher.java` (aucun `initStatsFor`) |
//!
//! Les 15 autres paires répondent **la même variante** des deux côtés — un chef
//! reste un chef, une momie reste une momie. C'est
//! [`peuples::Troupe::ecart`] qui répond, et
//! `tests::the_whole_norsemen_people_diverges_and_no_other_cell_does` qui le tient.
//!
//! # La table des peuples en une page
//!
//! Ordre de [`peuples::Peuple::TOUS`] et de [`peuples::Classe::TOUTES`]. « id de
//! base » est le suffixe du raid : le camp est `camp` + ce suffixe, 18 fois sur 18.
//!
//! | Peuple | Chef | Combattant | Archer |
//! | --- | --- | --- | --- |
//! | amazones | `amazonchief` (arc) | `amazonspearman` (lance, **à distance**) | `amazon` (arc) |
//! | barbares | `chiefbarbarian` (épée de chef + cottes) | `barbarian` (hache de pierre) | `archerbarbarian` (arc) |
//! | pirates noyés | `drownedchiefpirate` (cimeterre) | `drownedpirate` (cimeterre) | `drownedarcherpirate` (arc) |
//! | égyptiens | `pharao` (sceptre) | `mummy` (**rien**) | `archermummy` (arc) |
//! | nordiques | `norsemenchief` (hache de pierre) | `shieldmaiden` (hache de pierre) | `norsemenarcher` (arc) |
//! | pirates | `chiefpirate` (cimeterre + 4 pièces) | `pirate` (cimeterre) | `archerpirate` (arc) |
//!
//! Trois cellules surprendront un lecteur pressé, et elles sont mesurées, pas
//! choisies : **le combattant amazone est un lanceur** (donc `IRangedMobEntity`,
//! avec les deux buts de combat), **le chef amazone et le pharaon portent un arc**
//! (`IAmazonChief` et `IPharaoEntity` étendent `IArcherMobEntity`, et la branche
//! arc de `RaiderMobUtils.java:165` passe avant celle des chefs), et **la momie ne
//! porte rien** (`IMeleeMummyEntity` n'est testé par aucune branche de
//! `setEquipment`).
//!
//! # Ce que ce module ne fait pas
//!
//! Aucun `mod_api`. Comme [`crate::entity_ai`] et
//! [`crate::entity_mobs_behaviour`], il **décide et n'exécute pas** : il rend une
//! `&'static Kind`, un `InitStats`, un `Walk`, un `Option<&Model>`. Il ne spawn
//! rien, ne tick rien, n'écrit rien dans `data/`. Ce qui manque pour aller
//! jusqu'au monde est dans `MANQUANT.md` — et, pour cette tranche, **rien ne
//! manque au SDK** : les seuls trous sont des fichiers de contenu, déjà listés par
//! `entity_mobs/MANQUANT.md` §8.

pub mod camp;
pub mod peuples;

#[cfg(test)]
mod tests;

pub use camp::{
    attributs_par_defaut, camp_marche, camp_stats_du_kind, camp_stats_pour, despawn_ticks, oeuf,
    part_quand_loin, taille_de_la_boite, types_de_degats, Oeuf, OEUFS,
};
pub use peuples::{
    Classe, Cote, Ecart, Fichiers, Peuple, Refus, Troupe, DOSSIER_CORE, FICHIERS,
};

/// Le nombre de cellules du tableau : six peuples × trois classes.
pub const CELLULES: usize = 18;

/// Le nombre de classes Java de la source : 18 de raid, 18 de camp.
pub const CLASSES_JAVA: usize = 36;
