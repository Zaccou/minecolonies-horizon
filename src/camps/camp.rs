//! Le côté camp : ce qu'un raider de camp a de différent de son jumeau de raid,
//! mesuré ligne par ligne.
//!
//! Le brief demande « le camp auquel il appartient ». **Java n'a pas d'objet
//! camp.** Mesuré trois fois :
//!
//! 1. aucune classe de camp (`find . -iname '*camp*' -name '*.java'` → trois
//!    fichiers, aucun n'est un camp : `ItemSupplyCampDeployer` est le camp
//!    **du joueur**, `CampWalkAI` est le but de marche, `IColonyCampFireRaidEvent`
//!    est l'événement du feu de camp) ;
//! 2. aucun champ de camp sur l'entité : `AbstractEntityMinecoloniesMonster`
//!    (422 lignes) n'a ni colonie, ni id d'événement, ni position de camp — ces
//!    trois champs sont sur `AbstractEntityMinecoloniesRaider` (`:84`, `:104`,
//!    `:86`) ;
//! 3. aucun spawn par du code : les 18 types de camp sont absents de
//!    `ModEntities.getRaiders()` (`api/entity/ModEntities.java:125-148`, 18
//!    entrées, toutes de raid) et ne sont construits nulle part hors de
//!    [`OEUFS`].
//!
//! **Le camp, c'est une boîte de 21 × 11 × 21 blocs autour du point de spawn.**
//! `CampWalkAI.java:48-52` :
//!
//! ```text
//! startPos = getSpawnPos() == null ? blockPosition() : getSpawnPos()
//! box      = startPos.offset(-10, -5, -10) .. startPos.offset(10, 5, 10)
//! walkToRandomPosWithin(10, 0.6, box)           // :54, toutes les 600 tiques (:40)
//! ```
//!
//! Déjà porté, et **non rejoué ici** : `entity_mobs_behaviour::walk::camp_box` et
//! `camp_walk`. Ce module ne fournit que le point d'entrée qui assemble les faits
//! ([`camp_marche`]) — personne ne construisait `CampFacts` hors des tests de
//! l'autre module.
//!
//! # Ce que ce fichier porte vraiment
//!
//! | Question | Réponse | Pourquoi ici |
//! | --- | --- | --- |
//! | quelles stats a un camp | [`camp_stats_pour`] | `stats::camp_stats` existait **sans appelant** (son en-tête le dit) et attendait cette tranche |
//! | est-ce qu'il despawn | [`despawn_ticks`] | un raid disparaît à 30 min ou sans colonie ; un camp, jamais |
//! | comment il apparaît | [`OEUFS`] | un œuf d'invocation créatif est la **seule** entrée des 18 types |
//! | quels dégâts il porte | [`types_de_degats`] | 15 des 18 en ont un, les trois noyés non |
//! | quels attributs il reçoit | [`attributs_par_defaut`] | Java donne aux 18 camps le constructeur d'attributs du **raider** |
//!
//! # Deux mesures qui contredisent la documentation existante
//!
//! - **`MineColonies.java:241-258` donne aux 18 types de camp
//!   `AbstractEntityMinecoloniesRaider.getDefaultAttributes()`** — le constructeur
//!   d'attributs de la classe **raid**, employé pour des entités qui n'en
//!   héritent pas. C'est sans effet (la méthode est `static` et ne lit aucun
//!   champ de l'instance), mais un port qui « corrige » en appelant
//!   `AbstractEntityMinecoloniesMonster.getDefaultAttributes()` doit savoir qu'il
//!   s'écarte de la source : les deux rendent **les mêmes six attributs**, et
//!   [`attributs_par_defaut`] les nomme d'après le fichier réellement lu.
//! - **Les 18 fichiers `data/minecolonies/horizon/entity_type/camp*.json` disent
//!   tous `minecraft:zombie`**, y compris les 7 archers et les 3 noyés. Or
//!   `entity_mobs::types::template_for` répond `minecraft:skeleton` pour 16 lignes
//!   et `minecraft:drowned` pour 6. La divergence est **globale** (les 36 fichiers
//!   disent zombie, pas seulement les 18 de camp) ; elle appartient à
//!   `entity_mobs/MANQUANT.md` §8, et ce module la **constate** sans la corriger :
//!   `data/` n'est pas à moi.

