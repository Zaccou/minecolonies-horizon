//! La moitié « colonie » du PvP : le livre des attaquants, l'oubli des visiteurs, et
//! les trois messages que la colonie envoie.
//!
//! Java de référence : `core/colony/Colony.java` — le champ `:277`, puis cinq
//! méthodes : `addGuardToAttackers` `:1737-1768`, `isValidAttackingPlayer`
//! `:1699-1713`, `isValidAttackingGuard` `:1722-1726`, `updateAttackingPlayers`
//! `:660-685` et `isColonyUnderAttack` `:1775-1778`. Rien de tout cela n'était porté :
//! `crate::game_events::attacking_player` porte la **valeur** (`AttackingPlayer`) et le
//! dit (« the colony half … is `Colony.java:660-685` and `:1699-1768`, and it is **not**
//! here »), `src/wire_tick/mod.rs:122` déclare l'étape `AttackingPlayers` « absent :
//! visitingPlayers n'est pas porté », et aucune autre déclaration n'existe.
//!
//! **La liste des visiteurs n'est pas recopiée.** `visitingPlayers` est un champ de
//! colonie (`Colony.java:272`) que `crate::colony` possédera ; il entre ici en
//! **argument**, et ce module rend les identifiants à en retirer
//! ([`Sweep::visitors_to_remove`]) au lieu de le modifier. Même contrat que
//! `refresh_list`, qui rend les gardes retirés (`attacking_player.rs`).
//!
//! ## Trois comportements du Java que le port garde et nomme
//!
//! 1. **`addGuardToAttackers` ne dit rien quand le joueur n'est pas un visiteur.**
//!    `:1758` ouvre une boucle sur `visitingPlayers` ; si le joueur n'y est pas, le
//!    garde est **jeté en silence** — pas d'entrée, pas de message, pas de journal.
//!    C'est [`Refusal::NotVisiting`] ici, pour qu'un appelant puisse le voir.
//! 2. **`isColonyUnderAttack` reste vrai après une défense.** `:674-684` rafraîchit
//!    les entrées non vides et envoie `COLONY_DEFENDED_SUCCESS_MESSAGE`, mais ne
//!    **retire pas** l'entrée devenue vide : seul le départ d'un visiteur le fait
//!    (`:670`). Une colonie qui a repoussé une attaque reste donc « sous attaque »
//!    jusqu'au départ du joueur. Le port garde la ligne et [`Sweep`] rend les deux
//!    faits séparément, pour que ce ne soit pas une surprise.
//! 3. **`isValidAttackingPlayer` s'arrête à la première entrée du joueur** (`:1707-1711`).
//!    Une entrée vidée par une défense répond donc `NoGuards` et **masque** toute
//!    entrée plus récente du même joueur. Inatteignable aujourd'hui (le livre n'a
//!    jamais deux fois le même joueur), conservé tel quel.

use crate::colony::Colony;
use crate::colony_world::Claim;
use crate::entity_ai::facts::Tuned;
use crate::entity_ai::threat::EntityId;
use crate::game_events::attacking_player::{
    is_valid_attack, AttackingPlayer, GuardState, Refusal as PvpRefusal, Settlement,
};

/// `packageManager.getLastContactInHours() > 1` (`Colony.java:1701`) : la valeur lue
/// est le **seuil**, pas une durée. Une colonie dont les données n'ont pas été
/// touchées depuis plus d'une heure ne peut pas être attaquée — c'est la protection
/// d'une colonie hors ligne. L'incrément est horaire :
/// `ColonyPackageManager.java:142-151` compte `TICKS_HOUR` ticks sans « important
/// player » avant de monter de un.
pub const AWAY_LIMIT: Tuned = Tuned::new(1, "core/colony/Colony.java:1701");

