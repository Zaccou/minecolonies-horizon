//! Le drapeau de colonie : la bannière prend les motifs de la colonie.
//!
//! Référence Java : `core/tileentities/TileEntityColonyFlag.java` (143 lignes).
//!
//! **Deux champs, deux origines.** `patterns` (une `ListTag` de motifs) et
//! `colonyId` (un entier, `-1` pour aucun) (`:32-35`). Le premier **suit** la
//! colonie : `getPatterns` compare la liste locale à `colony.getColonyFlag()` et
//! la remplace si elles diffèrent (`:93-99`) — la colonie est la vérité, le bloc
//! n'en est qu'un cache. Le second se résout **une fois**, au chargement, quand
//! il vaut `-1` et que le bloc est posé (`:57-65`).
//!
//! **Trois états pour l'identifiant, pas deux.** Java distingue `-1` (« jamais
//! résolu », la valeur du champ à la construction, `:35`) de `0` (« pas de
//! colonie ») : `load` écrit `getInt(TAG_COLONY_ID)`, qui vaut **zéro** sur une
//! clé absente (`:55`), et l'adoption ne se déclenche que sur `-1` (`:57`). Une
//! bannière sauvée sans identifiant ne s'adopte donc pas : le port garde
//! l'identifiant brut pour ne pas confondre les deux cas.
//!
//! **La couche de base n'est pas une donnée.** Java construit la liste complète
//! avec `DyeColor.WHITE` comme base puis retire la première entrée
//! (`:101-107`) : elle est implicite, et le port ne la stocke pas non plus.
//!
//! **Rien n'est un refus ici** : un drapeau sans colonie est un drapeau blanc,
//! pas une erreur. Les seules règles sont celles du cache et de l'adoption,
//! et elles rendent `bool` — « est-ce que j'ai changé quelque chose », ce que
//! Java teste pour décider d'un `setChanged()`.

use mod_api::{Compound, Tag};

use super::nbt;

/// L'identifiant d'enregistrement (`TileEntityInitializer.java:44`).
pub const TYPE_ID: &str = "minecolonies:colony_flag";

/// La liste des motifs (`NbtTagConstants.java:473`).
pub const KEY_PATTERNS: &str = "Patterns";
/// L'identifiant de colonie (`NbtTagConstants.java:61`, `-1` par défaut à
/// `TileEntityColonyFlag.java:35`).
pub const KEY_COLONY: &str = "colony";
/// La valeur « aucune colonie » (`:35`).
pub const NO_COLONY: i32 = -1;
/// Les deux clés d'un motif dans un objet de bannière (`:126-127`).
pub const KEY_PATTERN: &str = "Pattern";
pub const KEY_COLOR: &str = "Color";
/// La couche de base implicite (`:102`).
pub const BASE_COLOR: i32 = 0;

/// Un motif de bannière : un nom de motif et un identifiant de couleur
/// (`:126-127`).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustif : les deux champs d'un motif
pub struct BannerLayer {
    /// Le nom haché du motif (`BannerPattern.getHashname`), écrit par Java au
    /// format objet.
    pub pattern: String,
    /// L'identifiant de `DyeColor` (`DyeColor.getId`), `0` pour le blanc.
    pub color: i32,
}

impl BannerLayer {
    pub fn new(pattern: &str, color: i32) -> BannerLayer {
        BannerLayer {
            pattern: pattern.to_owned(),
            color,
        }
    }

    fn to_compound(&self) -> Compound {
        Compound::from([
            (KEY_PATTERN.into(), Tag::String(self.pattern.as_str().into())),
            (KEY_COLOR.into(), Tag::Int(self.color)),
        ])
    }

    fn from_compound(data: &Compound) -> Option<BannerLayer> {
        Some(BannerLayer {
            pattern: nbt::text(data, KEY_PATTERN)?,
            color: nbt::int(data, KEY_COLOR).unwrap_or(BASE_COLOR),
        })
    }
}

/// L'état d'un drapeau.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustif : les deux champs de la classe Java
pub struct ColonyFlag {
    patterns: Vec<BannerLayer>,
    /// L'identifiant **tel que Java le garde** (`:35`) : `-1` veut dire « pas
    /// encore résolu », `0` et moins « aucune colonie ». Les deux ne se
    /// confondent pas, parce que l'adoption de `:57` ne teste que `-1`.
    colony_id: i32,
}

impl Default for ColonyFlag {
    fn default() -> ColonyFlag {
        ColonyFlag {
            patterns: Vec::new(),
            colony_id: NO_COLONY,
        }
    }
}

