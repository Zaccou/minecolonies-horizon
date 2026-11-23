//! Les six peuples et leurs trois classes : la clé que les 36 fichiers Java
//! n'écrivent nulle part.
//!
//! Java range les raiders par **paquet** (`camp/amazons/`, `raider/norsemen/`) et
//! par **id de registre** (`minecolonies:campnorsemenchief`). Il n'existe ni enum
//! de peuple, ni enum de classe, ni fonction qui réponde « donne-moi le chef des
//! norses ». Mesuré : `grep -rn "enum.*People\|enum.*Classe\|enum.*Tribe"` sur les
//! 4 377 fichiers Java ne rend rien ; les six peuples n'existent que comme six
//! dossiers et comme les cinq valeurs de `RaiderType`
//! (`api/entity/mobs/RaiderType.java:7-14` — cinq, parce que les pirates noyés
//! répondent `PIRATE`).
//!
//! **Cette table est donc la seule chose que ce module ajoute au port.** Elle ne
//! recopie aucun nombre : elle *joint* les modules qui les portent.
//!
//! | Ce que la cellule demande | Où la réponse existe déjà |
//! | --- | --- |
//! | l'id de registre, la classe Java, le rôle, `archer`, la variante de stats, l'équipement | [`crate::entity_mobs::types::Kind`], via [`Troupe::kind`] |
//! | la vie, l'armure, les dégâts | [`crate::entity_mobs::stats`], via [`crate::camps::camp::camp_stats_pour`] |
//! | la portée de tir, la cadence | [`crate::entity_mobs_behaviour::fight`] |
//! | le maillage | [`crate::raider_models`], via [`Troupe::modele`] |
//! | la texture et le renderer | `crate::render::entities::RENDERERS` |
//! | la boîte où il tourne | [`crate::entity_mobs_behaviour::walk::camp_box`] |
//!
//! **Ce fichier porte trois choses et rien d'autre** : les 18 noms de base
//! (`nom_base`, d'où se déduisent les 36 chemins), les 36 fichiers de classe avec
//! leur plage de lignes (`FICHIERS`, la preuve que chaque classe du brief a sa
//! ligne), et l'écart entre les deux jumeaux d'un peuple (`Ecart`).
//!
//! # Trois irrégularités de Java que la table ne lisse pas
//!
//! 1. **Le paquet API n'est pas le dossier `core/`.** Le code de `core/` est dans
//!    `drownedpirates/` et `norsemen/` ; les classes abstraites qu'il étend sont
//!    dans `drownedpirate/` (singulier) et **`vikings/`**. [`Peuple::paquet_api`]
//!    donne les deux graphies, et
//!    `tests::the_api_package_is_not_the_core_folder_for_two_peoples` refuse
//!    qu'on les confonde.
//! 2. **L'archer n'est pas nommé de la même façon partout.** `EntityArcherAmazon`,
//!    `EntityArcherBarbarian`, `EntityArcherMummy`, `EntityArcherPirate` mettent
//!    l'arme devant ; **`EntityNorsemenArcher`** met le peuple devant. Un nom de
//!    classe ne se déduit donc pas du chemin : il est lu dans
//!    [`crate::entity_mobs::types::Kind::java_class`], et
//!    `tests::every_file_names_the_class_the_table_declares` vérifie l'accord.
//! 3. **Le chef pirate s'appelle `Captain`, pas `Chief`** — `EntityCaptainPirate`
//!    et `ICaptainPirateEntity`. Seul le *rôle* est `Chief`
//!    (`types::Role::Chief`), et c'est pour ça que [`Classe::Chef`] ne se traduit
//!    pas en un suffixe de nom.
//!
//! # La seule règle de nommage qui tient
//!
//! **Le type de camp est le type de raid préfixé de `camp`.** Dix-huit sur dix-huit,
//! mesuré sur `apiimp/initializer/EntityInitializer.java:255-361` contre
//! `api/entity/ModEntities.java:128-148` — et c'est
//! `tests::the_camp_path_is_the_raid_path_prefixed`, qui refuse une exception
//! future au lieu de la laisser passer en silence. Attention : c'est une règle de
//! **registre**, pas de **classe** (voir l'irrégularité 2).

use crate::entity_mobs::types::{from_path, Kind, Role, Stock};
use crate::raider_models::{from_layer, Model};

