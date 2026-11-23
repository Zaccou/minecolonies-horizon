//! `IThreatTableEntity` : le crochet qui dit « cette entité porte une table », et
//! l'écriture que `ThreatTable.java:194-197` délègue à l'appelant.
//!
//! Java de référence : `api/entity/ai/combat/threat/IThreatTableEntity.java` (14
//! lignes, une méthode abstraite), la borne de type `ThreatTable.java:14`, et les
//! deux implémentations réelles — `EntityCitizen.java:136` (`implements
//! IThreatTableEntity`, champ `:224`, getter `:1895`) et
//! `AbstractEntityMinecoloniesMonster.java:46` (champ `:76`, getter `:362`).
//!
//! **Pourquoi il y a quelque chose à porter alors que [`crate::entity_ai::threat`]
//! couvre déjà l'interface.** Cette table-là a traduit l'interface en un fait
//! (`Seen::own_table_empty`, `Target::registers_owner`) : le *test* « a-t-elle une
//! table ? » est répondu, mais le **crochet** ne l'est pas. Or deux choses du Java
//! n'existent que par le crochet :
//!
//! 1. la borne `T extends LivingEntity & IThreatTableEntity` (`ThreatTable.java:14`)
//!    — le porteur d'une table est lui-même porteur d'une table, ce qui n'est pas un
//!    détail : c'est ce qui autorise la réciprocité de `:194-197` ;
//! 2. `entity instanceof IThreatTableEntity` (`:194`) — le test qui **refuse** un
//!    joueur, une vache, un objet. Le port rendait `own_table_empty = false` pour ces
//!    trois cas sans jamais nommer le refus ; ici il est nommé, [`NoTable`].
//!
//! **Les deux accesseurs et non un seul.** Java écrit `getThreatTable()` et mute le
//! retour ; Rust ne prête pas un `&mut` derrière un `&`, donc le trait porte la paire
//! `threat_table` / `threat_table_mut`. C'est la seule différence de forme du fichier,
//! et elle est mécanique, pas sémantique.

use crate::entity_ai::facts::Tuned;
use crate::entity_ai::threat::{EntityId, Hit, Moment, Target, ThreatTable};

/// La ligne qui déclare l'interface, pour un rapport qui doit la citer.
pub const JAVA_SOURCE: &str = "api/entity/ai/combat/threat/IThreatTableEntity.java:6-14";

/// `BASE_THREAT` ne s'applique pas ici : l'écriture de `:196` est un `addThreat(x, 0)`,
/// donc un enregistrement, pas une menace. La valeur est écrite pour être lue.
pub const REGISTRATION_THREAT: Tuned =
    Tuned::new(0, "api/entity/ai/combat/threat/ThreatTable.java:196");

/// Les sortes d'entités sur lesquelles Java pose la question `instanceof
/// IThreatTableEntity` (`:194`), et les deux seules qui répondent oui.
///
/// La liste est **fermée** et vient du Java, pas d'une intuition : les deux `new
/// ThreatTable<>(this)` du mod sont dans `EntityCitizen.java:224` et
/// `AbstractEntityMinecoloniesMonster.java:76`, et aucune autre classe n'implémente
/// l'interface (`grep -rn "implements.*IThreatTableEntity"` sur les 4 377 fichiers
/// rend exactement ces deux lignes, `:136` et `:46`). Un raider est un
/// `AbstractEntityMinecoloniesMonster` : il est donc couvert par [`Subject::Monster`],
/// pas par une troisième sorte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Subject {
    /// Un citoyen de colonie.
    Citizen,
    /// Un monstre de MineColonies, raiders compris.
    Monster,
    /// Un joueur : jamais porteur d'une table.
    Player,
    /// Tout le reste — vache, objet, projectile.
    Other,
}

impl Subject {
    /// `:194` : `current instanceof IThreatTableEntity`.
    pub fn holds_a_table(self) -> bool {
        matches!(self, Subject::Citizen | Subject::Monster)
    }

