//! Où l'état d'une colonie survit à un redémarrage, et comment il en revient.
//!
//! Référence Java : `core/colony/Colony.java:911-1013` (`write`) et `:760-894` (`read`),
//! `api/util/constant/ColonyConstants.java:19` (`DATA_VERSION`) et `:20`
//! (`DATA_VERSION_TAG`, posé par `write` à `Colony.java:913` et relu nulle part),
//! `Colony.java:349-363` (le centre d'une colonie **est** la position de son hôtel de
//! ville), `:917` / `:733` (la `dimension`, qui distingue deux colonies homonymes de
//! deux mondes), `core/colony/IColonyManagerCapability.java:128-218` (le fichier du
//! monde et sa copie de secours, `core/util/BackUpHelper.java:175-192`),
//! `api/util/constant/ColonyManagerConstants.java:21` (`colonies.dat`) et `:41`
//! (`colony%s.dat`, un par colonie, écrit par `BackUpHelper.java:347`),
//! `core/colony/Colony.java:725-745` (`loadColony`, qui abandonne une colonie plutôt
//! que la sauvegarde).
//!
//! Le block entity lui-même, c'est `core/tileentities/TileEntityColonyBuilding.java` :
//! `saveAdditional` (`:438-450`) y écrit `colony` (l'id, un **int**, `:442`), `mirror`
//! (un **booléen**, `:443`), `pack` (`:444`), `path` (`:445`) et `type` (le nom de
//! registre du bâtiment, `:446-449`), et `load` (`:362-436`) les relit tous les cinq avec
//! un défaut — `colony` sous un `contains` (`:365-368`, absent vaut `0`, et un `0` fait
//! chercher la colonie par position, `:177-180`), `mirror` par `getBoolean` (`:369`),
//! `pack` / `path` par `getString`, vide quand absents (`:390-391`), `type` sous un
//! `contains` (`:431-434`). Ce module n'écrit aucun de ces cinq noms : il range la
//! colonie entière sous [`KEY_SAVE`]. Il en **lit un**, `colony`, quand la mairie n'a pas
//! de `colonyRecord` du tout — c'est la seule identité qu'un compound écrit par Java
//! porte, et c'est `anchor_id_in`. `MANQUANT.md` §7 dit ce que coûte l'absence des
//! quatre autres.
//!
//! | Fichier | Question |
//! | --- | --- |
//! | `mod.rs` | **où** l'état vit, et l'écriture / la relecture à cet endroit |
//! | [`envelope`] | l'enveloppe qui dit *quelle* colonie ce compound est, et où elle se tient |
//! | [`aftermath`] | ce qu'il reste des huttes quand la mairie est cassée |
//!
//! Le format du compound lui-même n'est pas ici : c'est [`crate::persistence`], qui le
//! tient clé par clé dans `src/persistence/format.rs`. Ce module ne le réécrit pas, il
//! le **range**.
//!
//! # 1. Où l'état vit — et pourquoi ce n'est pas un bloc dédié
//!
//! **Ce que le SDK permet d'écrire.** Un compound de block entity, et rien d'autre qui
//! survive : `block_entity_merge_data` et `block_entity_replace_data`
//! (`crates/horizon-mod-vocab/src/host/block_entities.rs:107-130`), les deux passant par
//! le même enregistrement de chunk. Il n'existe **aucune** zone « sauvegarde du monde »
//! dans `crates/horizon-mod-vocab/src/host/` : les zones sont `advancements`,
//! `block_entities`, `block_states`, … `levels`, `players`, `world_edit` — pas un
//! handle de fichier, pas un `std::fs` dans un mod wasm. Un bloc dédié est donc
//! *possible* (le mod déclare déjà 86 blocs dans `data/minecolonies/horizon/block/`),
//! mais il n'apporte rien : son block entity est un compound comme un autre, il se
//! casse comme un autre, et il coûterait une déclaration de type dans `src/lib.rs:292-295`
//! (fichier que ce module ne possède pas) plus un JSON de bloc à vérifier contre Java.
//!
//! **L'endroit que le reste du port a déjà choisi est la mairie.** `src/hut.rs:51-56`
//! fait porter à chaque hutte un lien `{colony: id, main: {x,y,z}}` vers le block entity
//! du **bâtiment principal**, et `src/wiring.rs:13-44` y ancre l'enregistrement vivant
//! sous `colonyRecord`. C'est aussi la réponse de Java : le centre de la colonie est la
//! position de l'hôtel de ville (`Colony.java:356`). Ce module écrit donc **sur le même
//! block entity**, sous sa propre clé :
//!
//! ```text
//! block entity de la mairie (H)
//!   colonyRecord: { … }        ← écrit par crate::wiring, l'enregistrement vivant
//!   colonySave:   { portVersion, anchor, colony: { …persistence::write… } }   ← ici
//! ```
//!
//! Les cinq clés qu'une **hutte** porte (`style`, `mirror`, `blueprint`, `level`,
//! `hired`, `src/hut.rs:42-46`) ne sont pas sur ce compound-là : elles viennent de
//! `hut::initial_data`, qui est indexé sur le bloc, et nulle part du compound de la
//! mairie. Aucune des cinq clés de Java (`colony` l'id, `mirror` le booléen, `pack`,
//! `path`, `type`) n'est écrite ici non plus — voir l'en-tête. Une seule est **lue** en
//! second recours, `colony` (voir `anchor_id_in`) : c'est celle qu'un block entity
//! écrit par Java porte à la place d'un `colonyRecord`.
//!
//! **Deux clés, deux rôles, et c'est assumé.** `colonyRecord` est la projection courte
//! que les commandes et le clic lisent à chaque tick (`wiring::record_in`) ; `colonySave`
//! est la sauvegarde complète — les besoins, la recherche, les permissions telles que
//! Java les écrit — qu'aucun autre module ne produit. Les deux vivent sur le même
//! compound et `merge_data` fusionne clé par clé, donc écrire l'une ne touche pas
//! l'autre (un test le vérifie). Ils ne peuvent pas se contredire en silence : les deux
//! portent l'id de la colonie, et une écriture comme une relecture **refusent** l'écart
//! ([`WriteRefusal::LiveRecordDiffers`], [`Refusal::AnchorHoldsAnotherColony`]) comme
//! l'absence ([`WriteRefusal::LiveRecordMissing`], [`Refusal::AnchorHasNoLiveRecord`]) —
//! une colonie supprimée par `/colony delete` laisse sa sauvegarde derrière elle, et le
//! port refuse de la faire revivre.
//!
//! **Prémisse fausse, dite ici plutôt que contournée.** Aujourd'hui, un hôtel de ville
//! placé dans ce port **n'a pas de block entity** : `src/lib.rs:292-295` déclare le type
//! `minecolonies:hut` pour `minecolonies:blockhutbuilder` et pour lui seul, et
//! `data/minecolonies/horizon/block/blockhuttownhall.json` ne déclare aucun block
//! entity. En jeu, [`save`] répond donc [`WriteRefusal::NothingThere`] à la position de
//! la mairie — ce qui est la bonne réponse à la mauvaise question, et ce que la ligne
//! manquante de `src/lib.rs` répare (voir `MANQUANT.md` §1). La règle de ce module est
//! juste ; l'ancre n'existe pas encore.
//!
//! # 2. Ce qui est écrit
//!
//! Une seule clé, `colonySave`, dont la valeur est l'enveloppe de [`envelope`] — donc
//! **une** écriture de compound, atomique du point de vue de la fusion. L'ordre
//! d'insertion n'a pas de sens (`Compound` est un `BTreeMap`,
//! `crates/horizon-core/src/nbt.rs:35`) et c'est écrit dans l'en-tête d'`envelope`.
//!
//! Le chemin d'écriture, dans cet ordre et pas un autre : le compound de la colonie
//! d'abord ([`crate::persistence::write`], qui refuse une colonie incohérente **avant**
//! qu'on touche au monde), l'identité de l'ancre ensuite (l'enregistrement vivant doit
//! nommer exactement cette colonie, ni une autre ni aucune), la fusion en dernier. Une
//! colonie qui ne s'écrit pas laisse donc l'ancre intacte, et un test le vérifie.
//!
//! # 3. Ce que la relecture refuse
//!
//! Trois familles, une par manière de ne pas être une colonie :
//!
//! - **clé absente** — rien à la position ([`Refusal::NothingThere`] : bloc cassé, chunk
//!   d'un autre monde, position vide), aucune donnée lisible ([`Refusal::Unreadable`]),
//!   pas d'enveloppe ou pas de version ([`envelope::Refusal::Missing`],
//!   [`envelope::Refusal::VersionMissing`]…) ;
//! - **version inconnue** — [`envelope::Refusal::UnknownVersion`], et le `data_version`
//!   du compound intérieur, qui reste [`crate::persistence::Refusal::UnknownVersion`] —
//!   **un refus du port** : Java pose le tag (`Colony.java:913`) et ne le relit nulle
//!   part (`grep DATA_VERSION` ne rend que cette ligne), donc un `data_version` d'un
//!   autre écrivain n'y est jamais une erreur. `crate::persistence` le dit de son côté
//!   (`src/persistence/format.rs:163`) ;
//! - **incohérence** — l'enveloppe n'est pas à l'endroit où elle dit avoir été écrite
//!   ([`envelope::Refusal::AnchorMoved`]), son centre n'est pas son ancre
//!   ([`envelope::Refusal::CenterMoved`]), l'enregistrement vivant nomme une autre
//!   colonie ([`Refusal::AnchorHoldsAnotherColony`]), ou plus aucune
//!   ([`Refusal::AnchorHasNoLiveRecord`] — c'est le cas d'une colonie supprimée par
//!   `/colony delete`, dont la sauvegarde survit parce qu'une fusion ne retire aucune
//!   clé : `src/wiring.rs:415-427`).
//!
//! Ce qui se **répare** au lieu d'être refusé reste dans [`crate::persistence::Repair`]
//! et remonte tel quel dans [`Restored::repairs`] : ce module n'ajoute aucune réparation
//! à celles de Java, il les transporte.
//!
//! # 4. Et si le joueur casse la mairie ?
//!
//! **La colonie est perdue, définitivement.** Le compound du block entity *est* la
//! sauvegarde : détruire le bloc détruit l'enregistrement, et il n'y a derrière ni
//! fichier ni copie de secours (`core/colony/IColonyManagerCapability.java:128-218`
//! écrit la colonie dans la capacité du monde, `core/util/BackUpHelper.java:175-192`
//! relit le fichier de secours — deux choses que le SDK n'a pas). Les huttes survivent
//! avec leur lien et pointent vers un endroit qui ne répond plus :
//! [`aftermath::link_of`] nomme cet état `Dangling`, et [`aftermath::fate`] répond
//! `Orphaned`.
//!
//! **Caution : un `None` ne prouve pas la casse.** `block_entity` ne lit qu'un chunk
//! chargé (`host/block_entities.rs:7-11`), donc une mairie cassée et une mairie dans un
//! chunk déchargé répondent la même chose, [`Refusal::NothingThere`]. Ce qui tranche est
//! le **bloc** à la position : chargé, `level_block` répond (de l'air si la mairie est
//! cassée, le bloc de la hutte sinon) ; déchargé, il ne répond rien. Un appelant qui
//! annonce « la colonie est morte » doit avoir lu le bloc, pas seulement l'absence.
//!
//! **En Java, cela n'arrive pas**, et pour deux raisons qui manquent toutes les deux
//! ici : la casse d'un hôtel de ville est *annulée* tant qu'elle n'est pas « valide » et
//! que l'auteur n'est pas en créatif (`ColonyPermissionEventHandler.java:236-238`), et
//! le compound d'une colonie est un fichier, donc `building.destroy()` (`:250`) retire
//! un bâtiment et pas la colonie — seule une casse en mode pvp la supprime (`:254`).
//! Le hook qui permettrait d'annuler la casse existe pourtant
//! (`crates/horizon-mod-vocab/src/hooks/break_block.rs:1-27`) ; il n'est pas abonné par
//! `src/lib.rs`, qui implémente cinq hooks et pas celui-là. Ce module ne peut pas y
//! remédier : `MANQUANT.md` §2 dit ce que ça coûte.
//!
//! **Ce qui reste possible, et ce qui ne l'est pas.** Ce qui reste : constater
//! ([`aftermath::survey`]), et refuser de croire une ancre morte. Ce qui ne l'est pas :
//! empêcher la casse, ou restaurer la colonie ailleurs — il faudrait un second compound
//! à jour sur chaque hutte (la copie de secours que Java a en fichier), et une raison de
//! le relire, c'est-à-dire une primitive d'événement que le port n'abonne pas.