impl ColonyFlag {
    pub fn new() -> ColonyFlag {
        ColonyFlag::default()
    }

    /// `load` (`:50-66`) : les motifs, et l'identifiant lu par `getInt`, donc
    /// **zéro** quand la clé manque (`:55`).
    pub fn from_compound(data: &Compound) -> ColonyFlag {
        let patterns = nbt::compounds(data, KEY_PATTERNS)
            .into_iter()
            .filter_map(BannerLayer::from_compound)
            .collect();
        ColonyFlag {
            patterns,
            colony_id: nbt::int(data, KEY_COLONY).unwrap_or(0),
        }
    }

    /// `saveAdditional` (`:40-47`) : les deux clés, l'identifiant écrit **tel
    /// quel** — Java ne le normalise pas à la sauvegarde (`:46`), donc un `-1`
    /// non résolu reste `-1` sur le disque.
    pub fn merge(&self) -> Compound {
        Compound::from([
            (
                KEY_PATTERNS.into(),
                nbt::compound_list(self.patterns.iter().map(BannerLayer::to_compound).collect()),
            ),
            (KEY_COLONY.into(), Tag::Int(self.colony_id)),
        ])
    }

    /// Les motifs tels que le bloc les affiche (`getPatterns`, `:85-108`) :
    /// la liste sauvée, sans la couche de base qui est implicite.
    pub fn layers(&self) -> &[BannerLayer] {
        &self.patterns
    }

    /// La colonie connue, `None` pour `0`, les négatifs et un identifiant jamais
    /// résolu — les trois cas où `getColonyView` de Java ne trouve rien.
    pub fn colony(&self) -> Option<i32> {
        (self.colony_id > 0).then_some(self.colony_id)
    }

    /// L'adoption au chargement (`:57-65`) : seulement quand l'identifiant vaut
    /// **exactement** `-1`, et rend `true` quand elle a changé — c'est le
    /// `setChanged()` de Java.
    pub fn adopt(&mut self, colony: Option<i32>) -> bool {
        if self.colony_id != NO_COLONY {
            return false;
        }
        match colony.filter(|id| *id > 0) {
            Some(id) => {
                self.colony_id = id;
                true
            }
            None => false,
        }
    }

    /// Le cache qui suit la colonie (`:93-99`) : `this.patterns = colony
    /// .getColonyFlag()`, sans condition — la colonie **est** la vérité, et une
    /// colonie sans motif rend la bannière blanche.
    ///
    /// Java compare des **références** (`this.patterns != colony.getColonyFlag()`),
    /// ce qui, après la première adoption, revient à comparer le contenu : le
    /// port compare donc les listes, et rend `true` quand il a remplacé la sienne,
    /// c'est-à-dire à la condition exacte du `setChanged()`.
    pub fn sync_from_colony(&mut self, colony: &[BannerLayer]) -> bool {
        if colony == self.patterns.as_slice() {
            return false;
        }
        self.patterns = colony.to_vec();
        true
    }

