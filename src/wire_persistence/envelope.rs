//! L'enveloppe qui dit *quelle* colonie un compound est, et où elle se tient.
//!
//! Référence Java : `core/colony/Colony.java:911-1013` (`write`) et `:760-894` (`read`)
//! pour le compound qu'on emballe, `api/util/constant/ColonyConstants.java:19-20`
//! (`DATA_VERSION`, et le tag `data_version` posé à `Colony.java:913`), `Colony.java:917`
//! / `:733` (la `dimension`, qui distingue deux colonies de deux mondes), et
//! `Colony.java:349-363` : `@param c The center of the colony (location of Town Hall)`
//! (`:356`), `center = c` (`:362`) — le centre d'une colonie **est** la position de son
//! hôtel de ville.
//!
//! **L'enveloppe est une règle de ce port, pas de Java, et voilà pourquoi elle existe.**
//! Java n'a pas besoin de dire quelle colonie un fichier est : le nom du fichier est
//! l'id (`api/util/constant/ColonyManagerConstants.java:41`, `colony%s.dat`, écrit par
//! `core/util/BackUpHelper.java:347`), et le fichier du monde les indexe tous
//! (`core/colony/IColonyManagerCapability.java:128-218`, sous `colonies`). Un compound
//! posé dans un block entity n'a pas de nom de fichier. Il doit donc porter, lui-même,
//! les trois choses qu'un nom de fichier et un dossier donnaient gratis :
//!
//! ```text
//! colonySave: {                    ← KEY_SAVE, src/wire_persistence/mod.rs
//!   portVersion: int               ← la version de CETTE enveloppe, pas data_version
//!   anchor: {x, y, z}              ← où l'hôtel de ville se tient
//!   colony: { …persistence::write… }   ← le compound de Colony.write, inchangé
//! }
//! ```
//!
//! `portVersion` et `data_version` sont deux nombres différents et ne doivent jamais
//! être confondus : `data_version` appartient à Java
//! (`api/util/constant/ColonyConstants.java:19-20`) et le compound intérieur doit
//! continuer à le porter pour qu'un lecteur Java y retrouve ses marques ; `portVersion`
//! appartient à ce port et change quand **l'emballage** change.
//!
//! **L'ordre d'écriture n'existe pas, et c'est une propriété du type.** `Compound` est
//! un `BTreeMap<JavaString, Tag>` (`crates/horizon-core/src/nbt.rs:35`) : les clés
//! sortent triées, pas dans l'ordre où le code les insère. Ce qui compte à l'écriture
//! est donc l'**atomicité de la fusion** — `merge_data` écrit clé par clé, un compound
//! par clé (`crates/horizon-mod-vocab/src/host/block_entities.rs:107-120`) — et le fait
//! que l'enveloppe entière tient sous **une seule** clé : une écriture interrompue ne
//! peut pas laisser une colonie dont l'identité est à jour et le roster ne l'est pas.
//!
//! **Ce que la relecture refuse, et les trois familles.** Une clé absente
//! ([`Refusal::Missing`], [`Refusal::VersionMissing`], [`Refusal::AnchorMissing`],
//! [`Refusal::ColonyMissing`]), une version inconnue ([`Refusal::UnknownVersion`]), une
//! incohérence ([`Refusal::AnchorMoved`], [`Refusal::CenterMoved`],
//! [`Refusal::NotACompound`]). Les trois sont des refus et pas des réparations : une
//! enveloppe dont on ne sait pas ce qu'elle décrit ne se répare pas en devinant.

use mod_api::{Compound, Tag};

use crate::hut;
use crate::persistence::format;

/// La version de l'enveloppe que ce fichier écrit, et la plus haute qu'il lit.
///
/// **Un nombre à part de `data_version`** : voir l'en-tête. Incrémenter ici quand les
/// trois clés ci-dessous changent de sens, jamais quand le compound intérieur change
/// (celui-là a son propre `data_version`, et c'est `persistence` qui le juge).
pub const SAVE_VERSION: i32 = 1;

/// La version de l'enveloppe elle-même (`portVersion`). **Clé du port** : Java n'a pas
/// d'emballage, donc pas de version d'emballage.
pub const KEY_SAVE_VERSION: &str = "portVersion";
/// Où l'hôtel de ville se tient quand le compound a été écrit (`anchor`). **Clé du
/// port** : Java n'a pas besoin de la position, le fichier est rangé par monde.
pub const KEY_ANCHOR: &str = "anchor";
/// Le compound de `Colony.write`, sous son propre nom (`colony`).
pub const KEY_COLONY: &str = "colony";