/// Le dossier des 36 classes concrètes, relativement à
/// `minecolonies-src/src/main/java/com/minecolonies/`.
///
/// Mesuré : `find core/entity/mobs/{camp,raider} -name 'Entity*.java'` → 36
/// fichiers, 18 + 18.
pub const DOSSIER_CORE: &str = "core/entity/mobs";

// ---------------------------------------------------------------------------
// 1. Les côtés
// ---------------------------------------------------------------------------

/// Les deux moitiés de chaque peuple : le raid qui descend sur une colonie, et le
/// camp qui tourne sur place.
///
/// **Ce n'est pas une étiquette, c'est la classe abstraite.** Un type de raid
/// étend `AbstractEntityMinecoloniesRaider`, un type de camp étend
/// `AbstractEntityMinecoloniesMonster` (`types::Kind::camp` le dit déjà, et c'est
/// la colonne que [`Cote::of`] lit). Tout ce qui change entre les deux côtés
/// découle de cette seule ligne : la colonie et l'événement
/// (`AbstractEntityMinecoloniesRaider.java:410`), la marche
/// (`MobAIRegistry.java:56-57`), le despawn
/// ([`crate::camps::camp::despawn_ticks`]) et les stats
/// ([`crate::entity_mobs::stats::camp_stats`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cote {
    /// `core/entity/mobs/raider/` — `AbstractEntityMinecoloniesRaider`.
    Raid,
    /// `core/entity/mobs/camp/` — `AbstractEntityMinecoloniesMonster`.
    Camp,
}

impl Cote {
    /// Les deux, raid d'abord : c'est l'ordre de `types::KINDS`.
    pub const TOUS: [Cote; 2] = [Cote::Raid, Cote::Camp];

    /// Le dossier sous [`DOSSIER_CORE`].
    pub const fn dossier(self) -> &'static str {
        match self {
            Cote::Raid => "raider",
            Cote::Camp => "camp",
        }
    }

    /// Ce que Java `instanceof` : la classe abstraite qui décide du côté.
    pub const fn classe_abstraite(self) -> &'static str {
        match self {
            Cote::Raid => "AbstractEntityMinecoloniesRaider",
            Cote::Camp => "AbstractEntityMinecoloniesMonster",
        }
    }

    /// La ligne où la classe abstraite du côté est déclarée, dans l'arbre des
    /// classes abstraites de famille — le fichier est celui de [`Peuple`].
    pub const fn source_de_la_classe(self) -> &'static str {
        match self {
            Cote::Raid => "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:44",
            Cote::Camp => "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:46",
        }
    }

    /// Le côté d'une ligne de [`crate::entity_mobs::types::KINDS`].
    pub const fn of(kind: &Kind) -> Cote {
        if kind.camp {
            Cote::Camp
        } else {
            Cote::Raid
        }
    }

    /// L'autre côté.
    pub const fn autre(self) -> Cote {
        match self {
            Cote::Raid => Cote::Camp,
            Cote::Camp => Cote::Raid,
        }
    }
}

// ---------------------------------------------------------------------------
// 2. Les six peuples
// ---------------------------------------------------------------------------

/// Un peuple de raiders : un dossier de `core/`, une paire de classes abstraites
/// dans `api/`, et une valeur de `RaiderType` (sauf les noyés, qui partagent celle
/// des pirates).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Peuple {
    /// `camp/amazons/`, `AbstractEntityAmazon` — `RaiderType.AMAZON`.
    Amazons,
    /// `camp/barbarians/`, `AbstractEntityBarbarian` — `RaiderType.BARBARIAN`.
    Barbarians,
    /// `camp/drownedpirates/`, `AbstractDrownedEntityPirate` — `RaiderType.PIRATE`.
    DrownedPirates,
    /// `camp/egyptians/`, `AbstractEntityEgyptian` — `RaiderType.EGYPTIAN`.
    Egyptiens,
    /// `camp/norsemen/`, `AbstractEntityNorsemen` — `RaiderType.NORSEMAN`.
    Norsemen,
    /// `camp/pirates/`, `AbstractEntityPirate` — `RaiderType.PIRATE`.
    Pirates,
}

