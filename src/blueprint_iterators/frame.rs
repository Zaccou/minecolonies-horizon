//! Les cadres : l'échafaudage d'un blueprint, et l'ordre où on le monte.
//!
//! Référence Java : `core/entity/ai/workers/util/BlueprintFrameIterator.java`
//! (129 lignes), la requête qui le précède
//! (`AbstractEntityAIStructure.java:538-569`), la lecture des tags
//! (`BlueprintTagUtils.java:32-43`) et leur format
//! (`IBlueprintDataProviderBE.java:19-28`, `:86-150`).
//!
//! # Ce qu'est un cadre
//!
//! Un `.blueprint` de MineColonies porte, dans la charge NBT du bloc d'ancre, une
//! liste `posTagMap` : des positions **relatives à l'ancre** et, pour chacune, des
//! noms de tags (`IBlueprintDataProviderBE.readTagPosMapFrom`, `:147-185`). Deux
//! noms intéressent le constructeur (`SchematicTagConstants.java:19-20`) :
//!
//! - `vframe` — un montant vertical : de la **base du blueprint** jusqu'au tag
//!   (`BlueprintFrameIterator.java:32-39`) ;
//! - `hframe` — un coin de rail horizontal : deux tags à la même hauteur et sur la
//!   même ligne déterminent un segment, et tout le segment est construit
//!   (`:42-72`).
//!
//! Puis la liste est triée par `y` croissant (`:74`), ce qui est tout l'ordre de
//! pose : on monte l'échafaudage par étages. L'étape `BUILD_FRAME` n'existe que si
//! la **garde sur les tags** passe (`hframe >= 2` ou au moins un `vframe`) ; sinon
//! Java rend `null` et **saute** l'étape (`AbstractEntityAIStructure.java:561-566`),
//! ce que le port nomme [`Refusal::NoFrameTags`]. La garde porte sur les tags, pas
//! sur la liste : un `hframe` est toujours son propre cadre (voir [`Frames::is_empty`]).
//!
//! # Cinq règles mesurées sur le corpus (23/11/2026)
//!
//! 1. **7 982 fichiers** portent une charge `blueprintDataProvider` sur **exactement
//!    une** cellule, **314** sur plusieurs, **1 219** aucune. Mais **264** fichiers
//!    posent aussi une cellule du bloc d'ancre de Structurize, et **261** de ceux-là
//!    ont déjà une charge : deux candidates, donc repli. **7 722 fichiers (81,2 %)**
//!    donnent donc une carte de tags, et 1 793 n'en donnent pas.
//! 2. Pour les fichiers sans ancre unique, Java retombe sur le **centre
//!    géométrique** (`Blueprint.java:591-604`) — et ce centre n'est **jamais** une
//!    cellule à charge (mesuré : 0 coïncidence sur 314). Ces fichiers n'ont pas de
//!    carte de tags, et pas d'étape `BUILD_FRAME`.
//! 3. **81 fichiers** contiennent `hframe`, **102** `vframe`, **80** les deux, et
//!    **aucun** ne porte `hframe` sans `vframe`. Ce sont les chiffres de
//!    `src/structures/RAPPORT_AUDIT.md:454`, reproduits.
//! 4. **Trois** de ces fichiers ont deux cells à charge (`ancientathens/education/
//!    university1`, `ancientathens/military/barracks1`, `original/military/
//!    barracks1`) : Java n'en lit donc **rien**, alors que le deuxième en porte 10
//!    `hframe` et 51 `vframe`. L'étape n'existe que pour **99 fichiers**.
//! 5. **18 fichiers** ont des `hframe` à des hauteurs différentes et **29** un
//!    `hframe` qui n'est pas aussi un `vframe` — donc la paire `hframe`/`hframe`
//!    n'est pas toujours un couple de colonnes existantes. La plus longue liste
//!    fait **532 cadres** (`original/agriculture/horticulture/florist1` : 46
//!    `vframe` et 22 `hframe`), la plus courte **16**
//!    (`original/agriculture/husbandry/cowboy1`, quatre montants).
//!
//! # Trois pièges de la classe Java, portés tels quels
//!
//! - **`decrement()` incrémente.** `iterate(boolean up)` ignore son argument
//!   (`:77-86`) et les deux méthodes publiques l'appellent l'une avec `true`,
//!   l'autre avec `false` (`:118-128`) : reculer avance. Le port garde un seul
//!   [`Frames::advance`] et le dit.
//! - **`setProgressPos` hors liste vaut « recommencer ».** `index =
//!   frameList.indexOf(localPosition)` rend `-1` (`:98`), et le premier
//!   `increment` ramène à `0` — c'est ainsi qu'une progression d'une autre étape
//!   ne bloque rien.
//! - **`reset()` met l'index à 0, pas à « avant le premier »** (`:112-116`) : après
//!   un `reset`, la position courante est la **première** cellule, alors qu'après
//!   un `AT_END` (qui ne touche pas l'index, `:79-82`) elle est restée la
//!   **dernière**. Les deux chemins ne se ressemblent pas, et un test les sépare.
//!
//! # La seule divergence assumée
//!
//! Java lit la carte de tags dans une `HashMap` (`BlueprintTagUtils.java:32-43`)
//! et l'itère (`AbstractEntityAIStructure.java:550`) : **l'ordre des tags à
//! l'intérieur d'une hauteur n'est pas spécifié**, il dépend du hachage des
//! `BlockPos`. Le tri final étant stable et portant sur `y` seul (`:74`), deux
//! exécutions de Java peuvent poser l'échafaudage d'un étage dans deux ordres
//! différents. Le port prend les tags dans l'ordre où [`tags_of`] les rend — celui
//! du fichier — et fige ainsi **une** des exécutions possibles de Java. L'ensemble
//! des cadres et leur ordre par étage sont, eux, identiques.

use mod_api::{Compound, Tag as NbtTag};

use crate::blueprint::nbt;
use crate::blueprint::{BlockEntity, Blueprint, Pos};

use super::{Advance, Refusal, Step, inside, walk};