/// `COLONY_ATTACK_START_MESSAGE` — `TranslationConstants.java:250`. Envoyé une fois,
/// à l'ouverture du dossier (`Colony.java:1765`), aux **managers** seulement.
pub const ATTACK_START_MESSAGE: &str = "com.minecolonies.coremod.pvp.attack.start";

/// `COLONY_ATTACK_GUARD_GROUP_SIZE_MESSAGE` — `TranslationConstants.java:252`. Envoyé
/// à chaque garde supplémentaire (`Colony.java:1750`), avec le nom du joueur et la
/// taille du groupe.
pub const GUARD_GROUP_SIZE_MESSAGE: &str = "com.minecolonies.coremod.pvp.attack.guardgroupsize";

/// `COLONY_DEFENDED_SUCCESS_MESSAGE` — `TranslationConstants.java:248`. Envoyé quand
/// la liste de gardes d'un attaquant tombe à zéro après un rafraîchissement
/// (`Colony.java:681`).
pub const DEFENDED_MESSAGE: &str = "com.minecolonies.coremod.pvp.defended.success";

/// Les lignes du Java couvertes par ce fichier.
pub const JAVA_SOURCE: &str =
    "core/colony/Colony.java:277, :660-685, :1699-1713, :1722-1726, :1737-1768, :1775-1778";

/// Une colonie est-elle « absente » au sens de `:1701` ?
pub fn is_away(last_contact_in_hours: i32) -> bool {
    last_contact_in_hours > AWAY_LIMIT.v() as i32
}

/// Le message qu'un appel doit envoyer, ou aucun.
///
/// Java n'envoie rien quand `addGuard` répond `false` (`Colony.java:1749`) : le garde
/// était déjà engagé, la taille du groupe n'a pas bougé. Ce cas est `Ok(None)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Notice {
    /// `COLONY_ATTACK_START_MESSAGE` : le dossier s'ouvre (`:1765`).
    AttackStart {
        /// Le joueur qui attaque.
        player: u128,
    },
    /// `COLONY_ATTACK_GUARD_GROUP_SIZE_MESSAGE` : un garde de plus (`:1750`).
    GuardGroupSize {
        /// Le joueur qui attaque.
        player: u128,
        /// `attackingPlayer.getGuards().size()` après l'ajout.
        guards: usize,
    },
    /// `COLONY_DEFENDED_SUCCESS_MESSAGE` : plus un garde (`:681`).
    Defended {
        /// Le joueur repoussé.
        player: u128,
    },
}

impl Notice {
    /// La clé de traduction à envoyer, recopiée de `TranslationConstants`.
    pub fn key(self) -> &'static str {
        match self {
            Notice::AttackStart { .. } => ATTACK_START_MESSAGE,
            Notice::GuardGroupSize { .. } => GUARD_GROUP_SIZE_MESSAGE,
            Notice::Defended { .. } => DEFENDED_MESSAGE,
        }
    }

    /// La ligne qui construit ce message.
    pub fn source(self) -> &'static str {
        match self {
            Notice::AttackStart { .. } => "Colony.java:1765",
            Notice::GuardGroupSize { .. } => "Colony.java:1750",
            Notice::Defended { .. } => "Colony.java:681",
        }
    }

    /// Le joueur concerné.
    pub fn player(self) -> u128 {
        match self {
            Notice::AttackStart { player }
            | Notice::GuardGroupSize { player, .. }
            | Notice::Defended { player } => player,
        }
    }
}

/// Ce qu'un tour de `updateAttackingPlayers` (`:660-685`) a décidé, à appliquer par
/// l'appelant : retirer ces visiteurs de sa liste, et envoyer ces messages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sweep {
    /// Les visiteurs qui ne sont plus abonnés (`:666-672`) : la colonie doit les
    /// retirer de `visitingPlayers` — et le livre, lui, a déjà retiré leurs dossiers.
    pub visitors_to_remove: Vec<u128>,
    /// Par joueur, les gardes que `refreshList` a retirés (`:675`), dans l'ordre de
    /// la liste.
    pub removed_guards: Vec<(u128, Vec<EntityId>)>,
    /// Les joueurs dont la liste de gardes est **devenue** vide (`:676-683`) : un
    /// `Defended` chacun.
    pub defended: Vec<u128>,
}