impl Peuple {
    /// Les six, dans l'ordre de `tests` et de `RAPPORT.md` : l'ordre des dossiers
    /// de `core/entity/mobs/camp/` (`ls` : amazons, barbarians, drownedpirates,
    /// egyptians, norsemen, pirates).
    pub const TOUS: [Peuple; 6] = [
        Peuple::Amazons,
        Peuple::Barbarians,
        Peuple::DrownedPirates,
        Peuple::Egyptiens,
        Peuple::Norsemen,
        Peuple::Pirates,
    ];

    /// Le dossier de `core/entity/mobs/`, celui du brief.
    pub const fn dossier(self) -> &'static str {
        match self {
            Peuple::Amazons => "amazons",
            Peuple::Barbarians => "barbarians",
            Peuple::DrownedPirates => "drownedpirates",
            Peuple::Egyptiens => "egyptians",
            Peuple::Norsemen => "norsemen",
            Peuple::Pirates => "pirates",
        }
    }

    /// Le dossier de `api/entity/mobs/`, **qui n'est pas le même dans deux cas** :
    /// `drownedpirates` → `drownedpirate` (singulier) et `norsemen` → `vikings`.
    ///
    /// Mesuré : `ls api/entity/mobs/` → `amazons barbarians drownedpirate
    /// egyptians pirates vikings`. Un port qui déduit l'un de l'autre ouvre six
    /// fichiers sur huit et croit que les norses n'ont pas de classe abstraite.
    pub const fn paquet_api(self) -> &'static str {
        match self {
            Peuple::Amazons => "amazons",
            Peuple::Barbarians => "barbarians",
            Peuple::DrownedPirates => "drownedpirate",
            Peuple::Egyptiens => "egyptians",
            Peuple::Norsemen => "vikings",
            Peuple::Pirates => "pirates",
        }
    }

    /// La paire de classes abstraites dont les trois classes du peuple héritent
    /// (`types::Stock`), déjà portée par `entity_mobs::types`.
    ///
    /// **Six valeurs pour six peuples, et c'est une coincidence qui pourrait
    /// casser** : `Stock` compte six entrées parce que les noyés sont un stock à
    /// part qui répond quand même `Family::Pirate`. Un septième peuple
    /// n'ajouterait pas forcément un septième `Stock`.
    pub const fn stock(self) -> Stock {
        match self {
            Peuple::Amazons => Stock::Amazon,
            Peuple::Barbarians => Stock::Barbarian,
            Peuple::DrownedPirates => Stock::Drowned,
            Peuple::Egyptiens => Stock::Egyptian,
            Peuple::Norsemen => Stock::Norsemen,
            Peuple::Pirates => Stock::Pirate,
        }
    }

    /// Le libellé français, pour le rapport et les tests — jamais pour un id.
    pub const fn libelle(self) -> &'static str {
        match self {
            Peuple::Amazons => "amazones",
            Peuple::Barbarians => "barbares",
            Peuple::DrownedPirates => "pirates noyés",
            Peuple::Egyptiens => "égyptiens",
            Peuple::Norsemen => "nordiques",
            Peuple::Pirates => "pirates",
        }
    }

    /// La ligne où la classe abstraite **de camp** de ce peuple appelle
    /// `initStatsFor` dans son constructeur — les six lignes que
    /// [`crate::entity_mobs::stats::camp_stats`] reproduit.
    ///
    /// Mesuré le 23/11 : `amazons/AbstractEntityAmazon.java:33`,
    /// `barbarians/AbstractEntityBarbarian.java:31`,
    /// `egyptians/AbstractEntityEgyptian.java:33`,
    /// `pirates/AbstractEntityPirate.java:40`,
    /// `vikings/AbstractEntityNorsemen.java:40`,
    /// `drownedpirate/AbstractDrownedEntityPirate.java:44`.
    pub const fn source_stats_de_camp(self) -> &'static str {
        match self {
            Peuple::Amazons => "api/entity/mobs/amazons/AbstractEntityAmazon.java:33",
            Peuple::Barbarians => "api/entity/mobs/barbarians/AbstractEntityBarbarian.java:31",
            Peuple::DrownedPirates => {
                "api/entity/mobs/drownedpirate/AbstractDrownedEntityPirate.java:44"
            }
            Peuple::Egyptiens => "api/entity/mobs/egyptians/AbstractEntityEgyptian.java:33",
            Peuple::Norsemen => "api/entity/mobs/vikings/AbstractEntityNorsemen.java:40",
            Peuple::Pirates => "api/entity/mobs/pirates/AbstractEntityPirate.java:40",
        }
    }
}