/// Pourquoi un compound n'est pas une enveloppe que ce port sait lire.
///
/// Les noms sont préfixés (`wire_persistence.envelope.…`) pour ne jamais pouvoir être
/// pris pour une phrase de joueur : les phrases vivent dans
/// `assets/minecolonies/lang/`, que ce module ne possède pas.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustif : le jeu de refus de ce fichier, fermé exprès
pub enum Refusal {
    /// Aucune clé `colonySave` : un block entity qui n'a jamais porté de colonie, ou
    /// une hutte ordinaire. Java n'a pas d'équivalent — un fichier absent, c'est un
    /// monde neuf (`core/util/BackUpHelper.java:175-192` ne lit qu'un fichier, et un
    /// fichier illisible ne lève rien), pas une colonie.
    Missing,
    /// La clé existe et n'est pas un compound : écrite à la main par
    /// `/data merge block`, ou par une version qui la rangeait autrement.
    NotACompound,
    /// Pas de `portVersion` : une enveloppe qui ne dit pas ce qu'elle est. Le port
    /// refuse plutôt que de supposer la version 1 (`Colony.java:913` fait l'inverse
    /// pour `data_version`, et c'est le droit de Java : le tag n'y est lu nulle part).
    VersionMissing,
    /// Une `portVersion` que ce fichier ne connaît pas : au-dessus de
    /// [`SAVE_VERSION`] c'est un port plus récent, en dessous de 1 c'est une valeur
    /// qu'aucune version n'a jamais écrite. Les deux sont un refus, pas une migration :
    /// ce port n'a pas de version antérieure à laquelle retomber.
    UnknownVersion { found: i32, known: i32 },
    /// Pas d'`anchor` lisible : l'enveloppe ne dit pas où elle a été écrite, donc
    /// elle ne peut pas être comparée à l'endroit où elle se trouve.
    AnchorMissing,
    /// L'`anchor` de l'enveloppe n'est pas l'endroit où elle se tient : le compound a
    /// été copié (structure collée, sauvegarde restaurée à la main), ou l'hôtel de
    /// ville a été déplacé. Le croire, c'est répondre pour une colonie qui n'est pas
    /// là ; Java ne peut pas être dans cet état, son fichier n'a pas de position.
    AnchorMoved {
        written: [i32; 3],
        stands_at: [i32; 3],
    },
    /// Le `center` du compound intérieur n'est pas l'ancre. **Ce n'est pas un détail de
    /// format, c'est `Colony.java:356`** : le centre d'une colonie *est* la position de
    /// son hôtel de ville, donc deux réponses différentes à « où est cette colonie »
    /// sont deux colonies dans un compound.
    CenterMoved {
        center: [i32; 3],
        anchor: [i32; 3],
    },
    /// Pas de `colony` : l'enveloppe est là, la colonie n'y est pas.
    ColonyMissing,
}