    /// La ligne qui prouve la réponse, pour un rapport ou un test.
    pub fn source(self) -> &'static str {
        match self {
            Subject::Citizen => "core/entity/citizen/EntityCitizen.java:136, :224",
            Subject::Monster => "api/entity/mobs/AbstractEntityMinecoloniesMonster.java:46, :76",
            Subject::Player => "api/entity/ai/combat/threat/ThreatTable.java:194 (not a carrier)",
            Subject::Other => "api/entity/ai/combat/threat/ThreatTable.java:194 (not a carrier)",
        }
    }

    /// Un nom stable, pour un journal ou un nom de refus.
    pub fn name(self) -> &'static str {
        match self {
            Subject::Citizen => "citizen",
            Subject::Monster => "monster",
            Subject::Player => "player",
            Subject::Other => "other",
        }
    }
}

/// Le refus nommé du crochet : **cette entité n'a pas de table**.
///
/// Java n'a pas d'erreur ici — `instanceof` répond oui ou non et le `if` de `:194`
/// ne fait rien dans le cas non. Le port refuse explicitement, parce qu'un appelant
/// qui croyait enregistrer une réciprocité doit savoir qu'il ne l'a pas fait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum NoTable {
    /// L'entité est d'une sorte qui ne porte jamais de table (`:194` a répondu non).
    NotACarrier {
        /// L'identité de l'entité.
        id: EntityId,
        /// La sorte, pour que le journal dise *pourquoi*.
        subject: Subject,
    },
    /// La table existe, mais la lecture de la cible n'a pas demandé l'enregistrement :
    /// `threatList.isEmpty()` a répondu non (`:194`), donc `:196` n'est pas atteint.
    NotRequested {
        /// L'identité de la cible.
        id: EntityId,
    },
    /// La table de la cible n'est **pas** vide : la précondition de `:194` est fausse.
    NotEmpty {
        /// L'identité de la cible.
        id: EntityId,
    },
    /// La table a refusé l'écriture. Inatteignable par ce fichier, et la raison est
    /// dans le code : [`Hit::new`] ne construit jamais un faux joueur, et
    /// `ThreatTable::add_threat` ne refuse que cela (`ThreatTable.java:64-67`). Le
    /// variant existe pour que la fonction n'ait pas d'`unwrap`.
    Refused {
        /// L'identité de la cible.
        id: EntityId,
    },
}

impl NoTable {
    /// Un nom stable, namespacé comme une entrée de registre.
    pub fn name(self) -> &'static str {
        match self {
            NoTable::NotACarrier { .. } => "threat.refusal.not_a_carrier",
            NoTable::NotRequested { .. } => "threat.refusal.not_requested",
            NoTable::NotEmpty { .. } => "threat.refusal.table_not_empty",
            NoTable::Refused { .. } => "threat.refusal.write_refused",
        }
    }

    /// La ligne Java de ce refus.
    pub fn source(self) -> &'static str {
        match self {
            NoTable::NotACarrier { .. } => "ThreatTable.java:194 (`instanceof`)",
            NoTable::NotRequested { .. } => "ThreatTable.java:194 (`isEmpty()`)",
            NoTable::NotEmpty { .. } => "ThreatTable.java:194 (`isEmpty()`)",
            NoTable::Refused { .. } => "ThreatTable.java:64-67 (port's own guard)",
        }
    }
}

impl std::fmt::Display for NoTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for NoTable {}

/// `IThreatTableEntity` en Rust : une entité qui porte une table.
///
/// Deux accesseurs parce que Java rend une référence mutable ; voir l'en-tête du
/// fichier. Aucune autre méthode : l'interface Java n'en a qu'une.
pub trait ThreatCarrier {
    /// `getThreatTable()` (`IThreatTableEntity.java:13`, `EntityCitizen.java:1895`,
    /// `AbstractEntityMinecoloniesMonster.java:362`).
    fn threat_table(&self) -> &ThreatTable;

    /// Le même, en écriture. Java écrit à travers le retour de `getThreatTable()`
    /// (`ThreatTable.java:196`), ce que Rust ne permet pas d'un `&`.
    fn threat_table_mut(&mut self) -> &mut ThreatTable;
}

/// Un porteur concret, pour l'appelant et pour les tests.
///
/// Java garde la table dans le champ de l'entité ; le port n'a pas d'état d'entité
/// (voir `src/entity_ai/threat/MANQUANT.md` §1), donc ce petit type est la façon
/// honnête d'avoir un porteur : une sorte, une table, et le refus à la construction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holder {
    /// La sorte d'entité, qui décide si la construction est permise.
    subject: Subject,
    /// La table elle-même, celle de [`crate::entity_ai::threat`].
    table: ThreatTable,
}