impl Sweep {
    /// Les messages à envoyer, dans l'ordre du Java : d'abord les défenses, puisqu'un
    /// visiteur parti ne reçoit rien.
    pub fn notices(&self) -> Vec<Notice> {
        self.defended
            .iter()
            .copied()
            .map(|player| Notice::Defended { player })
            .collect()
    }

    /// Rien n'a bougé.
    pub fn is_empty(&self) -> bool {
        self.visitors_to_remove.is_empty()
            && self.removed_guards.is_empty()
            && self.defended.is_empty()
    }
}

/// Pourquoi une entrée, une validation ou un tour a été refusé : la règle qui a
/// parlé, jamais un `false` nu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// `player == null` (`:1739-1742`) : Java sort sans rien faire. Dans le port le
    /// joueur est un `Option<u128>`, donc `None` est ce cas.
    NoPlayer,
    /// Le joueur n'est pas dans `visitingPlayers` (`:1758-1767`) : Java **jette le
    /// garde en silence**. La variante existe pour que ce silence soit visible.
    NotVisiting {
        /// Le joueur fourni.
        player: u128,
    },
    /// `getLastContactInHours() > 1` (`:1701-1704`, `:1723-1726`) : la colonie est
    /// hors ligne, elle ne peut pas être attaquée.
    Away,
    /// Aucune entrée pour ce joueur (`:1713`, `return false`) : il n'a jamais engagé
    /// de garde contre cette colonie.
    NotAttacking {
        /// Le joueur demandé.
        player: u128,
    },
    /// Le jugement a été délégué à `AttackingPlayer` et refusé là-bas
    /// (`AttackingPlayer.java:55-70`, `:104-112`).
    Attack(PvpRefusal),
}