pub mod aftermath;
pub mod envelope;

use std::collections::BTreeMap;

use mod_api::{Compound, Host, LevelRef, ServerHost, Tag};

pub use envelope::{Refusal as EnvelopeRefusal, SAVE_VERSION};

use crate::building;
use crate::citizens::Needs;
use crate::colony::colonie;
use crate::colony::Colony;
use crate::persistence;
use crate::research::Progress;

/// La clé sous laquelle ce module range la sauvegarde d'une colonie.
///
/// **Pas `colonyRecord`** : cette clé-là est à `crate::wiring`, et y écrire un compound
/// d'une autre forme ferait lire « aucune colonie » à un `Colony::from_compound` qui ne
/// trouve pas d'`id` à la racine. Une clé par écrivain, et l'enveloppe dit laquelle.
pub const KEY_SAVE: &str = "colonySave";

/// Ce que l'hôte a répondu à une écriture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les deux réponses documentées de `merge_data`
pub enum Outcome {
    /// `Ok(true)` : la donnée a changé et le chunk sera resauvegardé.
    Wrote,
    /// `Ok(false)` : « no change, or data nested too deep, or data the entity cannot
    /// load » (`host/block_entities.rs:111-113`). Les trois sont indiscernables depuis
    /// l'API, donc `Unchanged` n'est **pas** une preuve d'écriture : un appelant qui a
    /// besoin de certitude relit ([`restore`]).
    Unchanged,
}

