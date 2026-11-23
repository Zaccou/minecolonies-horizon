//! Le hook de pose : reconnaître la mairie, décider, et dire ce que devient le bloc.
//!
//! # La prémisse du brief est fausse, et c'est mesurable
//!
//! Le brief dit qu'`OnBlockPlacedByEvent` n'existe pas dans cette version du SDK et
//! que « le hook du moteur n'a pas la forme que `wire_founding` attend ». **Les deux
//! sont faux**, vérifié fichier par fichier :
//!
//! - `crates/horizon-mod-vocab/generated/mod_api_generated.rs:16214` déclare
//!   `OnBlockPlacedByEvent<'a>` avec les six champs du hook (`stack`, `placer`,
//!   `pos`, `state`, `face`, `click`) ;
//! - `:9211` déclare `ItemPart::on_block_placed_by(&self, host: &mut dyn
//!   ServerHost, event: &mut OnBlockPlacedByEvent<'_>)` — **la signature que
//!   `wire_founding::hook::Placed` implémente déjà** (`wire_founding/hook.rs:52-62`).
//!
//! Le hook libre `Hooks::on_block_placed_by` (`crates/horizon-mod-vocab/src/hooks/
//! on_block_placed_by.rs:25-42`), à arguments plats, est une **seconde** porte
//! d'abonnement, et c'est celle-là qui n'avait pas de pont : c'est [`adapter`].
//!
//! Le vrai blocage de `wire_founding` n'est donc pas une forme, c'est un
//! enregistrement : `src/lib.rs::register` n'attache jamais `Placed` à l'item de la
//! mairie et ne déclare pas de block entity pour `TOWN_HALL_BLOCK`. `MANQUANT.md` §2
//! donne les deux lignes exactes ; ce module ne les écrit pas (hors de son dossier).
//!
//! # Ce que ce module est, et ce qu'il n'est pas
//!
//! Une **couche d'adaptation**, rien d'autre. Aucune règle de fondation n'est
//! réécrite ici : [`placed`] remplit un `wire_founding::Facts` et appelle
//! `wire_founding::place`, qui exécute les règles de `founding::found` dans l'ordre
//! de Java. [`commit`] n'est que `wire_founding::apply`. Les deux questions que ce
//! module ajoute sont celles que `wire_founding` ne pose pas :
//!
//! | Question | Réponse |
//! | --- | --- |
//! | Que donne le hook, exactement ? | [`PlacedFacts`] : les quatre champs du hook, plus les faits que le bord du monde lit |
//! | Est-ce notre bloc, et faut-il fonder ? | [`placed`] → [`Outcome`] |
//! | Qu'est-ce que ça coûte au bloc posé ? | [`Outcome::block`] → [`Disposition`] |
//! | Qui écrit, et dans quel ordre ? | [`commit`], qui délègue à `wire_founding::apply` |
//!
//! # Ce qu'un refus fait du bloc
//!
//! **Un refus casse le bloc, et c'est lu sur la décision, pas supposé ici.**
//! [`Disposition::of`] lit les effets que `wire_founding` a produits
//! (`wire_founding/place.rs:59-66`) : le jour où cette décision gardera le bloc,
//! [`Outcome::block`] le dira sans qu'une ligne change ici. Aujourd'hui elle le
//! casse, et c'est ce que le port veut — Java, lui, laisse une mairie sans colonie
//! debout et laisse le joueur la casser (`CreateColonyMessage.java:148-173`), ce qui
//! donne exactement la mairie fantôme que le port refuse.
//!
//! **Tout le reste est un [`Ignore`], et un `Ignore` ne touche rien.** Un
//! [`Ignore`] n'est pas un refus déguisé : c'est « la décision n'a pas pu courir »
//! (pas de joueur, pas de dimension, pas de niveau), et casser le bloc d'un joueur
//! sur un fait qu'on n'a pas su lire serait pire que le laisser. Chaque variante
//! nomme ce qu'elle coûte ; la dernière section de `MANQUANT.md` dit lesquelles ne
//! sont pas couvertes par un test unitaire, et pourquoi.

use mod_api::{BlockKey, BlockState, Host, ItemStack, PlayerRef};

