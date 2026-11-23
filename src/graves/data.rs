//! `GraveData` : ce qu'une tombe sait du colon qu'elle tient.
//!
//! Référence Java : `api/colony/GraveData.java` (114 lignes) et son interface
//! `api/colony/IGraveData.java` (55 lignes), lues par
//! `api/tileentities/AbstractTileEntityGrave.java:38`, `:59-72` et écrites par
//! `core/tileentities/TileEntityGrave.java:141-168`, remplies par
//! `core/colony/managers/GraveManager.java:313-321` et relues par
//! `core/colony/buildings/modules/GraveyardManagementModule.java:339-365`.
//!
//! **Trois champs, tous nullables, et c'est la classe entière.** Le NBT du
//! citoyen (`:31`), son nom (`:37`) et le nom de son métier (`:43`) — pas de
//! position, pas de compétence, pas d'inventaire. Le brief attend « l'inventaire
//! du mort, son nom, sa position » : la mesure dit autre chose, et la voici.
//!
//! | Ce qu'une tombe garde | Où | Écrit par |
//! | --- | --- | --- |
//! | l'inventaire et l'armure | l'inventaire du **block entity** (54 slots, `AbstractTileEntityGrave.java:42`) | `GraveManager.java:297-308` |
//! | le nom, le métier, le NBT du citoyen | **`GraveData`**, clé `gravedata` | `GraveManager.java:313-321` |
//! | sa position | la clé du block entity et la carte de la colonie (`pos`), pas le `GraveData` | `GraveManager.java:79` |
//!
//! **`IGraveData` n'a qu'un implémenteur**, et c'est pour ça qu'il n'y a pas de
//! `trait` ici : les huit méthodes sont trois champs et deux
//! lectures/écritures, `GraveData` est la seule classe du dépôt qui
//! l'implémente, et `AbstractTileEntityGrave` ne garde qu'un `IGraveData` à
//! travers lequel il ne fait que passer. Un `trait` décrirait un choix qui
//! n'existe pas ; [`GraveData`] est le seul type, et il porte les huit.
//!
//! **Le NBT du citoyen est opaque, et il le reste.** `citizenData.serializeNBT()`
//! (`GraveManager.java:320`) est un compound entier (`CitizenData`, ses
//! compétences, sa famille, son métier) que rien dans ce module ne lit :
//! `resurrectCivilianData` (`CitizenManager.java:350-375`) le rend à
//! `deserializeCitizen`, et c'est `crate::ai_work_12` qui décide *quand*
//! ressusciter. Le transport est ici, l'interprétation est ailleurs.
//!
//! **Deux écritures qui n'écrivent que le non-nul** (`:104-113`) : un
//! `GraveData` dont les trois champs sont nuls écrit un compound **vide**, et
//! `TileEntityGrave.saveAdditional` l'écrit quand même dès que l'objet existe
//! (`:164-167`). Le lecteur doit donc distinguer « pas de clé » de « clé vide » :
//! [`GraveData::from_compound`] rend les deux comme trois champs nuls, et c'est
//! exactement ce que fait `read` (`:96-102`).

use mod_api::Compound;

use super::nbt;

/// La clé du NBT du citoyen (`GraveData.java:15`).
pub const KEY_CITIZEN_NBT: &str = "citizennbt";
/// La clé du nom du citoyen (`GraveData.java:20`).
pub const KEY_CITIZEN_NAME: &str = "citizenname";
/// La clé du nom du métier (`GraveData.java:25`).
pub const KEY_CITIZEN_JOB_NAME: &str = "citizenjobname";

/// Pourquoi une plaque ne peut pas être gravée.
///
/// **Un cas, et c'est une exception Java.** `GraveyardManagementModule.java:339`
/// fait `StringUtils.split(lastGraveData.getCitizenName())[0]` : `split(null)` rend
/// `null` et `[0]` lève `NullPointerException`, `split("")` rend un tableau vide et
/// `[0]` lève `ArrayIndexOutOfBoundsException`. Le port nomme le refus au lieu de
/// paniquer, et `module::Refusal::Nameless` le transporte jusqu'à l'appelant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : un nom absent, vide, ou fait d'espaces seulement
pub enum PlaqueRefusal {
    /// Aucun mot à graver : `:339-340` lève.
    Nameless,
}

impl PlaqueRefusal {
    pub fn name(&self) -> &'static str {
        "nameless"
    }
}