// ---------------------------------------------------------------------------
// 3. Les trois classes
// ---------------------------------------------------------------------------

/// Les trois rôles qu'un peuple décline : un chef, un combattant, un archer.
///
/// **Ce n'est pas [`Role`].** `Role` est le marqueur que la classe implémente
/// (`IMeleeMobEntity`, `IChiefMobEntity`, …) ; `Classe` est la place du peuple.
/// Les deux se contredisent à un endroit précis : le **combattant amazone est un
/// lanceur** (`EntityAmazonSpearman implements IAmazonSpearman`, donc
/// `ISpearmanMobEntity`), pas un corps-à-corps. Un port qui lit `Classe` pour en
/// déduire `Role::Melee` donne une lance à un mob qui n'en a pas et lui retire son
/// but de tir.
///
/// C'est pour ça que [`Troupe::role`] lit le `Role` dans la table des 36 et ne le
/// calcule pas ici.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Classe {
    /// `*Chief`, `*Captain`, `Pharao` — la classe qui porte `IChiefMobEntity`.
    Chef,
    /// Le corps-à-corps du peuple — `Barbarian`, `Pirate`, `Mummy`,
    /// `Shieldmaiden`, et **`Spearman`** chez les amazones.
    Combattant,
    /// La classe qui porte `IArcherMobEntity`.
    Archer,
}

impl Classe {
    /// Les trois, dans l'ordre où le brief les nomme.
    pub const TOUTES: [Classe; 3] = [Classe::Chef, Classe::Combattant, Classe::Archer];

    /// Le libellé français.
    pub const fn libelle(self) -> &'static str {
        match self {
            Classe::Chef => "chef",
            Classe::Combattant => "combattant",
            Classe::Archer => "archer",
        }
    }
}

// ---------------------------------------------------------------------------
// 4. Une cellule : un peuple, une classe
// ---------------------------------------------------------------------------

/// Une cellule du tableau 6 × 3 : deux types de registre, deux fichiers de classe
/// et un maillage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Troupe {
    /// Le peuple.
    pub peuple: Peuple,
    /// La classe.
    pub classe: Classe,
}

impl Troupe {
    /// Les 18 cellules, peuple par peuple puis classe par classe.
    ///
    /// `into_iter()` sur le tableau et non `.iter()` : `TOUS` est une `const`, et
    /// un itérateur qui emprunte la valeur temporaire d'une `const` ne survit pas
    /// à l'expression qui l'a créée (E0716). Le tableau est `Copy`, il se donne
    /// par valeur.
    pub fn tous() -> impl Iterator<Item = Troupe> {
        Peuple::TOUS.into_iter().flat_map(|peuple| {
            Classe::TOUTES
                .into_iter()
                .map(move |classe| Troupe { peuple, classe })
        })
    }