/// La clé du compound d'ancre — `IBlueprintDataProviderBE.TAG_BLUEPRINTDATA`.
///
/// `blockentities/interfaces/IBlueprintDataProviderBE.java:28`.
pub const KEY_DATA: &str = "blueprintDataProvider";
/// La liste des positions taguées — `TAG_POS_TAG_MAP`, `:25`.
pub const KEY_POS_TAG_MAP: &str = "posTagMap";
/// Une entrée de cette liste : la position — `TAG_TAG_POS`, `:23`.
pub const KEY_TAG_POS: &str = "tagPos";
/// Une entrée de cette liste : les noms — `TAG_TAG_NAME_LIST`, `:26`.
pub const KEY_TAG_NAME_LIST: &str = "tagNameList";
/// Un nom, dans cette liste — `TAG_TAG_NAME`, `:24`.
pub const KEY_TAG_NAME: &str = "tagName";
/// Le montant horizontal — `SchematicTagConstants.TAG_H_FRAME`, `:19`.
pub const TAG_H_FRAME: &str = "hframe";
/// Le montant vertical — `SchematicTagConstants.TAG_V_FRAME`, `:20`.
pub const TAG_V_FRAME: &str = "vframe";
/// Le bloc d'ancre de Structurize — `BlockTagSubstitution` est la **seule** classe
/// du mod qui implémente `IAnchorBlock`
/// (`blocks/schematic/BlockTagSubstitution.java:19`) et son nom d'enregistrement
/// est `"blockTagSubstitution".toLowerCase()` (`blocks/ModBlocks.java:67`).
pub const ANCHOR_BLOCK: &str = "structurize:blocktagsubstitution";

/// D'où vient la position d'ancre — `Blueprint.findPrimaryBlockOffset`
/// (`Blueprint.java:591-604`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les deux façons dont Java trouve l'ancre, et son repli
pub enum AnchorSource {
    /// Une cellule dont l'entité de bloc porte `blueprintDataProvider` (`:596-598`).
    Payload,
    /// Une cellule qui est le bloc d'ancre de Structurize (`:595`).
    AnchorBlock,
    /// Ni l'un ni l'autre en quantité 1 : le centre géométrique
    /// `(sizeX/2, 0, sizeZ/2)` (`:601-603`).
    Fallback,
}

/// La cellule d'ancre d'un blueprint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Anchor {
    /// La cellule, en coordonnées du blueprint.
    pub at: Pos,
    /// Comment elle a été trouvée — et donc si elle porte une carte de tags.
    pub source: AnchorSource,
}

/// Un tag : une position relative à l'ancre, et les noms qui y sont posés.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    /// La position, **telle que le fichier la donne** : relative à l'ancre
    /// (`IBlueprintDataProviderBE.java:49-51`).
    pub at: Pos,
    /// Les noms, dédoublonnés dans l'ordre du fichier.
    ///
    /// Java passe par un `HashSet` puis un `ArrayList` (`:169-180`) : un nom en
    /// double disparaît, et l'ordre n'est pas celui du fichier. Le port garde
    /// l'ordre et jette les doublons — le même ensemble, une fois pour toutes.
    pub names: Vec<String>,
}

impl Tag {
    /// Ce tag porte-t-il ce nom ? `tag.getValue().contains(TAG_…)`
    /// (`AbstractEntityAIStructure.java:552`, `:556`).
    pub fn has(&self, name: &str) -> bool {
        self.names.iter().any(|known| known == name)
    }
}

/// Les positions de cadre, en coordonnées du blueprint.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FrameTags {
    /// `hframe`, dans l'ordre du fichier.
    pub horizontal: Vec<Pos>,
    /// `vframe`, dans l'ordre du fichier.
    pub vertical: Vec<Pos>,
}

/// La cellule d'ancre, comme `Blueprint.getPrimaryBlockOffset` la calcule.
///
/// Java **scanne** les cellules (`:591-604`) : une cellule est candidate si elle
/// est le bloc d'ancre de Structurize **ou** si son entité de bloc porte
/// `blueprintDataProvider`. Une seule candidate → c'est l'ancre. Zéro ou
/// plusieurs → `(sizeX/2, 0, sizeZ/2)`.
///
/// La position déclarée du fichier — `optional_data.structurize.primary_offset`,
/// que [`Blueprint::primary_offset`] porte — **n'est pas lue ici** : Java ne la
/// lit pas non plus à ce moment-là (elle n'est écrite que par l'outil de
/// construction, `BlueprintUtil.java:274-280`). Mesuré : sur les 7 982 fichiers à
/// charge unique, les deux coïncident ; sur les 314 à plusieurs charges, la
/// déclaration désigne une cellule que Java n'utilise pas — `barracks1` par
/// exemple, dont le `primary_offset` est `(11, 5, 11)` alors que Java répond
/// `(11, 0, 11)`, et les 261 fichiers qui posent en plus le bloc d'ancre perdent
/// leur ancre de la même façon.
///
/// Une entité de bloc hors de la boîte n'est pas candidate : Java lit les entités
/// de sa grille de cellules, et son constructeur indexe
/// `tileEntities[y][z][x]` (`Blueprint.java:171-176`) — un fichier dont l'entité
/// sort de la grille ne se charge même pas. Le filtre [`inside`] reproduit donc
/// ce que Java peut voir, sans hériter de son exception.
///
/// [`Refusal::NoAnchor`] n'est rendu que pour une boîte sans cellule — un axe de
/// taille 0. Aucun fichier du corpus n'en a (le minimum mesuré est 1) : ce refus
/// est une ceinture contre un blueprint fabriqué.
pub fn anchor_of(blueprint: &Blueprint) -> Result<Anchor, Refusal> {
    let size = [blueprint.size.x, blueprint.size.y, blueprint.size.z];
    // `findPrimaryBlockOffset` collects **cells**, so a cell that is both the
    // anchor block and a payload counts once (`:594-599`).
    let mut candidates: Vec<(Pos, AnchorSource)> = Vec::new();
    for entity in &blueprint.block_entities {
        if inside(entity.pos, size).is_ok() && nbt::tag(&entity.data, KEY_DATA).is_some() {
            candidates.push((entity.pos, AnchorSource::Payload));
        }
    }
    for block in &blueprint.blocks {
        if block.state.name != ANCHOR_BLOCK {
            continue;
        }
        if candidates.iter().any(|(at, _)| *at == block.pos) {
            continue;
        }
        candidates.push((block.pos, AnchorSource::AnchorBlock));
    }

    if candidates.len() == 1 {
        if let Some((at, source)) = candidates.into_iter().next() {
            return Ok(Anchor { at, source });
        }
    }
    // `:601-603`: `new BlockPos(getSizeX() / 2, 0, getSizeZ() / 2)`.
    let fallback = Pos::new(
        i32::from(blueprint.size.x) / 2,
        0,
        i32::from(blueprint.size.z) / 2,
    );
    inside(fallback, size).map_err(|_| Refusal::NoAnchor { size })?;
    Ok(Anchor {
        at: fallback,
        source: AnchorSource::Fallback,
    })
}

