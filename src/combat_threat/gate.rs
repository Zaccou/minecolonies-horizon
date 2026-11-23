//! Les trois portes que le PvP ouvre, et ce que la colonie répond quand on la frappe.
//!
//! Java de référence : `core/colony/permissions/ColonyPermissionEventHandler.java`
//! `:457-477` (la protection annulée, et la porte PvP qui la rouvre) et `:606-625`
//! (frapper un citoyen), `core/entity/ai/workers/guard/AbstractEntityAIGuard.java`
//! `:807-847` (qui est une cible pour un garde), `core/entity/citizen/EntityCitizen.java`
//! `:1303-1344` (ce qu'un citoyen accepte comme dégât) et
//! `api/colony/buildings/IGuardBuilding.java:24-36` (le garde qui suit son joueur).
//!
//! **Ce fichier ne recompose pas `isAttackableTarget`.** La combinaison booléenne du
//! garde est déjà portée : [`crate::entity_ai::combat::guard_attackable_target`]
//! (`:811-847`, testée). Ce qui manquait, c'est **d'où viennent ses deux booléens de
//! PvP** — `hostile_player` et `foreign_attacker` — et c'est exactement ce que
//! [`AttackSubject`] calcule ici, à partir du rang et du livre des attaquants. Le
//! module ne duplique pas la décision, il l'alimente.

use crate::colony::{Action, Rank};
use crate::entity_ai::combat::guard_attackable_target;
use crate::entity_ai::facts::Tuned;

/// Les lignes du Java couvertes par ce fichier.
pub const JAVA_SOURCE: &str = "ColonyPermissionEventHandler.java:457-477, :606-625; \
     AbstractEntityAIGuard.java:807-847; EntityCitizen.java:1303-1344; IGuardBuilding.java:24-36";

/// Le `damage > 1` de `EntityCitizen.java:1330` : un coup d'au plus **un** point
/// passe sans permission. Littéral du Java, écrit pour être lu.
pub const HURT_CITIZEN_DAMAGE_FLOOR: Tuned =
    Tuned::new(1, "core/entity/citizen/EntityCitizen.java:1330");

// ---------------------------------------------------------------------------
// 1. La protection de colonie, et la porte PvP qui la rouvre
// ---------------------------------------------------------------------------

/// Six faits pour les conditions de `checkEventCancelation` (`:457-477`), dans
/// l'ordre du Java : `:468` la protection est active, `:469` la position est dans la
/// colonie, `:470` le rang a (ou non) la permission, et `:471` les trois termes de la
/// porte PvP — le mode, le côté serveur, et l'attaque valide
/// ([`super::registry::AttackingPlayers::is_valid_attacking_player`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProtectionFacts {
    /// `enableColonyProtection.get()` (`:468`).
    pub protection_enabled: bool,
    /// `colony.isCoordInColony(world, pos)` (`:469`).
    pub inside_colony: bool,
    /// `colony.getPermissions().hasPermission(player, action)` (`:470`).
    pub has_permission: bool,
    /// `pvp_mode.get()` (`:471`).
    pub pvp_mode: bool,
    /// `!world.isClientSide` (`:471`) — l'inverse, pour que le nom dise ce qu'il teste.
    pub server_side: bool,
    /// `colony.isValidAttackingPlayer(playerIn)` (`:471`).
    pub valid_attacking_player: bool,
}

impl ProtectionFacts {
    /// Le cas courant d'un événement hors de toute colonie : tout est permis et rien
    /// n'est lu.
    pub const fn open() -> ProtectionFacts {
        ProtectionFacts {
            protection_enabled: false,
            inside_colony: false,
            has_permission: true,
            pvp_mode: false,
            server_side: true,
            valid_attacking_player: false,
        }
    }
}

/// La réponse de `checkEventCancelation` (`:457-477`), nommée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Protection {
    /// La protection n'est pas active (`:468`) : l'événement n'est pas touché.
    ProtectionOff,
    /// La position n'est pas dans la colonie (`:469`).
    OutsideColony,
    /// Le joueur a la permission (`:470`).
    Permitted,
    /// Le joueur n'a pas la permission mais mène une attaque PvP valide (`:471`) :
    /// **l'événement n'est pas annulé**. C'est la porte que le mode PvP ouvre, et
    /// elle ne s'ouvre que côté serveur.
    OverriddenByPvp,
    /// `cancelEvent` (`:474-475`).
    Cancelled {
        /// L'action que le rang ne portait pas, pour le journal.
        action: Action,
    },
}