/// Le colon qu'une tombe tient (`GraveData.java:10-113`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustif : les trois champs de la classe, et rien de plus
pub struct GraveData {
    /// `citizenDataNBT` (`:31`) : le NBT entier du citoyen, opaque.
    citizen: Option<Compound>,
    /// `citizenName` (`:37`).
    name: Option<String>,
    /// `citizenJobName` (`:43`) : le nom du métier **traduit**, pas la clé
    /// (`GraveManager.java:317-318` appelle `getString()` sur le composant
    /// traduit).
    job: Option<String>,
}

impl GraveData {
    /// Trois champs nuls — ce qu'un `new GraveData()` est avant d'être rempli.
    pub fn new() -> GraveData {
        GraveData::default()
    }

    /// `read` (`:96-102`) : chaque champ est lu **si sa clé est là**, et
    /// `getCompound` / `getString` décident du reste — un `citizennbt` écrit en
    /// entier rend un compound vide, un `citizenname` écrit en entier rend `""`.
    /// C'est la tolérance de [`nbt::compound_or_empty`] et
    /// [`nbt::text_or_empty`], et elle est testée.
    pub fn from_compound(data: &Compound) -> GraveData {
        GraveData {
            citizen: nbt::compound_or_empty(data, KEY_CITIZEN_NBT),
            name: nbt::text_or_empty(data, KEY_CITIZEN_NAME),
            job: nbt::text_or_empty(data, KEY_CITIZEN_JOB_NAME),
        }
    }

    /// `write` (`:104-113`) : une clé par champ non nul, aucune pour les autres.
    /// Les trois nuls écrivent un compound vide, comme Java.
    pub fn write(&self) -> Compound {
        let mut data = Compound::new();
        if let Some(citizen) = &self.citizen {
            data.insert(KEY_CITIZEN_NBT.into(), mod_api::Tag::Compound(citizen.clone()));
        }
        if let Some(name) = &self.name {
            data.insert(
                KEY_CITIZEN_NAME.into(),
                mod_api::Tag::String(name.as_str().into()),
            );
        }
        if let Some(job) = &self.job {
            data.insert(
                KEY_CITIZEN_JOB_NAME.into(),
                mod_api::Tag::String(job.as_str().into()),
            );
        }
        data
    }

    /// Ce que `createCitizenGrave` pose (`GraveManager.java:313-321`) : le nom, le
    /// métier s'il y en a un, et le NBT sauvé du citoyen.
    ///
    /// **Le métier est déjà traduit** quand Java l'arrive ici
    /// (`:317-318` : `getJobRegistryEntry().getTranslationKey()` puis
    /// `getString()`), donc le port reçoit un texte et ne traduit rien.
    pub fn of_dead_citizen(
        name: Option<&str>,
        job: Option<&str>,
        saved: Option<Compound>,
    ) -> GraveData {
        GraveData {
            citizen: saved,
            name: name.map(str::to_owned),
            job: job.map(str::to_owned),
        }
    }

