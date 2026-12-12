//! L'interface `IPermissions` elle-même : le trait des 24 membres, et l'implémentation
//! adossée à [`Members`](crate::colony::permissions::Members) qui **appelle** la règle là
//! où elle existe déjà.
//!
//! Java : `api/colony/permissions/IPermissions.java` (191 lignes). Chaque méthode du
//! trait cite la ligne de l'interface qu'elle porte ; l'implémentation cite, quand il
//! tranche, la ligne de `core/colony/permissions/Permissions.java` qui décide.
//!
//! # Les adaptations, toutes nommées
//!
//! - `Player`, `UUID` et `GameProfile.getId()` deviennent un `u128` : c'est l'id de
//!   joueur que [`Members`](crate::colony::permissions::Members) connaît déjà
//!   (`colony::permissions`, `getRank(UUID)` :153 et `getRank(Player)` :161 se lisent
//!   donc par la même méthode).
//! - `ColonyPlayer` porte un nom que le port ne stocke nulle part (`MANQUANT.md` §2) :
//!   les collections rendent des `u128`, et la carte des joueurs rend
//!   `id → Rank` comme [`Members::iter`](crate::colony::permissions::Members::iter).
//! - `Level` (le monde passé à `addPlayer(String, Rank, Level)` :86 et
//!   `setPlayerRank(UUID, Rank, Level)` :142) n'existe pas sur `Members` : la résolution
//!   par le cache de profils du monde (`Permissions.java:810`, `:748`) est un refus nommé.
//!
//! # Ce qui délègue, ce qui refuse
//!
//! Délèguent : le masque à `Rank::allows` ([`has_permission`](IPermissions::has_permission),
//! :28), le rang effectif à `Members::rank_of`/`contains` (:84, :99, :153, :161), les
//! listes à `Members::iter` (:30, :32, :140, :190), `canAlterPermission` à
//! `crate::ui_window_15::permissions::can_alter` (:124, déjà porté sur
//! `Permissions.java:315-323`), l'ajout et le retrait à `Members::set`/`remove`
//! (:88, :144, :175). **Rien ici ne recopie** les 27 bits, ni les trois portes de
//! `policy::Rules::may` : la version « joueur » complète (bypass opérateur créatif,
//! colonie abandonnée) reste celle de [`policy::Rules::may`](super::policy::Rules::may).
//!
//! Refusent par un [`Missing`] nommé : tout ce qui demande un masque **stocké**
//! (`alterPermission` :110, `setPermission` :173 — le masque du port est calculé,
//! `MANQUANT.md` §1), un rang personnalisé (`addRank` :182, `removeRank` :188, §1), un
//! nom de joueur (`getOwnerName` :91, §2) ou le cache de profils
//! (`addPlayer(String, …)` :86, `restoreOwnerIfNull` :163, §2/§4).

use std::collections::BTreeMap;

use crate::colony::permissions::{Action, Members, Rank};

/// `Explosions.java:3-9` : le réglage d'explosions d'une colonie. Le type, son nom et
/// son aller-retour texte vivent dans [`super::explosions`] ; ce module le ré-exporte
/// sans le dupliquer, comme l'interface le déclare à côté des rangs.
pub use super::explosions::Explosions;

/// Id du rang propriétaire (`IPermissions.java:22`).
pub const OWNER_RANK_ID: i32 = 0;
/// Id du rang officier (`IPermissions.java:23`).
pub const OFFICER_RANK_ID: i32 = 1;
/// Id du rang ami (`IPermissions.java:24`).
pub const FRIEND_RANK_ID: i32 = 2;
/// Id du rang neutre (`IPermissions.java:25`).
pub const NEUTRAL_RANK_ID: i32 = 3;
/// Id du rang hostile (`IPermissions.java:26`).
pub const HOSTILE_RANK_ID: i32 = 4;