/// La carte de tags de la cellule d'ancre — `BlueprintTagUtils.getBlueprintTags`
/// (`:32-43`).
///
/// Java lit `<nbt>.getCompound(TAG_BLUEPRINTDATA)` puis
/// `readTagPosMapFrom(…)` : une carte vide quand la clé manque (`:147-150`). Le
/// port distingue les deux causes de « pas de carte » — pas d'entité de bloc du
/// tout, ou une entité sans la clé — mais les deux répondent
/// [`Refusal::NoTagMap`], parce que l'appelant n'en fait pas deux choses
/// différentes : il saute l'étape.
///
/// Les positions rendues sont **relatives à l'ancre**, comme le fichier les
/// écrit ; [`frame_tags`] ajoute l'ancre.
pub fn tags_of(blueprint: &Blueprint, anchor: &Anchor) -> Result<Vec<Tag>, Refusal> {
    let refuse = Refusal::NoTagMap { anchor: anchor.at };
    let Some(entity) = find_entity(blueprint, anchor.at) else {
        return Err(refuse);
    };
    let Some(NbtTag::Compound(data)) = nbt::tag(&entity.data, KEY_DATA) else {
        return Err(refuse);
    };
    let Some(NbtTag::List(entries)) = nbt::tag(data, KEY_POS_TAG_MAP) else {
        return Err(refuse);
    };

    let mut tags = Vec::with_capacity(entries.len());
    for entry in entries {
        let NbtTag::Compound(fields) = entry else {
            // `readTagPosMapFrom` skips a non-compound entry (`:157-160`).
            continue;
        };
        let at = read_pos(fields, KEY_TAG_POS);
        let mut names: Vec<String> = Vec::new();
        if let Some(NbtTag::List(list)) = nbt::tag(fields, KEY_TAG_NAME_LIST) {
            for name_entry in list {
                let NbtTag::Compound(name_fields) = name_entry else {
                    continue; // `:170-173`
                };
                let name = nbt::tag(name_fields, KEY_TAG_NAME)
                    .and_then(nbt::as_text)
                    .unwrap_or_default();
                if !names.iter().any(|known| *known == name) {
                    names.push(name);
                }
            }
        }
        tags.push(Tag { at, names });
    }
    Ok(tags)
}

/// La carte de tags, triée en `hframe` / `vframe`, **en coordonnées du blueprint**.
///
/// `AbstractEntityAIStructure.createFrameIteratorForBlueprint` (`:542-569`) :
/// `tag.getKey().offset(offset)`, où `offset = blueprint.getPrimaryBlockOffset()`.
/// La position d'un tag est relative à l'ancre, donc l'ajouter à l'ancre donne la
/// cellule du blueprint — et c'est cette coordonnée que la liste de cadres porte
/// ensuite, jusqu'à la pose.
///
/// **Une cellule peut porter les deux tags** (80 fichiers du corpus) : elle donne
/// alors une colonne **et** des segments, ce qui est le cas normal d'un coin.
pub fn frame_tags(tags: &[Tag], anchor: Pos) -> FrameTags {
    let mut out = FrameTags::default();
    for tag in tags {
        let at = Pos::new(
            tag.at.x + anchor.x,
            tag.at.y + anchor.y,
            tag.at.z + anchor.z,
        );
        if tag.has(TAG_H_FRAME) {
            out.horizontal.push(at);
        }
        if tag.has(TAG_V_FRAME) {
            out.vertical.push(at);
        }
    }
    out
}

/// La liste de cadres d'un blueprint, ou le refus qui dit pourquoi il n'y en a pas.
///
/// C'est `createFrameIteratorForBlueprint` en entier (`:542-569`) : l'ancre, les
/// tags, la carte, et la garde `hframe < 2 && vframe.isEmpty()` qui rend `null` en
/// Java — donc saute l'étape entière (`:384-391`).
pub fn frames_of(blueprint: &Blueprint) -> Result<Frames, Refusal> {
    let anchor = anchor_of(blueprint)?;
    let tags = tags_of(blueprint, &anchor)?;
    let split = frame_tags(&tags, anchor.at);
    if split.horizontal.len() < 2 && split.vertical.is_empty() {
        return Err(Refusal::NoFrameTags {
            horizontal: split.horizontal.len(),
            vertical: split.vertical.len(),
        });
    }
    Ok(Frames::new(&split.horizontal, &split.vertical))
}

/// La liste ordonnée des cadres — `BlueprintFrameIterator`.
///
/// La construction (`:29-75`) a deux temps, et **l'ordre du premier compte**,
/// parce que le tri final est stable :
///
/// 1. pour chaque `vframe`, dans l'ordre donné, la colonne de `y = 0` **jusqu'au
///    `y` du tag inclus** (`:32-39`) — pas en dessous, et pas un bloc au-dessus ;
/// 2. pour chaque **couple** de `hframe` (donc chaque paire, dans les deux sens),
///    si les deux partagent `y` et `x` la ligne en `z` de `min` à `max`, et si
///    elles partagent `y` et `z` la ligne en `x` (`:42-72`), chaque cellule
///    n'étant ajoutée qu'une fois (`:53`, `:64`) ;
/// 3. tri stable par `y` (`:74`).
///
/// **Rien n'exige deux `hframe` voisins.** Deux tags à dix blocs sur la même ligne
/// produisent les dix blocs : c'est ainsi que le pack dessine ses rails de
/// chantier, et c'est pourquoi la distance entre deux tags n'est pas une erreur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frames {
    list: Vec<Pos>,
    /// `index` de Java, avec `None` pour son `-1` : « avant le premier ».
    index: Option<usize>,
}