use crate::founding::{Air, Colonies, ColonyAt, Founder, Ground, Rules};
use crate::manager::{LoadRefusal, LookupRefusal};
use crate::wire_founding::{Applied, Effect, Line, Placement, Refusal as WireRefusal, Store, Writes};

mod adapter;
#[cfg(test)]
mod tests;

pub use adapter::on_block_placed_by;
/// Le bloc d'où une colonie est fondée : **la même constante que
/// `wire_founding`**, ré-exportée pour que l'appelant n'ait pas deux chemins à
/// tenir à jour. Elle n'est pas redéfinie ici (`wire_founding/mod.rs:96`).
pub use crate::wire_founding::TOWN_HALL_BLOCK;

/// L'air : le sol d'une décision qui ne regarde pas les blocs (`founding::Air`),
/// en `static` pour qu'un [`PlacedFacts`] neuf puisse l'emprunter.
static OPEN_AIR: Air = Air;

/// Un magasin vide, sans allocation : `founding::Registry::new()` dirait la même
/// chose en allouant un `Vec`, et un `static` ne peut pas l'appeler.
struct NoColony;

impl Colonies for NoColony {
    fn ids(&self) -> Vec<i32> {
        Vec::new()
    }

    fn colony(&self, _id: i32) -> Option<ColonyAt<'_>> {
        None
    }

    /// `ColonyList.getNextColonyID` sur une liste vide : `1`, jamais `0`
    /// (`founding/colonies.rs:67-69`, l'id `0` est la pierre tombale).
    fn next_id(&self) -> i32 {
        1
    }
}

static NO_COLONY: NoColony = NoColony;

/// Les colonies qu'une fondation doit prendre en compte — **ou la raison pour
/// laquelle elles n'ont pas pu être lues**.
///
/// La lecture du compound de manager vit dans `wire_founding::hook::store_at`, qui
/// est privé (`wire_founding/hook.rs:191-213`) : cette couche ne peut donc pas lire
/// le magasin elle-même, et le prend en fait. C'est le seul endroit où l'appelant
/// doit fournir quelque chose que le monde lui a donné ; `MANQUANT.md` §1 demande
/// l'inverse (rendre `store_at` public).
pub enum StoreFacts<'a> {
    /// Le compound s'est lu : voici les colonies.
    Read(&'a dyn Colonies),
    /// Le compound existe et le port ne le comprend pas
    /// (`manager::LoadRefusal`). On ne fonde pas par-dessus une sauvegarde qu'on
    /// ne sait pas lire.
    Unreadable(LoadRefusal),
}

impl<'a> StoreFacts<'a> {
    /// Aucune colonie nulle part : une mairie posée sur un monde neuf.
    pub fn empty() -> StoreFacts<'a> {
        StoreFacts::Read(&NO_COLONY)
    }
}

/// Tout ce qu'une pose de bloc est, avant la première règle.
///
/// Les quatre premiers champs sont **exactement** ce que le hook donne
/// (`hooks/on_block_placed_by.rs:36-41`) ; les suivants sont les faits que le bord
/// du monde lit autour, parce qu'ils ne se devinent pas depuis une position. Chaque
/// champ dit la ligne du Java ou du SDK qui l'exige.
pub struct PlacedFacts<'a> {
    /// La position du bloc posé, qui est aussi le centre de la colonie
    /// (`Colony.java:921`).
    pub pos: [i32; 3],
    /// L'état final que la pose a écrit (`on_block_placed_by.rs:37`) : après lui,
    /// le bloc existe, donc c'est lui qui fait autorité sur « quel bloc ».
    pub state: BlockState,
    /// Le joueur qui a posé le bloc ; `None` pour un distributeur
    /// (`on_block_placed_by.rs:10`).
    pub placer: Option<PlayerRef>,
    /// La pile d'où le bloc a été posé, **avant** consommation
    /// (`on_block_placed_by.rs:35`).
    ///
    /// **Portée, pas lue.** Le SDK n'a pas de `Host::item_key(&str)`
    /// (`host/keys.rs:22-61` nomme biome, game event, bloc et effet, pas item), donc
    /// comparer la pile demanderait de balayer tout `item_keys()` à chaque pose du
    /// monde ; et ce n'est pas nécessaire : l'état du bloc tranche
    /// (`on_block_placed_by.rs:5-13`). `MANQUANT.md` §3.
    pub stack: &'a ItemStack,
    /// La clé que l'hôte a frappée pour [`TOWN_HALL_BLOCK`], ou `None` si le
    /// registre ne connaît pas ce nom (contenu non chargé).
    pub town_hall: Option<BlockKey>,
    /// `dimensionId.location().toString()` (`Colony.java:917`).
    pub dimension: Option<&'a str>,
    /// `sender.getName()`, dont le nom par défaut de la colonie est bâti
    /// (`WindowTownHallColonyManage.java:54`, `"%s's Colony"`).
    pub name: Option<&'a str>,
    /// Le spawn partagé du monde, d'où les deux distances au spawn se mesurent
    /// (`CreateColonyMessage.java:147`).
    pub spawn: Option<[i32; 3]>,
    /// Ce que le sol répond : `founding::Ground`, deux questions.
    pub ground: &'a dyn Ground,
    /// Les colonies déjà fondées, ou pourquoi elles ne sont pas lisibles.
    pub store: StoreFacts<'a>,
    /// Les quatre distances, `Rules::DEFAULT` sauf configuration serveur.
    pub rules: Rules,
}

