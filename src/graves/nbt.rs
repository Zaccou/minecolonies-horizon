//! Les lectures et écritures de tags que les cinq fichiers de ce module partagent.
//!
//! **Une copie, la sixième.** `crate::colony::nbt`, `crate::building::nbt`,
//! `crate::requests::nbt`, `crate::manager_04::nbt` et `crate::manager_05::nbt`
//! portent déjà la même paire ; tous sont `mod nbt;` dans leur propre module, donc
//! privés, et un frère ne peut pas les nommer. Élargir l'un d'eux serait une
//! écriture hors de `src/graves`. Les six copies sont compatibles octet pour
//! octet ; le jour où l'une devient publique, cinq disparaissent.
//!
//! **Deux tolérances de Java sont reproduites, et une est refusée.**
//!
//! - [`compound_or_empty`] rend un compound **vide** pour une clé présente d'un
//!   autre type, parce que c'est ce que fait `CompoundTag.getCompound` : un
//!   `citizennbt` écrit en entier par une main distraite devient donc un citoyen
//!   sans champ, pas un tombeau sans donnée. L'appelant doit tester
//!   [`holds`] d'abord, comme `GraveData.read` teste `contains` (`:99`).
//! - [`text_or_empty`] rend `""` pour une clé présente d'un autre type, comme
//!   `CompoundTag.getString`.
//! - [`position_in`] rend `None` pour une coordonnée absente, là où
//!   `BlockPosUtil.read` (`api/util/BlockPosUtil.java:190-197`) lit `0` : une
//!   tombe à l'origine n'est pas une tombe sans position, et
//!   `crate::colony::nbt` documente déjà ce choix.

use mod_api::{Compound, Tag};

/// Une position, posée comme `BlockPosUtil` la pose : trois entiers sous `x`,
/// `y`, `z` (`api/util/BlockPosUtil.java:219-226`, écrit à `:88-97`).
pub fn position(at: [i32; 3]) -> Tag {
    Tag::compound([
        ("x", Tag::Int(at[0])),
        ("y", Tag::Int(at[1])),
        ("z", Tag::Int(at[2])),
    ])
}

/// La position que porte un tag. Une coordonnée manquante est `None`, pas zéro.
pub fn position_of(tag: &Tag) -> Option<[i32; 3]> {
    Some([
        number(tag.get("x")?)?,
        number(tag.get("y")?)?,
        number(tag.get("z")?)?,
    ])
}

/// La position rangée sous `key`.
pub fn position_in(data: &Compound, key: &str) -> Option<[i32; 3]> {
    position_of(data.get(&key.into())?)
}

/// Un entier sous `key`, dans la largeur où il a été sauvé.
pub fn int(data: &Compound, key: &str) -> Option<i32> {
    number(data.get(&key.into())?)
}

/// Une chaîne sous `key`. Un tag d'une autre sorte est `None`, pas sa forme de
/// débogage.
pub fn text(data: &Compound, key: &str) -> Option<String> {
    match data.get(&key.into())? {
        Tag::String(value) => Some(value.to_string_lossy()),
        _ => None,
    }
}

/// `CompoundTag.getString` : une clé **présente** d'une autre sorte rend `""`.
///
/// `None` seulement quand la clé n'est pas là — c'est la différence avec
/// [`text`], et elle compte : `GraveData.read` distingue « pas de nom » (`null`,
/// `:100`) de « un nom qui n'est pas une chaîne » (`""`).
pub fn text_or_empty(data: &Compound, key: &str) -> Option<String> {
    Some(match data.get(&key.into())? {
        Tag::String(value) => value.to_string_lossy(),
        _ => String::new(),
    })
}

/// `CompoundTag.getCompound` : une clé **présente** d'une autre sorte rend un
/// compound **vide**. `None` seulement quand la clé n'est pas là.
pub fn compound_or_empty(data: &Compound, key: &str) -> Option<Compound> {
    Some(match data.get(&key.into())? {
        Tag::Compound(inner) => inner.clone(),
        _ => Compound::new(),
    })
}

/// Java's `CompoundTag.getBoolean` : tout octet non nul est vrai, une clé absente
/// est fausse.
pub fn boolean(data: &Compound, key: &str) -> bool {
    match data.get(&key.into()) {
        Some(Tag::Byte(value)) => *value != 0,
        Some(Tag::Int(value)) => *value != 0,
        _ => false,
    }
}

/// La clé est-elle là, quel que soit son type — `compound.contains(key)`.
pub fn holds(data: &Compound, key: &str) -> bool {
    data.contains_key(&key.into())
}

/// La clé est-elle là **et** est-ce une liste — `compound.contains(key,
/// Tag.TAG_LIST)` (`GraveyardManagementModule.java:108`, `:179`).
pub fn holds_list(data: &Compound, key: &str) -> bool {
    matches!(data.get(&key.into()), Some(Tag::List(_)))
}