impl Frames {
    /// La liste que Java construirait, dans le même ordre.
    pub fn new(horizontal: &[Pos], vertical: &[Pos]) -> Frames {
        let mut list: Vec<Pos> = Vec::new();
        for pos in vertical {
            // `for (int i = 0; i <= pos.getY(); i++)` (`:35`): from the bottom of
            // the blueprint up to the tag, the tag included.
            for y in 0..=pos.y {
                list.push(Pos::new(pos.x, y, pos.z));
            }
        }
        for a in horizontal {
            for b in horizontal {
                if a.y != b.y {
                    continue;
                }
                if a.x == b.x {
                    for z in a.z.min(b.z)..=a.z.max(b.z) {
                        let cell = Pos::new(a.x, a.y, z);
                        if !list.contains(&cell) {
                            list.push(cell);
                        }
                    }
                }
                if a.z == b.z {
                    for x in a.x.min(b.x)..=a.x.max(b.x) {
                        let cell = Pos::new(x, a.y, a.z);
                        if !list.contains(&cell) {
                            list.push(cell);
                        }
                    }
                }
            }
        }
        // `frameList.sort(Comparator.comparingInt(Vec3i::getY))` (`:74`), stable, so
        // within a level the insertion order survives.
        list.sort_by_key(|pos| pos.y);
        Frames { list, index: None }
    }

    /// La liste, dans l'ordre de pose.
    pub fn list(&self) -> &[Pos] {
        &self.list
    }

    /// Le nombre de cadres.
    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// Aucun cadre.
    ///
    /// `Frames::new` ne rend une liste vide que si **les deux** entrées sont
    /// vides. Un `hframe` est toujours son propre cadre : la boucle des couples se
    /// couple avec lui-même (`:42-44`), et une ligne de longueur 1 ajoute le tag
    /// (`:50-57`). Deux `hframe` à des hauteurs différentes ne sont donc pas
    /// reliés — la garde `pos.getY() == pos2.getY()` (`:46`) le refuse — mais
    /// **chacun reste une cellule**, et la liste en contient deux. L'appelant
    /// refuse déjà le cas `hframe < 2 && vframe vide` ([`Refusal::NoFrameTags`]),
    /// donc une liste vide ne vient pas d'un fichier ; le port la laisse vide au
    /// lieu de lever comme `getProgressPos` le ferait sur une liste vide (`:91`).
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// La cellule courante — `getProgressPos` (`:88-92`).
    pub fn progress(&self) -> Option<Pos> {
        self.index.and_then(|index| self.list.get(index)).copied()
    }

    /// La cellule d'avant — `getPrevProgressPos` (`:101-109`).
    ///
    /// Java rend `NULL_POS` quand l'index est 0 (`:104-107`) et lève quand il est
    /// `-1` (`get(-2)`) ; le port rend `None` dans les deux cas.
    pub fn prev(&self) -> Option<Pos> {
        match self.index {
            Some(0) | None => None,
            Some(index) => self.list.get(index - 1).copied(),
        }
    }

    /// Poser la progression — `setProgressPos` (`:94-99`).
    ///
    /// `index = frameList.indexOf(localPosition)` : `-1` pour `NULL_POS` comme
    /// pour une position qui n'est pas un cadre, et le pas suivant repart alors
    /// de la première cellule. C'est voulu : la progression d'une étape
    /// précédente n'a pas de sens ici.
    pub fn set_progress(&mut self, at: Option<Pos>) {
        self.index = at.and_then(|pos| self.list.iter().position(|cell| *cell == pos));
    }

    /// `reset()` (`:111-116`) : l'index revient **à 0**, pas à « avant le
    /// premier » — la position courante est donc la première cellule.
    pub fn reset(&mut self) {
        self.index = Some(0);
    }

    /// Un pas — `increment()` **et** `decrement()`, qui sont la même chose.
    ///
    /// `iterate(boolean up)` ne lit jamais `up` (`:77-86`) et les deux méthodes
    /// publiques ne font que l'appeler (`:118-128`) : reculer avance. Le port n'a
    /// donc qu'un pas, et le dit.
    pub fn advance(&mut self) -> Advance {
        let next = self.index.map_or(0, |index| index + 1);
        // `if (index + 1 >= frameList.size()) return AT_END` (`:79-82`) — l'index
        // reste où il était.
        if next >= self.list.len() {
            return Advance::AtEnd;
        }
        self.index = Some(next);
        match self.list.get(next) {
            Some(pos) => Advance::Cell(*pos),
            None => Advance::AtEnd,
        }
    }

    /// La cellule suivante à traiter — `increment(TriPredicate)`.
    pub fn next(&mut self, skip: &mut dyn FnMut(Pos) -> bool) -> Step {
        walk(&mut || self.advance(), skip)
    }
}

/// L'entité de bloc à une position, sans passer par les `u16` de `block_entity_at`.
fn find_entity<'a>(blueprint: &'a Blueprint, at: Pos) -> Option<&'a BlockEntity> {
    blueprint
        .block_entities
        .iter()
        .find(|entity| entity.pos == at)
}