/// Ce qu'une méthode de l'interface demande et que le port n'a pas : le refus **nomme**
/// la pièce manquante au lieu de rendre le `false`/vide qui la laisserait passer pour
/// un verdict de la règle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Missing {
    /// Le masque est **calculé** (`Rank::mask`), pas stocké : aucun bit ne s'écrit
    /// (`MANQUANT.md` §1, `setPermission` :173, `alterPermission` :110).
    RankMaskIsDerived,
    /// Aucun nom de joueur n'est stocké (`MANQUANT.md` §2, `getOwnerName` :91).
    PlayerNames,
    /// La résolution nom/id → profil demande le cache de profils du monde, absent du
    /// port (`MANQUANT.md` §2/§4, `Permissions.java:810`, `:748`, `:458`).
    ProfileCache,
    /// Les cinq rangs de stock sont les seuls : pas de rang personnalisé
    /// (`MANQUANT.md` §1, `addRank` :182, `removeRank` :188).
    CustomRanks,
    /// `setOwnerAbandoned` écrit un UUID aléatoire et le nom `[abandoned]`
    /// (`Permissions.java:518-529`) : le port porte le nom et la condition
    /// (`policy::fully_abandoned`), pas cet uuid (`MANQUANT.md` §4).
    AbandonedOwnerIdentity,
}

/// Le trait de `IPermissions.java`, membre pour membre.
pub trait IPermissions {
    /// `hasPermission(Rank, Action)` :28. Délègue au masque du rang,
    /// [`Rank::allows`] — la clause « colonie abandonnée » du corps Java
    /// (`Permissions.java:646-648`) relève de `policy::Rules::may`, pas du masque.
    fn has_permission(&self, rank: Rank, action: Action) -> bool;

    /// Les joueurs d'un rang : `getPlayersByRank(Rank)` :30. `Members::iter` filtré
    /// (`MANQUANT.md` §3) ; Java rend des `ColonyPlayer`, le port des ids (§2).
    fn players_by_rank(&self, rank: Rank) -> Vec<u128>;

    /// Les joueurs d'un ensemble de rangs : `getPlayersByRank(Set<Rank>)` :32.
    fn players_by_rank_in(&self, ranks: &[Rank]) -> Vec<u128>;

    /// La carte des rangs par id : `getRanks()` :38.
    fn ranks(&self) -> BTreeMap<i32, Rank>;

    /// Le rang d'un id : `getRank(int)` :45. Un id inconnu est `None` — Java rend
    /// `null` (`ranks.get(id)`, `Permissions.java:1032-1035`).
    fn rank_by_id(&self, id: i32) -> Option<Rank>;

    /// `getRankOwner()` :51 (`ranks.get(OWNER_RANK_ID)`, `Permissions.java:982-985`).
    fn rank_owner(&self) -> Rank;

    /// `getRankOfficer()` :57 (`Permissions.java:993-996`).
    fn rank_officer(&self) -> Rank;

    /// `getRankHostile()` :63 (`Permissions.java:1004-1007`).
    fn rank_hostile(&self) -> Rank;

    /// `getRankNeutral()` :69 (`Permissions.java:1026-1029`).
    fn rank_neutral(&self) -> Rank;

    /// `getRankFriend()` :75 (`Permissions.java:1015-1018`).
    fn rank_friend(&self) -> Rank;

    /// `hasPermission(Player, Action)` :84. Le rang effectif par `Members::rank_of`,
    /// puis le masque : un non-membre est jugé `Neutral`. Le bypass créatif/opérateur
    /// de `Permissions.java:700-704` n'est **pas** ici — il est dans
    /// `policy::Rules::may`, qui le porte avec son `Attempt`.
    fn has_permission_player(&self, player: u128, action: Action) -> bool;

    /// `addPlayer(String, Rank, Level)` :86. Java résout le nom dans le cache de
    /// profils du monde (`Permissions.java:810`) : absent du port, c'est
    /// [`Missing::ProfileCache`]. Le nom vide rend `Ok(false)` comme Java (`:806-809`).
    fn add_player_by_name(&mut self, name: &str, rank: Rank) -> Result<bool, Missing>;

    /// `addPlayer(UUID, String, Rank)` :88. Délègue à `Members::set` et rend `true`
    /// comme Java ; le nom est abandonné (§2), seul l'id entre.
    fn add_player(&mut self, player: u128, name: &str, rank: Rank) -> bool;

    /// `addPlayer(GameProfile, Rank)` :144. Le profil porte déjà son id : même
    /// délégation que :88, le nom abandonné comme lui.
    fn add_player_profile(&mut self, player: u128, name: &str, rank: Rank) -> bool;