impl Refusal {
    /// Le nom stable, namespacé comme une entrée de registre.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Missing => "wire_persistence.envelope.missing",
            Self::NotACompound => "wire_persistence.envelope.not_a_compound",
            Self::VersionMissing => "wire_persistence.envelope.version_missing",
            Self::UnknownVersion { .. } => "wire_persistence.envelope.unknown_version",
            Self::AnchorMissing => "wire_persistence.envelope.anchor_missing",
            Self::AnchorMoved { .. } => "wire_persistence.envelope.anchor_moved",
            Self::CenterMoved { .. } => "wire_persistence.envelope.center_moved",
            Self::ColonyMissing => "wire_persistence.envelope.colony_missing",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

/// L'enveloppe d'une colonie née à `anchor`, prête à être posée sous
/// `super::KEY_SAVE`.
///
/// `colony` est le compound de [`crate::persistence::write`], tel quel : ce fichier
/// n'ajoute rien dedans, il ajoute deux clés **à côté**.
pub fn wrap(anchor: [i32; 3], colony: Compound) -> Compound {
    Compound::from([
        (KEY_SAVE_VERSION.into(), Tag::Int(SAVE_VERSION)),
        (KEY_ANCHOR.into(), hut::position(anchor)),
        (KEY_COLONY.into(), Tag::Compound(colony)),
    ])
}

/// Le compound de la colonie rangé dans `data`, après les trois vérifications.
///
/// `stands_at` est l'endroit où le block entity se trouve **vraiment** : c'est
/// l'appelant qui le sait, ce fichier ne lit pas le monde. Tout ce que l'enveloppe
/// affirme est comparé à cette réponse, et une différence est un refus nommé, jamais
/// une correction : réécrire l'ancre d'une enveloppe déplacée rendrait deux colonies
/// lisibles sous un seul hôtel de ville.
pub fn unwrap(data: &Compound, stands_at: [i32; 3]) -> Result<Compound, Refusal> {
    let Some(tag) = data.get(&super::KEY_SAVE.into()) else {
        return Err(Refusal::Missing);
    };
    let Tag::Compound(save) = tag else {
        return Err(Refusal::NotACompound);
    };

    let Some(version) = save.get(&KEY_SAVE_VERSION.into()) else {
        return Err(Refusal::VersionMissing);
    };
    let found = whole(version).ok_or(Refusal::VersionMissing)?;
    if !(1..=SAVE_VERSION).contains(&found) {
        return Err(Refusal::UnknownVersion {
            found,
            known: SAVE_VERSION,
        });
    }

    let written = hut::position_in(save, KEY_ANCHOR).ok_or(Refusal::AnchorMissing)?;
    if written != stands_at {
        return Err(Refusal::AnchorMoved {
            written,
            stands_at,
        });
    }

    let Some(Tag::Compound(colony)) = save.get(&KEY_COLONY.into()) else {
        return Err(Refusal::ColonyMissing);
    };
    // Le centre est facultatif dans le compound de Java (`Colony.java:732` le laisse
    // au défaut) : absent, il n'y a rien à comparer, et c'est `persistence` qui
    // rapportera `Repair::CenterDefaulted`. Présent, il doit être l'ancre.
    if let Some(center) = hut::position_in(colony, format::KEY_CENTER) {
        if center != stands_at {
            return Err(Refusal::CenterMoved {
                center,
                anchor: stands_at,
            });
        }
    }
    Ok(colony.clone())
}

/// Un entier, quelle que soit la largeur où NBT l'a sauvé. Une enveloppe écrite à la
/// main par `/data merge block` pose un `byte` là où ce fichier pose un `int`.
///
/// **Cinquième copie de la même lecture** (voir `src/wire_persistence/MANQUANT.md`
/// §5) : `src/colony/nbt.rs:52`, `src/building/nbt.rs:45`, `src/research/nbt.rs:25` et
/// `src/persistence/mod.rs:556` en gardent chacune une — celle-ci est la cinquième,
/// celle de `mod.rs` la sixième — parce qu'aucune n'est `pub(crate)`.
fn whole(tag: &Tag) -> Option<i32> {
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

    const HALL: [i32; 3] = [10, 64, -20];
    const ELSEWHERE: [i32; 3] = [0, 70, 0];

    /// Une colonie réduite à ce que l'enveloppe regarde : son centre.
    fn colony(center: [i32; 3]) -> Compound {
        Compound::from([
            (format::KEY_ID.into(), Tag::Int(7)),
            (format::KEY_CENTER.into(), hut::position(center)),
        ])
    }

    /// Un block entity qui porte l'enveloppe de `center`, écrite à `anchor`.
    fn stored(anchor: [i32; 3], center: [i32; 3]) -> Compound {
        Compound::from([(
            super::super::KEY_SAVE.into(),
            Tag::Compound(wrap(anchor, colony(center))),
        )])
    }

    #[test]
    fn the_envelope_carries_a_version_an_anchor_and_the_colony() {
        let save = wrap(HALL, colony(HALL));
        assert_eq!(
            whole(
                save
                    .get(&KEY_SAVE_VERSION.into())
                    .expect("l'enveloppe porte sa version")
            ),
            Some(SAVE_VERSION)
        );
        assert_eq!(hut::position_in(&save, KEY_ANCHOR), Some(HALL));
        assert_eq!(save.len(), 3, "deux clés à côté, et la colonie");
    }

    #[test]
    fn a_written_envelope_gives_the_colony_back_unchanged() {
        let save = stored(HALL, HALL);
        assert_eq!(unwrap(&save, HALL), Ok(colony(HALL)));
    }

    #[test]
    fn a_block_entity_without_the_key_is_not_an_envelope() {
        assert_eq!(unwrap(&Compound::new(), HALL), Err(Refusal::Missing));
        let hut_only = Compound::from([("level".into(), Tag::Int(1))]);
        assert_eq!(unwrap(&hut_only, HALL), Err(Refusal::Missing));
    }

    #[test]
    fn a_key_of_another_kind_is_refused_rather_than_read_as_empty() {
        let data = Compound::from([(super::super::KEY_SAVE.into(), Tag::Int(3))]);
        assert_eq!(unwrap(&data, HALL), Err(Refusal::NotACompound));
        // Et une colonie qui n'est pas un compound est refusée de même, au fond.
        let mut save = wrap(HALL, colony(HALL));
        save.insert(KEY_COLONY.into(), Tag::String("Bridgewater".into()));
        let data = Compound::from([(super::super::KEY_SAVE.into(), Tag::Compound(save))]);
        assert_eq!(unwrap(&data, HALL), Err(Refusal::ColonyMissing));
    }

    #[test]
    fn an_envelope_that_does_not_name_its_version_is_refused() {
        let mut save = wrap(HALL, colony(HALL));
        save.remove(&KEY_SAVE_VERSION.into());
        let data = Compound::from([(super::super::KEY_SAVE.into(), Tag::Compound(save))]);
        assert_eq!(unwrap(&data, HALL), Err(Refusal::VersionMissing));
    }

    #[test]
    fn a_version_from_a_later_port_or_from_none_is_refused() {
        for found in [SAVE_VERSION + 1, 0, -4] {
            let mut save = wrap(HALL, colony(HALL));
            save.insert(KEY_SAVE_VERSION.into(), Tag::Int(found));
            let data = Compound::from([(super::super::KEY_SAVE.into(), Tag::Compound(save))]);
            assert_eq!(
                unwrap(&data, HALL),
                Err(Refusal::UnknownVersion {
                    found,
                    known: SAVE_VERSION
                })
            );
        }
    }

    #[test]
    fn a_version_written_as_a_byte_or_a_short_is_read_as_one() {
        // `/data merge block` choisit la largeur du tag : `byte` et `short` sont la
        // même version que l'`int` de [`wrap`], et [`whole`] les accepte toutes les
        // trois. Sans cette règle, une enveloppe touchée à la main répondrait
        // [`Refusal::VersionMissing`] alors que sa version est là.
        for written in [Tag::Byte(SAVE_VERSION as i8), Tag::Short(SAVE_VERSION as i16)] {
            let mut save = wrap(HALL, colony(HALL));
            save.insert(KEY_SAVE_VERSION.into(), written);
            let data = Compound::from([(super::super::KEY_SAVE.into(), Tag::Compound(save))]);
            assert_eq!(unwrap(&data, HALL), Ok(colony(HALL)));
        }
    }

    #[test]
    fn a_version_of_another_kind_is_missing_not_a_version() {
        // Le refus est nommé : une `portVersion` qui n'est pas un entier vaut une
        // enveloppe qui ne dit pas ce qu'elle est ([`Refusal::VersionMissing`]), pas
        // une version inconnue — le port ne devine pas ce qu'un texte voulait dire.
        let mut save = wrap(HALL, colony(HALL));
        save.insert(KEY_SAVE_VERSION.into(), Tag::String("1".into()));
        let data = Compound::from([(super::super::KEY_SAVE.into(), Tag::Compound(save))]);
        assert_eq!(unwrap(&data, HALL), Err(Refusal::VersionMissing));
    }

    #[test]
    fn an_envelope_copied_under_another_block_is_refused() {
        let save = stored(HALL, HALL);
        assert_eq!(
            unwrap(&save, ELSEWHERE),
            Err(Refusal::AnchorMoved {
                written: HALL,
                stands_at: ELSEWHERE
            })
        );
    }

    #[test]
    fn an_envelope_without_its_anchor_is_refused() {
        let mut save = wrap(HALL, colony(HALL));
        save.remove(&KEY_ANCHOR.into());
        let data = Compound::from([(super::super::KEY_SAVE.into(), Tag::Compound(save))]);
        assert_eq!(unwrap(&data, HALL), Err(Refusal::AnchorMissing));
    }

    #[test]
    fn a_colony_whose_centre_is_not_its_town_hall_is_refused() {
        let save = stored(HALL, ELSEWHERE);
        assert_eq!(
            unwrap(&save, HALL),
            Err(Refusal::CenterMoved {
                center: ELSEWHERE,
                anchor: HALL
            })
        );
    }

    #[test]
    fn a_colony_without_a_centre_is_read_and_left_to_the_repairs() {
        // `Colony.java:732` laisse le centre au défaut ; l'enveloppe n'a donc rien à
        // comparer et ne refuse pas — c'est `persistence` qui parle ensuite.
        let mut save = wrap(HALL, colony(HALL));
        if let Some(Tag::Compound(colony)) = save.get_mut(&KEY_COLONY.into()) {
            colony.remove(&format::KEY_CENTER.into());
        }
        let data = Compound::from([(super::super::KEY_SAVE.into(), Tag::Compound(save))]);
        assert!(unwrap(&data, HALL).is_ok());
    }

    #[test]
    fn every_envelope_refusal_has_its_own_name() {
        let all = [
            Refusal::Missing,
            Refusal::NotACompound,
            Refusal::VersionMissing,
            Refusal::UnknownVersion { found: 2, known: 1 },
            Refusal::AnchorMissing,
            Refusal::AnchorMoved {
                written: HALL,
                stands_at: ELSEWHERE,
            },
            Refusal::CenterMoved {
                center: ELSEWHERE,
                anchor: HALL,
            },
            Refusal::ColonyMissing,
        ];
        for (index, refusal) in all.iter().enumerate() {
            assert!(refusal.name().starts_with("wire_persistence.envelope."));
            assert_eq!(refusal.to_string(), refusal.name());
            for other in &all[index + 1..] {
                assert_ne!(refusal.name(), other.name(), "deux refus, un nom");
            }
        }
        assert_eq!(all.len(), 8, "un refus par règle que ce fichier énonce");
    }
}