/// Une position lue dans un compound — `BlockPosUtil.readFromNBT`
/// (`api/util/BlockPosUtil.java:58-65`).
///
/// `getCompound` sur une clé absente rend un compound vide et `getInt` rend 0 :
/// une entrée sans coordonnées est donc l'ancre `(0, 0, 0)`, pas une erreur. Le
/// port fait pareil, plutôt que de refuser un fichier que Java lit.
fn read_pos(fields: &Compound, key: &str) -> Pos {
    let Some(NbtTag::Compound(coords)) = nbt::tag(fields, key) else {
        return Pos::new(0, 0, 0);
    };
    let number = |name: &str| {
        nbt::tag(coords, name)
            .and_then(nbt::as_i64)
            .and_then(|value| i32::try_from(value).ok())
            .unwrap_or(0)
    };
    Pos::new(number("x"), number("y"), number("z"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blueprint_iterators::fixtures::{blueprint, compound, state};
    use std::sync::Arc;

    fn at(x: i32, y: i32, z: i32) -> Pos {
        Pos::new(x, y, z)
    }

    /// One tag, as `frame_tags` receives it from [`tags_of`].
    fn tag(pos: (i32, i32, i32), names: &[&str]) -> Tag {
        Tag {
            at: at(pos.0, pos.1, pos.2),
            names: names.iter().map(|name| (*name).to_owned()).collect(),
        }
    }

    /// A `blueprintDataProvider` compound holding the given `posTagMap` entries.
    fn tag_map(entries: &[((i32, i32, i32), &[&str])]) -> Compound {
        let list = entries
            .iter()
            .map(|(pos, names)| {
                let mut coords = Compound::new();
                coords.insert("x".into(), NbtTag::Int(pos.0));
                coords.insert("y".into(), NbtTag::Int(pos.1));
                coords.insert("z".into(), NbtTag::Int(pos.2));
                let mut fields = Compound::new();
                fields.insert(KEY_TAG_POS.into(), NbtTag::Compound(coords));
                let named = names
                    .iter()
                    .map(|name| {
                        let mut one = Compound::new();
                        one.insert(KEY_TAG_NAME.into(), NbtTag::String((*name).into()));
                        NbtTag::Compound(one)
                    })
                    .collect();
                fields.insert(KEY_TAG_NAME_LIST.into(), NbtTag::List(named));
                NbtTag::Compound(fields)
            })
            .collect();
        let mut inner = Compound::new();
        inner.insert(KEY_POS_TAG_MAP.into(), NbtTag::List(list));
        let mut data = Compound::new();
        data.insert(KEY_DATA.into(), NbtTag::Compound(inner));
        data
    }

    /// A payload blueprint: a stone box with one block entity at `pos`.
    fn payload(size: (u16, u16, u16), pos: Pos, data: Compound) -> Blueprint {
        blueprint(
            size,
            "minecraft:stone",
            Some((pos, "minecolonies:colonybuilding", data)),
        )
    }

    #[test]
    fn a_payload_cell_is_the_anchor() {
        // `Blueprint.java:595-599`: one candidate carrying `blueprintDataProvider`.
        let plan = payload((10, 6, 10), at(3, 1, 4), compound(&[KEY_DATA]));
        let anchor = anchor_of(&plan).expect("an anchor");
        assert_eq!(anchor.at, at(3, 1, 4));
        assert_eq!(anchor.source, AnchorSource::Payload);
    }

    #[test]
    fn the_anchor_block_alone_is_an_anchor_even_without_a_payload() {
        // `ancientathens/decorations/harbor/piers/large.blueprint` (48x22x20) is the
        // corpus' single file whose palette holds `structurize:blocktagsubstitution`
        // and whose block entities carry no `blueprintDataProvider`. Java finds the
        // block (`:595`), then reads no tag map (`BlueprintTagUtils.java:35-42`).
        let mut plan = blueprint((48, 22, 20), "minecraft:stone", None);
        let index = (6 * 20 + 9) * 48 + 2; // y-major, then z, then x
        assert_eq!(plan.blocks[index].pos, at(2, 6, 9), "the fixture's layout");
        plan.blocks[index].state = Arc::new(state(ANCHOR_BLOCK));
        let anchor = anchor_of(&plan).expect("the block is the anchor");
        assert_eq!(anchor.at, at(2, 6, 9));
        assert_eq!(anchor.source, AnchorSource::AnchorBlock);
        assert_eq!(
            tags_of(&plan, &anchor),
            Err(Refusal::NoTagMap {
                anchor: at(2, 6, 9)
            })
        );
    }

    #[test]
    fn two_payload_cells_fall_back_to_the_centre() {
        // `original/military/barracks1` (23x24x23) carries two payload cells,
        // (11, 5, 11) and (3, 5, 19). Java's candidate list has two elements, so it
        // answers the centre (11, 0, 11) — while the declared `primary_offset`
        // (11, 5, 11), which the port does not read, would have been the other
        // answer. Consequence: no tag map, therefore no BUILD_FRAME for that
        // barracks, although its tag map carries 4 hframe and 20 vframe.
        let mut plan = payload((23, 24, 23), at(11, 5, 11), compound(&[KEY_DATA]));
        plan.block_entities.push(BlockEntity {
            pos: at(3, 5, 19),
            id: String::from("minecolonies:colonybuilding"),
            data: compound(&[KEY_DATA]),
        });
        let anchor = anchor_of(&plan).expect("the centre exists");
        assert_eq!(anchor.at, at(11, 0, 11));
        assert_eq!(anchor.source, AnchorSource::Fallback);
        assert_eq!(
            frames_of(&plan),
            Err(Refusal::NoTagMap {
                anchor: at(11, 0, 11)
            })
        );
    }

    #[test]
    fn a_cell_that_is_both_anchor_block_and_payload_counts_once() {
        // `:594-599` collects cells, not conditions: a cell matching both is one
        // element of the list, so the anchor stays that cell.
        let mut plan = payload((8, 4, 8), at(2, 1, 2), compound(&[KEY_DATA]));
        let index = (1 * 8 + 2) * 8 + 2;
        assert_eq!(plan.blocks[index].pos, at(2, 1, 2));
        plan.blocks[index].state = Arc::new(state(ANCHOR_BLOCK));
        let anchor = anchor_of(&plan).expect("an anchor");
        assert_eq!(anchor.at, at(2, 1, 2));
        assert_eq!(anchor.source, AnchorSource::Payload);
    }

    #[test]
    fn a_payload_outside_the_box_is_not_a_candidate() {
        // Java's scan walks the grid, and its constructor would have rejected such
        // a file (`tileEntities[y][z][x]`, `Blueprint.java:171-176`); the port
        // ignores the cell rather than index out of bounds.
        let outside = payload((4, 4, 4), at(9, 9, 9), compound(&[KEY_DATA]));
        let anchor = anchor_of(&outside).expect("the centre is inside");
        assert_eq!(anchor.at, at(2, 0, 2));
        assert_eq!(anchor.source, AnchorSource::Fallback);
    }

    #[test]
    fn a_blueprint_with_no_anchor_at_all_falls_back_to_the_centre() {
        // 1 219 corpus files carry no payload and no anchor block; the centre is
        // still a cell, so this is not a refusal — it is a fallback with no tags.
        let plan = blueprint((7, 3, 9), "minecraft:stone", None);
        let anchor = anchor_of(&plan).expect("the centre is inside");
        assert_eq!(anchor.at, at(3, 0, 4));
        assert_eq!(anchor.source, AnchorSource::Fallback);
    }

    #[test]
    fn a_box_without_cells_is_the_only_no_anchor_refusal() {
        // No corpus file has a zero axis (measured minimum: 1), so this is the
        // belt for a hand-made structure.
        let plan = blueprint((0, 4, 4), "minecraft:stone", None);
        assert_eq!(anchor_of(&plan), Err(Refusal::NoAnchor { size: [0, 4, 4] }));
    }

    #[test]
    fn a_tag_position_is_relative_to_the_anchor_until_frame_tags_adds_it() {
        // `AbstractEntityAIStructure.java:554`: `tag.getKey().offset(offset)`.
        // Measured on `acacia/agriculture/fields/bamboo`: anchor (7, 2, 8), and the
        // tag (0, 0, 0) is the anchor cell itself.
        let tags = vec![
            tag((0, 0, 0), &["bamboo_field"]),
            tag((-2, -1, 0), &["bamboo"]),
        ];
        assert_eq!(tags[0].at, at(0, 0, 0), "the file's coordinate is kept");
        let split = frame_tags(&tags, at(7, 2, 8));
        assert!(split.horizontal.is_empty());
        assert!(split.vertical.is_empty());
    }

    #[test]
    fn the_split_is_by_tag_name() {
        let tags = vec![
            tag((1, 4, 1), &[TAG_H_FRAME, TAG_V_FRAME]),
            tag((1, 4, 5), &[TAG_H_FRAME, TAG_V_FRAME]),
            tag((0, 0, 0), &["groundlevel"]),
        ];
        let split = frame_tags(&tags, at(2, 1, 3));
        assert_eq!(split.horizontal, vec![at(3, 5, 4), at(3, 5, 8)]);
        assert_eq!(split.vertical, vec![at(3, 5, 4), at(3, 5, 8)]);
    }

    #[test]
    fn a_vertical_frame_runs_from_the_floor_to_its_tag() {
        // `:32-39`: `for (int i = 0; i <= pos.getY(); i++)`. A tag at y = 3 on a
        // 20-high blueprint gives four cells, y 0..3 — not three, not twenty.
        let frames = Frames::new(&[], &[at(5, 3, 7)]);
        assert_eq!(
            frames.list(),
            &[at(5, 0, 7), at(5, 1, 7), at(5, 2, 7), at(5, 3, 7)]
        );
    }

    #[test]
    fn a_vertical_frame_at_floor_level_is_one_cell() {
        // A tag at y = 0 cannot go below 0: the column is the cell itself.
        let frames = Frames::new(&[], &[at(5, 0, 7)]);
        assert_eq!(frames.list(), &[at(5, 0, 7)]);
    }

    #[test]
    fn two_horizontal_frames_draw_the_whole_segment_between_them() {
        // `:42-72`: the pair fills every cell from min to max, so two tags ten
        // blocks apart build ten blocks. Measured on `baker1`: the corners (11, 4,
        // 2) and (11, 4, 6) give z 2..6.
        let frames = Frames::new(&[at(11, 4, 2), at(11, 4, 6)], &[]);
        assert_eq!(
            frames.list(),
            &[
                at(11, 4, 2),
                at(11, 4, 3),
                at(11, 4, 4),
                at(11, 4, 5),
                at(11, 4, 6),
            ]
        );
    }

    #[test]
    fn two_horizontal_frames_on_the_same_row_draw_along_x() {
        let frames = Frames::new(&[at(1, 4, 5), at(4, 4, 5)], &[]);
        assert_eq!(
            frames.list(),
            &[at(1, 4, 5), at(2, 4, 5), at(3, 4, 5), at(4, 4, 5)]
        );
    }

    #[test]
    fn two_horizontal_frames_on_different_levels_draw_no_segment() {
        // `if (pos.getY() == pos2.getY())` (`:46`) guards both branches: the pair
        // (1, 4, 5)/(1, 6, 5) fills no cell *between* the two tags. But the loop
        // pairs every tag with itself too (`:42-44`), and a line of length one
        // adds that tag (`:50-57`) — so both tags are frames, and the list is not
        // empty. Java gives the same two cells; it is the *segment* that is
        // absent, not the frames.
        let mut frames = Frames::new(&[at(1, 4, 5), at(1, 6, 5)], &[]);
        assert_eq!(frames.list(), &[at(1, 4, 5), at(1, 6, 5)]);
        assert_eq!(frames.advance(), Advance::Cell(at(1, 4, 5)));
        assert_eq!(frames.advance(), Advance::Cell(at(1, 6, 5)));
        assert_eq!(frames.advance(), Advance::AtEnd);
    }

    #[test]
    fn an_iterator_built_from_nothing_ends_at_once() {
        // The only way to get an empty list: no tag at all (`:29-75` never adds
        // else). The caller refuses that case before building (`Refusal::NoFrameTags`,
        // `:561-566`), so this is a belt, not a file-shaped case.
        let mut frames = Frames::new(&[], &[]);
        assert!(frames.is_empty());
        assert_eq!(frames.progress(), None);
        assert_eq!(
            frames.advance(),
            Advance::AtEnd,
            "an empty list ends at once"
        );
    }

    #[test]
    fn a_corner_is_never_added_twice() {
        // Four corners on one level: the two `x` rows of ten cells are disjoint, and
        // the two `z` rows of four only add their two middle cells each — the four
        // corners are already there. 20 + 2 + 2 = 24, and never 28.
        let corners = [at(7, 4, 0), at(4, 4, 9), at(4, 4, 0), at(7, 4, 9)];
        let frames = Frames::new(&corners, &[]);
        assert_eq!(
            frames.len(),
            24,
            "two rows of 10 and two rows of 2 new cells"
        );
        // `Pos` n'a pas d'`Ord`, et il ne doit pas en avoir : Java ne trie les
        // cadres que par `y` (`BlueprintFrameIterator.java:74`,
        // `sort(Comparator.comparingInt(Vec3i::getY))`, stable) — un `Ord` sur
        // les trois coordonnées inventerait un ordre de visite que personne ne
        // demande, et changerait l'ordre de pose des blocs.
        //
        // Ici le tri ne sert qu'à **détecter les doublons** : n'importe quelle
        // clé totale fait l'affaire, celle-ci (`y`, puis `z`, puis `x`) est
        // explicite et ne prétend pas être l'ordre de Java. L'ordre de visite,
        // lui, est vérifié par `the_list_is_sorted_by_height_and_stable_within_a_level`.
        let mut sorted = frames.list().to_vec();
        sorted.sort_by_key(|pos| (pos.y, pos.z, pos.x));
        sorted.dedup();
        assert_eq!(sorted.len(), frames.len(), "no cell twice");
        assert!(frames.list().iter().all(|pos| pos.y == 4));
    }

    #[test]
    fn the_list_is_sorted_by_height_and_stable_within_a_level() {
        // `:74`: `sort(Comparator.comparingInt(Vec3i::getY))` — stable. The six
        // cells are two columns `y` 0..2; grouped by height, not one column after
        // the other, and inside a level the insertion order survives.
        let frames = Frames::new(&[], &[at(9, 2, 9), at(1, 2, 1)]);
        let heights: Vec<i32> = frames.list().iter().map(|pos| pos.y).collect();
        assert_eq!(heights, vec![0, 0, 1, 1, 2, 2]);
        // Level 0 keeps the insertion order: the first column first.
        assert_eq!(frames.list()[0], at(9, 0, 9));
        assert_eq!(frames.list()[1], at(1, 0, 1));
        assert_eq!(frames.list()[2], at(9, 1, 9));
    }

    #[test]
    fn the_walk_visits_every_frame_and_then_stops() {
        let mut frames = Frames::new(&[], &[at(1, 2, 1)]);
        let mut never = |_: Pos| false;
        let mut seen = Vec::new();
        loop {
            match frames.next(&mut never) {
                Step::Cell(pos) => seen.push(pos),
                Step::Finished => break,
                Step::ConfigLimit => panic!("3 cells cannot hit the budget"),
            }
        }
        assert_eq!(seen, vec![at(1, 0, 1), at(1, 1, 1), at(1, 2, 1)]);
        // `AT_END` does not move the index (`:79-82`): the position is still the
        // last frame, unlike the layer's cursor which resets itself.
        assert_eq!(frames.progress(), Some(at(1, 2, 1)));
    }

    #[test]
    fn decrementing_advances_like_incrementing() {
        // `iterate(boolean up)` ignores `up` (`:77-86`) and `decrement()` calls it
        // (`:125-128`): there is one step, and it goes forward.
        let mut frames = Frames::new(&[], &[at(1, 3, 1)]);
        frames.set_progress(None);
        assert_eq!(frames.advance(), Advance::Cell(at(1, 0, 1)));
        assert_eq!(frames.advance(), Advance::Cell(at(1, 1, 1)));
    }

    #[test]
    fn a_position_that_is_not_a_frame_restarts_the_walk() {
        // `index = frameList.indexOf(localPosition)` (`:98`): -1, and the next step
        // lands on the first frame.
        let mut frames = Frames::new(&[], &[at(1, 2, 1)]);
        frames.set_progress(Some(at(1, 1, 1)));
        assert_eq!(frames.progress(), Some(at(1, 1, 1)));
        frames.set_progress(Some(at(0, 0, 0)));
        assert_eq!(frames.progress(), None, "Java stores -1 here");
        assert_eq!(frames.advance(), Advance::Cell(at(1, 0, 1)));
    }

    #[test]
    fn reset_lands_on_the_first_frame_but_at_end_stays_on_the_last() {
        // Two different resets in one class (`:79-82` against `:111-116`).
        let mut frames = Frames::new(&[], &[at(1, 2, 1)]);
        frames.advance();
        frames.advance();
        frames.reset();
        assert_eq!(frames.progress(), Some(at(1, 0, 1)), "reset is index 0");
        frames.set_progress(None);
        frames.advance();
        frames.advance();
        frames.advance();
        assert_eq!(
            frames.progress(),
            Some(at(1, 2, 1)),
            "AT_END keeps the index"
        );
    }

    #[test]
    fn the_previous_frame_of_the_first_one_is_nothing() {
        let mut frames = Frames::new(&[], &[at(1, 2, 1)]);
        assert_eq!(frames.prev(), None);
        frames.advance();
        assert_eq!(frames.prev(), None, "index 0 answers NULL_POS (`:104-107`)");
        frames.advance();
        assert_eq!(frames.prev(), Some(at(1, 0, 1)));
    }

    #[test]
    fn a_skipped_frame_is_not_returned() {
        let mut frames = Frames::new(&[at(0, 0, 0), at(2, 0, 0)], &[]);
        let mut skip = |pos: Pos| pos.x == 0;
        assert_eq!(frames.next(&mut skip), Step::Cell(at(1, 0, 0)));
        assert_eq!(
            frames.next(&mut skip),
            Step::Cell(at(2, 0, 0)),
            "the third cell is kept"
        );
    }

    #[test]
    fn one_horizontal_frame_alone_has_no_frame_to_build() {
        // `:561-566`: `hframe < 2 && vframe.isEmpty()` → Java returns null and the
        // BUILD_FRAME stage is skipped. The port names it.
        assert_eq!(
            frames_of(&payload(
                (8, 4, 8),
                at(0, 0, 0),
                tag_map(&[((2, 3, 2), &[TAG_H_FRAME])]),
            )),
            Err(Refusal::NoFrameTags {
                horizontal: 1,
                vertical: 0
            })
        );
    }

    #[test]
    fn a_tag_map_without_any_frame_tag_is_the_same_refusal() {
        // The common case: of the 7 722 files whose anchor answers a tag map, only
        // 99 carry a frame tag. The others have tags, and no scaffolding.
        assert_eq!(
            frames_of(&payload(
                (6, 3, 6),
                at(0, 0, 0),
                tag_map(&[((1, 1, 1), &["work", "sit"])]),
            )),
            Err(Refusal::NoFrameTags {
                horizontal: 0,
                vertical: 0
            })
        );
    }

    #[test]
    fn a_single_vertical_frame_is_enough_to_build_a_stage() {
        // `ancientathens/mystic/mysticalsite1`: 14 `vframe`, no `hframe` — the guard
        // passes on the vertical alone (`:561`, `vframePos.isEmpty()`). Measured:
        // each tag sits at y = 3 of the blueprint, so each column is 4 frames, and
        // the file's 14 tags give its 56 frames.
        let frames = frames_of(&payload(
            (40, 20, 43),
            at(22, 1, 21),
            tag_map(&[((-7, 2, 10), &[TAG_V_FRAME])]),
        ))
        .expect("a frame");
        assert_eq!(frames.len(), 4, "y 0..3");
        assert_eq!(frames.list()[0], at(15, 0, 31), "the tag is (15, 3, 31)");
    }

    #[test]
    fn the_real_fletcher_blueprint_gives_its_measured_forty_eight_frames() {
        // `minecolonies/ancientathens/craftsmanship/carpentry/fletcher1.blueprint`,
        // size 8x7x10, anchor (6, 1, 8), measured on 23/11/2026. Its tags, in the
        // file's order, are h = [(7,4,0), (4,4,9), (4,4,0), (7,4,9)] and
        // v = [(7,3,4), (4,3,4)] followed by the same four corners. Java's HashMap
        // fixes no order inside a level; this is the file's, and the *set* is
        // Java's. 24 vertical cells + the 28 of the 4x10 rectangle, minus the four
        // corners already in the columns: 48.
        let entries = [
            ((1, 3, -4), &[TAG_V_FRAME][..]),
            ((-2, 3, -4), &[TAG_V_FRAME][..]),
            ((1, 3, -8), &[TAG_H_FRAME, TAG_V_FRAME][..]),
            ((-2, 3, 1), &[TAG_H_FRAME, TAG_V_FRAME][..]),
            ((-2, 3, -8), &[TAG_H_FRAME, TAG_V_FRAME][..]),
            ((1, 3, 1), &[TAG_H_FRAME, TAG_V_FRAME][..]),
        ];
        let frames =
            frames_of(&payload((8, 7, 10), at(6, 1, 8), tag_map(&entries))).expect("48 frames");
        assert_eq!(frames.len(), 48);
        assert!(frames.list().iter().all(|pos| pos.y <= 4));
        let ground: Vec<Pos> = frames.list().iter().copied().filter(|p| p.y == 0).collect();
        assert_eq!(ground.len(), 6, "six columns, one cell each at the floor");
        assert_eq!(
            frames.list()[0],
            at(7, 0, 4),
            "the first column, at the floor"
        );
        // The scaffolding reaches the four top corners of the frame.
        for corner in [at(7, 4, 0), at(4, 4, 9), at(4, 4, 0), at(7, 4, 9)] {
            assert!(frames.list().contains(&corner), "{corner} is a frame");
        }
    }

    #[test]
    fn the_tag_map_of_a_real_anchor_is_split_as_java_splits_it() {
        // `fletcher1`'s two pure `vframe` tags are at y = 3, one level above the
        // anchor; the four corners carry both names.
        let entries = [
            ((1, 3, -4), &[TAG_V_FRAME][..]),
            ((1, 3, -8), &[TAG_H_FRAME, TAG_V_FRAME][..]),
        ];
        let plan = payload((8, 7, 10), at(6, 1, 8), tag_map(&entries));
        let anchor = anchor_of(&plan).expect("an anchor");
        let tags = tags_of(&plan, &anchor).expect("a tag map");
        assert_eq!(tags.len(), 2);
        let split = frame_tags(&tags, anchor.at);
        assert_eq!(split.vertical, vec![at(7, 4, 4), at(7, 4, 0)]);
        assert_eq!(split.horizontal, vec![at(7, 4, 0)]);
    }

    #[test]
    fn a_duplicated_tag_name_collapses_like_java_hashset() {
        // `readTagPosMapFrom` collects the names in a `HashSet` (`:169-180`): the
        // same name twice is one tag, and the column is built once.
        let plan = payload(
            (4, 4, 4),
            at(0, 0, 0),
            tag_map(&[((1, 1, 1), &[TAG_V_FRAME, TAG_V_FRAME])]),
        );
        let anchor = anchor_of(&plan).expect("an anchor");
        let tags = tags_of(&plan, &anchor).expect("a tag map");
        assert_eq!(tags[0].names.len(), 1);
        let frames = frames_of(&plan).expect("one column");
        assert_eq!(frames.len(), 2, "y 0..1: one column, not two");
    }

    #[test]
    fn a_tag_map_whose_entries_are_not_compounds_is_skipped_not_refused() {
        // `:157-160`: a non-compound entry of `posTagMap` is skipped.
        let mut inner = Compound::new();
        inner.insert(KEY_POS_TAG_MAP.into(), NbtTag::List(vec![NbtTag::Int(7)]));
        let mut data = Compound::new();
        data.insert(KEY_DATA.into(), NbtTag::Compound(inner));
        let plan = payload((4, 4, 4), at(1, 1, 1), data);
        let anchor = anchor_of(&plan).expect("an anchor");
        assert_eq!(tags_of(&plan, &anchor), Ok(Vec::new()));
    }

    #[test]
    fn an_entry_without_coordinates_reads_as_the_anchor_like_java() {
        // `BlockPosUtil.readFromNBT` on a missing compound answers (0,0,0)
        // (`:58-65`), and `getString` on a missing key is "": a malformed entry
        // lands on the anchor rather than failing the whole file.
        let mut fields = Compound::new();
        fields.insert(
            KEY_TAG_NAME_LIST.into(),
            NbtTag::List(vec![NbtTag::Compound(Compound::new())]),
        );
        let mut inner = Compound::new();
        inner.insert(
            KEY_POS_TAG_MAP.into(),
            NbtTag::List(vec![NbtTag::Compound(fields)]),
        );
        let mut data = Compound::new();
        data.insert(KEY_DATA.into(), NbtTag::Compound(inner));
        let plan = payload((4, 4, 4), at(1, 1, 1), data);
        let anchor = anchor_of(&plan).expect("an anchor");
        let tags = tags_of(&plan, &anchor).expect("a tag map");
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].at, at(0, 0, 0));
        assert_eq!(tags[0].names, vec![String::new()], "getString answers \"\"");
    }

    #[test]
    fn a_payload_entity_without_the_key_is_not_an_anchor() {
        // `BlueprintTagUtils.java:35-42`: the cell is only an anchor if its payload
        // holds `blueprintDataProvider`; an entity with another id is not.
        let plan = payload((6, 6, 6), at(1, 1, 1), compound(&["textureData"]));
        let anchor = anchor_of(&plan).expect("the centre");
        assert_eq!(anchor.source, AnchorSource::Fallback);
        assert_eq!(
            tags_of(&plan, &anchor),
            Err(Refusal::NoTagMap {
                anchor: at(3, 0, 3)
            })
        );
    }
}
