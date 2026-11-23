//! Ce qu'un parchemin et un panneau retiennent d'une utilisation à l'autre.
//!
//! Un parchemin garde **quatre** clés sur sa propre pile, écrites toutes les quatre au
//! même endroit et lues à trois moments différents ; un panneau en garde **deux**. Rien
//! n'est sauvé ailleurs : la pile est le seul état, ce qui est exactement pourquoi un
//! parchemin échangé garde sa colonie et pourquoi un panneau encore vierge n'en a pas.
//!
//! | Clé | Écrite par | Lue par |
//! | --- | --- | --- |
//! | `colony` | `AbstractItemScroll.java:132` | `getColony` `:166`, `ItemColonySign.java:83`, `:127` |
//! | `colony_dim` | `AbstractItemScroll.java:133` | `getColony` `:171` |
//! | `building_pos` | `AbstractItemScroll.java:134` | `ItemScrollGuardHelp.java:66` seulement |
//! | `cached_colony_name` | `AbstractItemScroll.java:136` | l'infobulle de `ItemScrollColonyTP.java:137-139` |
//!
//! **`building_pos` n'est lu par aucun des quatre items de ce module**, et ce n'est pas un
//! oubli du port : c'est `ItemScrollGuardHelp`, un cinquième parchemin, qui le lit. La clé
//! est écrite quand même, parce que l'écriture est le fait de la classe mère et qu'un
//! parchemin de garde rempli par ce chemin doit rester lisible.
//!
//! **Deux clés portent le même nom que le block entity du panneau** : `colony` est
//! `NbtTagConstants.TAG_COLONY_ID` (`:61`), `ItemColonySign.TAG_COLONY` (`:45`) et
//! `crate::tile_entities::colony_sign::KEY_COLONY` à la fois. Une seule chaîne, trois
//! fichiers : le port l'écrit une fois, ici.
//!
//! **Trois lecteurs tolérants, comme `crate::colony::nbt`.** Ce module ne peut pas
//! réutiliser ce fichier — il est privé de son module (`colony/mod.rs:33`) — et
//! `crate::network::common` en a déjà sa propre copie. Les règles sont les mêmes, et
//! recopiées ici pour la même raison qu'elles le sont là-bas : un `Byte` se lit à sa
//! valeur, une clé d'un autre type ne se lit pas comme du texte, et une position à qui
//! manque une coordonnée n'est pas l'origine.

use mod_api::{Compound, Tag};

/// `NbtTagConstants.TAG_COLONY_ID` (`api/util/constant/NbtTagConstants.java:61`),
/// `ItemColonySign.TAG_COLONY` (`:45`) et `AbstractItemScroll`'s own read (`:166`) : la
/// colonie que la pile désigne.
pub const TAG_COLONY: &str = "colony";

/// `AbstractItemScroll.TAG_COLONY_DIM` (`:37`) : la dimension dans laquelle cet
/// identifiant de colonie a un sens. Deux colonies de deux dimensions peuvent porter le
/// même id, donc la lecture a besoin des deux clés.
pub const TAG_COLONY_DIM: &str = "colony_dim";

/// `AbstractItemScroll.TAG_BUILDING_POS` (`:38`) : la hutte sur laquelle la pile a été
/// enregistrée, en trois entiers (`BlockPosUtil.write`, `:134`).
pub const TAG_BUILDING_POS: &str = "building_pos";

/// `AbstractItemScroll.TAG_CACHED_COLONY_NAME` (`:39`) : le nom au moment de
/// l'enregistrement, pour une infobulle qui n'a pas de serveur sous la main.
pub const TAG_CACHED_COLONY_NAME: &str = "cached_colony_name";

/// `NbtTagConstants.TAG_POS` (`:51`) : sur un **panneau**, la position de la hutte
/// cliquée au moment où le panneau a été nominé (`ItemColonySign.java:105`, `:149`).
///
/// Deux items, une clé, deux sens : `building_pos` dit « je suis enregistré sur cette
/// hutte » et `pos` dit « pose-moi en pointant vers elle ». Le port les garde séparées
/// parce que Java les garde séparées.
pub const TAG_POS: &str = "pos";

/// Ce qu'un parchemin enregistré porte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registration {
    /// The colony the stack names (`colony`).
    pub colony: i32,
    /// The dimension that id is meaningful in (`colony_dim`).
    pub dimension: String,
    /// The hut it was registered on (`building_pos`), when the key is there. Absent is
    /// a stack written by hand, not a broken one: `getColony` never reads it.
    pub building: Option<[i32; 3]>,
    /// The colony's name as it was (`cached_colony_name`). `None` is Java's
    /// `contains(...) == false`, which its tooltip tells apart from an empty name.
    pub name: Option<String>,
}

