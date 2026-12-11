//! La décision : ce geste est-il annulé, et sinon **par quelle branche** il est permis.
//!
//! Java : `core/colony/permissions/ColonyPermissionEventHandler.java` (632 lignes), la
//! classe qui écoute quinze événements Forge et annule le geste d'un joueur quand la
//! colonie ne lui en donne pas le droit. Le port garde la règle et jette le `Event` :
//! chaque fonction prend des faits et rend une [`Decision`], pour qu'un refus ne soit
//! jamais un `false` nu.
//!
//! # Deux sorties, pas une
//!
//! Le Java refuse de deux façons, et elles ne se valent pas :
//!
//! - `cancelEvent(...)` (`:161-207`) annule, point. Placement (`:111`), hôtel de ville
//!   (`:238`), `OPEN_CONTAINER` (`:378`), `USE_SCAN_TOOL` (`:404`), `ACCESS_HUTS`
//!   (`:351`), attaque (`:622`, `:628`), explosion (`:327`).
//! - `checkEventCancelation(...)` (`:456-482`) annule **sauf** si `pvp_mode` est actif et
//!   que la colonie reconnaît le joueur comme attaquant valide (`:471-474`) : c'est le
//!   passe-partout de la guerre. `BREAK_HUTS` (`:244`), `BREAK_BLOCKS` (`:267`),
//!   `RIGHTCLICK_BLOCK` (`:371`), `RIGHTCLICK_ENTITY` (`:384`, `:443`, `:498`),
//!   `TOSS_ITEM` (`:511`), `PICKUP_ITEM` (`:529`), `FILL_BUCKET` (`:551`),
//!   `SHOOT_ARROW` (`:564`).
//!
//! [`Rules::cancel`] est la seconde, [`Rules::deny`] la première. Les confondre dans un
//! sens ou dans l'autre change le jeu : tout passer par `cancelEvent` retire l'exemption
//! de guerre au cassage de blocs et au tir à l'arc, et tout passer par
//! `checkEventCancelation` l'accorde au placement et à l'attaque d'un citoyen. Deux
//! tests le prouvent, `war_unlocks_breaking_and_shooting_but_not_containers` et
//! `war_does_not_open_a_container_to_a_member_who_has_the_block_bit`.
//!
//! # Ce que le module ne calcule pas
//!
//! - `colony.isCoordInColony` → [`Attempt::inside`], que l'appelant lit par
//!   [`crate::colony_world::Claim::owner_at`] (`Colony.java:1306-1307`).
//! - `colony.isValidAttackingPlayer(player)` → [`Attempt::war`], qui est
//!   `crate::combat_threat::registry::AttackingBook::is_valid_attacking_player`
//!   (`Colony.java:1699-1713`). Le module ne le rejuge pas ; il l'utilise là où Java
//!   l'utilise.
//! - `EntityUtils.getPlayerOfFakePlayer` (`:131`, `:460`) : Java déroule une
//!   pseudo-entité vers son joueur avant de tester la permission. Le port n'a pas de
//!   `FakePlayer` ; l'appelant donne le joueur, et `MANQUANT.md` §6 dit ce que ça coûte.

use crate::colony::permissions::{Action, Rank, Refusal};
use crate::colony::Colony;

use super::explosions::Explosions;

/// Le niveau de permission minimum qui ouvre le bypass opérateur quand le joueur est en
/// créatif : `defineInteger(builder, "permissioneventbypassminpermlevel", 2, 0, 4)`
/// (`ServerConfiguration.java:188`).
pub const DEFAULT_BYPASS_LEVEL: i32 = 2;

/// Le nom que `setOwnerAbandoned` écrit dans `ownerName`
/// (`Permissions.java:522`), et que `checkFullyAbandoned` compare (`:970`).
pub const ABANDONED_NAME: &str = "[abandoned]";

/// Les quatre réglages que les règles lisent, avec les défauts du Java
/// (`ServerConfiguration.java:182-188`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Config {
    /// `enableColonyProtection`, défaut `true` (`:186`).
    pub protection: bool,
    /// `pvp_mode`, défaut `false` (`:182`).
    pub pvp: bool,
    /// `turnOffExplosionsInColonies`, défaut `DAMAGE_ENTITIES` (`:187`).
    pub explosions: Explosions,
    /// `permissionEventMinBypassPermLevel`, défaut `2` (`:188`).
    pub bypass_level: i32,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            protection: true,
            pvp: false,
            explosions: Explosions::DEFAULT,
            bypass_level: DEFAULT_BYPASS_LEVEL,
        }
    }
}

/// Par quelle des trois portes de `hasPermission` le droit est venu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three limbs of Permissions.java:646-704
pub enum Grant {
    /// Le masque du rang (`Rank::allows`, `Permissions.java:646`).
    Rank,
    /// La colonie est abandonnée et l'action n'est pas dans les cinq exclues
    /// (`:647`, le drapeau de `:60-82`).
    Abandoned,
    /// Créatif + niveau de permission : la table `OP_RANK` (`:700-704`).
    Operator,
}

/// Une branche du Java qui **laisse passer** le geste, nommée comme elle.
///
/// Java répond `false` (« non annulé ») dans onze endroits différents ; un seul `false`
/// ne dit pas lesquels, et c'est pourtant ce qu'un appelant doit savoir pour expliquer
/// au joueur pourquoi son clic n'a rien fait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: every allow branch of ColonyPermissionEventHandler, one variant each
pub enum Allowance {
    /// Le masque du rang porte le bit.
    Rank,
    /// La colonie est abandonnée.
    Abandoned,
    /// Le bypass opérateur.
    Operator,
    /// La position n'est pas dans la colonie : Java ne refuse rien dehors
    /// (`:132`, `:148`, `:468`).
    OutsideColony,
    /// `enableColonyProtection` est faux (`:105`, `:230`, `:367`, `:467`, `:605`).
    ProtectionOff,
    /// `IColonyManager.getBuilding` n'a pas trouvé de bâtiment sous la hutte
    /// (`:225-228`).
    NoBuilding,
    /// Bloc ou position ouverts à tous, et le joueur n'est pas hostile (`:357-360`).
    FreeToInteract,
    /// Entité de la liste `freeToInteractWith` (`:438-441`).
    FreeEntityTag,
    /// Porte ou portail, avec `ACCESS_TOGGLEABLES` (`:362-365`).
    DoorsAndGates,
    /// Main vide ou objet comestible : la chaîne s'arrête là (`:388-392`).
    EmptyOrEdibleHand,
    /// Objet ordinaire : Java ne teste plus rien après (`:388-405`).
    OtherItem,
    /// Le joueur ramasse l'objet qu'il a jeté (`:527`).
    OwnThrownItem,
    /// Cible monstre : aucune permission (`:598-601`).
    Monster,
    /// Cible `Enemy` : aucune permission non plus (`:626`, la négation).
    Enemy,
    /// Garde attaqué par un joueur hostile au rang `Hostile` (`:612-615`).
    HostileGuard,
    /// L'exemption de guerre : `pvp_mode` + attaquant valide (`:471-474`).
    AttackingPlayer,
}

/// Pourquoi le geste est annulé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Denial {
    /// Le bit manque et aucune des trois portes ne s'ouvre. Mêmes deux champs que
    /// `Refusal::LacksAction`, parce que c'est la même question (`:469`).
    Lacks { rank: Rank, action: Action },
    /// L'hôtel de ville sans casse valide (`:236-240`, `BlockHutTownHall.java:150`) :
    /// en pvp, un rang hostile dont le minage n'est pas complet. Hors pvp la casse est
    /// toujours valide (`BlockHutTownHall.java:125-127`), donc ce refus ne s'y produit pas.
    TownHallNotBreakable,
    /// Un citoyen frappe un joueur non hostile pendant un raid (`:578-585`).
    HurtByCitizen { rank: Rank },
    /// Un refus de `colony::permissions` qui n'est pas un manque de bit. La variante
    /// existe pour que la conversion soit totale — jamais un `unwrap`.
    Other(Refusal),
}

/// La décision, avec sa raison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Allow(Allowance),
    Deny(Denial),
}

impl Decision {
    pub fn is_allowed(self) -> bool {
        matches!(self, Decision::Allow(_))
    }

    pub fn is_denied(self) -> bool {
        matches!(self, Decision::Deny(_))
    }
}