use crate::ai::facts::Pos;
use crate::entity_mobs::constants as k;
use crate::entity_mobs::stats::{camp_stats, InitStats};
use crate::entity_mobs::types::{Kind, KINDS};
use crate::entity_mobs_behaviour::walk::{camp_walk, CampFacts, CampMemory};
use crate::entity_mobs_behaviour::Walk;

use super::peuples::{Cote, Peuple, Refus, Troupe, Classe};

// ---------------------------------------------------------------------------
// 1. La passe de stats d'un camp
// ---------------------------------------------------------------------------

/// Les stats d'un camp, à partir de sa cellule et de la difficulté **du monde**.
///
/// `difficulte_monde` est `world.getDifficulty().getId()` : 0 paisible, 1 facile,
/// 2 normal, 3 difficile. Ce n'est **pas** le niveau de raid d'une colonie, et
/// c'est la seule chose qui compte ici — un camp n'a pas de colonie à qui
/// demander un niveau.
///
/// La ligne Java, dans le constructeur de la classe abstraite du peuple :
///
/// ```text
/// initStatsFor(BARBARIAN_BASE_HEALTH * (d + 0.1), d + 0.1, ATTACK_DAMAGE * d)
/// ```
///
/// avec, pour les six peuples, la même expression et six fichiers différents
/// ([`Peuple::source_stats_de_camp`]). L'arithmétique est
/// [`crate::entity_mobs::stats::camp_stats`], qui applique ensuite la variante de
/// la classe — les huit classes de camp qui redéfinissent `initStatsFor`.
///
/// **La variante est lue dans la table, pas passée par l'appelant** : un appelant
/// qui choisirait la variante lui-même pourrait donner à un chef de camp la règle
/// de son jumeau de raid — c'est exactement l'erreur que
/// `tests::the_norsemen_camp_chief_gets_the_plain_chief_rule` surveille, et elle
/// est réelle : le chef nordique de camp suit `Variant::Chief` quand le raid suit
/// `Variant::NorsemenChief`.
pub fn camp_stats_pour(troupe: Troupe, difficulte_monde: i32) -> Result<InitStats, Refus> {
    camp_stats_du_kind(troupe.kind(Cote::Camp)?, difficulte_monde)
}

/// La même chose depuis une ligne de [`KINDS`], en refusant un type de raid.
///
/// Le refus est nommé ([`Refus::PasUnCamp`]) et non silencieux : la passe de stats
/// d'un raid dépend du niveau de raid de la colonie, elle n'est pas calculable
/// ici, et rendre un nombre qui ressemble aurait l'air juste.
pub fn camp_stats_du_kind(kind: &Kind, difficulte_monde: i32) -> Result<InitStats, Refus> {
    if !kind.camp {
        return Err(Refus::PasUnCamp(kind.path.to_owned()));
    }
    Ok(camp_stats(difficulte_monde, kind.variant))
}

// ---------------------------------------------------------------------------
// 2. Le despawn : un raid s'en va, un camp reste
// ---------------------------------------------------------------------------

/// Combien de tiques avant que le mob disparaisse de lui-même, ou `None` quand il
/// ne disparaît jamais.
///
/// **Raid : 36 000 tiques, soit 30 minutes.** Deux conditions, toutes deux dans
/// `AbstractEntityMinecoloniesRaider` :
///
/// - `removeWhenFarAway` (`:201-205`) : `shouldDespawn() || (aire chargée &&
///   getColony() == null)` — un raider qui a perdu sa colonie disparaît ;
/// - `shouldDespawn` (`:219-222`) : `gameTime - worldTimeAtSpawn >=
///   TICKS_TO_DESPAWN`, et `worldTimeAtSpawn` reste à 0 tant que le raider n'a pas
///   été enregistré — donc la minuterie ne démarre qu'à l'enregistrement.
///
/// **Camp : jamais.** `AbstractEntityMinecoloniesMonster` (422 lignes) ne redéfinit
/// ni `removeWhenFarAway` ni `shouldDespawn` ; il appelle `setPersistenceRequired()`
/// dans son constructeur (`:97`), ce qui suffit à ce que vanilla ne le supprime
/// pas pour distance. La seule sortie d'un camp est la mort, ou la paix :
/// `shouldDespawnInPeaceful()` rend `true` (`:417-421`).
///
/// Conséquence concrète pour le port : un camp invoqué par œuf reste chargé
/// jusqu'à ce qu'on le tue, et ne « rentre » nulle part — sa boîte est tout ce
/// qu'il a.
pub const fn despawn_ticks(cote: Cote) -> Option<i64> {
    match cote {
        Cote::Raid => Some(k::TICKS_TO_DESPAWN.v()),
        Cote::Camp => None,
    }
}