    /// `getOwnerName()` :91. Aucun nom n'est stocké (§2) : [`Missing::PlayerNames`].
    fn get_owner_name(&self) -> Result<String, Missing>;

    /// `isColonyMember(Player)` :99. Délègue à `Members::contains`.
    fn is_colony_member(&self, player: u128) -> bool;

    /// `alterPermission(...)` :110. Java refuse d'abord par `canAlterPermission`
    /// (`Permissions.java:306-309`) — ce `false` est rendu — puis écrit le bit, ce que
    /// le masque calculé ne permet pas : [`Missing::RankMaskIsDerived`] (§1).
    fn alter_permission(
        &mut self,
        actor: Rank,
        rank: Rank,
        action: Action,
        enable: bool,
    ) -> Result<bool, Missing>;

    /// `getOwnerEntry()` :113. La première entrée au rang `Owner`, s'il y en a une
    /// (Java rend `null` alors, `Permissions.java:480-490`).
    fn get_owner_entry(&self) -> Option<(u128, Rank)>;

    /// `setOwner(Player)` :115. Java retire l'ancien propriétaire et pose le nouveau
    /// au rang `Owner` (`Permissions.java:499-512`) ; le nom du joueur est abandonné
    /// (§2), ce que `Members` ne stocke pas.
    fn set_owner(&mut self, player: u128) -> bool;

    /// `canAlterPermission(...)` :124. Délègue à
    /// `crate::ui_window_15::permissions::can_alter`, qui porte la règle telle quelle
    /// (`Permissions.java:315-323`).
    fn can_alter_permission(&self, actor: Rank, rank: Rank, action: Action) -> bool;

    /// `setOwnerAbandoned()` :129. Écrit l'uuid aléatoire `[abandoned]` de Java
    /// (`Permissions.java:518-529`), absent du port (§4) :
    /// [`Missing::AbandonedOwnerIdentity`].
    fn set_owner_abandoned(&mut self) -> Result<(), Missing>;

    /// `getOwner()` :132. Java le déclare `@NotNull` ; `Members` peut ne contenir
    /// aucun propriétaire, et le port rend ce `None` au lieu d'inventer un uuid.
    fn get_owner(&self) -> Option<u128>;

    /// `getPlayers()` :140. La carte `UUID → ColonyPlayer` de Java, lue sans les noms
    /// (§2) : une copie `id → Rank` dans l'ordre de `Members::iter`.
    fn get_players(&self) -> BTreeMap<u128, Rank>;

    /// `setPlayerRank(UUID, Rank, Level)` :142. Un membre reçoit le rang (`true`) ;
    /// pour un inconnu, Java retombe sur le cache de profils du monde
    /// (`Permissions.java:744-751`) — absent ici, le joueur n'est **pas** ajouté et la
    /// réponse est `false`.
    fn set_player_rank(&mut self, player: u128, rank: Rank) -> bool;

    /// `getRank(UUID)` :153 et `getRank(Player)` :161. Délègue à `Members::rank_of` :
    /// un inconnu est `Neutral` (`Permissions.java:789-792`).
    fn rank_of(&self, player: u128) -> Rank;

    /// `restoreOwnerIfNull()` :163. No-op quand un propriétaire existe ; sinon Java
    /// relit le cache de profils ou abandonne la colonie (`Permissions.java:453-469`),
    /// deux pièces absentes (§4) : [`Missing::ProfileCache`].
    fn restore_owner_if_null(&mut self) -> Result<(), Missing>;

    /// `setPermission(Rank, Action, bool)` :173. Écrit un bit du masque
    /// (`Permissions.java:272-289`) : le masque est calculé (§1),
    /// [`Missing::RankMaskIsDerived`].
    fn set_permission(
        &mut self,
        rank: Rank,
        action: Action,
        enable: bool,
    ) -> Result<bool, Missing>;

    /// `removePlayer(UUID)` :175. Délègue à `Members::remove`, qui refuse le
    /// propriétaire comme Java (`Permissions.java:876-885`) : `false` alors.
    fn remove_player(&mut self, player: u128) -> bool;