impl<'a> PlacedFacts<'a> {
    /// Les quatre faits du hook, et rien d'autre : pas de clé de mairie (donc
    /// [`Ignore::UnregisteredTownHall`]), pas de dimension, pas de nom, pas de
    /// spawn, l'air pour sol, un magasin vide. Chaque `with_` ajoute le fait qu'une
    /// règle a besoin, comme `wire_founding::Facts` (`wire_founding/world.rs:60-101`).
    pub fn new(
        pos: [i32; 3],
        state: BlockState,
        placer: Option<PlayerRef>,
        stack: &'a ItemStack,
    ) -> PlacedFacts<'a> {
        PlacedFacts {
            pos,
            state,
            placer,
            stack,
            town_hall: None,
            dimension: None,
            name: None,
            spawn: None,
            ground: &OPEN_AIR,
            store: StoreFacts::empty(),
            rules: Rules::DEFAULT,
        }
    }

    /// Le registre connaît [`TOWN_HALL_BLOCK`] et voici sa clé.
    pub fn town_hall(mut self, key: BlockKey) -> PlacedFacts<'a> {
        self.town_hall = Some(key);
        self
    }

    /// La dimension du bloc posé.
    pub fn dimension(mut self, dimension: &'a str) -> PlacedFacts<'a> {
        self.dimension = Some(dimension);
        self
    }

    /// Le nom du joueur qui a posé le bloc.
    pub fn named(mut self, name: &'a str) -> PlacedFacts<'a> {
        self.name = Some(name);
        self
    }

    /// Le spawn partagé du monde : ce que `level.respawn_data` a répondu.
    pub fn with_spawn(mut self, spawn: [i32; 3]) -> PlacedFacts<'a> {
        self.spawn = Some(spawn);
        self
    }

    /// Un sol lu sur le monde au lieu de l'air.
    pub fn ground(mut self, ground: &'a dyn Ground) -> PlacedFacts<'a> {
        self.ground = ground;
        self
    }

    /// Les colonies à prendre en compte, ou le refus de lecture.
    pub fn store(mut self, store: StoreFacts<'a>) -> PlacedFacts<'a> {
        self.store = store;
        self
    }

    /// La configuration du serveur au lieu de `Rules::DEFAULT`.
    pub fn with_rules(mut self, rules: Rules) -> PlacedFacts<'a> {
        self.rules = rules;
        self
    }
}

/// Pourquoi une pose n'a **rien décidé** : la décision n'a pas pu courir, ou ce
/// n'est pas notre bloc. Rien n'est écrit, et le bloc reste où le joueur l'a mis.
///
/// Ce n'est pas un refus : un refus (plus bas) est une décision qui a couru et dit
/// non, et il casse le bloc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : l'ensemble fermé de ce module
pub enum Ignore {
    /// Un distributeur a posé le bloc (`on_block_placed_by.rs:10`) : il n'y a pas de
    /// `ServerPlayer` à qui répondre (`CreateColonyMessage.java:107-110`). Ça coûte
    /// une mairie qui reste debout et ne fonde rien, exactement comme en Java.
    NoPlacer,
    /// `host.block_key(TOWN_HALL_BLOCK)` a répondu `None` : le contenu n'est pas
    /// chargé, donc aucun bloc ne peut être reconnu comme la mairie. Ça coûte tout :
    /// aucune fondation n'est possible tant que le contenu manque.
    UnregisteredTownHall,
    /// Le bloc posé n'est pas la mairie (`BlockHutTownHall.java:157-160`). Ne coûte
    /// rien : c'est le cas de tous les autres blocs du monde.
    OtherBlock,
    /// La dimension du bloc n'a pas de nom, et un enregistrement de colonie porte la
    /// sienne (`Colony.java:917`). Ça coûte la fondation, et le bloc reste.
    NoDimension,
    /// Le niveau du joueur n'est plus lisible (poignée périmée). Même coût.
    NoLevel,
    /// `wire_founding::place` a répondu le silence alors que les deux silences qu'il
    /// connaît (pas de mairie, pas de fondateur) sont filtrés plus haut. Inatteignable
    /// aujourd'hui : si `place` en gagne un troisième, il est nommé ici plutôt que de
    /// se faire passer pour une fondation.
    NothingDecided,
}

impl Ignore {
    /// Un nom stable, namespacé comme les refus de `wire_founding`, pour un journal.
    pub fn name(&self) -> &'static str {
        match self {
            Self::NoPlacer => "hook_placed.ignore.no_placer",
            Self::UnregisteredTownHall => "hook_placed.ignore.unregistered_town_hall",
            Self::OtherBlock => "hook_placed.ignore.other_block",
            Self::NoDimension => "hook_placed.ignore.no_dimension",
            Self::NoLevel => "hook_placed.ignore.no_level",
            Self::NothingDecided => "hook_placed.ignore.nothing_decided",
        }
    }
}