impl Protection {
    /// L'événement continue-t-il ? `true` pour les trois premières réponses et pour
    /// la porte PvP, `false` pour [`Protection::Cancelled`].
    pub fn allows(self) -> bool {
        !matches!(self, Protection::Cancelled { .. })
    }

    /// La ligne Java de cette réponse.
    pub fn source(self) -> &'static str {
        match self {
            Protection::ProtectionOff => "ColonyPermissionEventHandler.java:468",
            Protection::OutsideColony => "ColonyPermissionEventHandler.java:469",
            Protection::Permitted => "ColonyPermissionEventHandler.java:470",
            Protection::OverriddenByPvp => "ColonyPermissionEventHandler.java:471",
            Protection::Cancelled { .. } => "ColonyPermissionEventHandler.java:474-475",
        }
    }
}

/// `checkEventCancelation(action, …)` (`:457-477`), sans l'événement.
///
/// L'ordre du Java est la règle : les trois conditions extérieures d'abord (protection,
/// position, permission), **puis** la porte PvP à l'intérieur du refus, et un
/// `cancelEvent` sinon. Une porte PvP testée avant la permission laisserait un joueur
/// hostile agir dans une colonie qui l'autorise.
pub fn protection(facts: &ProtectionFacts, action: Action) -> Protection {
    if !facts.protection_enabled {
        return Protection::ProtectionOff;
    }
    if !facts.inside_colony {
        return Protection::OutsideColony;
    }
    if facts.has_permission {
        return Protection::Permitted;
    }
    // `:471` — `pvp_mode && !isClientSide && colony.isValidAttackingPlayer(playerIn)`.
    if facts.pvp_mode && facts.server_side && facts.valid_attacking_player {
        return Protection::OverriddenByPvp;
    }
    Protection::Cancelled { action }
}

// ---------------------------------------------------------------------------
// 2. Qui est une cible pour un garde
// ---------------------------------------------------------------------------

/// Les six faits de `AbstractEntityAIGuard.isAttackableTarget` (`:807-847`), et rien
/// de plus.
///
/// Deux branches seulement portent du PvP : un **joueur** est attaquable si son rang
/// est hostile **ou** s'il mène une attaque valide (`:834`), et un **citoyen d'une
/// autre colonie** l'est s'il attaque celle-ci (`:840-841`). Les deux premiers champs
/// sont la branche monstre (`:813`, `:818-822`), déjà décidée par
/// [`guard_attackable_target`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttackSubject {
    /// `getAllMonsters().contains(key)` (`:813`) : l'entité est un monstre connu.
    pub monster_on_list: bool,
    /// `!module.isEntityInList(key)` (`:818-822`) : la hutte du garde l'a **retirée**
    /// de sa liste `HOSTILE_LIST` (`AbstractBuildingGuards.java:152`). Vrai = le garde
    /// ne doit pas l'attaquer malgré la liste de la colonie.
    pub listed_out: bool,
    /// `getRank((Player) entity)` (`:834`) — `None` quand l'entité n'est pas un
    /// joueur, ce qui est le `entity instanceof Player` du Java.
    pub rank: Option<Rank>,
    /// `colony.isValidAttackingPlayer((Player) entity)` (`:834`).
    pub valid_attacking_player: bool,
    /// L'entité est un citoyen **d'une autre colonie** (`:840` :
    /// `otherCitizen.getColonyId() != colony.getID()`).
    pub foreign_citizen: bool,
    /// `colony.isValidAttackingGuard(entity)` (`:841`).
    pub valid_attacking_guard: bool,
}

impl AttackSubject {
    /// Rien : ni monstre de la liste, ni joueur, ni citoyen étranger.
    pub const fn nobody() -> AttackSubject {
        AttackSubject {
            monster_on_list: false,
            listed_out: false,
            rank: None,
            valid_attacking_player: false,
            foreign_citizen: false,
            valid_attacking_guard: false,
        }
    }

    /// `colony.getPermissions().getRank((Player) entity).isHostile() || colony.isValidAttackingPlayer((Player) entity)`
    /// (`:834`). Faux pour tout ce qui n'est pas un joueur — Java ne pose la question
    /// qu'après `instanceof Player`.
    pub fn hostile_player(&self) -> bool {
        match self.rank {
            Some(rank) => rank.is_hostile() || self.valid_attacking_player,
            None => false,
        }
    }