    /// Poser les motifs localement (le blason qu'un joueur vient de choisir).
    pub fn set_layers(&mut self, layers: Vec<BannerLayer>) {
        self.patterns = layers;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blason() -> Vec<BannerLayer> {
        vec![BannerLayer::new("minecraft:base", 0), BannerLayer::new("mc:cross", 14)]
    }

    #[test]
    fn un_drapeau_neuf_n_a_ni_colonie_ni_motif() {
        let flag = ColonyFlag::new();
        assert_eq!(flag.colony(), None);
        assert!(flag.layers().is_empty());
        let merge = flag.merge();
        assert_eq!(nbt::int(&merge, KEY_COLONY), Some(NO_COLONY));
        assert_eq!(merge.len(), 2);
    }

    #[test]
    fn un_identifiant_absent_une_valeur_negative_ou_moins_un_valent_aucune_colonie() {
        for tag in [Tag::Int(NO_COLONY), Tag::Int(-9), Tag::Int(0)] {
            let data = Compound::from([(KEY_COLONY.into(), tag)]);
            assert_eq!(ColonyFlag::from_compound(&data).colony(), None);
        }
        let linked = Compound::from([(KEY_COLONY.into(), Tag::Int(4))]);
        assert_eq!(ColonyFlag::from_compound(&linked).colony(), Some(4));
        // Un octet écrit à la main se lit aussi.
        let byte = Compound::from([(KEY_COLONY.into(), Tag::Byte(4))]);
        assert_eq!(ColonyFlag::from_compound(&byte).colony(), Some(4));
    }

    #[test]
    fn une_banniere_sauvee_sans_identifiant_ne_s_adopte_pas() {
        // `load` écrit `getInt(TAG_COLONY_ID)` (`:55`), qui vaut **zéro** sur une
        // clé absente ; l'adoption de `:57` ne se déclenche que sur `-1`. Une
        // bannière sauvée sans identifiant reste donc sans colonie, alors qu'une
        // bannière neuve (champ `-1`, `:35`) s'adopte.
        let mut saved = ColonyFlag::from_compound(&Compound::new());
        assert_eq!(saved.colony(), None);
        assert!(!saved.adopt(Some(3)), "zéro n'est pas « jamais résolu »");
        assert_eq!(saved.colony(), None);
        // Et un `-1` écrit par Java, lui, s'adopte.
        let mut unresolved =
            ColonyFlag::from_compound(&Compound::from([(KEY_COLONY.into(), Tag::Int(NO_COLONY))]));
        assert!(unresolved.adopt(Some(3)));
        assert_eq!(unresolved.colony(), Some(3));
        // Un identifiant `-1` non résolu se sauve tel quel (`:46`).
        let fresh = ColonyFlag::new();
        assert_eq!(nbt::int(&fresh.merge(), KEY_COLONY), Some(NO_COLONY));
    }

    #[test]
    fn les_motifs_font_un_aller_retour_avec_leur_couleur() {
        let mut flag = ColonyFlag::new();
        flag.set_layers(blason());
        let read = ColonyFlag::from_compound(&flag.merge());
        assert_eq!(read.layers(), &blason()[..]);
        assert_eq!(read.layers()[1].color, 14);
    }

    #[test]
    fn un_motif_sans_nom_est_saute_et_un_motif_sans_couleur_est_blanc() {
        let data = Compound::from([(
            KEY_PATTERNS.into(),
            nbt::compound_list(vec![
                Compound::from([(KEY_COLOR.into(), Tag::Int(3))]),
                Compound::from([(KEY_PATTERN.into(), Tag::String("mc:cross".into()))]),
            ]),
        )]);
        let flag = ColonyFlag::from_compound(&data);
        assert_eq!(flag.layers().len(), 1);
        assert_eq!(flag.layers()[0].color, BASE_COLOR);
    }

    #[test]
    fn l_adoption_ne_se_fait_qu_une_fois_et_seulement_sur_un_drapeau_jamais_resolu() {
        let mut flag = ColonyFlag::new();
        assert!(flag.adopt(Some(3)));
        assert_eq!(flag.colony(), Some(3));
        assert!(!flag.adopt(Some(8)), "déjà rattaché");
        assert_eq!(flag.colony(), Some(3));
        let mut other = ColonyFlag::new();
        assert!(!other.adopt(None));
        assert!(!other.adopt(Some(0)));
        assert_eq!(other.colony(), None);
        // `-1` reste la valeur : un second essai peut encore réussir.
        assert!(other.adopt(Some(5)));
        assert_eq!(other.colony(), Some(5));
    }

    #[test]
    fn le_cache_suit_la_colonie_meme_quand_elle_n_a_aucun_motif() {
        // `:93-99` affecte `colony.getColonyFlag()` **sans condition** : une
        // colonie sans motif rend la bannière blanche, elle n'épargne pas le
        // blason local. Seul le changement de contenu évite le `setChanged()`.
        let mut flag = ColonyFlag::new();
        flag.set_layers(vec![BannerLayer::new("minecraft:base", 0)]);
        assert!(flag.sync_from_colony(&blason()), "les motifs diffèrent");
        assert_eq!(flag.layers(), &blason()[..]);
        assert!(!flag.sync_from_colony(&blason()), "identiques : rien à faire");
        assert!(flag.sync_from_colony(&[]), "la colonie est la vérité, même vide");
        assert!(flag.layers().is_empty());
        assert!(!flag.sync_from_colony(&[]), "déjà vide");
    }

    #[test]
    fn la_couche_de_base_est_implicite() {
        // Java construit la bannière avec une base blanche puis retire la première
        // entrée (`:101-107`) : ce que le bloc sauve, ce sont les motifs **posés
        // sur** la base.
        assert_eq!(BASE_COLOR, 0);
        let flag = ColonyFlag::from_compound(&Compound::new());
        assert!(flag.layers().is_empty(), "aucune couche de base dans les données");
    }
}