/// Ce que devient le bloc posé. **La seule question qu'un appelant ne doit pas
/// répondre lui-même.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : deux issues, pas trois
pub enum Disposition {
    /// Le bloc reste où le joueur l'a mis : la mairie est réelle, ou on n'a pas
    /// décidé.
    Keep,
    /// Le bloc sort du monde (`LevelRef::remove_block`, `host/levels.rs:912`).
    Break { at: [i32; 3] },
}

impl Disposition {
    /// Ce que la décision a décidé pour le bloc, lu sur ses effets — jamais écrit en
    /// dur ici. `wire_founding::place` met un [`Effect::Break`] dans tout refus
    /// (`wire_founding/place.rs:59-66`) ; le jour où il ne le fera plus, cette
    /// fonction répondra `Keep` sans que rien ne change ici.
    pub fn of(placement: &Placement) -> Disposition {
        placement
            .effects
            .iter()
            .find_map(|effect| match effect {
                Effect::Break { at } => Some(Disposition::Break { at: *at }),
                _ => None,
            })
            .unwrap_or(Disposition::Keep)
    }
}

/// Un refus, et **ce qu'il coûte au bloc**.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustif : les trois faits d'un refus
pub struct Refusal {
    /// La règle qui a dit non : le refus de `wire_founding`, verbatim (ses quinze
    /// règles de fondation et les trois questions que son hook pose avant). Aucune
    /// règle n'est réécrite ici, donc aucun refus non plus.
    pub reason: WireRefusal,
    /// La position du bloc, telle que la décision la donne (`Colony.java:921`).
    pub at: [i32; 3],
    /// Ce qu'il faut faire de ce bloc. `Break` aujourd'hui ; voir [`Disposition::of`].
    pub block: Disposition,
}

impl Refusal {
    /// Le nom de la règle : celui de `wire_founding`, donc cherchable des deux côtés.
    pub fn name(&self) -> &'static str {
        self.reason.name()
    }

    /// La position à casser, quand le refus casse le bloc.
    pub fn broken(&self) -> Option<[i32; 3]> {
        match self.block {
            Disposition::Break { at } => Some(at),
            Disposition::Keep => None,
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {:?}", self.reason, self.block)
    }
}