    /// `otherCitizen.getColonyId() != colony.getID() && colony.isValidAttackingGuard(entity)`
    /// (`:840-841`).
    pub fn foreign_attacker(&self) -> bool {
        self.foreign_citizen && self.valid_attacking_guard
    }
}

/// `isAttackableTarget(user, entity)` (`:811-847`) : la combinaison est celle de
/// [`guard_attackable_target`], qui porte déjà la règle ; ceci ne fait que lui donner
/// les deux booléens de PvP.
pub fn guard_attackable(subject: &AttackSubject) -> bool {
    guard_attackable_target(
        subject.monster_on_list,
        subject.listed_out,
        subject.hostile_player(),
        subject.foreign_attacker(),
    )
}

// ---------------------------------------------------------------------------
// 3. Ce que la colonie répond quand on la frappe
// ---------------------------------------------------------------------------

/// Pourquoi un citoyen a refusé un coup de joueur.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum DamageRefusal {
    /// `getRaiderManager().isRaided()` (`:1324`) : on ne se bat pas contre un joueur
    /// pendant un raid — les gardes ont autre chose à faire, et laisser un joueur
    /// taper impunément est le moindre mal.
    Raided,
    /// `damage > 1 && !hasPermission(player, HURT_CITIZEN)` (`:1329`).
    NoHurtCitizenPermission {
        /// Le coup, tel que reçu.
        damage: f32,
    },
    /// Le garde suit ce joueur (`IGuardBuilding.java:31-34`) : il ne riposte pas
    /// contre celui qu'il escorte.
    GuardFollowsAttacker,
    /// Côté client, la colonie du joueur est inconnue (`:1336`) et le coup dépasse un
    /// point.
    ClientColonyUnknown,
}

impl DamageRefusal {
    /// La ligne Java du refus.
    pub fn source(self) -> &'static str {
        match self {
            DamageRefusal::Raided => "EntityCitizen.java:1324",
            DamageRefusal::NoHurtCitizenPermission { .. } => "EntityCitizen.java:1329",
            DamageRefusal::GuardFollowsAttacker => "IGuardBuilding.java:31-34",
            DamageRefusal::ClientColonyUnknown => "EntityCitizen.java:1336",
        }
    }
}

/// La réponse d'un citoyen à un coup de joueur.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum DamageAnswer {
    /// Le coup est appliqué.
    Taken,
    /// `checkIfValidDamageSource` a répondu `false`.
    Refused(DamageRefusal),
}

/// Les faits de `checkIfValidDamageSource` pour un joueur (`EntityCitizen.java:1321-1338`).
///
/// `server_player` est le `instanceof ServerPlayer` du Java : les deux branches lisent
/// des choses différentes — le serveur regarde les raids et la hutte du garde, le
/// client se contente d'une permission.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerHit {
    /// `sourceEntity instanceof ServerPlayer` (`:1322`).
    pub server_player: bool,
    /// `isRaided()` (`:1324`).
    pub raided: bool,
    /// `damage`, la valeur reçue.
    pub damage: f32,
    /// `hasPermission(player, Action.HURT_CITIZEN)` (`:1329`, `:1336`).
    pub has_hurt_citizen: bool,
    /// `getColonyJob() instanceof AbstractJobGuard` (`:1334`).
    pub guard_job: bool,
    /// `getWorkBuilding() instanceof IGuardBuilding` (`IGuardBuilding.java:27`).
    pub guard_building: bool,
    /// `player.equals(getPlayerToFollowOrRally())` (`IGuardBuilding.java:31`).
    pub followed_by_guard: bool,
    /// Côté client, `getColonyView(...) != null` (`:1336`).
    pub client_colony_known: bool,
}

/// `IGuardBuilding.checkIfGuardShouldTakeDamage(citizen, player)` (`:24-36`).
///
/// Trois lignes, dans l'ordre du Java : une hutte qui n'est pas une hutte de garde
/// répond `true` sans rien lire, et un garde ne prend pas de dégât du joueur qu'il
/// suit.
pub fn guard_takes_damage(is_guard_building: bool, player_is_followed: bool) -> bool {
    if !is_guard_building {
        return true;
    }
    !player_is_followed
}