    pub fn citizen(&self) -> Option<&Compound> {
        self.citizen.as_ref()
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn job(&self) -> Option<&str> {
        self.job.as_deref()
    }

    pub fn set_citizen(&mut self, citizen: Option<Compound>) {
        self.citizen = citizen;
    }

    pub fn set_name(&mut self, name: Option<&str>) {
        self.name = name.map(str::to_owned);
    }

    pub fn set_job(&mut self, job: Option<&str>) {
        self.job = job.map(str::to_owned);
    }

    /// Les lignes gravées sur la tombe nommée (`GraveyardManagementModule.java:339-349`).
    ///
    /// **Le découpage de Java, gardé faute par faute.**
    ///
    /// 1. `StringUtils.split(name)[0]` : le **premier mot** séparé par une espace.
    ///    Aucun mot (nom nul, vide, ou fait d'espaces) : Java lève, le port refuse
    ///    avec [`PlaqueRefusal::Nameless`].
    /// 2. `name.replaceFirst(firstName, "")` : Java retire la **première
    ///    occurrence** du prénom, et il l'interprète comme une **expression
    ///    régulière** — un nom contenant `(` ou `\` lève
    ///    `PatternSyntaxException`. Le port retire la première occurrence
    ///    **littérale**, ce qui donne le même texte pour tous les noms que ce mod
    ///    génère (des lettres et des espaces) et ne lève jamais.
    /// 3. **Aucun `trim`.** « Ada Lovelace » donne donc `["Ada", " Lovelace"]`,
    ///    avec l'espace de tête. Une plaque qui affiche «  Lovelace » est fidèle :
    ///    c'est la ligne que Java écrit (`:343-344`).
    /// 4. Le métier n'est ajouté **que** s'il n'est pas nul (`:345-348`), donc une
    ///    tombe de colon sans emploi a deux lignes, pas trois.
    pub fn plaque(&self) -> Result<Vec<String>, PlaqueRefusal> {
        let name = self.name.as_deref().ok_or(PlaqueRefusal::Nameless)?;
        let first = name
            .split_whitespace()
            .next()
            .ok_or(PlaqueRefusal::Nameless)?;
        let last = match name.find(first) {
            Some(at) => format!("{}{}", &name[..at], &name[at + first.len()..]),
            None => name.to_owned(),
        };
        let mut lines = vec![first.to_owned(), last];
        if let Some(job) = &self.job {
            lines.push(job.clone());
        }
        Ok(lines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::Tag;

    #[test]
    fn les_trois_champs_font_l_aller_retour_et_les_nuls_ne_s_ecrivent_pas() {
        let grave = GraveData::of_dead_citizen(
            Some("Ada Lovelace"),
            Some("farmer"),
            Some(Compound::from([("id".into(), Tag::Int(7))])),
        );
        let written = grave.write();
        assert_eq!(
            nbt::text(&written, KEY_CITIZEN_NAME),
            Some("Ada Lovelace".to_owned()),
            "GraveData.java:109"
        );
        assert_eq!(nbt::text(&written, KEY_CITIZEN_JOB_NAME), Some("farmer".to_owned()));
        assert_eq!(GraveData::from_compound(&written), grave);
        assert_eq!(grave.citizen().and_then(|c| nbt::int(c, "id")), Some(7));
    }

    #[test]
    fn un_grave_data_vide_ecrit_un_compound_vide_et_se_relit_nul() {
        let empty = GraveData::new();
        assert!(empty.write().is_empty(), "GraveData.java:108-110 n'écrit que le non-nul");
        assert_eq!(GraveData::from_compound(&Compound::new()), empty);
        assert!(empty.name().is_none() && empty.job().is_none() && empty.citizen().is_none());
    }

    #[test]
    fn une_cle_du_mauvais_type_suit_get_compound_et_get_string() {
        let weird = Compound::from([
            (KEY_CITIZEN_NBT.into(), Tag::Int(3)),
            (KEY_CITIZEN_NAME.into(), Tag::Int(3)),
            (KEY_CITIZEN_JOB_NAME.into(), Tag::Byte(1)),
        ]);
        let read = GraveData::from_compound(&weird);
        assert_eq!(
            read.citizen(),
            Some(&Compound::new()),
            "getCompound sur un entier rend un compound vide"
        );
        assert_eq!(read.name(), Some(""), "getString sur un entier rend une chaîne vide");
        assert_eq!(read.job(), Some(""));
    }

    #[test]
    fn une_plaque_garde_l_espace_de_tete_et_ajoute_le_metier_s_il_y_en_a_un() {
        let with_job = GraveData::of_dead_citizen(Some("Ada Lovelace"), Some("farmer"), None);
        assert_eq!(
            with_job.plaque(),
            Ok(vec!["Ada".to_owned(), " Lovelace".to_owned(), "farmer".to_owned()]),
            "GraveyardManagementModule.java:339-348, sans trim"
        );

        let without_job = GraveData::of_dead_citizen(Some("Ada Lovelace"), None, None);
        assert_eq!(
            without_job.plaque(),
            Ok(vec!["Ada".to_owned(), " Lovelace".to_owned()]),
            ":345-348 n'ajoute rien quand le métier est nul"
        );
    }

    #[test]
    fn un_nom_d_un_seul_mot_donne_une_seconde_ligne_vide() {
        let solo = GraveData::of_dead_citizen(Some("Ada"), None, None);
        assert_eq!(solo.plaque(), Ok(vec!["Ada".to_owned(), String::new()]));
    }

    #[test]
    fn un_nom_absent_vide_ou_d_espaces_refuse_comme_java_leve() {
        assert_eq!(GraveData::new().plaque(), Err(PlaqueRefusal::Nameless), ":339 lève");
        for nameless in ["", "   ", "\t\n"] {
            let grave = GraveData::of_dead_citizen(Some(nameless), None, None);
            assert_eq!(grave.plaque(), Err(PlaqueRefusal::Nameless));
        }
        assert_eq!(PlaqueRefusal::Nameless.name(), "nameless");
    }

    #[test]
    fn un_nom_a_metacaractere_de_regex_ne_leve_pas_ici() {
        // `replaceFirst` interprète son motif : « A.*a » lèverait une
        // `PatternSyntaxException` en Java. Le port retire la première occurrence
        // littérale et garde le reste du nom.
        let grave = GraveData::of_dead_citizen(Some("A.*a Bo"), None, None);
        assert_eq!(
            grave.plaque(),
            Ok(vec!["A.*a".to_owned(), " Bo".to_owned()]),
            "divergence déclarée : Java lève, le port rend les lignes"
        );
    }
}