    /// `addRank(String)` :182. Crée un rang personnalisé (§1) : [`Missing::CustomRanks`].
    fn add_rank(&mut self, name: &str) -> Result<(), Missing>;

    /// `removeRank(Rank)` :188. Retire un rang personnalisé, inexistant dans le port
    /// (§1) : [`Missing::CustomRanks`].
    fn remove_rank(&mut self, rank: Rank) -> Result<(), Missing>;

    /// `getFilteredPlayers(Predicate<Rank>)` :190. `Members::iter` filtré par le
    /// prédicat de l'appelant.
    fn filtered_players(&self, predicate: impl Fn(Rank) -> bool) -> Vec<u128>;
}

impl IPermissions for Members {
    fn has_permission(&self, rank: Rank, action: Action) -> bool {
        rank.allows(action)
    }

    fn players_by_rank(&self, rank: Rank) -> Vec<u128> {
        self.iter()
            .filter(|(_, held)| *held == rank)
            .map(|(player, _)| player)
            .collect()
    }

    fn players_by_rank_in(&self, ranks: &[Rank]) -> Vec<u128> {
        self.iter()
            .filter(|(_, held)| ranks.contains(held))
            .map(|(player, _)| player)
            .collect()
    }

    fn ranks(&self) -> BTreeMap<i32, Rank> {
        Rank::ALL.into_iter().map(|rank| (rank.id(), rank)).collect()
    }

    fn rank_by_id(&self, id: i32) -> Option<Rank> {
        // `getRank(int)` :45 — l'id est porté par la méthode, pas par l'instance.
        Rank::from_id(id)
    }

    fn rank_owner(&self) -> Rank {
        Rank::Owner
    }

    fn rank_officer(&self) -> Rank {
        Rank::Officer
    }

    fn rank_hostile(&self) -> Rank {
        Rank::Hostile
    }

    fn rank_neutral(&self) -> Rank {
        Rank::Neutral
    }

    fn rank_friend(&self) -> Rank {
        Rank::Friend
    }

    fn has_permission_player(&self, player: u128, action: Action) -> bool {
        self.rank_of(player).allows(action)
    }

    fn add_player_by_name(&mut self, name: &str, _rank: Rank) -> Result<bool, Missing> {
        // `player.isEmpty()` avant tout accès au cache (`Permissions.java:806-809`).
        if name.is_empty() {
            return Ok(false);
        }
        Err(Missing::ProfileCache)
    }

    fn add_player(&mut self, player: u128, _name: &str, rank: Rank) -> bool {
        self.set(player, rank);
        true
    }

    fn add_player_profile(&mut self, player: u128, _name: &str, rank: Rank) -> bool {
        self.set(player, rank);
        true
    }

    fn get_owner_name(&self) -> Result<String, Missing> {
        Err(Missing::PlayerNames)
    }

    fn is_colony_member(&self, player: u128) -> bool {
        self.contains(player)
    }

    fn alter_permission(
        &mut self,
        actor: Rank,
        rank: Rank,
        action: Action,
        _enable: bool,
    ) -> Result<bool, Missing> {
        if !self.can_alter_permission(actor, rank, action) {
            return Ok(false);
        }
        Err(Missing::RankMaskIsDerived)
    }

    fn get_owner_entry(&self) -> Option<(u128, Rank)> {
        self.iter().find(|(_, held)| *held == Rank::Owner)
    }

    fn set_owner(&mut self, player: u128) -> bool {
        // `Permissions.java:499-512` : l'ancien propriétaire sort, le nouveau entre au
        // rang Owner. `Members::remove` refuse l'owner, la table est donc reconstruite
        // par les accesseurs publics, les autres membres inchangés.
        let others: Vec<(u128, Rank)> = self
            .iter()
            .filter(|(id, held)| *held != Rank::Owner && *id != player)
            .collect();
        *self = Members::new();
        self.set(player, Rank::Owner);
        for (id, held) in others {
            self.set(id, held);
        }
        true
    }

    fn can_alter_permission(&self, actor: Rank, rank: Rank, action: Action) -> bool {
        crate::ui_window_15::permissions::can_alter(actor, rank, action)
    }