/// `checkIfValidDamageSource(source, damage)` (`:1303-1344`), branche joueur
/// (`:1321-1338`).
///
/// L'ordre du Java est conservé, et il compte : le raid passe avant la permission
/// (`:1324` avant `:1329`), donc un joueur qui a `HURT_CITIZEN` ne frappe pas non plus
/// pendant un raid ; et la hutte du garde n'est consultée qu'après les deux premiers
/// tests, donc un garde hors raid avec la permission passe par
/// [`guard_takes_damage`] et peut encore refuser.
pub fn citizen_takes_player_damage(hit: &PlayerHit) -> DamageAnswer {
    if !hit.server_player {
        // `:1336` — `damage <= 1 || colonyView == null || hasPermission(...)`.
        if hit.damage <= HURT_CITIZEN_DAMAGE_FLOOR.v() as f32 || hit.has_hurt_citizen {
            return DamageAnswer::Taken;
        }
        if !hit.client_colony_known {
            return DamageAnswer::Taken;
        }
        return DamageAnswer::Refused(DamageRefusal::ClientColonyUnknown);
    }

    if hit.raided {
        return DamageAnswer::Refused(DamageRefusal::Raided);
    }
    if hit.damage > HURT_CITIZEN_DAMAGE_FLOOR.v() as f32 && !hit.has_hurt_citizen {
        return DamageAnswer::Refused(DamageRefusal::NoHurtCitizenPermission {
            damage: hit.damage,
        });
    }
    if hit.guard_job && !guard_takes_damage(hit.guard_building, hit.followed_by_guard) {
        return DamageAnswer::Refused(DamageRefusal::GuardFollowsAttacker);
    }
    DamageAnswer::Taken
}

/// La réponse d'un citoyen à un coup d'un citoyen d'une autre colonie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum CitizenOnCitizen {
    /// Même colonie (`:1310-1313`) : `return false`, on ne se frappe pas chez soi.
    SameColony,
    /// Le coup passe. `enrol` est l'identifiant du propriétaire de la colonie
    /// attaquante, que la colonie frappée inscrit au rang **hostile** (`:1315-1319`) :
    /// c'est la réponse en actes, pas un message.
    Accepted {
        /// Le propriétaire à passer au rang hostile.
        enrol: Option<u128>,
    },
}

/// `checkIfValidDamageSource`, branche citoyen (`:1305-1319`).
///
/// Java n'agit que si les **deux** colonies sont connues et si le mode PvP est actif ;
/// sinon le coup passe simplement, sans inscription. `attacker_owner` est
/// `permission.getOwner()` — `None` quand la colonie n'a pas de propriétaire, cas où
/// Java passerait `null` à `addPlayer`.
pub fn citizen_versus_citizen(
    same_colony: bool,
    pvp_mode: bool,
    colonies_known: bool,
    attacker_owner: Option<u128>,
) -> CitizenOnCitizen {
    if same_colony {
        return CitizenOnCitizen::SameColony;
    }
    let enrol = if pvp_mode && colonies_known {
        attacker_owner
    } else {
        None
    };
    CitizenOnCitizen::Accepted { enrol }
}

/// Pourquoi un coup sur un citoyen a été accepté (`:606-625`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum HitReason {
    /// La cible est un garde et l'attaquant a un rang hostile (`:612-615`) : Java
    /// sort **avant** la permission. Un rang hostile n'a donc pas besoin de
    /// `ATTACK_CITIZEN` pour frapper un garde.
    HostileRankedGuard,
    /// `hasPermission(player, Action.ATTACK_CITIZEN)` (`:617-620`).
    AttackCitizenPermission,
}

/// La réponse de `on(AttackEntityEvent)` pour une cible citoyen (`:606-625`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum CitizenHit {
    /// L'événement n'est pas annulé.
    Allowed(HitReason),
    /// `cancelEvent(event, player, colony, Action.ATTACK_CITIZEN, pos)` (`:623`).
    Cancelled,
}

/// `AttackEntityEvent` sur un `EntityCitizen` (`:606-625`) : l'ordre du Java est
/// « garde hostile d'abord, permission ensuite, annulation sinon ».
///
/// `attacker_rank` est `perms.getRank(event.getEntity())` — le rang **de l'attaquant**,
/// pas celui de la cible.
pub fn attack_citizen_outcome(
    target_is_guard: bool,
    attacker_rank: Rank,
    has_attack_citizen: bool,
) -> CitizenHit {
    if target_is_guard && attacker_rank.is_hostile() {
        return CitizenHit::Allowed(HitReason::HostileRankedGuard);
    }
    if has_attack_citizen {
        return CitizenHit::Allowed(HitReason::AttackCitizenPermission);
    }
    CitizenHit::Cancelled
}