/// Ce qu'une pose est devenue. Trois cas, et le troisième dit toujours quoi faire du
/// bloc.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustif : les trois issues d'une pose
pub enum Outcome {
    /// Pas notre bloc, ou pas de quoi décider : rien n'est lu de plus, rien n'est
    /// écrit, le bloc reste.
    Ignored(Ignore),
    /// Une colonie existe : le registre, le lien et le magasin restent à écrire
    /// ([`commit`]).
    Founded {
        /// La colonie, telle que `founding::found` l'a produite — le record, la
        /// mairie et le journal des écritures.
        founded: crate::founding::Founded,
    },
    /// Une décision a couru et a dit non, et le bloc a un sort.
    Refused(Refusal),
}

impl Outcome {
    /// Ce que devient le bloc posé. `Keep` pour tout ce qui n'est pas un refus :
    /// une colonie n'a aucune raison de casser sa propre mairie, et un ignoré n'a
    /// rien décidé.
    pub fn block(&self) -> Disposition {
        match self {
            Self::Ignored(_) => Disposition::Keep,
            Self::Founded { .. } => Disposition::Keep,
            Self::Refused(refusal) => refusal.block,
        }
    }

    /// La colonie créée, quand il y en a une.
    pub fn colony(&self) -> Option<&crate::colony::Colony> {
        match self {
            Self::Founded { founded } => Some(&founded.colony),
            _ => None,
        }
    }

    /// La décision de `wire_founding` que ce résultat résume, pour [`commit`] : elle
    /// est **reconstruite** avec ses propres constructeurs, donc un refus retrouve
    /// ses effets (`[Break]`) et une fondation ses trois écritures. `None` pour un
    /// ignoré, qui n'a pas de décision du tout.
    pub fn to_placement(&self) -> Option<Placement> {
        match self {
            Self::Ignored(_) => None,
            Self::Founded { founded } => Some(Placement::founded(founded.clone())),
            Self::Refused(refusal) => Some(Placement::refused(
                refusal.at,
                Line::Refused(refusal.reason.clone()),
            )),
        }
    }

    /// Résume une décision de `wire_founding`. Rien n'est décidé ici : le refus, la
    /// ligne et la colonie viennent tous de `placement`.
    fn of(placement: Placement, at: [i32; 3]) -> Outcome {
        let block = Disposition::of(&placement);
        if let Some(founded) = &placement.founded {
            return Outcome::Founded {
                founded: founded.clone(),
            };
        }
        match &placement.line {
            Line::Refused(reason) => Outcome::Refused(Refusal {
                reason: reason.clone(),
                at,
                block,
            }),
            _ => Outcome::Ignored(Ignore::NothingDecided),
        }
    }

    /// Un refus que ce module prononce sans passer par `place` (l'absence de nom,
    /// aujourd'hui) : **la disposition se demande quand même à `wire_founding`**, en
    /// lui faisant construire le refus. La ligne est un bouchon [`Line::Silent`],
    /// jamais montrée : celle du joueur est bâtie par `wire_founding::messages` au
    /// moment de l'écriture.
    fn refused(at: [i32; 3], reason: WireRefusal) -> Outcome {
        let placement = Placement::refused(at, Line::Refused(reason.clone()));
        Outcome::Refused(Refusal {
            reason,
            at,
            block: Disposition::of(&placement),
        })
    }
}