/// `removeWhenFarAway` : le mob s'éloigne-t-il de lui-même ?
///
/// `sans_colonie` est la seule entrée variable — `getColony() == null` —, et elle
/// n'a de sens que pour un raid. Un camp répond `false` quoi qu'on lui dise, parce
/// que la méthode n'existe pas dans sa hiérarchie.
pub const fn part_quand_loin(cote: Cote, sans_colonie: bool) -> bool {
    match cote {
        Cote::Raid => sans_colonie,
        Cote::Camp => false,
    }
}

// ---------------------------------------------------------------------------
// 3. La marche dans le camp
// ---------------------------------------------------------------------------

/// Une tique de `CampWalkAI` : remplit la boîte au premier appel, puis demande une
/// marche aléatoire dedans.
///
/// Assemble [`CampFacts`] et [`CampMemory`] — les deux types que
/// `entity_mobs_behaviour::walk` exporte sans qu'aucun appelant ne les construise
/// hors de ses propres tests. La décision rendue est celle de
/// `entity_mobs_behaviour::walk::camp_walk` : ce module ne la recalcule pas.
///
/// `spawn` est `getSpawnPos()`, qui vaut `None` pour une entité qui n'a jamais été
/// enregistrée avec une colonie (`AbstractEntityMinecoloniesMonster.java:86`) —
/// c'est-à-dire **tous** les camps, puisqu'aucun ne s'enregistre. Le repli de Java
/// (`:50`) est donc celui qui sert toujours.
pub fn camp_marche(spawn: Option<Pos>, at: Pos, memoire: &mut CampMemory) -> Walk {
    let faits = CampFacts {
        spawn_pos: spawn,
        at,
    };
    camp_walk(&faits, memoire)
}

// ---------------------------------------------------------------------------
// 4. La seule entrée dans le monde : les œufs d'invocation
// ---------------------------------------------------------------------------

/// L'œuf d'invocation d'un type de camp : l'unique façon dont les 18 types
/// entrent dans un monde.
///
/// **Mesuré, et c'est la découverte de cette tranche.** Les 18 types de camp
/// n'ont, dans tout l'arbre, que cinq consommateurs :
///
/// | Consommateur | Fichier | Ce qu'il en fait |
/// | --- | --- | --- |
/// | l'enregistrement | `EntityInitializer.java:255-361` | déclare le type |
/// | l'œuf | `ModItemsInitializer.java:386-460` | `ForgeSpawnEggItem(() -> CAMP_…)` |
/// | l'onglet créatif | `ModCreativeTabs.java:126-147` | ajoute les 18 œufs |
/// | les attributs | `MineColonies.java:241-258` | six attributs par type |
/// | les dégâts et le rendu | `DefaultDamageTypeProvider.java:67-85`, `ClientRegistryHandler.java:312-326` | 15 types de dégâts, 18 renderers |
///
/// Aucun événement de raid, aucun `worldgen`, aucune structure ne les nomme :
/// `grep -rn 'campbarbarian\|campamazon\|…' data/minecolonies/` sur les ressources
/// ne rend **rien**, alors que `data/minecolonies/structures/camps/` contient bien
/// six structures (`large_barbarian_camp`, `small_barbarian_camp`, `desert_camp`,
/// les pyramides amazones et égyptiennes) — les mobs qu'elles contiennent sont
/// écrits dans le NBT de la structure, pas par id de type.
///
/// Un port qui veut peupler un camp de son propre gré doit donc choisir un
/// déclencheur que Java n'a pas ; c'est une décision de l'orchestrateur, pas du
/// port. Ce module lui donne la table, pas un spawner inventé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Oeuf {
    /// La cellule qui l'invoque.
    pub troupe: Troupe,
    /// L'id de l'item, `minecolonies:barbarianegg`.
    pub item: &'static str,
    /// `fichier.java:ligne` de `registry.register(...)`.
    pub source: &'static str,
}