impl Holder {
    /// Un porteur de `subject`, dont la table appartient à `owner`.
    ///
    /// `Err(NotACarrier)` pour un joueur ou une vache : c'est le refus nommé du
    /// crochet, et il est posé **à la construction** plutôt qu'à chaque écriture.
    pub fn new(subject: Subject, owner: EntityId) -> Result<Holder, NoTable> {
        if !subject.holds_a_table() {
            return Err(NoTable::NotACarrier {
                id: owner,
                subject,
            });
        }
        Ok(Holder {
            subject,
            table: ThreatTable::new(owner),
        })
    }

    /// La sorte portée.
    pub fn subject(&self) -> Subject {
        self.subject
    }
}

impl ThreatCarrier for Holder {
    fn threat_table(&self) -> &ThreatTable {
        &self.table
    }

    fn threat_table_mut(&mut self) -> &mut ThreatTable {
        &mut self.table
    }
}

/// L'écriture de `ThreatTable.java:194-197`, que le port délègue à l'appelant.
///
/// Le Java, à l'intérieur du `getTarget()` du **lecteur** :
///
/// ```java
/// if (current instanceof IThreatTableEntity threatTableEntity
///         && threatTableEntity.getThreatTable().threatList.isEmpty())
/// {
///     threatTableEntity.getThreatTable().addThreat(owner, 0);
/// }
/// ```
///
/// Sans cette écriture, deux combattants se poursuivent sans que **ni l'un ni
/// l'autre** soit dans la table de l'autre : chacun voit l'autre, aucun ne le
/// retient. C'est la seule raison d'être de l'interface.
///
/// `reader` est l'entité qui vient de lire sa table (`owner` chez Java, l'`owner` du
/// `ThreatTable`) ; `target` est la [`Target`] rendue par
/// [`ThreatTable::target`](crate::entity_ai::threat::ThreatTable::target), dont le
/// champ `registers_owner` porte déjà le verdict de `:194`. `subject` est la sorte
/// d'entité que l'appelant a **vue** : c'est elle qui décide de
/// [`NoTable::NotACarrier`], et sans elle le refus ne pourrait pas dire *pourquoi*.
///
/// Trois refus, dans l'ordre du Java : pas de table (`instanceof` faux), pas demandé
/// (`isEmpty()` faux, donc Java ne fait rien), pas vide (même chose, constatée de
/// l'autre côté). Aucun n'est une erreur d'appel : ce sont les trois réponses
/// possibles de la ligne.
pub fn register_owner(
    subject: Subject,
    carrier: Option<&mut dyn ThreatCarrier>,
    reader: EntityId,
    moment: &Moment,
    target: &Target,
) -> Result<(), NoTable> {
    // `:194` — `current instanceof IThreatTableEntity`. Un joueur ou une vache
    // n'entre pas, et le refus porte la sorte.
    if !subject.holds_a_table() {
        return Err(NoTable::NotACarrier {
            id: target.id,
            subject,
        });
    }
    // La sorte dit qu'une table existe, mais l'appelant n'en a pas le handle : c'est
    // le `getThreatTable()` qu'on ne peut pas appeler, pas un `instanceof` faux. La
    // variante est la même et la sorte reste vraie.
    let Some(carrier) = carrier else {
        return Err(NoTable::NotACarrier {
            id: target.id,
            subject,
        });
    };
    if !target.registers_owner {
        return Err(NoTable::NotRequested { id: target.id });
    }
    if !carrier.threat_table().is_empty() {
        return Err(NoTable::NotEmpty { id: target.id });
    }
    // `addThreat(owner, 0)` (`:196`) : le lecteur s'inscrit chez la cible avec la
    // menace nulle de `REGISTRATION_THREAT`, à sa position de bloc (`:86`).
    let hit = Hit::new(reader, moment.owner_pos, REGISTRATION_THREAT.v() as i32);
    carrier
        .threat_table_mut()
        .add_threat(&hit, moment)
        .map_err(|_| NoTable::Refused { id: target.id })
}