    /// Le chemin de registre **du raid**, qui est aussi le nom de base du camp.
    ///
    /// Dix-huit valeurs, et elles sont irrégulières : `amazon` est l'archer des
    /// amazones (`EntityInitializer.java:171-175`), `pharao` le chef des
    /// égyptiens, `shieldmaiden` le combattant des norses. C'est la seule table de
    /// noms de ce fichier ; tout le reste s'en déduit.
    pub const fn nom_base(self) -> &'static str {
        match (self.peuple, self.classe) {
            (Peuple::Amazons, Classe::Chef) => "amazonchief",
            (Peuple::Amazons, Classe::Combattant) => "amazonspearman",
            (Peuple::Amazons, Classe::Archer) => "amazon",
            (Peuple::Barbarians, Classe::Chef) => "chiefbarbarian",
            (Peuple::Barbarians, Classe::Combattant) => "barbarian",
            (Peuple::Barbarians, Classe::Archer) => "archerbarbarian",
            (Peuple::Egyptiens, Classe::Chef) => "pharao",
            (Peuple::Egyptiens, Classe::Combattant) => "mummy",
            (Peuple::Egyptiens, Classe::Archer) => "archermummy",
            (Peuple::Norsemen, Classe::Chef) => "norsemenchief",
            (Peuple::Norsemen, Classe::Combattant) => "shieldmaiden",
            (Peuple::Norsemen, Classe::Archer) => "norsemenarcher",
            (Peuple::Pirates, Classe::Chef) => "chiefpirate",
            (Peuple::Pirates, Classe::Combattant) => "pirate",
            (Peuple::Pirates, Classe::Archer) => "archerpirate",
            (Peuple::DrownedPirates, Classe::Chef) => "drownedchiefpirate",
            (Peuple::DrownedPirates, Classe::Combattant) => "drownedpirate",
            (Peuple::DrownedPirates, Classe::Archer) => "drownedarcherpirate",
        }
    }

    /// Le chemin de registre du côté demandé : `nom_base` pour le raid,
    /// `camp` + `nom_base` pour le camp.
    ///
    /// Un `String` et non un `&'static str` : la moitié camp est une
    /// concaténation. Le préfixe est mesuré sur les 18 lignes de
    /// `EntityInitializer.java:255-361` et n'a aucune exception.
    pub fn chemin(self, cote: Cote) -> String {
        match cote {
            Cote::Raid => self.nom_base().to_owned(),
            Cote::Camp => format!("camp{}", self.nom_base()),
        }
    }

    /// La ligne des 36 types qui correspond à cette cellule et ce côté.
    ///
    /// `Err` et non `panic` : la cellule est compilée, donc l'échec ne peut venir
    /// que d'une table de 36 modifiée sans celle-ci. Aujourd'hui **les 36
    /// résolvent** (`tests::every_cell_resolves_on_both_sides`), et la fonction
    /// reste un `Result` pour que ça se voie si un jour ce n'est plus vrai.
    pub fn kind(self, cote: Cote) -> Result<&'static Kind, Refus> {
        let chemin = self.chemin(cote);
        from_path(&chemin).ok_or(Refus::CheminInconnu(chemin))
    }

    /// Le rôle que la classe porte, lu dans la table des 36 (côté raid : les deux
    /// côtés répondent la même chose, `tests::the_two_sides_agree_on_the_role`).
    pub fn role(self) -> Result<Role, Refus> {
        Ok(self.kind(Cote::Raid)?.role)
    }

    /// Le maillage du peuple, quand il en a un.
    ///
    /// **Neuf cellules sur dix-huit n'en ont pas**, et ce n'est pas un manque du
    /// port : `core/client/model/raiders/` ne contient que les neuf modèles des
    /// amazones, des égyptiens et des norses (`raider_models::MODELS`). Les
    /// barbares, les pirates et les noyés sont dessinés par le modèle joueur de
    /// vanilla (`crate::render::entities::Model::Player`).
    ///
    /// Le nom rendu est la couche de `raider_models` (`amazon`, `pharao`, …) ; la
    /// résolution passe par [`from_layer`], donc un renommage dans l'autre module
    /// casse ici au lieu de rendre un `None` silencieux.
    pub fn modele(self) -> Option<&'static Model> {
        self.couche().and_then(from_layer)
    }

    /// Le nom de couche attendu, sans résolution.
    pub const fn couche(self) -> Option<&'static str> {
        match (self.peuple, self.classe) {
            (Peuple::Amazons, Classe::Chef) => Some("amazon_chief"),
            (Peuple::Amazons, Classe::Combattant) => Some("amazon_spearman"),
            (Peuple::Amazons, Classe::Archer) => Some("amazon"),
            (Peuple::Egyptiens, Classe::Chef) => Some("pharao"),
            (Peuple::Egyptiens, Classe::Combattant) => Some("mummy"),
            (Peuple::Egyptiens, Classe::Archer) => Some("archer_mummy"),
            (Peuple::Norsemen, Classe::Chef) => Some("norsemen_chief"),
            (Peuple::Norsemen, Classe::Combattant) => Some("shield_maiden"),
            (Peuple::Norsemen, Classe::Archer) => Some("norsemen_archer"),
            // Les trois peuples que `core/client/model/raiders/` ne modélise pas.
            (Peuple::Barbarians, _) | (Peuple::Pirates, _) | (Peuple::DrownedPirates, _) => None,
        }
    }

    /// Les deux fichiers de classe de la cellule, avec leur plage de lignes.
    pub fn fichiers(self) -> Result<&'static Fichiers, Refus> {
        FICHIERS
            .iter()
            .find(|f| f.peuple == self.peuple && f.classe == self.classe)
            .ok_or_else(|| Refus::FichiersAbsents(self.nom_base().to_owned()))
    }

    /// Ce qui sépare le camp de son raid jumeau, colonne par colonne.
    ///
    /// C'est la question du brief — « la valeur est la table avec ses
    /// différences » — posée à l'endroit où elle a une réponse courte : **trois
    /// cellules sur dix-huit divergent**, et ce sont les trois classes d'un seul
    /// peuple, les nordiques (voir `mod.rs`, « Les trois vraies différences »).
    ///
    /// Le chef nordique est le cas qu'on rate facilement : son camp applique la
    /// règle de **chef ordinaire** (`camp/norsemen/EntityNorsemenChief.java:32`
    /// `difficulty * CHIEF_BONUS_ARMOR`), pas la règle nordique de son jumeau
    /// (`raider/...EntityNorsemenChiefRaider.java:38` `+ BASE_NORSE_ARMOR`).
    pub fn ecart(self) -> Result<Ecart, Refus> {
        let raid = self.kind(Cote::Raid)?;
        let camp = self.kind(Cote::Camp)?;
        Ok(Ecart {
            variante: raid.variant != camp.variant,
            role: raid.role != camp.role,
            archer: raid.archer != camp.archer,
            delai: raid.delay != camp.delay,
            mouvement: raid.movement_handler != camp.movement_handler,
        })
    }
}