/// Les 18 œufs, dans l'ordre de [`super::peuples::FICHIERS`].
///
/// **Une référence à un tableau, pas un tableau** : `oeuf()` rend
/// `Option<&'static Oeuf>`, et l'emprunt doit survivre à l'appel. Voir la note de
/// `peuples::FICHIERS` (E0716).
///
/// **Trois noms sont irréguliers dans Java et sont gardés tels quels** :
/// `barbarcheregg` (il manque `ian`), `barbchiefegg` (il manque `arian`), et
/// `piratecaptainegg` pour le chef pirate. Les corriger ici rendrait un id qui
/// n'existe pas dans le jeu ; `tests::three_egg_ids_are_irregular_on_purpose` les
/// nomme pour qu'on ne les « répare » pas.
pub const OEUFS: &[Oeuf; 18] = &[
    Oeuf {
        troupe: Troupe { peuple: Peuple::Amazons, classe: Classe::Chef },
        item: "minecolonies:amazonchiefegg",
        source: "apiimp/initializer/ModItemsInitializer.java:446",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::Amazons, classe: Classe::Combattant },
        item: "minecolonies:amazonspearmanegg",
        source: "apiimp/initializer/ModItemsInitializer.java:442",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::Amazons, classe: Classe::Archer },
        item: "minecolonies:amazonegg",
        source: "apiimp/initializer/ModItemsInitializer.java:438",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::Barbarians, classe: Classe::Chef },
        item: "minecolonies:barbchiefegg",
        source: "apiimp/initializer/ModItemsInitializer.java:394",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::Barbarians, classe: Classe::Combattant },
        item: "minecolonies:barbarianegg",
        source: "apiimp/initializer/ModItemsInitializer.java:386",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::Barbarians, classe: Classe::Archer },
        item: "minecolonies:barbarcheregg",
        source: "apiimp/initializer/ModItemsInitializer.java:390",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::DrownedPirates, classe: Classe::Chef },
        item: "minecolonies:drownedpiratecaptainegg",
        source: "apiimp/initializer/ModItemsInitializer.java:459",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::DrownedPirates, classe: Classe::Combattant },
        item: "minecolonies:drownedpirateegg",
        source: "apiimp/initializer/ModItemsInitializer.java:451",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::DrownedPirates, classe: Classe::Archer },
        item: "minecolonies:drownedpiratearcheregg",
        source: "apiimp/initializer/ModItemsInitializer.java:455",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::Egyptiens, classe: Classe::Chef },
        item: "minecolonies:pharaoegg",
        source: "apiimp/initializer/ModItemsInitializer.java:420",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::Egyptiens, classe: Classe::Combattant },
        item: "minecolonies:mummyegg",
        source: "apiimp/initializer/ModItemsInitializer.java:412",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::Egyptiens, classe: Classe::Archer },
        item: "minecolonies:mummyarcheregg",
        source: "apiimp/initializer/ModItemsInitializer.java:416",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::Norsemen, classe: Classe::Chef },
        item: "minecolonies:norsemenchiefegg",
        source: "apiimp/initializer/ModItemsInitializer.java:433",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::Norsemen, classe: Classe::Combattant },
        item: "minecolonies:shieldmaidenegg",
        source: "apiimp/initializer/ModItemsInitializer.java:425",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::Norsemen, classe: Classe::Archer },
        item: "minecolonies:norsemenarcheregg",
        source: "apiimp/initializer/ModItemsInitializer.java:429",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::Pirates, classe: Classe::Chef },
        item: "minecolonies:piratecaptainegg",
        source: "apiimp/initializer/ModItemsInitializer.java:407",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::Pirates, classe: Classe::Combattant },
        item: "minecolonies:pirateegg",
        source: "apiimp/initializer/ModItemsInitializer.java:399",
    },
    Oeuf {
        troupe: Troupe { peuple: Peuple::Pirates, classe: Classe::Archer },
        item: "minecolonies:piratearcheregg",
        source: "apiimp/initializer/ModItemsInitializer.java:403",
    },
];