    fn set_owner_abandoned(&mut self) -> Result<(), Missing> {
        Err(Missing::AbandonedOwnerIdentity)
    }

    fn get_owner(&self) -> Option<u128> {
        self.get_owner_entry().map(|(player, _)| player)
    }

    fn get_players(&self) -> BTreeMap<u128, Rank> {
        self.iter().collect()
    }

    fn set_player_rank(&mut self, player: u128, rank: Rank) -> bool {
        if !self.contains(player) {
            return false;
        }
        self.set(player, rank);
        true
    }

    fn rank_of(&self, player: u128) -> Rank {
        Members::rank_of(self, player)
    }

    fn restore_owner_if_null(&mut self) -> Result<(), Missing> {
        if self.get_owner_entry().is_some() {
            return Ok(());
        }
        Err(Missing::ProfileCache)
    }

    fn set_permission(
        &mut self,
        _rank: Rank,
        _action: Action,
        _enable: bool,
    ) -> Result<bool, Missing> {
        Err(Missing::RankMaskIsDerived)
    }

    fn remove_player(&mut self, player: u128) -> bool {
        self.remove(player).is_ok()
    }

    fn add_rank(&mut self, _name: &str) -> Result<(), Missing> {
        Err(Missing::CustomRanks)
    }

    fn remove_rank(&mut self, _rank: Rank) -> Result<(), Missing> {
        Err(Missing::CustomRanks)
    }