/// Pourquoi une écriture n'a pas eu lieu.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustif : le jeu de refus d'écriture, fermé exprès
pub enum WriteRefusal {
    /// Rien ne se tient à `at` : aucun block entity, donc aucun endroit où écrire.
    /// C'est la réponse à la mairie cassée, et à la mairie qui n'a pas de block entity
    /// (voir l'en-tête, prémisse fausse).
    ///
    /// **Les trois cas sont indiscernables ici**, et c'est une limite du SDK :
    /// `block_entity` ne lit qu'un chunk **chargé** d'un niveau ouvert
    /// (`host/block_entities.rs:7-11`), donc un bloc cassé, un bloc jamais placé et un
    /// chunk déchargé répondent tous `None`. Le refus nomme le fait constaté, pas la
    /// cause ; un appelant qui doit trancher relit quand le chunk est chargé.
    NothingThere { at: [i32; 3] },
    /// L'hôte a refusé la fusion : poignée périmée (bloc retiré entre la lecture et
    /// l'écriture). `BlockEntityError::Stale` dit « the entity was removed, replaced,
    /// unloaded or belongs to another level epoch »
    /// (`crates/horizon-mod-vocab/src/block/types.rs:281-288`), et c'est la seule
    /// variante que la fusion rend (`host/block_entities.rs:111-113`).
    Stale { at: [i32; 3] },
    /// L'enregistrement vivant de la mairie nomme une autre colonie que celle qu'on
    /// écrit. Écrire les deux produirait deux réponses à « quelle colonie est ici ».
    LiveRecordDiffers { live: i32, saved: i32 },
    /// L'ancre ne nomme **aucune** colonie : `colonyRecord` absent ou sans `id`, et
    /// `colony` (la clé de Java, lue en second recours par `anchor_id_in`) absent ou
    /// à `0` — ce que laisse `/colony delete`, dont la fusion ne peut pas retirer de clé
    /// (`src/wiring.rs:415-427`) et qui écrit donc un enregistrement vide. Une
    /// sauvegarde écrite là serait une colonie que la mairie ne reconnaît pas.
    LiveRecordMissing,
    /// La colonie ne s'écrit pas : [`crate::persistence::write`] a refusé, et rien n'a
    /// été touché. Le refus est celui de Java, il n'est pas retraduit.
    Colony(persistence::Refusal),
}

impl WriteRefusal {
    /// Le nom stable, namespacé comme une entrée de registre.
    pub fn name(&self) -> &'static str {
        match self {
            Self::NothingThere { .. } => "wire_persistence.write.nothing_there",
            Self::Stale { .. } => "wire_persistence.write.stale",
            Self::LiveRecordDiffers { .. } => "wire_persistence.write.live_record_differs",
            Self::LiveRecordMissing => "wire_persistence.write.live_record_missing",
            Self::Colony(_) => "wire_persistence.write.colony",
        }
    }
}

impl std::fmt::Display for WriteRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for WriteRefusal {}

/// Pourquoi une sauvegarde n'est pas une colonie que ce port peut charger.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustif : le jeu de refus de lecture, fermé exprès
pub enum Refusal {
    /// Rien ne se tient à `at` : le bloc a été cassé, la position n'est pas dans ce
    /// monde, ou son chunk n'est pas chargé — les trois sont indiscernables depuis l'API
    /// du SDK, voir [`WriteRefusal::NothingThere`]. C'est la réponse d'après la casse de
    /// la mairie, et elle est définitive **quand le chunk est chargé**.
    NothingThere { at: [i32; 3] },
    /// Un block entity se tient là et l'hôte n'a pas rendu son compound. **Deux causes,
    /// deux sites** : une poignée périmée (« Stale handles read as `None` »,
    /// `crates/horizon-mod-vocab/src/block/types.rs:267-270`) ou un tick en cours
    /// (« Its data reads still find nothing during that tick »,
    /// `crates/horizon-mod-vocab/src/host/block_entities.rs:12-16`). Ce que la lecture
    /// demande est le compound sans identité ni position (`block_entities.rs:54-58`).
    Unreadable { at: [i32; 3] },
    /// Le compound ne porte pas d'enveloppe lisible : voir [`envelope::Refusal`].
    Envelope(envelope::Refusal),
    /// L'enregistrement vivant de la mairie nomme une autre colonie que la sauvegarde.
    /// C'est l'état d'un block entity recopié, ou d'une colonie renommée par une
    /// commande sans que la sauvegarde suive.
    AnchorHoldsAnotherColony { live: i32, saved: i32 },
    /// L'ancre ne nomme aucune colonie : `colonyRecord` présent mais vide (ou sans `id`),
    /// et `colony` — la clé de Java, lue en second recours par `anchor_id_in` — absent
    /// ou à `0`. **La sauvegarde survit à la suppression** (`src/wiring.rs:415-427`) —
    /// une fusion ne retire pas de clé — donc la restaurer ferait revenir une colonie que
    /// le monde a supprimée. C'est le refus qui l'en empêche.
    AnchorHasNoLiveRecord,
    /// La colonie elle-même ne se lit pas : [`crate::persistence::read`] a refusé.
    Colony(persistence::Refusal),
}