/// Les items bruts de la liste sous `key`, quels qu'ils soient.
pub fn items<'a>(data: &'a Compound, key: &str) -> &'a [Tag] {
    match data.get(&key.into()) {
        Some(Tag::List(items)) => items.as_slice(),
        _ => &[],
    }
}

/// Chaque compound de la liste sous `key`, dans l'ordre.
pub fn compounds<'a>(data: &'a Compound, key: &str) -> Vec<&'a Compound> {
    items(data, key)
        .iter()
        .filter_map(|item| match item {
            Tag::Compound(inner) => Some(inner),
            _ => None,
        })
        .collect()
}

/// `CompoundTag.getList(key, Tag.TAG_STRING)` : une liste dont **tous** les items
/// sont des chaînes, sinon vide.
///
/// NBT ne mélange pas les types dans une liste, donc la seule façon d'obtenir
/// autre chose est un fichier écrit à la main : Java rend alors une liste vide,
/// et le port aussi (`GraveyardManagementModule.java:92`).
pub fn strings(data: &Compound, key: &str) -> Vec<String> {
    let items = items(data, key);
    if items.iter().any(|item| !matches!(item, Tag::String(_))) {
        return Vec::new();
    }
    items
        .iter()
        .filter_map(|item| match item {
            Tag::String(value) => Some(value.to_string_lossy()),
            _ => None,
        })
        .collect()
}

/// Une liste de chaînes, pour `ripCitizenList` (`GraveyardManagementModule.java:117-122`).
pub fn string_list(lines: &[String]) -> Tag {
    Tag::List(
        lines
            .iter()
            .map(|line| Tag::String(line.as_str().into()))
            .collect(),
    )
}

/// Une liste de compounds : les listes NBT sont homogènes
/// (`horizon-core/src/nbt.rs:52`), donc une liste d'enregistrements est une
/// `List<Compound>` et rien d'autre.
pub fn compound_list(items: Vec<Compound>) -> Tag {
    Tag::List(items.into_iter().map(Tag::Compound).collect())
}

fn number(tag: &Tag) -> Option<i32> {
    match tag {
        Tag::Int(value) => Some(*value),
        Tag::Byte(value) => Some(i32::from(*value)),
        Tag::Short(value) => Some(i32::from(*value)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_position_fait_l_aller_retour_et_une_coordonnee_manquante_est_none() {
        assert_eq!(position_of(&position([-3, 71, 1208])), Some([-3, 71, 1208]));
        let tronquee = Tag::compound([("x", Tag::Int(4)), ("z", Tag::Int(9))]);
        assert_eq!(position_of(&tronquee), None, "BlockPosUtil.read lirait (4, 0, 9)");
        assert_eq!(position_in(&Compound::new(), "currentGRAVE"), None);
    }

    #[test]
    fn les_deux_tolerances_de_get_compound_et_get_string() {
        let data = Compound::from([("nombre".into(), Tag::Int(7)), ("nom".into(), Tag::Int(7))]);
        assert_eq!(
            compound_or_empty(&data, "nombre"),
            Some(Compound::new()),
            "getCompound sur un entier rend un compound vide, pas None"
        );
        assert_eq!(compound_or_empty(&data, "absent"), None, "contains décide");
        assert_eq!(text_or_empty(&data, "nom"), Some(String::new()));
        assert_eq!(text_or_empty(&data, "absent"), None);
        assert_eq!(text(&data, "nom"), None, "text refuse ce que getString tolère");
    }

    #[test]
    fn une_liste_de_chaines_se_lit_telle_quelle_et_une_liste_mixte_est_vide() {
        let good = Compound::from([(
            "rip".into(),
            string_list(&["Ada".to_owned(), "Bo".to_owned()]),
        )]);
        assert_eq!(strings(&good, "rip"), vec!["Ada".to_owned(), "Bo".to_owned()]);
        assert!(holds_list(&good, "rip"));
        assert!(!holds_list(&good, "nope"));

        let mixed = Compound::from([(
            "rip".into(),
            Tag::List(vec![Tag::String("Ada".into()), Tag::Int(2)]),
        )]);
        assert!(
            strings(&mixed, "rip").is_empty(),
            "getList(key, TAG_STRING) rend une liste vide si un item n'est pas une chaîne"
        );

        let records = Compound::from([(
            "l".into(),
            compound_list(vec![
                Compound::from([("id".into(), Tag::Int(1))]),
                Compound::from([("id".into(), Tag::Int(2))]),
            ]),
        )]);
        assert_eq!(compounds(&records, "l").len(), 2);
        assert_eq!(int(compounds(&records, "l")[1], "id"), Some(2));
        assert!(compounds(&records, "nope").is_empty());
        assert!(boolean(&Compound::from([("b".into(), Tag::Byte(1))]), "b"));
        assert!(!boolean(&Compound::from([("b".into(), Tag::Byte(0))]), "b"));
    }
}