// ---------------------------------------------------------------------------
// 5. L'écart entre les deux jumeaux
// ---------------------------------------------------------------------------

/// Les cinq colonnes où un type de camp pourrait différer de son raid jumeau.
///
/// Cinq et pas plus : ce sont les cinq colonnes de [`Kind`] qui décrivent le
/// comportement d'une classe concrète (les autres — `path`, `java_field`,
/// `java_class`, `registered`, `declared`, `camp` — diffèrent *toujours*, par
/// construction, et les comparer n'apprendrait rien).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ecart {
    /// `initStatsFor` : la variante de [`crate::entity_mobs::stats`].
    pub variante: bool,
    /// Le marqueur de rôle.
    pub role: bool,
    /// `mob instanceof IArcherMobEntity`.
    pub archer: bool,
    /// `getAttackDelayModifier()`.
    pub delai: bool,
    /// `new MovementHandler(this)` dans le constructeur.
    pub mouvement: bool,
}

impl Ecart {
    /// Vrai quand les deux jumeaux sont identiques sur les cinq colonnes.
    pub const fn identique(self) -> bool {
        !(self.variante || self.role || self.archer || self.delai || self.mouvement)
    }

    /// Le nom de la première colonne qui diverge, pour un message de test.
    pub const fn colonne_divergente(self) -> Option<&'static str> {
        if self.variante {
            Some("variante")
        } else if self.role {
            Some("role")
        } else if self.archer {
            Some("archer")
        } else if self.delai {
            Some("delai")
        } else if self.mouvement {
            Some("mouvement")
        } else {
            None
        }
    }
}

// ---------------------------------------------------------------------------
// 6. Les 36 fichiers de classe
// ---------------------------------------------------------------------------

/// Les deux fichiers Java d'une cellule, avec la plage de lignes de la classe.
///
/// **C'est la demande littérale du brief** — « chaque classe de `camp/` et de
/// `raider/` a sa ligne » —, et c'est la seule donnée de ce fichier qui n'existe
/// nulle part ailleurs : [`Kind`] porte `java_class` mais pas le fichier de la
/// classe concrète ni ses bornes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fichiers {
    /// Le peuple.
    pub peuple: Peuple,
    /// La classe.
    pub classe: Classe,
    /// `raider/<peuple>/<Classe>.java:<première>-<dernière>`, relativement à
    /// `core/entity/mobs/`.
    pub raid: &'static str,
    /// `camp/<peuple>/<Classe>.java:<première>-<dernière>`, idem.
    pub camp: &'static str,
}

impl Fichiers {
    /// Le fichier du côté demandé.
    pub const fn pour(self, cote: Cote) -> &'static str {
        match cote {
            Cote::Raid => self.raid,
            Cote::Camp => self.camp,
        }
    }
}