impl Refusal {
    /// Un nom stable, namespacé comme une entrée de registre.
    pub fn name(self) -> &'static str {
        match self {
            Refusal::NoPlayer => "pvp.refusal.no_player",
            Refusal::NotVisiting { .. } => "pvp.refusal.not_visiting",
            Refusal::Away => "pvp.refusal.away",
            Refusal::NotAttacking { .. } => "pvp.refusal.not_attacking",
            Refusal::Attack(inner) => inner.name(),
        }
    }

    /// La ligne Java de ce refus.
    pub fn source(self) -> &'static str {
        match self {
            Refusal::NoPlayer => "Colony.java:1739-1742",
            Refusal::NotVisiting { .. } => "Colony.java:1758-1767",
            Refusal::Away => "Colony.java:1701-1704",
            Refusal::NotAttacking { .. } => "Colony.java:1706-1713",
            Refusal::Attack(inner) => inner.source(),
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

impl From<PvpRefusal> for Refusal {
    fn from(refusal: PvpRefusal) -> Refusal {
        Refusal::Attack(refusal)
    }
}

/// Le livre de la colonie : `private final List<AttackingPlayer> attackingPlayers`
/// (`Colony.java:277`).
///
/// Un `Vec` et pas une `HashMap` : Java itère dans l'ordre d'insertion et deux des
/// trois méthodes s'arrêtent à la **première** correspondance (`:1707`, `:1744`).
/// L'égalité est celle de [`AttackingPlayer`] — le joueur, jamais les gardes
/// (`AttackingPlayer.java:135-153`) — donc `find` est l'équivalent de
/// `attackingPlayers.remove(new AttackingPlayer(player))` (`:670`) pour la recherche.
#[derive(Clone, Debug, Default)]
pub struct AttackingPlayers {
    players: Vec<AttackingPlayer>,
}

/// Deux livres sont égaux quand ils portent **les mêmes dossiers, avec les mêmes
/// gardes, dans le même ordre** — c'est-à-dire quand leur `Debug` est le même.
///
/// **Écrit à la main, et pas dérivé, pour une raison précise.**
/// [`AttackingPlayer`] a une égalité d'**identité** : `equals`/`hashCode` ne
/// comparent que le joueur (`AttackingPlayer.java:135-153`), jamais les gardes. Ce
/// n'est pas un oubli, c'est ce qui fait marcher `:670`, où
/// `attackingPlayers.remove(new AttackingPlayer(player))` doit retrouver le dossier
/// d'un joueur sans rien savoir de ses gardes — et `attacking_player.rs` l'épingle
/// par un test.
///
/// Dériver `PartialEq` ici hériterait de cette identité : deux livres dont le même
/// joueur a engagé **des gardes différents** répondraient `==`. Un livre qui ne
/// distingue pas ses contenus ne sert à rien — il rend faux un test différentiel, et
/// il masque exactement le mouvement qu'une défense produit. Java n'a pas d'`equals`
/// sur la liste (`attackingPlayers` est un `ArrayList`, comparé par `AbstractList`
/// avec l'égalité des éléments, donc avec le même défaut) : cette égalité est celle
/// du port, et elle compare ce qu'un `Debug` montre.
///
/// **Rien à voir avec [`AttackingPlayers::find`]**, qui garde l'égalité d'identité
/// et compare `entry.player() == player` : chercher un dossier par joueur est la
/// question de `:1707`, comparer deux livres est celle d'un test.
impl PartialEq for AttackingPlayers {
    fn eq(&self, other: &AttackingPlayers) -> bool {
        self.players.len() == other.players.len()
            && self
                .players
                .iter()
                // `guards()` est la liste complète, dans l'ordre d'insertion : c'est
                // `getGuards()` (`:77-80`), pas l'identité du dossier.
                .zip(other.players.iter())
                .all(|(left, right)| {
                    left.player() == right.player() && left.guards() == right.guards()
                })
    }
}

impl Eq for AttackingPlayers {}

impl AttackingPlayers {
    /// Un livre vide.
    pub const fn new() -> AttackingPlayers {
        AttackingPlayers {
            players: Vec::new(),
        }
    }

    /// Combien de joueurs sont enregistrés.
    pub fn len(&self) -> usize {
        self.players.len()
    }

    /// Personne n'attaque.
    pub fn is_empty(&self) -> bool {
        self.players.is_empty()
    }

    /// Les dossiers, dans l'ordre d'insertion.
    pub fn players(&self) -> &[AttackingPlayer] {
        &self.players
    }

    /// Le dossier de `player`, première correspondance (`:1707`).
    pub fn find(&self, player: u128) -> Option<&AttackingPlayer> {
        self.players.iter().find(|entry| entry.player() == player)
    }

    /// `addGuardToAttackers(AbstractEntityCitizen, Player)` (`:1737-1768`).
    ///
    /// Le joueur entre en **`Option`** parce que Java teste `player == null` d'abord
    /// (`:1739`) : c'est [`Refusal::NoPlayer`] ici.
    ///
    /// Ordre du Java, conservé : le dossier existant est trouvé en premier et
    /// `addGuard` décide s'il y a un message (`:1746-1754`) ; sinon le joueur doit
    /// être un visiteur (`:1758`), auquel cas un dossier neuf est créé et
    /// `COLONY_ATTACK_START_MESSAGE` part (`:1762-1766`).
    ///
    /// `Ok(None)` est le cas silencieux du Java : le garde était déjà engagé
    /// (`addGuard` a répondu `false`, `:1749`), rien n'est ajouté et rien n'est dit.
    pub fn add_guard_to_attackers(
        &mut self,
        guard: EntityId,
        player: Option<u128>,
        visitors: &[u128],
    ) -> Result<Option<Notice>, Refusal> {
        let Some(player) = player else {
            return Err(Refusal::NoPlayer);
        };

        if let Some(entry) = self.players.iter_mut().find(|entry| entry.player() == player) {
            return match entry.add_guard(guard) {
                Ok(()) => Ok(Some(Notice::GuardGroupSize {
                    player,
                    guards: entry.guards().len(),
                })),
                Err(PvpRefusal::GuardAlreadyEngaged { .. }) => Ok(None),
                Err(other) => Err(Refusal::Attack(other)),
            };
        }

        // `:1758` — `for (final Player visitingPlayer : visitingPlayers)`. Hors de
        // cette liste, le Java ne fait rien du tout : le garde est perdu.
        if !visitors.contains(&player) {
            return Err(Refusal::NotVisiting { player });
        }

        // `:1760-1766`. Le Java ignore le retour de `addGuard` sur un dossier neuf :
        // la liste est vide, donc il ne peut pas répondre `false`.
        let mut entry = AttackingPlayer::new(player);
        entry.add_guard(guard)?;
        self.players.push(entry);
        Ok(Some(Notice::AttackStart { player }))
    }

    /// `isValidAttackingPlayer(Player)` (`:1699-1713`) : ce joueur mène-t-il une
    /// attaque que cette colonie doit prendre au sérieux ?
    ///
    /// Deux portes, dans l'ordre du Java : la colonie absente (`:1701`, [`is_away`]),
    /// puis le dossier du joueur. Sans dossier, `:1713` répond `false` —
    /// [`Refusal::NotAttacking`]. Avec dossier, le jugement est celui de
    /// `AttackingPlayer.isValidAttack(Colony)` (`:104-112`), qui ne regarde que le
    /// **premier** garde.
    ///
    /// `observed` est la table de correspondance garde → colonie du garde, telle que
    /// `AttackingPlayer::is_valid_attack` la prend : le port ne peut pas remonter d'une
    /// entité à sa colonie (`AttackingPlayer.java:57` demande une écriture, voir
    /// `src/game_events/MANQUANT.md` §18.2).
    pub fn is_valid_attacking_player(
        &self,
        player: u128,
        last_contact_in_hours: i32,
        observed: &[(EntityId, Option<Settlement<'_>>)],
        colony: &Settlement<'_>,
    ) -> Result<(), Refusal> {
        if is_away(last_contact_in_hours) {
            return Err(Refusal::Away);
        }
        let Some(entry) = self.find(player) else {
            return Err(Refusal::NotAttacking { player });
        };
        entry.is_valid_attack(observed, colony).map_err(Refusal::Attack)
    }

    /// `isColonyUnderAttack()` (`:1775-1778`) : `!attackingPlayers.isEmpty()`.
    ///
    /// **Ce n'est pas « une attaque est en cours ».** C'est « le livre n'est pas
    /// vide », et `updateAttackingPlayers` ne retire pas l'entrée d'un joueur repoussé
    /// (`:674-684`) : après une défense, la réponse reste `true` jusqu'au départ du
    /// visiteur (`:670`). Java a cette ligne ; le port la garde et la nomme.
    pub fn is_colony_under_attack(&self) -> bool {
        !self.players.is_empty()
    }

    /// `updateAttackingPlayers()` (`:660-685`), l'étape `AttackingPlayers` du tick lent
    /// (`Colony.java:492`).
    ///
    /// Trois temps, dans l'ordre du Java :
    ///
    /// 1. `:662-672` — un visiteur qui n'est plus dans `getCloseSubscribers()` quitte
    ///    `visitingPlayers` **et** son dossier est retiré (par égalité de joueur).
    ///    Le port ne touche pas à la liste des visiteurs : il rend les identifiants
    ///    dans [`Sweep::visitors_to_remove`].
    /// 2. `:674-682` — chaque dossier dont la liste de gardes n'est **pas vide** est
    ///    rafraîchi par `refreshList` (`AttackingPlayer.java:129-132`).
    /// 3. `:676-683` — si le rafraîchissement vide la liste,
    ///    `COLONY_DEFENDED_SUCCESS_MESSAGE` part. L'entrée **reste** dans le livre.
    ///
    /// `observed` et `claim` sont ce que `refreshList` demande au monde, déjà lus :
    /// l'état de chaque garde et le propriétaire de chunk.
    ///
    /// **Tout ou rien** : les rafraîchissements sont calculés sur des copies, et un
    /// refus laisse le livre intact. Java ne peut pas échouer ici (une entité répond
    /// toujours) ; le port, si (voir `pvp.refusal.unobserved`).
    pub fn update_attacking_players(
        &mut self,
        visitors: &[u128],
        subscribers: &[u128],
        observed: &[GuardState],
        colony: &Colony,
        claim: &impl Claim,
    ) -> Result<Sweep, Refusal> {
        let visitors_to_remove: Vec<u128> = visitors
            .iter()
            .copied()
            .filter(|visitor| !subscribers.contains(visitor))
            .collect();

        // Phase de calcul : sur des copies, donc un refus ne laisse rien à moitié fait.
        //
        // **L'ordre du Java compte ici** : `:662-672` retire les dossiers des
        // visiteurs partis, et `:674` ne rafraîchit que ce qui reste. Un dossier qui
        // va partir n'est donc jamais rafraîchi — et un de ses gardes sans observation
        // ne fait pas échouer le tour.
        let mut refreshed: Vec<(AttackingPlayer, Vec<EntityId>)> = Vec::new();
        for entry in &self.players {
            if visitors_to_remove.contains(&entry.player()) {
                continue;
            }
            // `:674` — `if (!player.getGuards().isEmpty())`.
            if entry.guards().is_empty() {
                continue;
            }
            let mut copy = entry.clone();
            let removed = copy.refresh_list(colony, observed, claim)?;
            refreshed.push((copy, removed));
        }

        let mut removed_guards = Vec::new();
        let mut defended = Vec::new();
        let mut kept = Vec::with_capacity(self.players.len());
        for entry in self.players.drain(..) {
            let player = entry.player();
            // `:670` — `attackingPlayers.remove(new AttackingPlayer(player))`.
            if visitors_to_remove.contains(&player) {
                continue;
            }
            let found = refreshed
                .iter()
                .position(|(candidate, _)| candidate.player() == player);
            match found {
                Some(index) => {
                    let (replacement, removed) = refreshed.swap_remove(index);
                    if replacement.guards().is_empty() {
                        defended.push(player);
                    }
                    // Rien de retiré, rien à signaler : une entrée vide par joueur
                    // ferait croire à un mouvement qui n'a pas eu lieu.
                    if !removed.is_empty() {
                        removed_guards.push((player, removed));
                    }
                    kept.push(replacement);
                }
                None => kept.push(entry),
            }
        }
        self.players = kept;

        Ok(Sweep {
            visitors_to_remove,
            removed_guards,
            defended,
        })
    }
}

/// `isValidAttackingGuard(AbstractEntityCitizen)` (`:1722-1726`).
///
/// Fonction libre et non méthode parce que le Java n'y lit **aucun** champ du livre :
/// la porte d'absence (`:1723`) et le jugement `AttackingPlayer.isValidAttack`
/// (`:1729`), rien d'autre. C'est le chemin d'un garde d'une **autre** colonie qui
/// attaque celle-ci.
pub fn is_valid_attacking_guard(
    last_contact_in_hours: i32,
    guard: Option<&Settlement<'_>>,
    colony: &Settlement<'_>,
) -> Result<(), Refusal> {
    if is_away(last_contact_in_hours) {
        return Err(Refusal::Away);
    }
    is_valid_attack(guard, colony).map_err(Refusal::Attack)
}