/// Why a stack's registration could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: two keys, two refusals — and the second names the first
pub enum Refusal {
    /// No `colony` key. Java's `getColony` (`AbstractItemScroll.java:166`) answers
    /// `null`, the same value it answers for a colony that is gone; the port keeps the
    /// two apart because one is a blank scroll and the other is a lost colony.
    NoColony,
    /// A `colony` with no `colony_dim`: an id with no dimension to resolve it in.
    /// `getColony` refuses this one too (`:166`), and the `colony` is carried so a log
    /// can say which id was left hanging.
    NoDimension { colony: i32 },
    /// A `colony_dim` that is the empty string. Java would build
    /// `new ResourceLocation("")` here and throw (`:171`); the port refuses first, and
    /// the read below normalises it to this case.
    EmptyDimension { colony: i32 },
}

impl Refusal {
    /// A stable name, for a log line or a test.
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::NoColony => "scrolls.tag.no_colony",
            Refusal::NoDimension { .. } => "scrolls.tag.no_dimension",
            Refusal::EmptyDimension { .. } => "scrolls.tag.empty_dimension",
        }
    }
}

/// Read the four keys a scroll writes: `AbstractItemScroll.java:132-136`.
///
/// Only `colony` and `colony_dim` are required, because they are the two `getColony`
/// reads (`:166`). `building_pos` and `cached_colony_name` are optional and stay
/// `None` when absent — the first is read by another scroll, the second by a tooltip
/// that checks the key's presence before its value.
pub fn registration(data: &Compound) -> Result<Registration, Refusal> {
    let colony = int(data, TAG_COLONY).ok_or(Refusal::NoColony)?;
    let dimension = text(data, TAG_COLONY_DIM).ok_or(Refusal::NoDimension { colony })?;
    if dimension.is_empty() {
        return Err(Refusal::EmptyDimension { colony });
    }
    Ok(Registration {
        colony,
        dimension,
        building: position_in(data, TAG_BUILDING_POS),
        name: text(data, TAG_CACHED_COLONY_NAME),
    })
}

/// Write the four keys, in the order Java writes them
/// (`AbstractItemScroll.java:132-136`).
///
/// `building` and `name` are written only when the caller has them, which is the one
/// place the port is looser than Java: `useOn` always has both, and a caller that keeps
/// a registration across a partial rewrite must not invent them.
pub fn write(data: &mut Compound, registration: &Registration) {
    data.insert(TAG_COLONY.into(), Tag::Int(registration.colony));
    data.insert(
        TAG_COLONY_DIM.into(),
        Tag::String(registration.dimension.as_str().into()),
    );
    if let Some(building) = registration.building {
        data.insert(TAG_BUILDING_POS.into(), position(building));
    }
    if let Some(name) = &registration.name {
        data.insert(
            TAG_CACHED_COLONY_NAME.into(),
            Tag::String(name.as_str().into()),
        );
    }
}

/// What a colony sign item carries: `ItemColonySign.java:45` and `:104-105`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignTag {
    /// The colony the sign will announce (`colony`).
    pub colony: i32,
    /// The hut it was nominated on (`pos`), which becomes the sign's anchor
    /// (`BlockColonySign.java:107`). Absent is Java's `contains(TAG_POS) ? … : null`,
    /// and the block entity then anchors on the colony's centre.
    pub anchor: Option<[i32; 3]>,
}

/// Read a sign's two keys, or `None` for a **blank** sign.
///
/// `None` is a legitimate state, not corrupt data: `ItemColonySign` checks
/// `contains(TAG_COLONY)` in three places (`:83`, `:127`, `:171`) and the answer decides
/// between "nominate me on a colony" and "place me as a blank sign". A `colony` of
/// another tag kind reads as `None` too, which is what Java's `getInt` does — it answers
/// `0`, and `getColonyByDimension(0, …)` is no colony.
pub fn sign(data: &Compound) -> Option<SignTag> {
    Some(SignTag {
        colony: int(data, TAG_COLONY)?,
        anchor: position_in(data, TAG_POS),
    })
}

/// Write the two keys, in Java's order (`ItemColonySign.java:104-105`, `:148-149`): the
/// colony, then the position.
pub fn write_sign(data: &mut Compound, colony: i32, at: [i32; 3]) {
    data.insert(TAG_COLONY.into(), Tag::Int(colony));
    data.insert(TAG_POS.into(), position(at));
}

// ---------------------------------------------------------------------------
// Les lectures tolérantes
// ---------------------------------------------------------------------------

/// A position laid out as `BlockPosUtil` lays one out: three ints under `x`, `y`, `z`
/// (`api/util/BlockPosUtil.java:88-97`, read at `:190-197`).
pub fn position(at: [i32; 3]) -> Tag {
    Tag::compound([
        ("x", Tag::Int(at[0])),
        ("y", Tag::Int(at[1])),
        ("z", Tag::Int(at[2])),
    ])
}

/// The position under `key`, or `None` if a coordinate is missing — the origin is not a
/// substitute (`BlockPosUtil.read`'s `getInt` would answer one, `:192-195`).
pub fn position_in(data: &Compound, key: &str) -> Option<[i32; 3]> {
    let Tag::Compound(inner) = data.get(&key.into())? else {
        return None;
    };
    Some([
        number(inner.get(&"x".into())?)?,
        number(inner.get(&"y".into())?)?,
        number(inner.get(&"z".into())?)?,
    ])
}