/// Les 18 cellules, dans l'ordre de [`Peuple::TOUS`] × [`Classe::TOUTES`].
///
/// **Une référence à un tableau, pas un tableau.** `&[Fichiers; 18]` garde le
/// compte vérifié à la compilation (18, comme la longueur déclarée) et donne des
/// emprunts `'static` : `fichiers()` rend `&'static Fichiers`, ce qu'un
/// `const FICHIERS: [Fichiers; 18]` ne peut pas garantir — l'emprunt y porterait
/// sur la valeur temporaire de la `const` (E0716). C'est la forme de
/// `entity_mobs::types::KINDS`.
///
/// **Les bornes sont mesurées**, pas estimées : chaque ligne est la ligne `class`
/// de la classe et la dernière accolade fermante de son fichier
/// (`grep -n '^public class'` et `wc -l` sur les 36 fichiers, 23/11/2026). Le
/// fichier le plus long de la série est
/// `camp/drownedpirates/EntityDrownedCaptainPirate.java` à 42 lignes ; le plus
/// court `raider/amazons/EntityAmazonSpearmanRaider.java` à 23. Aucun ne dépasse
/// la limite de 3000 lignes du dépôt, et aucun n'a de raison de grandir : ce sont
/// des constructeurs.
pub const FICHIERS: &[Fichiers; 18] = &[
    Fichiers {
        peuple: Peuple::Amazons,
        classe: Classe::Chef,
        raid: "raider/amazons/EntityAmazonChiefRaider.java:15-39",
        camp: "camp/amazons/EntityAmazonChief.java:15-37",
    },
    Fichiers {
        peuple: Peuple::Amazons,
        classe: Classe::Combattant,
        raid: "raider/amazons/EntityAmazonSpearmanRaider.java:11-23",
        camp: "camp/amazons/EntityAmazonSpearman.java:12-24",
    },
    Fichiers {
        peuple: Peuple::Amazons,
        classe: Classe::Archer,
        raid: "raider/amazons/EntityArcherAmazonRaider.java:11-29",
        camp: "camp/amazons/EntityArcherAmazon.java:11-29",
    },
    Fichiers {
        peuple: Peuple::Barbarians,
        classe: Classe::Chef,
        raid: "raider/barbarians/EntityChiefBarbarianRaider.java:15-39",
        camp: "camp/barbarians/EntityChiefBarbarian.java:15-37",
    },
    Fichiers {
        peuple: Peuple::Barbarians,
        classe: Classe::Combattant,
        raid: "raider/barbarians/EntityBarbarianRaider.java:11-24",
        camp: "camp/barbarians/EntityBarbarian.java:11-24",
    },
    Fichiers {
        peuple: Peuple::Barbarians,
        classe: Classe::Archer,
        raid: "raider/barbarians/EntityArcherBarbarianRaider.java:11-24",
        camp: "camp/barbarians/EntityArcherBarbarian.java:11-23",
    },
    Fichiers {
        peuple: Peuple::DrownedPirates,
        classe: Classe::Chef,
        raid: "raider/drownedpirates/EntityDrownedCaptainPirateRaider.java:16-42",
        camp: "camp/drownedpirates/EntityDrownedCaptainPirate.java:16-42",
    },
    Fichiers {
        peuple: Peuple::DrownedPirates,
        classe: Classe::Combattant,
        raid: "raider/drownedpirates/EntityDrownedPirateRaider.java:13-36",
        camp: "camp/drownedpirates/EntityDrownedPirate.java:13-36",
    },
    Fichiers {
        peuple: Peuple::DrownedPirates,
        classe: Classe::Archer,
        raid: "raider/drownedpirates/EntityDrownedArcherPirateRaider.java:12-39",
        camp: "camp/drownedpirates/EntityDrownedArcherPirate.java:12-39",
    },
    Fichiers {
        peuple: Peuple::Egyptiens,
        classe: Classe::Chef,
        raid: "raider/egyptians/EntityPharaoRaider.java:15-39",
        camp: "camp/egyptians/EntityPharao.java:15-39",
    },
    Fichiers {
        peuple: Peuple::Egyptiens,
        classe: Classe::Combattant,
        raid: "raider/egyptians/EntityMummyRaider.java:12-26",
        camp: "camp/egyptians/EntityMummy.java:12-26",
    },
    Fichiers {
        peuple: Peuple::Egyptiens,
        classe: Classe::Archer,
        raid: "raider/egyptians/EntityArcherMummyRaider.java:11-23",
        camp: "camp/egyptians/EntityArcherMummy.java:12-24",
    },
    Fichiers {
        peuple: Peuple::Norsemen,
        classe: Classe::Chef,
        raid: "raider/norsemen/EntityNorsemenChiefRaider.java:15-44",
        camp: "camp/norsemen/EntityNorsemenChief.java:15-38",
    },
    Fichiers {
        peuple: Peuple::Norsemen,
        classe: Classe::Combattant,
        raid: "raider/norsemen/EntityShieldmaidenRaider.java:15-34",
        camp: "camp/norsemen/EntityShieldmaiden.java:12-25",
    },
    Fichiers {
        peuple: Peuple::Norsemen,
        classe: Classe::Archer,
        raid: "raider/norsemen/EntityNorsemenArcherRaider.java:13-32",
        camp: "camp/norsemen/EntityNorsemenArcher.java:12-25",
    },
    Fichiers {
        peuple: Peuple::Pirates,
        classe: Classe::Chef,
        raid: "raider/pirates/EntityCaptainPirateRaider.java:14-37",
        camp: "camp/pirates/EntityCaptainPirate.java:14-37",
    },
    Fichiers {
        peuple: Peuple::Pirates,
        classe: Classe::Combattant,
        raid: "raider/pirates/EntityPirateRaider.java:12-26",
        camp: "camp/pirates/EntityPirate.java:12-26",
    },
    Fichiers {
        peuple: Peuple::Pirates,
        classe: Classe::Archer,
        raid: "raider/pirates/EntityArcherPirateRaider.java:11-23",
        camp: "camp/pirates/EntityArcherPirate.java:12-24",
    },
];