/// Décide ce qu'une pose est devenue, et **n'écrit rien**.
///
/// L'ordre des questions est celui de `wire_founding::hook::on_block_placed`
/// (`wire_founding/hook.rs:73-186`), pour qu'une même pose rende le même refus des
/// deux côtés : qui a posé, quel bloc, quelle dimension, le magasin, le nom, puis
/// `place` (spawn et règles), et enfin les écritures.
pub fn placed<'a>(facts: &PlacedFacts<'a>) -> Outcome {
    // 1. Le contenu de ce port doit être dans le registre, sinon aucun bloc ne peut
    //    être reconnu : c'est `BlockHutTownHall.java:157-160` qui dit quel bloc
    //    fonde, et sans sa clé il n'y a pas de comparaison possible.
    let Some(town_hall) = facts.town_hall else {
        return Outcome::Ignored(Ignore::UnregisteredTownHall);
    };

    // 2. Le bloc posé doit être la mairie (`BlockHutTownHall.java:157-160`), et
    //    c'est l'état final qui le dit (`on_block_placed_by.rs:37`).
    if facts.state.block() != town_hall {
        return Outcome::Ignored(Ignore::OtherBlock);
    }

    // 3. Il faut un joueur : `sender == null` sort avant tout
    //    (`CreateColonyMessage.java:107-110`), et un distributeur n'en a pas
    //    (`on_block_placed_by.rs:10`).
    let Some(placer) = facts.placer else {
        return Outcome::Ignored(Ignore::NoPlacer);
    };

    // 4. La dimension, qu'un enregistrement de colonie porte (`Colony.java:917`).
    let Some(dimension) = facts.dimension else {
        return Outcome::Ignored(Ignore::NoDimension);
    };

    // 5. Le magasin, avant toute décision : fonder par-dessus une sauvegarde qu'on
    //    ne comprend pas réclamerait deux fois les mêmes chunks
    //    (`wire_founding/mod.rs:118-126`, règle 4 du port).
    let colonies: &dyn Colonies = match &facts.store {
        StoreFacts::Read(colonies) => *colonies,
        StoreFacts::Unreadable(refusal) => {
            return Outcome::refused(
                facts.pos,
                WireRefusal::StoreUnreadable { refusal: *refusal },
            );
        }
    };

    // 6. Le nom, dont `"%s's Colony"` est bâti (`WindowTownHallColonyManage.java:54`,
    //    `manual_en_us.json:547`) : sans nom la colonie s'appellerait `'s Colony`
    //    (`wire_founding/mod.rs:41-43`, règle 3 du port).
    let Some(name) = facts.name else {
        return Outcome::refused(facts.pos, WireRefusal::NoPlayerName { player: placer.uuid() });
    };

    // 7. La décision, qui est celle de `wire_founding` : les quatre distances, la
    //    mairie au sol, le spawn, les colonies voisines, dans l'ordre de Java.
    let placement = crate::wire_founding::place(&crate::wire_founding::Facts {
        at: facts.pos,
        dimension,
        spawn: facts.spawn,
        founder: Some(Founder::new(placer.uuid(), name)),
        town_hall: true,
        ground: facts.ground,
        colonies,
        rules: facts.rules,
    });
    Outcome::of(placement, facts.pos)
}

/// Écrit ce que la décision a coûté : **`wire_founding::apply`, et rien d'autre**.
///
/// Un ignoré n'a pas de décision, donc rien à écrire et aucun `Result` à rendre :
/// `Applied::default()` est un zéro, et une implémentation de [`Writes`] qui
/// compterait les appels le verrait vide. Un `Err` est le magasin qui refuse l'id
/// (`manager::LookupRefusal`) : dans ce cas `apply` n'atteint même pas les effets,
/// et rien du monde n'est touché.
pub fn commit(
    outcome: &Outcome,
    store: &mut dyn Store,
    writes: &mut dyn Writes,
) -> Result<Applied, LookupRefusal> {
    match outcome.to_placement() {
        Some(placement) => crate::wire_founding::apply(store, writes, &placement),
        None => Ok(Applied::default()),
    }
}

/// Le sol, lu sur le monde : les deux questions de `founding::Ground`.
///
/// **Neuf lignes dupliquées de `wire_founding::hook::LevelGround`**
/// (`wire_founding/hook.rs:216-237`), qui est privé : la seule façon de ne pas les
/// écrire serait de rendre ce type public, ce qui est hors de ce dossier.
/// `MANQUANT.md` §1 le demande.
struct LevelGround<'a> {
    host: &'a dyn Host,
    level: mod_api::LevelRef,
    town_hall: BlockKey,
}

impl Ground for LevelGround<'_> {
    /// `level.getBlockState(pos).isAir()` (`DirectPlaceMessage.java:117`).
    fn is_free(&self, at: [i32; 3]) -> bool {
        self.level.block(self.host, at).is_none()
    }

    /// `tileEntity instanceof TileEntityColonyBuilding`
    /// (`CreateColonyMessage.java:118-126`) : le bloc **et** sa block entity.
    fn holds_town_hall(&self, at: [i32; 3]) -> bool {
        self.level.block(self.host, at) == Some(self.town_hall)
            && self.host.block_entity(self.level, at).is_some()
    }
}