    fn filtered_players(&self, predicate: impl Fn(Rank) -> bool) -> Vec<u128> {
        self.iter()
            .filter(|(_, held)| predicate(*held))
            .map(|(player, _)| player)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{action_from_name, action_name, ACTIONS};
    use super::*;

    const ALICE: u128 = 1;
    const BOB: u128 = 2;
    const STRANGER: u128 = 999;

    /// Deux joueurs et un rang : la fondatrice propriétaire, un second joueur ajouté
    /// au rang ami par `addPlayer(UUID, String, Rank)` :88.
    fn colony() -> Members {
        let mut members = Members::with_owner(ALICE);
        assert!(members.add_player(BOB, "bob", Rank::Friend));
        members
    }

    #[test]
    fn two_players_and_one_rank_are_members_with_that_rank() {
        let members = colony();
        assert!(members.is_colony_member(ALICE), "isColonyMember :99");
        assert!(members.is_colony_member(BOB));
        assert_eq!(members.rank_of(BOB), Rank::Friend, "getRank(UUID) :153");
        assert_eq!(members.players_by_rank(Rank::Friend), vec![BOB], "getPlayersByRank :30");
        assert_eq!(members.players_by_rank(Rank::Owner), vec![ALICE]);
        assert_eq!(
            members.players_by_rank_in(&[Rank::Owner, Rank::Hostile]),
            vec![ALICE],
            "getPlayersByRank(Set) :32"
        );
        assert_eq!(members.get_owner(), Some(ALICE), "getOwner :132");
        assert_eq!(
            members.get_owner_entry(),
            Some((ALICE, Rank::Owner)),
            "getOwnerEntry :113"
        );
    }

    #[test]
    fn has_permission_follows_rank_allows_for_every_rank_and_action() {
        let members = colony();
        // `hasPermission(Rank, Action)` :28 — le masque, rien d'autre : les 27 actions
        // de `ACTIONS` contre `Rank::allows`, rang par rang.
        for rank in Rank::ALL {
            for action in ACTIONS {
                assert_eq!(members.has_permission(rank, action), rank.allows(action), "{rank:?} {action:?}");
            }
        }
        assert!(members.has_permission(Rank::Officer, Action::PlaceHuts));
        assert!(!members.has_permission(Rank::Friend, Action::PlaceHuts));
        assert!(!members.has_permission(Rank::Friend, Action::EditPermissions));
    }

    #[test]
    fn a_non_member_is_refused_as_neutral_and_is_never_added_by_a_rank_change() {
        let mut members = colony();
        // `hasPermission(Player, Action)` :84 : l'inconnu est jugé au rang Neutral
        // effectif (`Permissions.java:789-792`), qui n'a ni `PLACE_BLOCKS` ni
        // `ACCESS_HUTS` dans son masque.
        assert!(!members.is_colony_member(STRANGER));
        assert_eq!(members.rank_of(STRANGER), Rank::Neutral);
        assert!(!members.has_permission_player(STRANGER, Action::PlaceBlocks));
        assert!(!members.has_permission_player(STRANGER, Action::AccessHuts));
        // `setPlayerRank` :142 retombe sur le cache de profils pour un inconnu :
        // absent ici, il n'est pas ajouté.
        assert!(!members.set_player_rank(STRANGER, Rank::Officer));
        assert!(!members.is_colony_member(STRANGER));
        assert!(!members.remove_player(STRANGER), "removePlayer :175");
        // Un membre, lui, suit son rang.
        assert!(members.has_permission_player(BOB, Action::AccessHuts));
        assert!(members.set_player_rank(BOB, Rank::Officer), ":142");
        assert!(members.has_permission_player(BOB, Action::PlaceBlocks));
    }

    #[test]
    fn the_ranks_map_round_trips_by_id() {
        let members = colony();
        let map = members.ranks();
        assert_eq!(map.len(), 5, "getRanks :38 — les cinq rangs de stock");
        for (id, rank) in &map {
            assert_eq!(Rank::from_id(*id), Some(*rank), "aller-retour id → rang");
            assert_eq!(members.rank_by_id(*id), Some(*rank), "getRank(int) :45");
        }
        assert_eq!(members.rank_by_id(99), None, "Java rend null pour un id inconnu");
        // Les constantes `IPermissions.java:22-26` sont les ids des cinq accesseurs.
        assert_eq!(members.rank_by_id(OWNER_RANK_ID), Some(members.rank_owner()), ":51");
        assert_eq!(members.rank_by_id(OFFICER_RANK_ID), Some(members.rank_officer()), ":57");
        assert_eq!(members.rank_by_id(FRIEND_RANK_ID), Some(members.rank_friend()), ":75");
        assert_eq!(members.rank_by_id(NEUTRAL_RANK_ID), Some(members.rank_neutral()), ":69");
        assert_eq!(members.rank_by_id(HOSTILE_RANK_ID), Some(members.rank_hostile()), ":63");
        assert_eq!(
            (OWNER_RANK_ID, OFFICER_RANK_ID, FRIEND_RANK_ID, NEUTRAL_RANK_ID, HOSTILE_RANK_ID),
            (Rank::Owner.id(), Rank::Officer.id(), Rank::Friend.id(), Rank::Neutral.id(), Rank::Hostile.id())
        );
    }

    #[test]
    fn the_players_map_and_the_permission_names_round_trip() {
        let members = colony();
        // `getPlayers()` :140 — la carte rendue est celle de `Members::iter`.
        let expected: BTreeMap<u128, Rank> = members.iter().collect();
        assert_eq!(members.get_players(), expected);
        // L'aller-retour d'une map de permissions par nom : chaque action des 27
        // relue par son nom Java (`action_name`/`action_from_name`, `Action.java:9-43`).
        for action in ACTIONS {
            assert_eq!(action_from_name(action_name(action)), Some(action), "{action:?}");
        }
        assert_eq!(action_from_name("NOT_AN_ACTION"), None);
    }

    #[test]
    fn what_the_port_does_not_have_is_a_named_refusal() {
        let mut members = colony();
        // Le masque est calculé (§1) : écrire un bit est refusé par son nom.
        assert_eq!(
            members.set_permission(Rank::Friend, Action::PlaceBlocks, true),
            Err(Missing::RankMaskIsDerived),
            "setPermission :173"
        );
        // `alterPermission` :110 refuse d'abord là où `canAlterPermission` refuse…
        assert_eq!(
            members.alter_permission(Rank::Officer, Rank::Friend, Action::ManageHuts, true),
            Ok(false),
            "l'officier n'a pas EDIT_PERMISSIONS (`Permissions.java:322`)"
        );
        // …et nomme l'absence là où l'altération serait permise.
        assert_eq!(
            members.alter_permission(Rank::Owner, Rank::Friend, Action::PlaceBlocks, true),
            Err(Missing::RankMaskIsDerived),
            "alterPermission :110"
        );
        assert_eq!(members.get_owner_name(), Err(Missing::PlayerNames), "getOwnerName :91");
        assert_eq!(
            members.add_player_by_name("carol", Rank::Friend),
            Err(Missing::ProfileCache),
            "addPlayer(String, Rank, Level) :86"
        );
        assert_eq!(
            members.add_player_by_name("", Rank::Friend),
            Ok(false),
            "le nom vide d'abord (`Permissions.java:806-809`)"
        );
        assert_eq!(members.add_rank("Veteran"), Err(Missing::CustomRanks), "addRank :182");
        assert_eq!(members.remove_rank(Rank::Friend), Err(Missing::CustomRanks), "removeRank :188");
        assert_eq!(
            members.set_owner_abandoned(),
            Err(Missing::AbandonedOwnerIdentity),
            "setOwnerAbandoned :129"
        );
        // Rien n'a bougé : les refus ne sont pas des écritures déguisées.
        assert_eq!(members.rank_of(BOB), Rank::Friend);
        assert_eq!(members.get_owner(), Some(ALICE));
    }

    #[test]
    fn can_alter_permission_delegates_to_the_carried_rule() {
        let members = colony();
        // `canAlterPermission` :124, règle portée par `ui_window_15::can_alter`
        // (`Permissions.java:315-323`).
        assert!(members.can_alter_permission(Rank::Owner, Rank::Owner, Action::MapBorder));
        assert!(!members.can_alter_permission(Rank::Owner, Rank::Owner, Action::EditPermissions));
        assert!(!members.can_alter_permission(Rank::Officer, Rank::Friend, Action::ManageHuts));
        assert!(!members.can_alter_permission(Rank::Officer, Rank::Owner, Action::MapBorder));
    }

    #[test]
    fn setting_a_new_owner_replaces_the_old_one_and_keeps_the_others() {
        let mut members = colony();
        assert_eq!(members.restore_owner_if_null(), Ok(()), "restoreOwnerIfNull :163, no-op");
        assert!(members.set_owner(BOB), "setOwner :115");
        assert_eq!(members.get_owner(), Some(BOB));
        assert_eq!(members.rank_of(BOB), Rank::Owner);
        assert!(!members.is_colony_member(ALICE), "l'ancien propriétaire sort (`Permissions.java:499-512`)");
        assert!(!members.remove_player(BOB), "le propriétaire ne sort jamais (`:876-885`)");
    }

    #[test]
    fn restore_owner_if_null_without_an_owner_names_the_missing_cache() {
        let mut members = Members::new();
        assert_eq!(members.get_owner(), None);
        assert_eq!(members.restore_owner_if_null(), Err(Missing::ProfileCache), ":163");
    }

    #[test]
    fn filtered_players_applies_the_callers_predicate() {
        let mut members = colony();
        assert!(members.add_player_profile(3, "mallory", Rank::Hostile), "addPlayer(GameProfile) :144");
        assert_eq!(members.filtered_players(|rank| rank.is_hostile()), vec![3], ":190");
        assert_eq!(
            members.filtered_players(|rank| rank.is_manager()),
            vec![ALICE],
            "getFilteredPlayers(Predicate) :190"
        );
        assert!(members.remove_player(3));
        assert!(!members.is_colony_member(3));
    }

    #[test]
    fn explosions_round_trips_by_name_through_the_interface() {
        // `Explosions.java:3-9` : les quatre valeurs, leur nom, l'aller-retour texte.
        for setting in [
            Explosions::DamageNothing,
            Explosions::DamagePlayers,
            Explosions::DamageEntities,
            Explosions::DamageEverything,
        ] {
            assert_eq!(Explosions::from_name(setting.name()), Some(setting), "{setting:?}");
        }
        assert_eq!(Explosions::DamageNothing.name(), "DAMAGE_NOTHING");
        assert_eq!(Explosions::DamagePlayers.name(), "DAMAGE_PLAYERS");
        assert_eq!(Explosions::DamageEntities.name(), "DAMAGE_ENTITIES");
        assert_eq!(Explosions::DamageEverything.name(), "DAMAGE_EVERYTHING");
        assert_eq!(Explosions::from_name("DAMAGE_SOME"), None);
        assert_eq!(Explosions::DEFAULT, Explosions::DamageEntities);
    }
}