impl Refusal {
    /// Le nom stable, namespacé comme une entrée de registre.
    pub fn name(&self) -> &'static str {
        match self {
            Self::NothingThere { .. } => "wire_persistence.refusal.nothing_there",
            Self::Unreadable { .. } => "wire_persistence.refusal.unreadable",
            Self::Envelope(_) => "wire_persistence.refusal.envelope",
            Self::AnchorHoldsAnotherColony { .. } => {
                "wire_persistence.refusal.anchor_holds_another_colony"
            }
            Self::AnchorHasNoLiveRecord => "wire_persistence.refusal.anchor_has_no_live_record",
            Self::Colony(_) => "wire_persistence.refusal.colony",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

/// Une colonie relue, avec ce que la lecture a coûté.
///
/// Les quatre champs sont ceux de [`crate::persistence::Loaded`], sans la structure
/// intermédiaire : `buildings` est la liste des bâtiments (pas la liste légère de
/// `Colony::buildings`, qui en est dérivée) et `needs` a une entrée par citoyen.
#[derive(Clone, Debug)]
// exhaustif : une valeur de ce port, pas un type de `mod_api`
pub struct Restored {
    pub colony: Colony,
    pub buildings: Vec<building::Building>,
    pub needs: BTreeMap<i32, Needs>,
    pub research: Progress,
    /// Ce que la lecture a laissé tomber ou mis au défaut, dans l'ordre où c'est arrivé.
    pub repairs: Vec<persistence::Repair>,
}

/// Écrit la colonie à la mairie `at`, sous [`KEY_SAVE`].
///
/// L'ordre est celui de l'en-tête §2, et il est la seule chose qui protège d'une
/// sauvegarde à moitié écrite : la colonie est validée et sérialisée avant qu'on touche
/// au monde, l'ancre est vérifiée avant la fusion, et la fusion est **une** clé.
pub fn save(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [i32; 3],
    colony: &Colony,
    buildings: &[building::Building],
    needs: &BTreeMap<i32, Needs>,
    research: &Progress,
) -> Result<Outcome, WriteRefusal> {
    // Le compound de `Colony.write`, pas l'enregistrement vivant : `record` est le nom
    // que `src/wiring` réserve à `colonyRecord`, et deux choses différentes sous un mot
    // sont deux façons de les confondre.
    let written =
        persistence::write(colony, buildings, needs, research).map_err(WriteRefusal::Colony)?;
    let entity = host
        .block_entity(level, at)
        .ok_or(WriteRefusal::NothingThere { at })?;
    let live = {
        let reads: &dyn Host = &*host;
        entity.data(reads).as_ref().and_then(anchor_id_in)
    };
    // Une seule règle, et elle est symétrique avec [`restore`] : l'ancre doit déjà
    // nommer la colonie qu'on lui confie. Un `id` de `0` est une colonie supprimée
    // (`src/wiring.rs:415-427`), pas une ancre libre.
    match live {
        Some(live) if live == colony.id => {}
        Some(live) => {
            return Err(WriteRefusal::LiveRecordDiffers {
                live,
                saved: colony.id,
            });
        }
        None => return Err(WriteRefusal::LiveRecordMissing),
    }
    let payload = Compound::from([(
        KEY_SAVE.into(),
        Tag::Compound(envelope::wrap(at, written)),
    )]);
    match entity.merge_data(&mut *host, payload) {
        Ok(true) => Ok(Outcome::Wrote),
        Ok(false) => Ok(Outcome::Unchanged),
        Err(_) => Err(WriteRefusal::Stale { at }),
    }
}

/// Relit la colonie rangée à la mairie `at`.
///
/// Quatre questions avant de croire quoi que ce soit, dans cet ordre : y a-t-il un
/// block entity, porte-t-il une enveloppe lisible et rangée ici, l'enregistrement vivant
/// nomme-t-il une colonie, et est-ce bien celle de la sauvegarde. Ensuite seulement
/// [`crate::persistence::read`], qui applique les règles de Java et rend ses réparations.
pub fn restore(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> Result<Restored, Refusal> {
    let entity = host
        .block_entity(level, at)
        .ok_or(Refusal::NothingThere { at })?;
    let data = entity.data(host).ok_or(Refusal::Unreadable { at })?;
    // `saved` et pas `record` : c'est le compound de `Colony.write` (le champ `saved`
    // de [`Refusal::AnchorHoldsAnotherColony`]), quand `record` nomme partout ailleurs
    // dans le port l'enregistrement vivant `colonyRecord`.
    let saved = envelope::unwrap(&data, at).map_err(Refusal::Envelope)?;
    // La même règle qu'à l'écriture, dans le même sens : une ancre qui ne nomme plus
    // la colonie de sa sauvegarde ne la fait pas revivre.
    let live = anchor_id_in(&data).ok_or(Refusal::AnchorHasNoLiveRecord)?;
    if let Some(named) = whole_id(&saved) {
        if live != named {
            return Err(Refusal::AnchorHoldsAnotherColony {
                live,
                saved: named,
            });
        }
    }
    let loaded = persistence::read(&saved).map_err(Refusal::Colony)?;
    Ok(Restored {
        colony: loaded.colony,
        buildings: loaded.buildings,
        needs: loaded.needs,
        research: loaded.research,
        repairs: loaded.repairs,
    })
}

/// L'id de colonie auquel le block entity de `at` répond, ou `None` quand rien n'y
/// répond : c'est le `record` que [`aftermath::survey`] attend.
///
/// **La même question que `crate::wiring::colony_of`, et volontairement pas le même
/// retour** : ici un entier par hutte, parce qu'un relevé de vingt huttes n'a pas
/// besoin de vingt colonies. La règle est celle de `wiring` : la clé `colonyRecord`, et
/// un `id` de `0` qui vaut « pas de colonie » (c'est ce que laisse un enregistrement
/// supprimé par une fusion qui ne peut pas retirer de clé).
pub fn standing_at(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> Option<i32> {
    let entity = host.block_entity(level, at)?;
    live_id_in(&entity.data(host)?)
}

/// L'id de l'enregistrement vivant d'un compound : `colonyRecord.id`, lu comme
/// `crate::wiring` le lit (`record_in`, privé là-bas), un `0` valant « aucune ».
///
/// **Strict, et c'est ce que [`standing_at`] doit être** : une hutte porte elle aussi un
/// `colony` (son lien, `src/hut.rs:51`), donc lire ce repli ici ferait répondre à une
/// hutte l'id qu'elle *réclame* au lieu de celui qui *se tient* à sa position.
fn live_id_in(data: &Compound) -> Option<i32> {
    let Some(Tag::Compound(inner)) = data.get(&crate::wiring::KEY_RECORD.into()) else {
        return None;
    };
    whole(inner, colonie::KEY_ID).filter(|id| *id > 0)
}

/// L'id que l'**ancre** nomme : `colonyRecord.id`, ou, quand la clé `colonyRecord`
/// n'existe pas du tout, l'entier `colony` de Java.
///
/// **Pourquoi ce repli, et pourquoi il est étroit.**
/// `core/tileentities/TileEntityColonyBuilding.java:442` écrit l'id d'un bâtiment sous
/// `colony` (un `int`, `:75`) et `:365-368` le relit sous un `contains` — même clé, même
/// type que `hut::KEY_COLONY` (`src/hut.rs:51`). Une mairie écrite par Java n'a que
/// celle-là : sans ce repli, elle répondrait `AnchorHasNoLiveRecord` /
/// `LiveRecordMissing` alors que son id est là.
///
/// Il ne s'applique **que si la clé `colonyRecord` est absente**, jamais si elle est
/// présente et vide : `/colony delete` laisse exactement cela (`src/wiring.rs:415-427`),
/// et reprendre `colony` à ce moment-là ferait revivre la colonie supprimée — le refus
/// que ce module existe pour opposer. La présence de la clé distingue donc « écrite par
/// Java » de « supprimée par ce port », et c'est la seule chose qui les distingue.
fn anchor_id_in(data: &Compound) -> Option<i32> {
    if data.contains_key(&crate::wiring::KEY_RECORD.into()) {
        return live_id_in(data);
    }
    whole(data, crate::hut::KEY_COLONY).filter(|id| *id > 0)
}

/// L'id porté par le compound intérieur d'une sauvegarde, quand il y en a un : la
/// comparaison avec l'enregistrement vivant. Absent, c'est `persistence` qui refusera
/// (`persistence::Refusal::MissingId`) — ce module ne double pas son refus.
fn whole_id(saved: &Compound) -> Option<i32> {
    whole(saved, colonie::KEY_ID)
}

/// Un entier sous `key`, quelle que soit la largeur où NBT l'a sauvé : `/data merge
/// block` écrit un `byte` là où le port écrit un `int`.
///
/// **Sixième copie de la même lecture** : `src/colony/nbt.rs:52`, `src/building/nbt.rs:45`,
/// `src/research/nbt.rs:25` et `src/persistence/mod.rs:556` en gardent une, puis
/// `src/wire_persistence/envelope.rs:212` la cinquième et celle-ci la sixième — parce
/// qu'aucune n'est `pub(crate)`. `MANQUANT.md` §5 dit ce qu'une ligne dans `src/lib.rs`
/// coûterait.
fn whole(data: &Compound, key: &str) -> Option<i32> {
    match data.get(&key.into())? {
        Tag::Int(value) => Some(*value),
        Tag::Byte(value) => Some(i32::from(*value)),
        Tag::Short(value) => Some(i32::from(*value)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::{Kind, Module};
    use crate::colony::permissions::Rank;
    use crate::colony::ordre::WorkType;
    use crate::colony::Citizen;
    use crate::harness::FakeHost;
    use crate::hut;
    use crate::persistence::format;

    const OWNER: u128 = 0x0123_4567_89ab_cdef_fedc_ba98_7654_3210;
    const ID: i32 = 7;
    const HALL: [i32; 3] = [10, 64, -20];
    const SITE: [i32; 3] = [16, 64, -20];
    const FARM: [i32; 3] = [4, 64, -20];

    /// Trois bâtiments : la mairie (niveau 3), le chantier (niveau 2, un module et un
    /// ouvrier), la ferme (niveau 1, un ouvrier). Trois, comme la démonstration demandée.
    fn buildings() -> Vec<building::Building> {
        let mut hall = building::Building::new(Kind::TownHall, HALL);
        hall.complete(3).expect("une mairie se construit");
        let mut site = building::Building::new(Kind::Builder, SITE);
        site.complete(2).expect("le chantier se construit");
        site.set_parent(Some(HALL))
            .expect("le chantier appartient à la mairie");
        site.attach_module(Module::new("work", 2).expect("un module nommé"))
            .expect("deux sur deux");
        site.hire(1).expect("un bâtiment construit embauche");
        let mut farm = building::Building::new(Kind::Farmer, FARM);
        farm.complete(1).expect("la ferme se construit");
        farm.hire(2).expect("un bâtiment construit embauche");
        vec![hall, site, farm]
    }

    /// La colonie `Bridgewater` : trois bâtiments, **cinq** citoyens, deux ordres, un
    /// membre, la recherche. Ce que la sauvegarde doit rendre identique.
    fn colony() -> Colony {
        let mut colony = Colony::new(ID, "Bridgewater", "minecraft:overworld", HALL, OWNER);
        colony.set_level(3);
        for (id, name) in [(1, "Ada"), (2, "Bram"), (3, "Cleo"), (4, "Dirk"), (5, "Els")] {
            colony.citizens.push(Citizen::new(id, name));
        }
        for built in &buildings() {
            colony.buildings.push(crate::colony::Building::new(
                &built.kind().path(),
                built.at(),
                built.level(),
            ));
        }
        colony.members.set(2, Rank::Friend);
        let first = colony.place_order(&Kind::Builder.path(), SITE, WorkType::Build, 2);
        let index = colony
            .orders
            .iter()
            .position(|order| order.id == first)
            .expect("l'ordre vient d'être posé");
        colony.orders[index].claim(HALL).expect("une hutte le prend");
        colony.place_order(&Kind::Farmer.path(), FARM, WorkType::Upgrade, 2);
        colony
    }

    /// Un besoin par citoyen, tous différents : une sauvegarde qui perd l'ordre ou
    /// confond deux citoyens se voit.
    fn needs() -> BTreeMap<i32, Needs> {
        let mut needs = BTreeMap::new();
        for id in 1..=5 {
            let mut held = Needs::new();
            held.saturation = 60.0 - f64::from(id);
            held.asleep = id == 3;
            held.just_ate = id == 2;
            needs.insert(id, held);
        }
        needs
    }

    fn research() -> Progress {
        fn record(state: i32, id: &str, branch: &str, progress: i32, depth: i32) -> Tag {
            Tag::compound([
                ("state", Tag::Int(state)),
                ("id", Tag::String(id.into())),
                ("branch", Tag::String(branch.into())),
                ("progress", Tag::Int(progress)),
                ("depth", Tag::Int(depth)),
            ])
        }
        Progress::from_compound(&Compound::from([(
            "researchTree".into(),
            Tag::List(vec![
                record(2, "civilian/woodwork", "civilian", 5, 1),
                record(1, "technology/glassblower", "technology", 12, 2),
            ]),
        )]))
    }

    /// Le monde d'un serveur qui vient de démarrer : les trois blocs, l'enregistrement
    /// vivant de `crate::wiring` à la mairie, et le lien de chaque hutte. Rien de ce
    /// module n'y est encore écrit.
    fn world() -> FakeHost {
        let mut host = FakeHost::new();
        for at in [HALL, SITE, FARM] {
            host.level.put_block(at, hut::BLOCK_ID, Some("north"));
        }
        let mut hall = hut::initial_data();
        hall.extend(Compound::from([(
            crate::wiring::KEY_RECORD.into(),
            Tag::Compound(colony().to_compound()),
        )]));
        host.level.put_data(HALL, hall);
        for at in [SITE, FARM] {
            let mut data = hut::initial_data();
            data.extend(hut::with_colony(ID, HALL));
            host.level.put_data(at, data);
        }
        host
    }

    fn written(host: &mut FakeHost) -> Outcome {
        let level = host.level.level();
        save(host, level, HALL, &colony(), &buildings(), &needs(), &research())
            .expect("la sauvegarde s'écrit")
    }

    /// Applique `edit` à l'enveloppe posée à la mairie, et la remet en place.
    fn edit_save(host: &mut FakeHost, edit: impl FnOnce(&mut Compound)) {
        let mut data = host
            .level
            .data_at(HALL)
            .cloned()
            .expect("la mairie porte des données");
        let Some(Tag::Compound(mut save)) = data.remove(&KEY_SAVE.into()) else {
            panic!("la mairie ne porte pas de sauvegarde");
        };
        edit(&mut save);
        data.insert(KEY_SAVE.into(), Tag::Compound(save));
        host.level.put_data(HALL, data);
    }

    /// Applique `edit` au compound de la colonie, dans l'enveloppe.
    fn edit_colony(host: &mut FakeHost, edit: impl FnOnce(&mut Compound)) {
        edit_save(host, |save| {
            let Some(Tag::Compound(colony)) = save.get_mut(&envelope::KEY_COLONY.into()) else {
                panic!("l'enveloppe ne range pas de colonie");
            };
            edit(colony);
        });
    }

    /// Fait nommer `id` à l'enregistrement vivant de la mairie.
    fn live_record_names(host: &mut FakeHost, id: i32) {
        let mut data = host
            .level
            .data_at(HALL)
            .cloned()
            .expect("la mairie porte des données");
        let mut other = colony().to_compound();
        other.insert(colonie::KEY_ID.into(), Tag::Int(id));
        data.insert(crate::wiring::KEY_RECORD.into(), Tag::Compound(other));
        host.level.put_data(HALL, data);
    }

    /// Les huttes du monde, telles qu'`aftermath::survey` les prend.
    fn huts(host: &FakeHost) -> Vec<([i32; 3], hut::State)> {
        [SITE, FARM]
            .iter()
            .map(|at| {
                (
                    *at,
                    hut::state_of(host.level.data_at(*at).expect("la hutte porte son lien")),
                )
            })
            .collect()
    }

    #[test]
    fn a_colony_of_three_buildings_and_five_citizens_survives_a_restart() {
        let mut host = world();
        assert_eq!(written(&mut host), Outcome::Wrote);

        let level = host.level.level();
        let restored = restore(&host, level, HALL).expect("la sauvegarde se relit");
        assert!(
            restored.repairs.is_empty(),
            "une sauvegarde propre ne demande aucune réparation : {:?}",
            restored.repairs
        );
        assert_eq!(restored.colony, colony());
        assert_eq!(restored.buildings, buildings());
        assert_eq!(restored.needs, needs());
        assert_eq!(restored.research.to_compound(), research().to_compound());
        assert_eq!(restored.colony.citizens.len(), 5, "cinq citoyens, pas quatre");
        assert_eq!(restored.colony.buildings.len(), 3, "trois huttes, pas deux");
    }

    #[test]
    fn the_save_touches_its_key_and_leaves_the_others_alone() {
        let mut host = world();
        let before = host
            .level
            .data_at(HALL)
            .cloned()
            .expect("la mairie porte des données");
        written(&mut host);
        let after = host
            .level
            .data_at(HALL)
            .cloned()
            .expect("la mairie porte toujours des données");

        for (key, tag) in &before {
            assert_eq!(after.get(key), Some(tag), "la clé {key:?} a bougé");
        }
        assert_eq!(after.len(), before.len() + 1, "une clé de plus, `colonySave`");
        // Et l'enregistrement vivant de `wiring` répond toujours la même colonie.
        let level = host.level.level();
        assert_eq!(standing_at(&host, level, HALL), Some(ID));
    }

    #[test]
    fn writing_the_same_colony_twice_leaves_the_same_bytes() {
        let mut host = world();
        written(&mut host);
        let once = host.level.data_at(HALL).cloned().expect("des données");
        written(&mut host);
        let twice = host.level.data_at(HALL).cloned().expect("des données");
        assert_eq!(once, twice, "écrire deux fois, c'est écrire une fois");
        // Ce que le faux hôte ne peut pas dire : il répond toujours « changé »
        // (`src/harness/level.rs:156-162`), donc `Outcome::Unchanged` n'est pas
        // atteignable ici. Le test dit ce qu'il peut dire.
    }

    #[test]
    fn a_restart_where_the_block_is_gone_answers_nothing_there() {
        let host = FakeHost::new();
        let level = host.level.level();
        assert_eq!(
            restore(&host, level, HALL).err(),
            Some(Refusal::NothingThere { at: HALL })
        );
        // Et une écriture à la même position ne trouve rien où écrire.
        let mut host = FakeHost::new();
        assert_eq!(
            save(&mut host, level, HALL, &colony(), &buildings(), &needs(), &research()).err(),
            Some(WriteRefusal::NothingThere { at: HALL })
        );
    }

    #[test]
    fn a_hut_that_never_held_a_colony_has_no_save() {
        let mut host = FakeHost::new();
        host.level.put_block(HALL, hut::BLOCK_ID, None);
        host.level.put_data(HALL, hut::initial_data());
        let level = host.level.level();
        assert_eq!(
            restore(&host, level, HALL).err(),
            Some(Refusal::Envelope(envelope::Refusal::Missing))
        );
    }

    #[test]
    fn a_save_written_by_a_later_port_is_refused() {
        let mut host = world();
        written(&mut host);
        edit_save(&mut host, |save| {
            save.insert(envelope::KEY_SAVE_VERSION.into(), Tag::Int(SAVE_VERSION + 1));
        });
        let level = host.level.level();
        assert_eq!(
            restore(&host, level, HALL).err(),
            Some(Refusal::Envelope(envelope::Refusal::UnknownVersion {
                found: SAVE_VERSION + 1,
                known: SAVE_VERSION
            }))
        );
    }

    #[test]
    fn a_save_copied_under_another_town_hall_is_refused() {
        let mut host = world();
        written(&mut host);
        // La même sauvegarde, déplacée d'un bloc : c'est ce que fait une structure
        // collée, ou une sauvegarde restaurée à la main.
        edit_save(&mut host, |save| {
            save.insert(envelope::KEY_ANCHOR.into(), hut::position(SITE));
        });
        let level = host.level.level();
        assert_eq!(
            restore(&host, level, HALL).err(),
            Some(Refusal::Envelope(envelope::Refusal::AnchorMoved {
                written: SITE,
                stands_at: HALL
            }))
        );
    }

    #[test]
    fn a_save_whose_centre_is_not_the_town_hall_is_refused() {
        let mut host = world();
        written(&mut host);
        edit_colony(&mut host, |colony| {
            colony.insert(format::KEY_CENTER.into(), hut::position(SITE));
        });
        let level = host.level.level();
        assert_eq!(
            restore(&host, level, HALL).err(),
            Some(Refusal::Envelope(envelope::Refusal::CenterMoved {
                center: SITE,
                anchor: HALL
            }))
        );
    }

    #[test]
    fn an_anchor_that_names_another_colony_is_refused_on_both_sides() {
        // En écriture : la mairie dit 8, on écrit 7.
        let mut host = world();
        live_record_names(&mut host, 8);
        let level = host.level.level();
        assert_eq!(
            save(&mut host, level, HALL, &colony(), &buildings(), &needs(), &research()).err(),
            Some(WriteRefusal::LiveRecordDiffers { live: 8, saved: ID })
        );
        assert!(
            host.level.data_at(HALL).is_some_and(|data| !data.contains_key(&KEY_SAVE.into())),
            "rien n'a été écrit"
        );

        // En relecture : la sauvegarde dit 7, la mairie dit 8.
        let mut host = world();
        written(&mut host);
        live_record_names(&mut host, 8);
        let level = host.level.level();
        assert_eq!(
            restore(&host, level, HALL).err(),
            Some(Refusal::AnchorHoldsAnotherColony { live: 8, saved: ID })
        );
    }

    #[test]
    fn a_colony_that_does_not_write_leaves_the_anchor_untouched() {
        let mut host = world();
        let mut broken = colony();
        broken.set_level(5); // la mairie est de niveau 3
        let level = host.level.level();
        assert_eq!(
            save(&mut host, level, HALL, &broken, &buildings(), &needs(), &research()).err(),
            Some(WriteRefusal::Colony(persistence::Refusal::LevelDisagrees {
                saved: 5,
                town_hall: 3
            }))
        );
        assert!(
            host.level
                .data_at(HALL)
                .is_some_and(|data| !data.contains_key(&KEY_SAVE.into())),
            "une colonie refusée n'atteint pas le monde"
        );
    }

    #[test]
    fn a_colony_without_an_id_is_refused_by_this_port_and_not_by_java() {
        // **Le refus est celui du port, pas celui de Java.** `loadColony` lit l'id avec
        // `compound.getInt(TAG_ID)` (`Colony.java:729`), ce qui vaut `0` quand le tag
        // manque, et seule une exception fait abandonner la colonie (`:740-744`) : une
        // colonie sans id se charge donc comme la colonie 0 en Java. `persistence`
        // choisit de refuser (`src/persistence/mod.rs:81`, « A rule of this port's
        // own »), et ce module transporte son refus sans le retraduire.
        let mut host = world();
        written(&mut host);
        edit_colony(&mut host, |colony| {
            colony.remove(&colonie::KEY_ID.into());
        });
        let level = host.level.level();
        assert_eq!(
            restore(&host, level, HALL).err(),
            Some(Refusal::Colony(persistence::Refusal::MissingId))
        );
    }

    #[test]
    fn what_the_read_repairs_comes_back_as_a_list_and_not_as_a_failure() {
        let mut host = world();
        written(&mut host);
        // La satiété du citoyen 1 disparaît : Java lit 0.0 et `persistence` le rapporte.
        edit_colony(&mut host, |colony| {
            let Some(Tag::Compound(manager)) =
                colony.get_mut(&format::KEY_CITIZEN_MANAGER.into())
            else {
                panic!("citizenManager est un compound");
            };
            let Some(Tag::List(items)) = manager.get_mut(&format::KEY_CITIZENS.into()) else {
                panic!("citizens est une liste");
            };
            let Some(Tag::Compound(first)) = items.first_mut() else {
                panic!("un citoyen est un compound");
            };
            first.remove(&format::KEY_SATURATION.into());
        });
        let level = host.level.level();
        let restored = restore(&host, level, HALL).expect("une réparation n'est pas un refus");
        assert_eq!(
            restored.repairs,
            vec![persistence::Repair::SaturationMissing { id: 1 }]
        );
        assert_eq!(restored.colony.citizens.len(), 5, "le citoyen reste, affamé");
    }

    #[test]
    fn a_deleted_colony_cannot_come_back_from_its_save() {
        // `/colony delete` écrit un enregistrement vide : la clé reste, l'id tombe à 0
        // (`src/wiring.rs:415-427`). La sauvegarde, elle, ne peut pas être retirée.
        let mut host = world();
        written(&mut host);
        let mut data = host
            .level
            .data_at(HALL)
            .cloned()
            .expect("la mairie porte des données");
        data.insert(
            crate::wiring::KEY_RECORD.into(),
            Tag::Compound(Compound::new()),
        );
        host.level.put_data(HALL, data);

        let level = host.level.level();
        assert_eq!(
            restore(&host, level, HALL).err(),
            Some(Refusal::AnchorHasNoLiveRecord),
            "une colonie supprimée ne se relit pas"
        );
        assert_eq!(
            save(&mut host, level, HALL, &colony(), &buildings(), &needs(), &research()).err(),
            Some(WriteRefusal::LiveRecordMissing),
            "et on ne réécrit pas non plus une colonie que l'ancre a oubliée"
        );
    }

    #[test]
    fn an_id_stored_as_a_byte_or_a_short_is_the_same_id_on_both_sides() {
        // `/data merge block` choisit la largeur du tag. Le module le dit deux fois —
        // `live_id_in` pour `colonyRecord.id`, `whole_id` pour l'id de la sauvegarde —
        // et les deux passent par [`whole`], qui accepte `Int`, `Byte` et `Short`.
        // Un seul des deux qui l'oublierait ferait refuser une colonie intacte.
        let mut host = world();
        written(&mut host);
        let mut data = host
            .level
            .data_at(HALL)
            .cloned()
            .expect("la mairie porte des données");
        let Some(Tag::Compound(live)) = data.get_mut(&crate::wiring::KEY_RECORD.into()) else {
            panic!("colonyRecord est un compound");
        };
        live.insert(colonie::KEY_ID.into(), Tag::Byte(ID as i8));
        host.level.put_data(HALL, data);
        edit_colony(&mut host, |colony| {
            colony.insert(colonie::KEY_ID.into(), Tag::Short(ID as i16));
        });

        let level = host.level.level();
        assert_eq!(
            standing_at(&host, level, HALL),
            Some(ID),
            "un byte 7 est la colonie 7"
        );
        let restored = restore(&host, level, HALL).expect("deux largeurs, un seul id");
        assert_eq!(restored.colony.id, ID);
    }

    #[test]
    fn an_id_of_another_kind_is_left_to_the_colony_read() {
        // Une sauvegarde dont l'id n'est pas un entier ne fait pas refuser l'ancre :
        // `whole_id` rend `None`, la comparaison est sautée, et c'est `persistence` qui
        // tranche (`Refusal::MissingId`). Ce module ne double pas son refus.
        let mut host = world();
        written(&mut host);
        edit_colony(&mut host, |colony| {
            colony.insert(colonie::KEY_ID.into(), Tag::String("7".into()));
        });
        let level = host.level.level();
        assert_eq!(
            restore(&host, level, HALL).err(),
            Some(Refusal::Colony(persistence::Refusal::MissingId))
        );
    }

    #[test]
    fn a_town_hall_written_by_java_is_the_same_colony_through_its_own_key() {
        // Un block entity de Java ne porte ni `colonyRecord` ni `colonySave` : son id est
        // l'entier `colony` (`TileEntityColonyBuilding.java:442`), relu sous un
        // `contains` (`:365-368`) — la même clé et le même type que `hut::KEY_COLONY`.
        // Sans le repli de [`anchor_id_in`], cette mairie serait « aucune colonie ».
        let mut host = FakeHost::new();
        host.level.put_block(HALL, hut::BLOCK_ID, Some("north"));
        let mut hall = hut::initial_data();
        hall.extend(Compound::from([(hut::KEY_COLONY.into(), Tag::Int(ID))]));
        host.level.put_data(HALL, hall);
        assert!(
            !host
                .level
                .data_at(HALL)
                .is_some_and(|data| data.contains_key(&crate::wiring::KEY_RECORD.into())),
            "la clé du port est absente, comme dans un compound de Java"
        );

        let level = host.level.level();
        assert_eq!(
            save(&mut host, level, HALL, &colony(), &buildings(), &needs(), &research()),
            Ok(Outcome::Wrote)
        );
        let restored = restore(&host, level, HALL).expect("l'id de Java suffit à l'ancre");
        assert_eq!(restored.colony, colony());
    }

    #[test]
    fn a_java_town_hall_that_names_another_colony_is_refused_by_name() {
        // Le repli ne croit pas n'importe quel entier : un `colony` qui nomme 8 quand on
        // écrit 7 est l'écart que [`WriteRefusal::LiveRecordDiffers`] nomme, pas une
        // ancre libre.
        let mut host = FakeHost::new();
        host.level.put_block(HALL, hut::BLOCK_ID, Some("north"));
        let mut hall = hut::initial_data();
        hall.extend(Compound::from([(hut::KEY_COLONY.into(), Tag::Int(8))]));
        host.level.put_data(HALL, hall);
        let level = host.level.level();
        assert_eq!(
            save(&mut host, level, HALL, &colony(), &buildings(), &needs(), &research()).err(),
            Some(WriteRefusal::LiveRecordDiffers { live: 8, saved: ID })
        );
    }

    #[test]
    fn a_deleted_record_is_not_rescued_by_javas_key() {
        // Le cas qui interdit d'élargir le repli : `/colony delete` laisse un
        // `colonyRecord` **présent et vide** (`src/wiring.rs:415-427`), et la mairie
        // garde son lien `colony` (écrit par `wire_founding`, `src/hut.rs:51`). Si le
        // repli regardait aussi une clé présente, la colonie supprimée reviendrait.
        let mut host = world();
        written(&mut host);
        let mut data = host
            .level
            .data_at(HALL)
            .cloned()
            .expect("la mairie porte des données");
        data.insert(
            crate::wiring::KEY_RECORD.into(),
            Tag::Compound(Compound::new()),
        );
        data.insert(hut::KEY_COLONY.into(), Tag::Int(ID));
        host.level.put_data(HALL, data);

        let level = host.level.level();
        assert_eq!(
            restore(&host, level, HALL).err(),
            Some(Refusal::AnchorHasNoLiveRecord),
            "une clé présente et vide reste une colonie supprimée"
        );
        assert_eq!(
            save(&mut host, level, HALL, &colony(), &buildings(), &needs(), &research()).err(),
            Some(WriteRefusal::LiveRecordMissing)
        );
    }

    #[test]
    fn standing_at_reads_a_record_and_never_a_hut_link() {
        // [`standing_at`] répond pour une **ancre** : une hutte qui nomme une colonie
        // sans en tenir l'enregistrement ne « tient » rien, et c'est ce que
        // `aftermath::survey` lit quand il passe la position du bâtiment principal.
        let mut host = FakeHost::new();
        host.level.put_block(SITE, hut::BLOCK_ID, Some("north"));
        host.level.put_data(SITE, hut::with_colony(ID, HALL));
        let level = host.level.level();
        assert_eq!(standing_at(&host, level, SITE), None);
    }

    #[test]
    fn every_read_and_write_refusal_has_its_own_name() {
        let reads = [
            Refusal::NothingThere { at: HALL },
            Refusal::Unreadable { at: HALL },
            Refusal::Envelope(envelope::Refusal::Missing),
            Refusal::AnchorHoldsAnotherColony { live: 8, saved: 7 },
            Refusal::AnchorHasNoLiveRecord,
            Refusal::Colony(persistence::Refusal::MissingId),
        ];
        for (index, refusal) in reads.iter().enumerate() {
            assert!(refusal.name().starts_with("wire_persistence.refusal."));
            assert_eq!(refusal.to_string(), refusal.name());
            for other in &reads[index + 1..] {
                assert_ne!(refusal.name(), other.name(), "deux refus, un nom");
            }
        }

        let writes = [
            WriteRefusal::NothingThere { at: HALL },
            WriteRefusal::Stale { at: HALL },
            WriteRefusal::LiveRecordDiffers { live: 8, saved: 7 },
            WriteRefusal::LiveRecordMissing,
            WriteRefusal::Colony(persistence::Refusal::MissingId),
        ];
        for (index, refusal) in writes.iter().enumerate() {
            assert!(refusal.name().starts_with("wire_persistence.write."));
            assert_eq!(refusal.to_string(), refusal.name());
            for other in &writes[index + 1..] {
                assert_ne!(refusal.name(), other.name(), "deux refus, un nom");
            }
        }
    }

    #[test]
    fn breaking_the_town_hall_loses_the_colony_and_leaves_every_hut_dangling() {
        // Le monde avant : les deux huttes trouvent leur colonie.
        let mut before = world();
        written(&mut before);
        let level = before.level.level();
        let standing = aftermath::survey(huts(&before), |at| standing_at(&before, level, at));
        assert_eq!(aftermath::fate(&standing), aftermath::Fate::Held { huts: 2 });

        // La mairie est cassée : le bloc et son compound partent ensemble, il ne reste
        // que les huttes. C'est l'état exact d'après la casse, et un second hôte le
        // dit mieux qu'une suppression de clé : il n'y a plus de position du tout.
        let mut after = FakeHost::new();
        for at in [SITE, FARM] {
            after.level.put_block(at, hut::BLOCK_ID, Some("north"));
            let data = before
                .level
                .data_at(at)
                .cloned()
                .expect("la hutte porte son lien");
            after.level.put_data(at, data);
        }
        let level = after.level.level();
        assert_eq!(
            restore(&after, level, HALL).err(),
            Some(Refusal::NothingThere { at: HALL }),
            "il n'y a plus de sauvegarde à relire : elle était dans le bloc"
        );

        let survey = aftermath::survey(huts(&after), |at| standing_at(&after, level, at));
        assert_eq!(survey.standing, 0);
        assert_eq!(survey.dangling, vec![(SITE, ID), (FARM, ID)]);
        assert_eq!(aftermath::fate(&survey), aftermath::Fate::Orphaned { huts: 2 });
        // Et rien dans les huttes ne permet de reconstruire : une hutte ne garde que
        // deux entiers et une position (`src/hut.rs:51-56`).
        for at in [SITE, FARM] {
            let data = after.level.data_at(at).expect("la hutte porte son lien");
            assert!(!data.contains_key(&KEY_SAVE.into()));
            assert!(!data.contains_key(&crate::wiring::KEY_RECORD.into()));
        }
    }

    #[test]
    fn the_save_key_is_not_the_live_record_key() {
        // La contrainte qui empêche les deux écrivains de se marcher dessus : deux clés,
        // et chacune lue par son module.
        assert_ne!(KEY_SAVE, crate::wiring::KEY_RECORD);
        assert_eq!(KEY_SAVE, "colonySave");
    }
}