/// Un joueur et les quatre faits que les règles du Java lisent autour de lui.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Attempt {
    /// L'identifiant du joueur, tel que `Members` le connaît (`u128`, `host/players.rs:18`).
    pub player: u128,
    /// `colony.isCoordInColony(world, pos)` (`:132`, `:341`, `:468`). Voir le module.
    pub inside: bool,
    /// `player.isCreative()` (`:236`, `:700`).
    pub creative: bool,
    /// `player.hasPermissions(level)` : le niveau d'opération (`:700`).
    pub op_level: i32,
    /// `pvp_mode && !client && colony.isValidAttackingPlayer(player)` (`:471`).
    pub war: bool,
}

impl Attempt {
    /// Un joueur survivant, non opérateur, hors guerre, **dans** la colonie.
    pub fn inside(player: u128) -> Attempt {
        Attempt {
            player,
            inside: true,
            creative: false,
            op_level: 0,
            war: false,
        }
    }

    /// Le même joueur, **hors** de la colonie.
    pub fn outside(player: u128) -> Attempt {
        Attempt {
            inside: false,
            ..Attempt::inside(player)
        }
    }

    /// Le même joueur, en créatif avec ce niveau de permission.
    pub fn creative(mut self, op_level: i32) -> Attempt {
        self.creative = true;
        self.op_level = op_level;
        self
    }

    /// Le même joueur, reconnu attaquant valide par la colonie.
    pub fn at_war(mut self) -> Attempt {
        self.war = true;
        self
    }
}

/// Ce que le joueur tient en main, dans les cinq formes que
/// `ColonyPermissionEventHandler.java:388-405` distingue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the five shapes the right-click chain tells apart
pub enum Held {
    /// `ItemStackUtils.isEmpty(stack)` (`:389`).
    Nothing,
    /// `stack.isEdible()` (`:389`).
    Food,
    /// `stack.getItem() instanceof PotionItem` (`:395`).
    Potion,
    /// `stack.getItem() instanceof ItemScanTool` (`:401`).
    ScanTool,
    /// Tout le reste : Java ne teste rien (`:405`).
    Other,
}

/// Un clic droit sur un bloc, dans les sept faits que la chaîne de `:339-408` lit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Touch {
    /// `block instanceof AbstractBlockHut` (`:348`).
    pub hut: bool,
    /// `isFreeToInteractWith(block, pos)` (`:357`, `:417-420`).
    pub free: bool,
    /// `state.is(BlockTags.DOORS) || state.is(BlockTags.FENCE_GATES)` (`:362`).
    pub door: bool,
    /// `block instanceof AirBlock` (`:369`).
    pub air: bool,
    /// `block instanceof BaseEntityBlock` (`:375`).
    pub container: bool,
    /// `level.getBlockEntity(pos) != null` (`:382`).
    pub block_entity: bool,
    /// Ce que la main tient (`:388-405`).
    pub held: Held,
}

impl Touch {
    /// Un bloc plein ordinaire, main vide : le cas par défaut, que les tests dégradent
    /// un champ à la fois.
    pub fn block() -> Touch {
        Touch {
            hut: false,
            free: false,
            door: false,
            air: false,
            container: false,
            block_entity: false,
            held: Held::Nothing,
        }
    }
}

/// Ce qu'un joueur attaque, dans les quatre formes de `:596-631`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four shapes the attack handler tells apart
pub enum Prey {
    /// `target instanceof Monster` (`:598`).
    Monster,
    /// `target instanceof EntityCitizen` (`:609`) — `guard` dit si son métier est un
    /// garde (`:612`).
    Citizen { guard: bool },
    /// `target instanceof Enemy` (`:626`).
    Enemy,
    /// Tout autre vivant : animal, villageois, golem.
    Other,
}

/// `fullyAbandonedPermissionsFlag` (`Permissions.java:60-82`) : **tout sauf cinq**.
///
/// Java construit un `int` en ORant les actions non exclues puis teste le bit
/// (`:646-648`). Le port teste la prédicat, et les deux répondent la même chose pour
/// chaque action : l'action est dans le drapeau si et seulement si elle n'est pas l'une
/// des cinq exclues. Les cinq sont `EDIT_PERMISSIONS` (`:73`), `MANAGE_HUTS` (`:74`),
/// `TELEPORT_TO_COLONY` (`:75`), `EXPLODE` (`:76`) et `RALLY_GUARDS` (`:77`).
pub fn abandoned_allows(action: Action) -> bool {
    !matches!(
        action,
        Action::EditPermissions
            | Action::ManageHuts
            | Action::TeleportToColony
            | Action::Explode
            | Action::RallyGuards
    )
}

/// La table `OP_RANK` (`Permissions.java:124-147`) : **21** des 27 actions.
///
/// Ce qui n'y est **pas** est aussi important que ce qui y est : un opérateur créatif ne
/// modifie pas les permissions (`EDIT_PERMISSIONS`), ne reçoit pas les messages de la
/// colonie (`RECEIVE_MESSAGES`), ne fait pas exploser un bloc (`EXPLODE`), ne peut pas
/// frapper citoyen ni visiteur (`HURT_CITIZEN`, `HURT_VISITOR`) et ne lit pas les morts
/// sur la carte (`MAP_DEATHS`).
pub fn op_allows(action: Action) -> bool {
    matches!(
        action,
        Action::AccessHuts
            | Action::UseScanTool
            | Action::TossItem
            | Action::PickupItem
            | Action::RightClickBlock
            | Action::RightClickEntity
            | Action::ThrowPotion
            | Action::ShootArrow
            | Action::AttackCitizen
            | Action::AttackEntity
            | Action::TeleportToColony
            | Action::AccessToggleables
            | Action::PlaceHuts
            | Action::BreakHuts
            | Action::ManageHuts
            | Action::PlaceBlocks
            | Action::BreakBlocks
            | Action::FillBucket
            | Action::OpenContainer
            | Action::RallyGuards
            | Action::MapBorder
    )
}

/// `checkFullyAbandoned` (`Permissions.java:968-974`) : le propriétaire s'appelle
/// `[abandoned]` et **aucun** officier ne reste.
///
/// Java écrit `fullyAbandoned = true` sans jamais le remettre à `false` ici ; les trois
/// remises à `false` sont `setOwner` (`:508`), `setPlayerRank` (`:735`) et
/// `addPlayer` (`:774`, `:823`, `:827`, `:863`). Le port rend la **condition**, que
/// l'appelant recalcule après chaque changement de rang — une valeur figée serait une
/// seconde réponse à la même question.
pub fn fully_abandoned(owner_name: &str, officers: usize) -> bool {
    owner_name == ABANDONED_NAME && officers == 0
}

/// `LivingHurtEvent` (`:576-586`) : un citoyen de la colonie frappe-t-il un joueur ?
///
/// Annulé quand la colonie est **en raid** et que la victime n'est pas de rang
/// `Hostile` : les citoyens d'une colonie raidée ne touchent pas ses alliés, et
/// touchent les hostiles.
pub fn citizen_hurts_player(rank: Rank, raided: bool) -> Result<(), Denial> {
    if !raided || rank.is_hostile() {
        Ok(())
    } else {
        Err(Denial::HurtByCitizen { rank })
    }
}

/// Les règles d'**une** colonie, avec son réglage et son état d'abandon.
pub struct Rules<'a> {
    /// La colonie : ses membres, son id, son centre. La permission se lit sur
    /// `colony.members` et nulle part ailleurs.
    pub colony: &'a Colony,
    /// Les quatre réglages du serveur (`ServerConfiguration.java:182-188`).
    pub config: Config,
    /// `Permissions.fullyAbandoned` (`:114`, `:968-974`) — un fait, pas une règle.
    pub abandoned: bool,
}