/// An integer under `key`, in whichever of NBT's three integer widths it was saved.
pub fn int(data: &Compound, key: &str) -> Option<i32> {
    number(data.get(&key.into())?)
}

/// A string under `key`. A tag of another kind is `None`, not its debug form.
pub fn text(data: &Compound, key: &str) -> Option<String> {
    match data.get(&key.into())? {
        Tag::String(value) => Some(value.to_string_lossy()),
        _ => None,
    }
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

    fn sample() -> Registration {
        Registration {
            colony: 7,
            dimension: "minecraft:overworld".to_owned(),
            building: Some([12, 64, -3]),
            name: Some("Auberge".to_owned()),
        }
    }

    #[test]
    fn a_registration_round_trips_all_four_keys() {
        let mut data = Compound::new();
        write(&mut data, &sample());
        assert_eq!(registration(&data), Ok(sample()));
        // The four keys are Java's own strings, one by one.
        assert_eq!(int(&data, "colony"), Some(7));
        assert_eq!(text(&data, "colony_dim").as_deref(), Some("minecraft:overworld"));
        assert_eq!(position_in(&data, "building_pos"), Some([12, 64, -3]));
        assert_eq!(text(&data, "cached_colony_name").as_deref(), Some("Auberge"));
    }

    #[test]
    fn a_stack_with_no_colony_is_refused_with_a_name() {
        let data = Compound::from([("colony_dim".into(), Tag::String("x".into()))]);
        assert_eq!(registration(&data), Err(Refusal::NoColony));
        assert_eq!(Refusal::NoColony.name(), "scrolls.tag.no_colony");
    }

    #[test]
    fn a_colony_with_no_dimension_is_refused_and_carries_its_id() {
        let data = Compound::from([("colony".into(), Tag::Int(4))]);
        assert_eq!(registration(&data), Err(Refusal::NoDimension { colony: 4 }));
        // An empty dimension is not a dimension: Java would throw building the key.
        let empty = Compound::from([
            ("colony".into(), Tag::Int(4)),
            ("colony_dim".into(), Tag::String("".into())),
        ]);
        assert_eq!(registration(&empty), Err(Refusal::EmptyDimension { colony: 4 }));
    }

    #[test]
    fn the_hut_and_the_cached_name_are_optional_and_absent_is_not_empty() {
        let data = Compound::from([
            ("colony".into(), Tag::Int(2)),
            ("colony_dim".into(), Tag::String("minecraft:the_nether".into())),
        ]);
        let read = registration(&data).expect("colony and dimension are there");
        assert_eq!(read.building, None);
        assert_eq!(read.name, None, "Java's `contains` is false, not an empty name");
        // A cached empty name is a name, and reads as one.
        let named = Compound::from([
            ("colony".into(), Tag::Int(2)),
            ("colony_dim".into(), Tag::String("minecraft:the_nether".into())),
            ("cached_colony_name".into(), Tag::String("".into())),
        ]);
        assert_eq!(registration(&named).map(|r| r.name), Ok(Some(String::new())));
    }

    #[test]
    fn a_sign_round_trips_and_a_blank_one_is_blank() {
        let mut data = Compound::new();
        assert_eq!(sign(&data), None, "an untouched stack names no colony");
        write_sign(&mut data, 9, [100, 63, 100]);
        assert_eq!(
            sign(&data),
            Some(SignTag { colony: 9, anchor: Some([100, 63, 100]) })
        );
        // `pos` is optional: a sign nominated without an anchor still names its colony.
        let bare = Compound::from([("colony".into(), Tag::Int(9))]);
        assert_eq!(sign(&bare), Some(SignTag { colony: 9, anchor: None }));
    }

    #[test]
    fn a_colony_of_the_wrong_tag_kind_reads_as_blank_like_javas_get_int() {
        let data = Compound::from([("colony".into(), Tag::String("9".into()))]);
        assert_eq!(sign(&data), None);
    }

    #[test]
    fn a_position_missing_a_coordinate_is_not_the_origin() {
        let half = Compound::from([(
            "pos".into(),
            Tag::compound([("x", Tag::Int(4)), ("z", Tag::Int(9))]),
        )]);
        assert_eq!(position_in(&half, "pos"), None);
        // And a byte is the integer it holds, as in `crate::colony::nbt`.
        let byte = Compound::from([(
            "pos".into(),
            Tag::compound([
                ("x", Tag::Byte(4)),
                ("y", Tag::Short(-64)),
                ("z", Tag::Int(9)),
            ]),
        )]);
        assert_eq!(position_in(&byte, "pos"), Some([4, -64, 9]));
    }

    #[test]
    fn the_five_keys_are_the_strings_java_writes() {
        assert_eq!(TAG_COLONY, "colony");
        assert_eq!(TAG_COLONY_DIM, "colony_dim");
        assert_eq!(TAG_BUILDING_POS, "building_pos");
        assert_eq!(TAG_CACHED_COLONY_NAME, "cached_colony_name");
        assert_eq!(TAG_POS, "pos");
    }
}