// ---------------------------------------------------------------------------
// 7. Le refus nommé
// ---------------------------------------------------------------------------

/// Ce que cette table refuse, et pourquoi.
///
/// Aucune donnée de disque ici : les 18 noms et les 36 fichiers sont des
/// littéraux compilés. Le refus existe pour la jointure avec
/// [`crate::entity_mobs::types::KINDS`], qui est une **autre** table et pourrait
/// diverger ; `tests::` mesure aujourd'hui zéro divergence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refus {
    /// Le chemin calculé n'est dans aucune des 36 lignes de `KINDS`.
    CheminInconnu(String),
    /// Aucune ligne de [`FICHIERS`] pour cette cellule.
    FichiersAbsents(String),
    /// La ligne de `KINDS` reçue est un type de **raid**, alors que l'appelant
    /// demande la passe de stats d'un **camp**.
    ///
    /// C'est le refus que [`crate::entity_mobs::spawn`] rend déjà dans l'autre
    /// sens (`Refusal::NotARaidKind`) : les deux passes ne sont pas
    /// interchangeables, parce que la difficulté n'a pas la même source
    /// (`world.getDifficulty().getId()` contre le niveau de raid de la colonie).
    PasUnCamp(String),
}

impl Refus {
    /// Un code stable, pour un test ou un journal.
    pub fn code(&self) -> &'static str {
        match self {
            Refus::CheminInconnu(_) => "chemin_inconnu",
            Refus::FichiersAbsents(_) => "fichiers_absents",
            Refus::PasUnCamp(_) => "pas_un_camp",
        }
    }

    /// Le chemin qui a échoué.
    pub fn chemin(&self) -> &str {
        match self {
            Refus::CheminInconnu(chemin)
            | Refus::FichiersAbsents(chemin)
            | Refus::PasUnCamp(chemin) => chemin,
        }
    }
}

impl core::fmt::Display for Refus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Refus::CheminInconnu(chemin) => {
                write!(f, "aucun type de registre pour « {chemin} »")
            }
            Refus::FichiersAbsents(chemin) => {
                write!(f, "aucun fichier de classe pour « {chemin} »")
            }
            Refus::PasUnCamp(chemin) => {
                write!(
                    f,
                    "« {chemin} » est un type de raid, pas de camp : la passe de stats n'est pas la même"
                )
            }
        }
    }
}