impl<'a> Rules<'a> {
    pub fn new(colony: &'a Colony, config: Config, abandoned: bool) -> Rules<'a> {
        Rules {
            colony,
            config,
            abandoned,
        }
    }

    /// Le rang **effectif** du joueur : un inconnu est `Neutral`
    /// (`Permissions.java:789-792`).
    pub fn rank_of(&self, player: u128) -> Rank {
        self.colony.members.rank_of(player)
    }

    /// **La résolution complète.** `hasPermission(Player, Action)`
    /// (`Permissions.java:694-706`) : les trois portes de [`Grant`], dans l'ordre du
    /// Java, et le refus nommé sinon.
    ///
    /// L'ordre compte : la clause `Neutral` (`:641-644`) passe **avant** le drapeau
    /// d'abandon (`:647`), qui passe avant le bypass opérateur (`:700-704`).
    pub fn may(&self, attempt: &Attempt, action: Action) -> Result<Grant, Refusal> {
        let rank = self.rank_of(attempt.player);

        // `:641-644` : `if (rank == getRankNeutral() && (action == EDIT_PERMISSIONS ||
        // action == TELEPORT_TO_COLONY)) return false;`
        if rank == Rank::Neutral
            && (action == Action::EditPermissions || action == Action::TeleportToColony)
        {
            return Err(Refusal::LacksAction { rank, action });
        }

        // `:646` : `Utils.testFlag(rank.getPermissions(), action.getFlag())`.
        if rank.allows(action) {
            return Ok(Grant::Rank);
        }

        // `:647` : `|| (fullyAbandoned && Utils.testFlag(flag, action.getFlag()))`.
        if self.abandoned && abandoned_allows(action) {
            return Ok(Grant::Abandoned);
        }

        // `:700-704` : `player.hasPermissions(minBypassPermLevel) && player.isCreative()`
        // puis `hasPermission(OP_RANK, action)`.
        if attempt.creative
            && attempt.op_level >= self.config.bypass_level
            && op_allows(action)
        {
            return Ok(Grant::Operator);
        }

        Err(Refusal::LacksAction { rank, action })
    }

    /// `checkEventCancelation` (`:456-482`) : la porte qui cède en guerre.
    ///
    /// Trois questions, dans l'ordre du Java : dans la colonie, protection active, bit
    /// présent — et si le bit manque, `pvp_mode && !client &&
    /// colony.isValidAttackingPlayer(player)` (`:471-474`) laisse passer. Le côté client
    /// n'est pas un cas du port : cet appel est le serveur.
    pub fn cancel(&self, attempt: &Attempt, action: Action) -> Decision {
        if !attempt.inside {
            return Decision::Allow(Allowance::OutsideColony);
        }
        if !self.config.protection {
            return Decision::Allow(Allowance::ProtectionOff);
        }
        match self.may(attempt, action) {
            Ok(grant) => Decision::Allow(allowance(grant)),
            Err(refusal) => {
                if self.config.pvp && attempt.war {
                    Decision::Allow(Allowance::AttackingPlayer)
                } else {
                    Decision::Deny(denial(refusal))
                }
            }
        }
    }

    /// `cancelEvent` (`:161-207`) : la porte qui ne cède pas, même en guerre.
    pub fn deny(&self, attempt: &Attempt, action: Action) -> Decision {
        match self.may(attempt, action) {
            Ok(grant) => Decision::Allow(allowance(grant)),
            Err(refusal) => Decision::Deny(denial(refusal)),
        }
    }

    /// `BlockEvent.EntityPlaceEvent` (`:102-113`) avec `checkBlockEventDenied`
    /// (`:125-149`).
    ///
    /// Deux faits suffisent : la hutte (qui choisit `PLACE_HUTS` plutôt que
    /// `PLACE_BLOCKS`, `:104`) et l'action demandée. La branche `:134-138` — une hutte
    /// dont la permission est accordée n'est pas refusée — est redondante avec `:140`,
    /// qui accorde exactement la même chose : le port garde la seconde, seule.
    ///
    /// L'appel passe par [`Rules::deny`] : Java annule avec `cancelEvent` (`:111`), donc
    /// **poser un bloc en guerre n'est pas permis** à un attaquant refusé.
    pub fn place(&self, attempt: &Attempt, hut: bool) -> Decision {
        let action = if hut {
            Action::PlaceHuts
        } else {
            Action::PlaceBlocks
        };
        if !self.config.protection {
            return Decision::Allow(Allowance::ProtectionOff);
        }
        if !attempt.inside {
            return Decision::Allow(Allowance::OutsideColony);
        }
        self.deny(attempt, action)
    }

    /// `getValidBreak()` (`BlockHutTownHall.java:150`), calculé sans le compteur de
    /// minage : hors pvp il vaut toujours `true` (`:125-127`) ; en pvp il vaut `true`
    /// pour un rang non hostile (`:122`, le `else` du test `isHostile()` de `:81`) et
    /// `false` pour un rang hostile, dont la casse ne devient valide qu'à minage
    /// complet (`localProgress >= hardness - 1`, `:103-105`) — le compteur
    /// `breakProgressOnTownHall` n'est pas porté (§9), donc ce refus-là reste.
    pub fn valid_town_hall_break(&self, attempt: &Attempt) -> bool {
        !self.config.pvp || !self.rank_of(attempt.player).is_hostile()
    }

    /// `BlockEvent.BreakEvent` pour une hutte (`:222-256`).
    ///
    /// `exists` est `IColonyManager.getBuilding(level, pos) != null` (`:224`) ; un
    /// bâtiment d'une **autre** colonie n'arrive pas ici, chaque colonie ayant son
    /// gestionnaire. `town_hall` et `valid_break` sont `blockHutTownHall` (`:236`) et
    /// `getValidBreak()` (`BlockHutTownHall.java:150`).
    ///
    /// Trois points d'ordre, tous du Java : sans bâtiment, rien n'est refusé ; protection
    /// coupée, la hutte est détruite directement (`:230-234`) ; et l'hôtel de ville est
    /// refusé **avant** la permission quand la casse n'est pas valide (`:236-240`) — sauf
    /// en créatif. La validité se calcule par [`Rules::valid_town_hall_break`] :
    /// inconditionnelle hors pvp (`BlockHutTownHall.java:125-127`), elle ne dépend en pvp
    /// que du rang (`:122`) et du compteur de minage du rang hostile (`:103-105`), que le
    /// port ne porte pas (`MANQUANT.md` §9).
    pub fn break_hut(
        &self,
        attempt: &Attempt,
        exists: bool,
        town_hall: bool,
        valid_break: bool,
    ) -> Decision {
        if !exists {
            return Decision::Allow(Allowance::NoBuilding);
        }
        if !self.config.protection {
            return Decision::Allow(Allowance::ProtectionOff);
        }
        if town_hall && !valid_break && !attempt.creative {
            return Decision::Deny(Denial::TownHallNotBreakable);
        }
        self.cancel(attempt, Action::BreakHuts)
    }

    /// Un bloc ordinaire (`:265-268`) : `checkEventCancelation(BREAK_BLOCKS, ...)`, donc
    /// la guerre laisse passer.
    pub fn break_block(&self, attempt: &Attempt) -> Decision {
        self.cancel(attempt, Action::BreakBlocks)
    }

    /// Le contrôleur de décoration (`:257-264`) : la permission demandée est
    /// `BREAK_HUTS`, pas `BREAK_BLOCKS`. Le retrait du site de loisir (`:263`) est une
    /// conséquence, pas une règle de permission.
    pub fn break_decoration(&self, attempt: &Attempt) -> Decision {
        self.cancel(attempt, Action::BreakHuts)
    }

    /// `PlayerInteractEvent` sur un bloc (`:339-408`), dans l'ordre exact du Java.
    ///
    /// La chaîne est longue parce que le Java la fait longue : une hutte d'abord
    /// (`:348-353`), puis l'exception « libre » (`:357-360`, fermée aux hostiles), puis
    /// les portes (`:362-365`), puis — seulement si la protection est active — le bloc
    /// (`:369-373`), le conteneur (`:375-380`), l'entité du bloc (`:382-386`), et enfin
    /// la main (`:388-405`). S'arrêter à la première qui répond est la règle, pas une
    /// optimisation.
    pub fn touch_block(&self, attempt: &Attempt, touch: &Touch) -> Decision {
        if !attempt.inside {
            return Decision::Allow(Allowance::OutsideColony);
        }
        // `:348-353`, **avant** l'exception libre : une hutte demande ACCESS_HUTS même
        // si son bloc est déclaré libre. `cancelEvent`, donc pas d'exemption de guerre.
        if touch.hut && self.may(attempt, Action::AccessHuts).is_err() {
            return self.deny(attempt, Action::AccessHuts);
        }
        // `:357-360` : `isFreeToInteractWith(block, pos) && !rank.isHostile()`.
        if touch.free && !self.rank_of(attempt.player).is_hostile() {
            return Decision::Allow(Allowance::FreeToInteract);
        }
        // `:362-365` : une porte qui a ACCESS_TOGGLEABLES s'ouvre, sans autre question.
        if touch.door && self.may(attempt, Action::AccessToggleables).is_ok() {
            return Decision::Allow(Allowance::DoorsAndGates);
        }
        // `:367` : tout ce qui suit est sous `enableColonyProtection`.
        if !self.config.protection {
            return Decision::Allow(Allowance::ProtectionOff);
        }
        if !touch.air && self.may(attempt, Action::RightClickBlock).is_err() {
            return self.cancel(attempt, Action::RightClickBlock);
        }
        if touch.container && self.may(attempt, Action::OpenContainer).is_err() {
            return self.deny(attempt, Action::OpenContainer);
        }
        if touch.block_entity && self.may(attempt, Action::RightClickEntity).is_err() {
            return self.cancel(attempt, Action::RightClickEntity);
        }
        match touch.held {
            // `:388-392` : main vide ou comestible, la chaîne s'arrête.
            Held::Nothing | Held::Food => Decision::Allow(Allowance::EmptyOrEdibleHand),
            // `:395-399` : une potion, `checkEventCancelation(THROW_POTION)`.
            Held::Potion => self.cancel(attempt, Action::ThrowPotion),
            // `:401-405` : le scanner, `cancelEvent(USE_SCAN_TOOL)` — pas d'exemption.
            Held::ScanTool => self.deny(attempt, Action::UseScanTool),
            // `:405` : Java ne teste rien d'autre, la méthode se termine sans annuler.
            Held::Other => Decision::Allow(Allowance::OtherItem),
        }
    }

    /// Un clic droit sur une entité (`:430-444`, `:491-499`, les deux gestionnaires
    /// disent la même chose).
    ///
    /// `free` est la position libre (`:432`), `tagged` le type dans
    /// `ModTags.freeToInteractWith` (`:438`). Le second se teste **sans** la condition de
    /// rang hostile : c'est une différence avec le premier, et elle est dans le Java.
    pub fn touch_entity(&self, attempt: &Attempt, free: bool, tagged: bool) -> Decision {
        if free && !self.rank_of(attempt.player).is_hostile() {
            return Decision::Allow(Allowance::FreeToInteract);
        }
        if tagged {
            return Decision::Allow(Allowance::FreeEntityTag);
        }
        self.cancel(attempt, Action::RightClickEntity)
    }

    /// `ItemTossEvent` (`:509-515`). Le Java remet l'objet dans l'inventaire quand il
    /// annule (`:513`) : c'est une conséquence pour l'appelant, pas une règle ici.
    pub fn toss_item(&self, attempt: &Attempt) -> Decision {
        self.cancel(attempt, Action::TossItem)
    }

    /// `EntityItemPickupEvent` (`:525-530`). Ramasser **son propre** objet jeté est
    /// toujours permis (`:527`), avant toute question.
    pub fn pickup_item(&self, attempt: &Attempt, own: bool) -> Decision {
        if own {
            return Decision::Allow(Allowance::OwnThrownItem);
        }
        self.cancel(attempt, Action::PickupItem)
    }

    /// `FillBucketEvent` (`:540-552`) : la position testée est celle de la cible du
    /// rayon (`:542-550`), que l'appelant a déjà résolue dans [`Attempt::inside`].
    pub fn fill_bucket(&self, attempt: &Attempt) -> Decision {
        self.cancel(attempt, Action::FillBucket)
    }

    /// `ArrowLooseEvent` (`:562-565`).
    pub fn shoot_arrow(&self, attempt: &Attempt) -> Decision {
        self.cancel(attempt, Action::ShootArrow)
    }

    /// `AttackEntityEvent` (`:596-631`).
    ///
    /// Un monstre est attaquable sans permission (`:598-601`), un `Enemy` aussi
    /// (`:626`, la négation), et un garde est attaquable par un joueur de rang
    /// `Hostile` (`:612-615`). Tout le reste passe par le bit, et par `cancelEvent` :
    /// **en guerre, attaquer un citoyen reste refusé**.
    pub fn attack(&self, attempt: &Attempt, prey: Prey) -> Decision {
        if prey == Prey::Monster {
            return Decision::Allow(Allowance::Monster);
        }
        if !attempt.inside {
            return Decision::Allow(Allowance::OutsideColony);
        }
        if !self.config.protection {
            return Decision::Allow(Allowance::ProtectionOff);
        }
        match prey {
            Prey::Citizen { guard } => {
                if guard && self.rank_of(attempt.player).is_hostile() {
                    return Decision::Allow(Allowance::HostileGuard);
                }
                self.deny(attempt, Action::AttackCitizen)
            }
            Prey::Enemy => Decision::Allow(Allowance::Enemy),
            Prey::Other => self.deny(attempt, Action::AttackEntity),
            // Traité en tête de fonction ; écrit pour que le `match` soit exhaustif.
            Prey::Monster => Decision::Allow(Allowance::Monster),
        }
    }
}

/// L'[`Allowance`] d'un [`Grant`] : la porte qui a accordé le droit.
fn allowance(grant: Grant) -> Allowance {
    match grant {
        Grant::Rank => Allowance::Rank,
        Grant::Abandoned => Allowance::Abandoned,
        Grant::Operator => Allowance::Operator,
    }
}

/// Le [`Denial`] d'un [`Refusal`]. Total : un refus qui n'est pas un manque de bit garde
/// son nom dans [`Denial::Other`] au lieu d'être deviné.
fn denial(refusal: Refusal) -> Denial {
    match refusal {
        Refusal::LacksAction { rank, action } => Denial::Lacks { rank, action },
        other => Denial::Other(other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::permissions::{Action, Rank};
    use crate::permissions_api::ACTIONS;

    const OWNER: u128 = 1;
    const OFFICER: u128 = 2;
    const FRIEND: u128 = 3;
    const STRANGER: u128 = 4;
    const ENEMY: u128 = 5;

    fn colony() -> Colony {
        let mut colony = Colony::new(1, "colony", "minecraft:overworld", [0, 64, 0], OWNER);
        colony.members.set(OFFICER, Rank::Officer);
        colony.members.set(FRIEND, Rank::Friend);
        colony.members.set(ENEMY, Rank::Hostile);
        colony
    }

    fn rules(colony: &Colony) -> Rules<'_> {
        Rules::new(colony, Config::default(), false)
    }

    fn lacks(rank: Rank, action: Action) -> Decision {
        Decision::Deny(Denial::Lacks { rank, action })
    }

    // ── l'ordre des trois portes ─────────────────────────────────────────

    #[test]
    fn outside_the_colony_no_gesture_is_ever_refused() {
        // `:132`, `:148`, `:468` : `isCoordInColony` faux, rien n'est annulé.
        let colony = colony();
        let rules = rules(&colony);
        let stranger = Attempt::outside(STRANGER);
        assert_eq!(rules.place(&stranger, true), Decision::Allow(Allowance::OutsideColony));
        assert_eq!(rules.break_block(&stranger), Decision::Allow(Allowance::OutsideColony));
        assert_eq!(
            rules.break_hut(&stranger, true, false, true),
            Decision::Allow(Allowance::OutsideColony)
        );
        assert_eq!(
            rules.touch_block(&stranger, &Touch::block()),
            Decision::Allow(Allowance::OutsideColony)
        );
        assert_eq!(rules.toss_item(&stranger), Decision::Allow(Allowance::OutsideColony));
        assert_eq!(rules.shoot_arrow(&stranger), Decision::Allow(Allowance::OutsideColony));
        assert_eq!(
            rules.attack(&stranger, Prey::Citizen { guard: false }),
            Decision::Allow(Allowance::OutsideColony)
        );
    }

    #[test]
    fn with_protection_off_every_gesture_is_allowed() {
        // `enableColonyProtection` (`:105`, `:230`, `:367`, `:467`, `:605`).
        let colony = colony();
        let off = Config {
            protection: false,
            ..Config::default()
        };
        let rules = Rules::new(&colony, off, false);
        let stranger = Attempt::inside(STRANGER);
        assert_eq!(rules.place(&stranger, true), Decision::Allow(Allowance::ProtectionOff));
        assert_eq!(rules.break_block(&stranger), Decision::Allow(Allowance::ProtectionOff));
        assert_eq!(
            rules.touch_block(&stranger, &Touch::block()),
            Decision::Allow(Allowance::ProtectionOff)
        );
        assert_eq!(
            rules.attack(&stranger, Prey::Citizen { guard: false }),
            Decision::Allow(Allowance::ProtectionOff)
        );
        // La hutte sans bâtiment répond avant même la protection (`:225-228`).
        assert_eq!(
            rules.break_hut(&stranger, false, false, true),
            Decision::Allow(Allowance::NoBuilding)
        );
    }

    #[test]
    fn the_resolution_agrees_with_the_mask_when_the_three_extra_clauses_are_off() {
        // La garantie de non-divergence : sans créatif, sans abandon, `Rules::may`
        // répond exactement `Rank::allows`, pour les 27 actions et les cinq rangs. Si
        // les deux tables s'éloignaient, ce test tomberait.
        let colony = colony();
        let rules = rules(&colony);
        for (player, rank) in [
            (OWNER, Rank::Owner),
            (OFFICER, Rank::Officer),
            (FRIEND, Rank::Friend),
            (STRANGER, Rank::Neutral),
            (ENEMY, Rank::Hostile),
        ] {
            let attempt = Attempt::inside(player);
            for action in ACTIONS {
                let expected = rank.allows(action)
                    && !(rank == Rank::Neutral
                        && (action == Action::EditPermissions
                            || action == Action::TeleportToColony));
                assert_eq!(
                    rules.may(&attempt, action).is_ok(),
                    expected,
                    "{rank:?} / {action:?}"
                );
                assert_eq!(rules.rank_of(player), rank);
            }
        }
    }

    // ── les trois clauses ───────────────────────────────────────────────

    #[test]
    fn the_neutral_clause_cannot_fire_with_the_five_stock_ranks() {
        // `:641-644` refuse EDIT_PERMISSIONS et TELEPORT_TO_COLONY à `Neutral` quel que
        // soit son masque. Avec les cinq rangs de `OldRank`, le masque ne les lui donne
        // jamais : la clause est écrite, et inatteignable. Ce test épingle la raison, pour
        // que la ligne ne soit pas supprimée comme du code mort le jour où un rang
        // personnalisé apparaîtrait.
        assert!(!Rank::Neutral.allows(Action::EditPermissions));
        assert!(!Rank::Neutral.allows(Action::TeleportToColony));
        for rank in Rank::ALL {
            if rank == Rank::Neutral {
                continue;
            }
            if rank.allows(Action::EditPermissions) || rank.allows(Action::TeleportToColony) {
                assert!(rank == Rank::Owner || rank == Rank::Officer || rank == Rank::Friend);
            }
        }
        let colony = colony();
        assert_eq!(
            rules(&colony).may(&Attempt::inside(STRANGER), Action::EditPermissions),
            Err(Refusal::LacksAction {
                rank: Rank::Neutral,
                action: Action::EditPermissions
            })
        );
    }

    #[test]
    fn an_abandoned_colony_opens_everything_but_five_actions() {
        // `:60-82` puis `:646-648`.
        let colony = colony();
        let rules = Rules::new(&colony, Config::default(), true);
        let stranger = Attempt::inside(STRANGER);
        for action in ACTIONS {
            let opened = abandoned_allows(action);
            assert_eq!(
                rules.may(&stranger, action).is_ok(),
                opened,
                "{action:?}"
            );
        }
        for shut in [
            Action::EditPermissions,
            Action::ManageHuts,
            Action::TeleportToColony,
            Action::Explode,
            Action::RallyGuards,
        ] {
            assert!(!abandoned_allows(shut), "{shut:?} is excluded at :73-77");
            assert_eq!(rules.may(&stranger, shut), Err(Refusal::LacksAction { rank: Rank::Neutral, action: shut }));
        }
        // …et ce qui n'est pas exclu est bien accordé à un inconnu.
        assert_eq!(rules.may(&stranger, Action::BreakBlocks), Ok(Grant::Abandoned));
        assert_eq!(rules.may(&stranger, Action::OpenContainer), Ok(Grant::Abandoned));
        // Le refus, lui, dit que la porte était l'abandon.
        assert_eq!(
            rules.deny(&stranger, Action::BreakBlocks),
            Decision::Allow(Allowance::Abandoned)
        );
    }

    #[test]
    fn the_operator_bypass_needs_creative_and_the_configured_level() {
        // `:700-704` : `hasPermissions(minBypassPermLevel) && isCreative()`.
        let colony = colony();
        let rules = rules(&colony);
        let level_one = Attempt::inside(STRANGER).creative(1);
        let level_two = Attempt::inside(STRANGER).creative(2);
        assert_eq!(
            rules.may(&level_one, Action::BreakBlocks),
            Err(Refusal::LacksAction { rank: Rank::Neutral, action: Action::BreakBlocks }),
            "level 1 is below the default of 2"
        );
        assert_eq!(rules.may(&level_two, Action::BreakBlocks), Ok(Grant::Operator));
        assert_eq!(
            rules.may(&Attempt::inside(STRANGER), Action::BreakBlocks),
            Err(Refusal::LacksAction { rank: Rank::Neutral, action: Action::BreakBlocks }),
            "level 2 without creative is not the bypass"
        );
        // Et la table d'OP n'est pas « tout ».
        assert_eq!(
            rules.may(&level_two, Action::EditPermissions),
            Err(Refusal::LacksAction { rank: Rank::Neutral, action: Action::EditPermissions })
        );
        assert_eq!(
            rules.may(&Attempt::inside(STRANGER).creative(4), Action::HurtCitizen),
            Err(Refusal::LacksAction { rank: Rank::Neutral, action: Action::HurtCitizen })
        );
        assert_eq!(
            rules.may(&Attempt::inside(STRANGER).creative(4), Action::PlaceBlocks),
            Ok(Grant::Operator),
            "a bit nobody at this rank has, but the OP table carries (`:141`)"
        );
        assert_eq!(
            rules.may(&Attempt::inside(STRANGER).creative(4), Action::MapBorder),
            Ok(Grant::Rank),
            "MAP_BORDER is already Neutral's (`:208`): the rank door answers first"
        );
    }

    #[test]
    fn the_operator_table_holds_twenty_one_of_the_twenty_seven_actions() {
        // `Permissions.java:126-146` : 21 `addPermission` pour 27 actions.
        let allowed = ACTIONS.iter().filter(|action| op_allows(**action)).count();
        assert_eq!(allowed, 21);
        let refused: Vec<&'static str> = ACTIONS
            .iter()
            .filter(|action| !op_allows(**action))
            .map(|action| crate::permissions_api::action_name(*action))
            .collect();
        assert_eq!(
            refused,
            vec![
                "EDIT_PERMISSIONS",
                "RECEIVE_MESSAGES",
                "EXPLODE",
                "HURT_CITIZEN",
                "HURT_VISITOR",
                "MAP_DEATHS",
            ]
        );
    }

    #[test]
    fn a_colony_is_abandoned_only_with_the_abandoned_name_and_no_officer() {
        // `:968-974`.
        assert!(fully_abandoned(ABANDONED_NAME, 0));
        assert!(!fully_abandoned(ABANDONED_NAME, 1), "an officer keeps it alive");
        assert!(!fully_abandoned("Simon", 0), "the owner is still somebody");
        assert!(!fully_abandoned("", 0));
    }

    // ── placement et casse ──────────────────────────────────────────────

    #[test]
    fn an_officer_may_place_and_break_a_hut_and_a_friend_may_not() {
        // `PlaceHuts` / `BreakHuts` : `Permissions.java:180-181`, absents de `FRIEND`
        // (`:192-205`).
        let colony = colony();
        let rules = rules(&colony);
        for (player, verdict) in [(OFFICER, true), (FRIEND, false)] {
            let attempt = Attempt::inside(player);
            assert_eq!(rules.place(&attempt, true).is_allowed(), verdict, "place hut {player}");
            assert_eq!(rules.place(&attempt, false).is_allowed(), verdict, "place block {player}");
            assert_eq!(
                rules.break_hut(&attempt, true, false, true).is_allowed(),
                verdict,
                "break hut {player}"
            );
        }
        assert_eq!(rules.place(&Attempt::inside(FRIEND), true), lacks(Rank::Friend, Action::PlaceHuts));
        assert_eq!(
            rules.break_hut(&Attempt::inside(FRIEND), true, false, true),
            lacks(Rank::Friend, Action::BreakHuts)
        );
    }

    #[test]
    fn the_town_hall_is_refused_before_the_permission_and_only_creative_escapes_it() {
        // `:236-240`, et `getValidBreak` (`BlockHutTownHall.java:150`). Hors pvp la
        // casse est valide inconditionnellement (`:125-127`) : le propriétaire passe
        // par la permission. En pvp, un rang hostile sans minage complet
        // (`:103-105`) reste refusé avant la permission — compteur non porté (§9).
        let colony = colony();
        let rules = rules(&colony);
        let owner = Attempt::inside(OWNER);
        let pvp_rules = Rules::new(
            &colony,
            Config {
                pvp: true,
                ..Config::default()
            },
            false,
        );
        let hostile = Attempt::inside(ENEMY);
        assert_eq!(
            pvp_rules.break_hut(
                &hostile,
                true,
                true,
                pvp_rules.valid_town_hall_break(&hostile)
            ),
            Decision::Deny(Denial::TownHallNotBreakable),
            "a hostile rank in pvp is refused: the test runs before the permission"
        );
        assert_eq!(
            rules.break_hut(&owner, true, true, rules.valid_town_hall_break(&owner)),
            Decision::Allow(Allowance::Rank),
            "outside pvp the break is valid (BlockHutTownHall.java:125-127), so the \
             owner's BREAK_HUTS lets him through"
        );
        assert_eq!(
            rules.break_hut(&owner, true, true, true),
            Decision::Allow(Allowance::Rank),
            "a completed pvp break lets the owner through"
        );
        assert_eq!(
            rules.break_hut(&owner.creative(0), true, true, false),
            Decision::Allow(Allowance::Rank),
            "creative skips the flag"
        );
        // La même hutte qui n'est pas l'hôtel de ville ne passe pas par cette branche.
        assert_eq!(
            rules.break_hut(&Attempt::inside(FRIEND), true, false, false),
            lacks(Rank::Friend, Action::BreakHuts)
        );
    }

    #[test]
    fn valid_break_outside_pvp_leaves_the_decision_to_break_huts() {
        // Les trois cas de `BlockHutTownHall.java:122-127` : hors pvp la casse est
        // valide (`:125-127`), donc c'est `BREAK_HUTS` (`:244`) qui décide ; en pvp un
        // rang hostile attend le compteur (`:103-105`), non porté (§9).
        let colony = colony();
        let rules = rules(&colony);
        let officer = Attempt::inside(OFFICER);
        assert_eq!(
            rules.break_hut(&officer, true, true, rules.valid_town_hall_break(&officer)),
            Decision::Allow(Allowance::Rank),
            "an officer with BREAK_HUTS breaks the town hall outside pvp"
        );
        let friend = Attempt::inside(FRIEND);
        assert_eq!(
            rules.break_hut(&friend, true, true, rules.valid_town_hall_break(&friend)),
            lacks(Rank::Friend, Action::BreakHuts),
            "without BREAK_HUTS the refusal names the permission, not the town hall"
        );
        let pvp_rules = Rules::new(
            &colony,
            Config {
                pvp: true,
                ..Config::default()
            },
            false,
        );
        let hostile = Attempt::inside(ENEMY);
        assert_eq!(
            pvp_rules.break_hut(
                &hostile,
                true,
                true,
                pvp_rules.valid_town_hall_break(&hostile)
            ),
            Decision::Deny(Denial::TownHallNotBreakable),
            "a hostile rank in pvp never gets a valid break without the mining counter"
        );
        // En pvp, un rang non hostile a une casse valide (`:122`) : la permission décide.
        assert!(pvp_rules.valid_town_hall_break(&officer));
    }

    #[test]
    fn a_hut_without_a_building_record_is_not_refused_at_all() {
        // `:225-228` : `getBuilding` rend null, Java sort sans annuler.
        let colony = colony();
        let denied = Attempt::inside(STRANGER);
        assert_eq!(
            rules(&colony).break_hut(&denied, false, false, true),
            Decision::Allow(Allowance::NoBuilding)
        );
    }

    #[test]
    fn the_decoration_controller_asks_break_huts_not_break_blocks() {
        // `:257-264` : c'est `BREAK_HUTS` qui est demandé, bien que ce ne soit pas une
        // hutte. `BREAK_HUTS` est un bit d'officier (`Permissions.java:181`), donc un
        // ami est refusé là où `BREAK_BLOCKS` — qu'il n'a pas non plus, `:192-205` —
        // aurait donné le même refus pour une autre raison. Le test compare donc au bon
        // rang : l'officier passe.
        let colony = colony();
        let rules = rules(&colony);
        assert_eq!(
            rules.break_decoration(&Attempt::inside(FRIEND)),
            lacks(Rank::Friend, Action::BreakHuts)
        );
        assert_eq!(
            rules.break_decoration(&Attempt::inside(OFFICER)),
            Decision::Allow(Allowance::Rank)
        );
    }

    // ── le clic droit ───────────────────────────────────────────────────

    #[test]
    fn a_hut_click_asks_access_huts_before_the_free_exception() {
        // `:348-353` passe avant `:357-360` : un bloc de hutte déclaré libre demande
        // quand même `ACCESS_HUTS`.
        let colony = colony();
        let rules = rules(&colony);
        let hut = Touch {
            hut: true,
            free: true,
            ..Touch::block()
        };
        assert_eq!(
            rules.touch_block(&Attempt::inside(STRANGER), &hut),
            lacks(Rank::Neutral, Action::AccessHuts)
        );
        assert_eq!(
            rules.touch_block(&Attempt::inside(FRIEND), &hut),
            Decision::Allow(Allowance::FreeToInteract),
            "ACCESS_HUTS is a Friend bit (`Permissions.java:193`), so the hut test lets it \
             through — and `:357` then answers first, before anything the hut would open"
        );
        // Ce qui compte pour l'ordre : le refus de l'inconnu vient de la **hutte**, pas
        // du bloc libre, et il a le nom de `ACCESS_HUTS`.
        assert_ne!(
            rules.touch_block(&Attempt::inside(STRANGER), &hut),
            Decision::Allow(Allowance::FreeToInteract)
        );
    }

    #[test]
    fn a_free_block_is_open_to_anyone_but_a_hostile() {
        // `:357-360` : `isFreeToInteractWith(block, pos) && !rank.isHostile()`.
        let colony = colony();
        let rules = rules(&colony);
        let free = Touch {
            free: true,
            ..Touch::block()
        };
        assert_eq!(
            rules.touch_block(&Attempt::inside(STRANGER), &free),
            Decision::Allow(Allowance::FreeToInteract)
        );
        // L'hostile a `MAP_BORDER` et rien qui ouvre un bloc : il retombe sur
        // `RIGHTCLICK_BLOCK`, qu'il n'a pas (`Permissions.java:210-214`).
        assert_eq!(
            rules.touch_block(&Attempt::inside(ENEMY), &free),
            lacks(Rank::Hostile, Action::RightClickBlock)
        );
    }

    #[test]
    fn a_door_opens_for_a_neutral_that_has_the_toggleable_bit() {
        // `:362-365`, et `ACCESS_TOGGLEABLES` que `NEUTRAL` porte
        // (`Permissions.java:207`) — c'est le seul geste qu'un inconnu peut faire dans
        // une colonie avec la carte.
        let colony = colony();
        let rules = rules(&colony);
        let door = Touch {
            door: true,
            ..Touch::block()
        };
        assert_eq!(
            rules.touch_block(&Attempt::inside(STRANGER), &door),
            Decision::Allow(Allowance::DoorsAndGates)
        );
        assert_eq!(
            rules.touch_block(&Attempt::inside(ENEMY), &door),
            lacks(Rank::Hostile, Action::RightClickBlock),
            "the hostile lacks ACCESS_TOGGLEABLES too"
        );
    }

    #[test]
    fn an_air_block_skips_the_right_click_refusal_and_still_finishes_the_chain() {
        // `:369` : `!(block instanceof AirBlock)` — l'air n'est pas refusé pour
        // `RIGHTCLICK_BLOCK`, et la suite (conteneur, entité, main) tourne quand même.
        let colony = colony();
        let rules = rules(&colony);
        let air = Touch {
            air: true,
            ..Touch::block()
        };
        assert_eq!(
            rules.touch_block(&Attempt::inside(STRANGER), &air),
            Decision::Allow(Allowance::EmptyOrEdibleHand),
            "a stranger with an empty hand on air is not refused"
        );
        let air_chest = Touch {
            air: true,
            container: true,
            ..Touch::block()
        };
        assert_eq!(
            rules.touch_block(&Attempt::inside(STRANGER), &air_chest),
            lacks(Rank::Neutral, Action::OpenContainer),
            "but a container still asks its bit"
        );
    }

    #[test]
    fn a_container_asks_open_container_and_a_block_entity_asks_right_click_entity() {
        // `:375-380` puis `:382-386`.
        let colony = colony();
        let rules = rules(&colony);
        let chest = Touch {
            container: true,
            block_entity: true,
            ..Touch::block()
        };
        // Officier : les deux bits (`:187`, `:193-199` pour l'ami) — ouvert.
        assert_eq!(
            rules.touch_block(&Attempt::inside(OFFICER), &chest),
            Decision::Allow(Allowance::EmptyOrEdibleHand)
        );
        // Ami : `OPEN_CONTAINER` est un bit d'officier (`:187`), donc refusé avant
        // d'arriver à l'entité du bloc.
        assert_eq!(
            rules.touch_block(&Attempt::inside(FRIEND), &chest),
            lacks(Rank::Friend, Action::OpenContainer)
        );
        // Une entité de bloc sans conteneur : `RIGHTCLICK_ENTITY`, que l'ami a.
        let plain = Touch {
            block_entity: true,
            ..Touch::block()
        };
        assert_eq!(
            rules.touch_block(&Attempt::inside(FRIEND), &plain),
            Decision::Allow(Allowance::EmptyOrEdibleHand)
        );
        assert_eq!(
            rules.touch_block(&Attempt::inside(STRANGER), &plain),
            lacks(Rank::Neutral, Action::RightClickBlock),
            "the stranger is stopped earlier, on the block itself"
        );
    }

    #[test]
    fn an_edible_hand_stops_the_chain_and_a_potion_or_a_scan_tool_do_not() {
        // `:388-392`, `:395-399`, `:401-405`.
        let colony = colony();
        let rules = rules(&colony);
        let food = Touch {
            held: Held::Food,
            ..Touch::block()
        };
        assert_eq!(
            rules.touch_block(&Attempt::inside(FRIEND), &food),
            Decision::Allow(Allowance::EmptyOrEdibleHand)
        );
        let potion = Touch {
            held: Held::Potion,
            ..Touch::block()
        };
        assert_eq!(
            rules.touch_block(&Attempt::inside(STRANGER), &potion),
            lacks(Rank::Neutral, Action::RightClickBlock),
            "the block is asked first, and a stranger does not have it"
        );
        assert_eq!(
            rules.touch_block(&Attempt::inside(FRIEND), &potion),
            Decision::Allow(Allowance::Rank),
            "a Friend has THROW_POTION (`Permissions.java:199`)"
        );
        let scanner = Touch {
            held: Held::ScanTool,
            ..Touch::block()
        };
        assert_eq!(
            rules.touch_block(&Attempt::inside(FRIEND), &scanner),
            Decision::Allow(Allowance::Rank)
        );
        assert_eq!(
            rules.touch_block(&Attempt::inside(STRANGER), &scanner),
            lacks(Rank::Neutral, Action::RightClickBlock)
        );
    }

    #[test]
    fn an_ordinary_item_is_not_checked_at_all_after_the_block() {
        // `:405` : la méthode se termine sans annuler.
        let colony = colony();
        let rules = rules(&colony);
        let item = Touch {
            held: Held::Other,
            ..Touch::block()
        };
        assert_eq!(
            rules.touch_block(&Attempt::inside(FRIEND), &item),
            Decision::Allow(Allowance::OtherItem)
        );
        // Un hostile bute sur le bloc, comme avec n'importe quel objet.
        assert_eq!(
            rules.touch_block(&Attempt::inside(ENEMY), &item),
            lacks(Rank::Hostile, Action::RightClickBlock)
        );
    }

    #[test]
    fn an_entity_click_asks_right_click_entity_except_free_and_tagged() {
        // `:430-444` puis `:491-499`.
        let colony = colony();
        let rules = rules(&colony);
        assert_eq!(
            rules.touch_entity(&Attempt::inside(STRANGER), false, false),
            lacks(Rank::Neutral, Action::RightClickEntity)
        );
        assert_eq!(
            rules.touch_entity(&Attempt::inside(FRIEND), false, false),
            Decision::Allow(Allowance::Rank)
        );
        assert_eq!(
            rules.touch_entity(&Attempt::inside(STRANGER), true, false),
            Decision::Allow(Allowance::FreeToInteract)
        );
        assert_eq!(
            rules.touch_entity(&Attempt::inside(ENEMY), true, false),
            lacks(Rank::Hostile, Action::RightClickEntity),
            "free is closed to a hostile"
        );
        // La liste de types, elle, ne demande pas le rang (`:438-441`).
        assert_eq!(
            rules.touch_entity(&Attempt::inside(ENEMY), false, true),
            Decision::Allow(Allowance::FreeEntityTag)
        );
    }

    // ── objets ──────────────────────────────────────────────────────────

    #[test]
    fn tossing_filling_and_shooting_each_ask_their_own_bit() {
        // `:511`, `:551`, `:564`. Deux de ces bits sont des bits d'ami
        // (`TOSS_ITEM`, `Permissions.java:195` ; `SHOOT_ARROW`, `:200`) et le troisième
        // ne l'est pas : `FILL_BUCKET` est dans le bloc `OFFICER` (`:186`). Un ami
        // remplit donc **pas** un seau dans sa propre colonie.
        let colony = colony();
        let rules = rules(&colony);
        let stranger = Attempt::inside(STRANGER);
        let friend = Attempt::inside(FRIEND);
        let officer = Attempt::inside(OFFICER);
        assert_eq!(rules.toss_item(&stranger), lacks(Rank::Neutral, Action::TossItem));
        assert_eq!(rules.shoot_arrow(&stranger), lacks(Rank::Neutral, Action::ShootArrow));
        assert_eq!(rules.fill_bucket(&stranger), lacks(Rank::Neutral, Action::FillBucket));
        assert_eq!(rules.toss_item(&friend), Decision::Allow(Allowance::Rank));
        assert_eq!(rules.shoot_arrow(&friend), Decision::Allow(Allowance::Rank));
        assert_eq!(rules.fill_bucket(&friend), lacks(Rank::Friend, Action::FillBucket));
        assert_eq!(rules.fill_bucket(&officer), Decision::Allow(Allowance::Rank));
    }

    #[test]
    fn a_stranger_may_not_pick_up_but_everyone_may_take_back_his_own_item() {
        // `:527` avant `:529`.
        let colony = colony();
        let rules = rules(&colony);
        assert_eq!(
            rules.pickup_item(&Attempt::inside(STRANGER), false),
            lacks(Rank::Neutral, Action::PickupItem)
        );
        assert_eq!(
            rules.pickup_item(&Attempt::inside(STRANGER), true),
            Decision::Allow(Allowance::OwnThrownItem)
        );
        assert_eq!(
            rules.pickup_item(&Attempt::inside(ENEMY), true),
            Decision::Allow(Allowance::OwnThrownItem),
            "a hostile too: the Java does not ask the rank here"
        );
    }

    // ── attaque ─────────────────────────────────────────────────────────

    #[test]
    fn a_monster_or_an_enemy_is_attackable_by_anyone() {
        // `:598-601`, puis `:626` dont la condition est une négation.
        let colony = colony();
        let rules = rules(&colony);
        assert_eq!(
            rules.attack(&Attempt::inside(STRANGER), Prey::Monster),
            Decision::Allow(Allowance::Monster)
        );
        assert_eq!(
            rules.attack(&Attempt::inside(STRANGER), Prey::Enemy),
            Decision::Allow(Allowance::Enemy)
        );
        assert_eq!(
            rules.attack(&Attempt::inside(STRANGER), Prey::Other),
            lacks(Rank::Neutral, Action::AttackEntity)
        );
        assert_eq!(
            rules.attack(&Attempt::inside(FRIEND), Prey::Other),
            Decision::Allow(Allowance::Rank)
        );
    }

    #[test]
    fn a_hostile_may_hit_a_guard_and_no_one_else() {
        // `:612-615` : garde + rang hostile, sans permission. `:617-622` sinon.
        let colony = colony();
        let rules = rules(&colony);
        assert_eq!(
            rules.attack(&Attempt::inside(ENEMY), Prey::Citizen { guard: true }),
            Decision::Allow(Allowance::HostileGuard)
        );
        assert_eq!(
            rules.attack(&Attempt::inside(ENEMY), Prey::Citizen { guard: false }),
            lacks(Rank::Hostile, Action::AttackCitizen)
        );
        assert_eq!(
            rules.attack(&Attempt::inside(STRANGER), Prey::Citizen { guard: true }),
            lacks(Rank::Neutral, Action::AttackCitizen),
            "only the hostile rank opens the guard door"
        );
    }

    #[test]
    fn a_citizen_spares_a_non_hostile_player_only_while_the_colony_is_raided() {
        // `:576-586`.
        assert_eq!(citizen_hurts_player(Rank::Friend, true), Err(Denial::HurtByCitizen { rank: Rank::Friend }));
        assert_eq!(citizen_hurts_player(Rank::Hostile, true), Ok(()));
        assert_eq!(citizen_hurts_player(Rank::Friend, false), Ok(()));
    }

    // ── la guerre ───────────────────────────────────────────────────────

    #[test]
    fn war_unlocks_breaking_and_shooting_but_not_containers_nor_attacks() {
        // **Le test qui compte.** `checkEventCancelation` (`:456-482`) cède en guerre,
        // `cancelEvent` (`:161-207`) non. La même exemption ne couvre donc pas les deux
        // sorties.
        let colony = colony();
        let rules = Rules::new(
            &colony,
            Config {
                pvp: true,
                ..Config::default()
            },
            false,
        );
        let attacker = Attempt::inside(STRANGER).at_war();

        // Ce qui cède : `:244`, `:267`, `:371`, `:384`, `:511`, `:529`, `:551`, `:564`.
        for (name, decision) in [
            ("break_block", rules.break_block(&attacker)),
            ("break_hut", rules.break_hut(&attacker, true, false, true)),
            ("toss_item", rules.toss_item(&attacker)),
            ("shoot_arrow", rules.shoot_arrow(&attacker)),
            ("fill_bucket", rules.fill_bucket(&attacker)),
            ("pickup", rules.pickup_item(&attacker, false)),
        ] {
            assert_eq!(decision, Decision::Allow(Allowance::AttackingPlayer), "{name}");
        }
        let block = Touch::block();
        assert_eq!(
            rules.touch_block(&attacker, &block),
            Decision::Allow(Allowance::AttackingPlayer),
            ":371 RIGHTCLICK_BLOCK goes through checkEventCancelation"
        );

        // Ce qui ne cède pas : `:111`, `:238`, `:351`, `:404`, `:622`, `:628`.
        assert_eq!(
            rules.place(&attacker, false),
            lacks(Rank::Neutral, Action::PlaceBlocks),
            ":111 uses cancelEvent"
        );
        assert_eq!(
            rules.attack(&attacker, Prey::Citizen { guard: false }),
            lacks(Rank::Neutral, Action::AttackCitizen),
            ":622 uses cancelEvent"
        );
        assert_eq!(
            rules.attack(&attacker, Prey::Other),
            lacks(Rank::Neutral, Action::AttackEntity),
            ":628 uses cancelEvent"
        );
        // Et sans `pvp_mode`, l'attaquant valide n'a plus d'exemption du tout.
        let peaceful = Rules::new(&colony, Config::default(), false);
        assert_eq!(
            peaceful.break_block(&attacker),
            lacks(Rank::Neutral, Action::BreakBlocks)
        );
    }

    #[test]
    fn war_does_not_open_a_container_to_a_member_who_has_the_block_bit() {
        // Le conteneur est refusé par `cancelEvent` (`:378`), qui ne cède pas. Il faut
        // donc un rang qui **a** `RIGHTCLICK_BLOCK` pour arriver jusqu'à cette ligne :
        // un ami, qui n'a pas `OPEN_CONTAINER` (`:187`, bloc `OFFICER`).
        let colony = colony();
        let rules = Rules::new(
            &colony,
            Config {
                pvp: true,
                ..Config::default()
            },
            false,
        );
        let friend = Attempt::inside(FRIEND).at_war();
        let chest = Touch {
            container: true,
            ..Touch::block()
        };
        assert_eq!(
            rules.touch_block(&friend, &chest),
            lacks(Rank::Friend, Action::OpenContainer)
        );
        // Le scanner aussi est `cancelEvent` (`:404`), mais un ami **a** ce bit-là.
        let scanner = Touch {
            held: Held::ScanTool,
            ..Touch::block()
        };
        assert_eq!(
            rules.touch_block(&friend, &scanner),
            Decision::Allow(Allowance::Rank)
        );
    }

    #[test]
    fn a_stranger_in_war_slips_past_the_container_check_because_java_returns() {
        // Trouvaille, gardée telle quelle. `:369-373` :
        //
        //     if (!hasPermission(RIGHTCLICK_BLOCK) && !(block instanceof AirBlock))
        //     {
        //         checkEventCancelation(RIGHTCLICK_BLOCK, ...);
        //         return;                       // ← inconditionnel
        //     }
        //
        // En guerre, `checkEventCancelation` ne refuse pas — **et le `return` part
        // quand même**. Les tests suivants (`OPEN_CONTAINER`, l'entité du bloc, la
        // potion, le scanner) ne sont donc jamais atteints : un attaquant valide de rang
        // `Neutral` ouvre n'importe quel coffre d'une colonie, ce qui est plus
        // permissif que la table des rangs ne le laisse croire.
        let colony = colony();
        let rules = Rules::new(
            &colony,
            Config {
                pvp: true,
                ..Config::default()
            },
            false,
        );
        let attacker = Attempt::inside(STRANGER).at_war();
        let chest = Touch {
            container: true,
            block_entity: true,
            ..Touch::block()
        };
        assert_eq!(
            rules.touch_block(&attacker, &chest),
            Decision::Allow(Allowance::AttackingPlayer)
        );
        // Hors guerre, le même coffre est refusé sur le bloc, avant le conteneur.
        let peaceful = Rules::new(&colony, Config::default(), false);
        assert_eq!(
            peaceful.touch_block(&attacker, &chest),
            lacks(Rank::Neutral, Action::RightClickBlock)
        );
    }

    #[test]
    fn a_war_attempt_without_pvp_mode_or_without_the_colony_s_verdict_is_just_a_stranger() {
        // `:471` : la conjonction est `pvp_mode && !client && isValidAttackingPlayer`.
        let colony = colony();
        let war_without_pvp = Rules::new(&colony, Config::default(), false);
        assert_eq!(
            war_without_pvp.break_block(&Attempt::inside(STRANGER).at_war()),
            lacks(Rank::Neutral, Action::BreakBlocks)
        );
        let pvp_without_war = Rules::new(
            &colony,
            Config {
                pvp: true,
                ..Config::default()
            },
            false,
        );
        assert_eq!(
            pvp_without_war.break_block(&Attempt::inside(STRANGER)),
            lacks(Rank::Neutral, Action::BreakBlocks)
        );
        // Ni l'un ni l'autre n'est un refus nouveau : c'est `Lacks`, le même que sans
        // guerre.
    }

    #[test]
    fn the_denial_never_invents_a_refusal_it_was_not_given() {
        // `denial` est totale : un refus de `colony::permissions` qui n'est pas un
        // manque de bit garde son nom.
        assert_eq!(
            denial(Refusal::NotAMember),
            Denial::Other(Refusal::NotAMember)
        );
        assert_eq!(
            denial(Refusal::LacksAction {
                rank: Rank::Friend,
                action: Action::OpenContainer
            }),
            Denial::Lacks {
                rank: Rank::Friend,
                action: Action::OpenContainer
            }
        );
        assert!(Decision::Allow(Allowance::Rank).is_allowed());
        assert!(!Decision::Allow(Allowance::Rank).is_denied());
        assert!(lacks(Rank::Neutral, Action::Explode).is_denied());
    }
}