/// L'œuf d'une cellule.
pub fn oeuf(troupe: Troupe) -> Option<&'static Oeuf> {
    OEUFS
        .iter()
        .find(|oeuf| oeuf.troupe == troupe)
}

// ---------------------------------------------------------------------------
// 5. Dégâts et attributs
// ---------------------------------------------------------------------------

/// Combien de types de dégâts `DefaultDamageTypeProvider` enregistre pour les
/// types de ce côté, et lesquels manquent.
///
/// **15 pour les camps, 18 pour les raids**, et le manque est nommé : les trois
/// pirates noyés de camp (`campdrownedpirate`, `campdrownedarcherpirate`,
/// `campdrownedchiefpirate`) n'ont pas d'entrée dans le bloc « camps »
/// (`DefaultDamageTypeProvider.java:67-85`, 15 `Map.entry`). Ce n'est pas une
/// omission du port : `grep -rn CAMP_DROWNED` dans `DamageSourceKeys.java` ne rend
/// rien, alors que les 15 autres y sont (`:44-58`).
///
/// Conséquence déjà écrite dans `entity_mobs` : `Kind::damage_type` rend `None`
/// pour ces trois lignes, et Java lui-même lèverait sur
/// `damageSources().source(key)`.
pub fn types_de_degats(cote: Cote) -> (usize, Vec<&'static str>) {
    let mut registres = 0;
    let mut manquants = Vec::new();
    for kind in KINDS.iter().filter(|kind| kind.camp == (cote == Cote::Camp)) {
        if kind.damage_registered.is_some() {
            registres += 1;
        } else {
            manquants.push(kind.path);
        }
    }
    (registres, manquants)
}

/// Les deux attributs que le constructeur d'attributs donne à **tous** les types,
/// camp compris : `FOLLOW_RANGE` et `MOVEMENT_SPEED`.
///
/// Le fichier lu est pourtant celui du raider : `MineColonies.java:241-258` écrit
/// 18 lignes `event.put(ModEntities.CAMP_…, AbstractEntityMinecoloniesRaider
/// .getDefaultAttributes().build())`. Le résultat est le même que
/// `AbstractEntityMinecoloniesMonster.getDefaultAttributes()` — six attributs,
/// dont `MOVEMENT_SPEED = 0.25` et `FOLLOW_RANGE = FOLLOW_RANGE * 2 = 70`
/// (`AbstractEntityMinecoloniesMonster.java:319-328`) —, et **aucune classe de
/// camp n'y touche** : ni les huit qui redéfinissent `initStatsFor`, ni les dix
/// autres. C'est ce que `stats::camp_stats` laisse hors de son `InitStats`, et le
/// pourquoi de son commentaire « `follow_range` and `movement_speed` are **not**
/// part of it ».
pub fn attributs_par_defaut() -> (f64, f64) {
    (
        k::FOLLOW_RANGE.v() * k::FOLLOW_RANGE_MULTIPLIER.v(),
        k::MOVEMENT_SPEED.v(),
    )
}

/// La taille de la boîte d'un camp, en blocs : `(21, 11, 21)`.
///
/// `startPos.offset(±10, ±5, ±10)` (`CampWalkAI.java:51`) — deux fois dix plus le
/// bloc central, deux fois cinq plus le bloc central. Rendue ici pour qu'un
/// spawner ou un test n'ait pas à additionner deux constantes de l'autre module ;
/// les valeurs, elles, restent celles de `entity_mobs_behaviour::facts`.
pub fn taille_de_la_boite() -> (i32, i32, i32) {
    let horizontal = crate::entity_mobs_behaviour::facts::CAMP_BOX_HORIZONTAL;
    let vertical = crate::entity_mobs_behaviour::facts::CAMP_BOX_VERTICAL;
    (
        horizontal.v() as i32 * 2 + 1,
        vertical.v() as i32 * 2 + 1,
        horizontal.v() as i32 * 2 + 1,
    )
}
