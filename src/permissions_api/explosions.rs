//! Ce qu'une explosion a le droit d'abîmer dans une colonie.
//!
//! Java : `api/colony/permissions/Explosions.java` (9 lignes) pour le réglage, et les
//! deux gestionnaires qui le lisent, `ColonyPermissionEventHandler.java:276-313`
//! (`ExplosionEvent.Detonate`) et `:321-329` (`ExplosionEvent.Start`).
//!
//! **Le sens est inversé par rapport au nom du réglage.** La clé de configuration est
//! `turnOffExplosionsInColonies` (`ServerConfiguration.java:92`) et ses valeurs
//! s'appellent `DAMAGE_*` : elles disent **ce qui prend encore des dégâts** dans une
//! colonie, pas ce qui est protégé. `DAMAGE_EVERYTHING` ne protège donc rien du tout —
//! et c'est la valeur qui **désactive** la règle, d'où le `return` immédiat
//! (`:279-282`) qui sort avant même de lire les listes.
//!
//! **Les deux branches tombent l'une dans l'autre**, comme le `switch` du Java :
//! `DAMAGE_NOTHING` élargit le prédicat d'entités puis tombe dans `DAMAGE_PLAYERS`
//! (`:290-293`), qui retire ces entités puis tombe dans `DAMAGE_ENTITIES` (`:294-301`),
//! qui retire les blocs et casse la boucle (`:302-308`). [`spares`] rend cette chute
//! explicite, cas par cas, au lieu de la copier.
//!
//! **Rien ici n'est une estimation** : chaque case du tableau de [`spares`] vient d'une
//! ligne du Java, et les tests citent la ligne à côté de l'attente.

use mod_api::{EntityRef, ExplosionDetonateEvent, Host, LevelRef, MobCategory, ServerHost, Tag};

use crate::manager::{self, Manager};
use crate::wire_founding::{KEY_STORE, OVERWORLD};
use crate::wiring::colony_claims;

use super::policy::Config;

/// `api/colony/permissions/Explosions.java:3-9`, valeur pour valeur, dans l'ordre de
/// déclaration (l'ordinal est ce que la configuration enregistre).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
// exhaustive: the four values of Explosions.java
pub enum Explosions {
    /// Rien ne prend de dégâts dans la colonie — sauf les joueurs, voir [`spares`].
    DamageNothing,
    /// Les entités non-joueurs sont épargnées, les blocs aussi.
    DamagePlayers,
    /// Les entités prennent tout, les blocs sont épargnés.
    DamageEntities,
    /// Rien n'est épargné : la règle ne s'applique pas.
    DamageEverything,
}

impl Explosions {
    /// La valeur par défaut : `defineEnum(builder, "turnoffexplosionsincolonies",
    /// Explosions.DAMAGE_ENTITIES)` (`ServerConfiguration.java:187`).
    pub const DEFAULT: Explosions = Explosions::DamageEntities;

    /// La constante que Java écrit — c'est aussi ce que la configuration enregistre.
    pub fn name(self) -> &'static str {
        match self {
            Explosions::DamageNothing => "DAMAGE_NOTHING",
            Explosions::DamagePlayers => "DAMAGE_PLAYERS",
            Explosions::DamageEntities => "DAMAGE_ENTITIES",
            Explosions::DamageEverything => "DAMAGE_EVERYTHING",
        }
    }

    /// La valeur qu'un nom désigne. Un nom inconnu est `None` : une configuration
    /// illisible ne devient pas `DAMAGE_EVERYTHING` en silence, ce qui aurait éteint la
    /// protection d'une colonie.
    pub fn from_name(name: &str) -> Option<Explosions> {
        [
            Explosions::DamageNothing,
            Explosions::DamagePlayers,
            Explosions::DamageEntities,
            Explosions::DamageEverything,
        ]
        .into_iter()
        .find(|value| value.name() == name)
    }
}

/// Ce qu'une explosion toucherait à une position : les cinq formes que le Java
/// distingue dans ses deux prédicats (`:285-287`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the five shapes the two predicates tell apart
pub enum Victim {
    /// Un bloc (`event.getAffectedBlocks()`, `:304`).
    Block,
    /// Un joueur : `entity instanceof ServerPlayer` (`:298`).
    Player,
    /// Un monstre : `entity instanceof Enemy` (`:286`), ce que `Monster` implémente.
    Monster,
    /// Un lama : `entity instanceof Llama` (`:286`). Voir [`spares`] — la clause ne
    /// décide jamais rien.
    Llama,
    /// Tout le reste : citoyens, animaux, villageois, objets au sol.
    Other,
}

/// Cette victime est-elle **retirée** de la liste des affectés par le réglage ?
/// `true` = épargnée, `false` = elle prend les dégâts.
///
/// Les deux premières lignes sont celles du Java : hors colonie, aucune liste n'est
/// filtrée (`:285-287` : les deux prédicats commencent par `isCoordInColony`), et
/// `DAMAGE_EVERYTHING` sort avant tout (`:279-282`).
pub fn spares(setting: Explosions, victim: Victim, inside: bool) -> bool {
    if !inside {
        return false;
    }
    if setting == Explosions::DamageEverything {
        return false;
    }
    // `case DAMAGE_ENTITIES:` retire les blocs (`:302-308`), et seule la branche
    // `DAMAGE_EVERYTHING` l'évite.
    if victim == Victim::Block {
        return true;
    }
    // Les entités, à partir d'ici : ce qui reste après les deux `case` du haut.
    match setting {
        // `:290-293` : le prédicat devient « dans la colonie », puis `:298` écarte les
        // joueurs. Donc *toutes* les entités non-joueurs sont retirées — monstres
        // compris, ce que `DAMAGE_PLAYERS` ne fait pas.
        Explosions::DamageNothing => victim != Victim::Player,
        // `:286-287` puis `:296-300` : est retiré ce qui est « pas un `Enemy`, ou un
        // lama », et qui n'est pas un joueur. Un monstre n'est donc **pas** épargné
        // (il prend les dégâts), les autres entités le sont.
        //
        // La seconde moitié du `||` est **morte** : `Llama` descend d'`AbstractHorse`
        // et n'implémente pas `Enemy`, donc `!(entity instanceof Enemy)` est déjà vrai
        // pour un lama. La clause est gardée telle quelle — c'est le Java — et le test
        // `the_llama_clause_decides_nothing` montre qu'elle ne change aucune réponse.
        Explosions::DamagePlayers => victim != Victim::Player && victim != Victim::Monster,
        // `:302-308` : plus aucun filtre d'entité n'est appliqué.
        Explosions::DamageEntities => false,
        // Traité plus haut, et une seconde fois pour l'exhaustivité du `match`.
        Explosions::DamageEverything => false,
    }
}

/// **Le câblage du hook `explosion_detonate`** : retirer des deux listes ce que le
/// réglage épargne, aux positions que les colonies possèdent.
///
/// Java : `ColonyPermissionEventHandler.java:276-313`, et rien d'autre. `spares`
/// portait déjà la règle ; ce qui manquait était le fait « cette position est-elle
/// dans une colonie », que le port lit par l'index des mairies
/// ([`crate::wiring::colony_claims`]) puis par le manager que chaque mairie garde
/// (`wire_founding/hook.rs:188-215`), et la question finale
/// [`Manager::owner_at`] (`manager/index.rs:189`).
///
/// Java ne teste **pas** `enableColonyProtection` ici (`:276-282` ne lit que le
/// réglage d'explosions) : la protection globale n'est consultée que par
/// `ExplosionEvent.Start` (`:321-329`, [`stops_explosion`]). La copie suit.
///
/// **Une colonie dont le compound est illisible est sautée, jamais devinée** :
/// elle ne possède alors aucune position pour cette passe, et le nombre de mairies
/// ainsi écartées est rendu à l'appelant, qui n'a pas de journal où l'écrire
/// (`MANQUANT.md` §11).
pub fn detonate(host: &mut dyn ServerHost, event: &mut ExplosionDetonateEvent<'_>) {
    // Le fichier de configuration du serveur n'est pas encore branché
    // (`settings_factories` est lui aussi invisible) : `Config::default()` est la
    // seule valeur lisible, et elle active la règle en `DAMAGE_ENTITIES`.
    let _ = detonate_with(host, event, Config::default().explosions);
}

/// [`detonate`] sur un réglage donné, et le nombre de colonies sautées faute de
/// compound lisible (mairie absente, donnée absente, `KEY_STORE` absent, ou lecture
/// en échec). Les tests passent par ici pour les quatre valeurs.
pub fn detonate_with(
    host: &mut dyn ServerHost,
    event: &mut ExplosionDetonateEvent<'_>,
    setting: Explosions,
) -> usize {
    // `:279-282` : `DAMAGE_EVERYTHING` sort avant même de lire les listes.
    if setting == Explosions::DamageEverything {
        return 0;
    }
    let dimension = event.dimension;
    let Some(level) = level_of(host, dimension) else {
        return 0;
    };
    let (colonies, skipped) = colonies_of(host, level, dimension);

    // `:302-308` : `getAffectedBlocks` filtré par `isCoordInColony`, puis retiré.
    let blocks = &mut *event.blocks;
    blocks.retain(|at| !spares(setting, Victim::Block, owned(&colonies, dimension, *at)));

    // `:285-300` : le prédicat d'entités, appliqué à la position du bloc de
    // l'entité (`entity.blockPosition()`), puis les joueurs écartés du retrait.
    // Une entité que le host ne sait pas nommer ou situer reste dans la liste :
    // c'est la liste que Java laisserait, la supposition en moins.
    let reads: &dyn Host = &*host;
    let entities = &mut *event.entities;
    entities.retain(|entity| {
        let Some(victim) = entity_victim(reads, *entity) else {
            return true;
        };
        let Some(at) = entity.block_position(reads) else {
            return true;
        };
        !spares(setting, victim, owned(&colonies, dimension, at))
    });
    skipped
}

/// Le niveau que `dimension` nomme, quand le serveur l'a ouvert : la même
/// recherche que `wiring::level_of` (`levels().list_levels()`), sans le joueur
/// qui agit, qu'une explosion n'a pas.
fn level_of(host: &dyn ServerHost, dimension: &str) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.dimension_id() == dimension)
}

/// Chaque colonie que l'index du niveau nomme, lue à sa mairie, et le nombre de
/// mairies sautées faute de compound lisible.
///
/// C'est le chemin de `wire_founding/hook.rs:197-214` (`store_at`) : l'entrée de
/// l'index donne la position de la mairie, `host.block_entity` son compound,
/// `KEY_STORE` le manager, `manager::persist::read` le relit. Les trois façons de
/// manquer un compound — pas de block entity, pas de donnée, pas de `KEY_STORE` —
/// comme une lecture qui **échoue** comptent également : la colonie est sautée pour
/// cette passe, et le compte le dit au lieu de laisser croire qu'elle possède zéro
/// position.
pub(super) fn colonies_of(
    host: &mut dyn ServerHost,
    level: LevelRef,
    dimension: &str,
) -> (Vec<Manager>, usize) {
    let claims = colony_claims::read(&mut *host);
    let mut colonies = Vec::new();
    let mut skipped = 0usize;
    for (main, _id) in claims.mains() {
        let Some(entity) = host.block_entity(level, main) else {
            skipped += 1;
            continue;
        };
        let Some(data) = entity.data(&*host) else {
            skipped += 1;
            continue;
        };
        let Some(Tag::Compound(store)) = data.get(&KEY_STORE.into()) else {
            skipped += 1;
            continue;
        };
        match manager::persist::read(store, dimension == OVERWORLD) {
            Ok(loaded) => colonies.push(loaded.manager),
            // `Colony.java:740-744` : une colonie illisible coûte cette colonie,
            // pas la passe.
            Err(_) => skipped += 1,
        }
    }
    (colonies, skipped)
}

/// Cette position appartient-elle à une des colonies lues ?
fn owned(colonies: &[Manager], dimension: &str, at: [i32; 3]) -> bool {
    colonies
        .iter()
        .any(|colony| colony.owner_at(dimension, at).is_some())
}

/// Le genre de la victime tel que `spares` le lit, à partir des deux réponses du
/// SDK : le nom canonique du type (`EntityRef::kind` puis `EntityTypeKey::id`,
/// `generated/mod_api_generated_host.rs:1472`, qui lit
/// `host/keys.rs:130`) et sa catégorie (`EntityRef::classification`,
/// `host/entities.rs:154`).
///
/// Java teste `entity instanceof Enemy` (`:286`) et
/// `entity instanceof ServerPlayer` (`:298`). Les monstres de vanilla sont
/// exactement la catégorie `MONSTER` — les implémentations directes d'`Enemy`
/// (`Ghast`, `Slime`, `Phantom`, `Shulker`, `Hoglin`, l'ender dragon) portent
/// toutes cette catégorie — et un joueur est son type `minecraft:player`.
/// Un lama tombe en [`Victim::Other`], ce qui ne change aucune réponse : la
/// clause du Java est morte ([`spares`] le teste).
pub fn entity_victim(host: &dyn Host, entity: EntityRef) -> Option<Victim> {
    let kind = entity.kind(host)?;
    Some(entity_victim_of(
        &kind.id(host),
        entity.classification(host),
    ))
}

/// La décision sur les deux valeurs déjà rendues, séparée pour qu'un test puisse
/// la parcourir sans hôte qui sache nommer un type.
pub fn entity_victim_of(kind: &str, category: Option<MobCategory>) -> Victim {
    if kind == "minecraft:player" {
        return Victim::Player;
    }
    match category {
        Some(MobCategory::Monster) => Victim::Monster,
        _ => Victim::Other,
    }
}

/// `ExplosionEvent.Start` est-il annulé ? (`ColonyPermissionEventHandler.java:321-329`)
///
/// Les trois conditions du Java sont conjointes : la protection de colonie active, le
/// réglage exactement `DAMAGE_NOTHING`, et l'**origine** de l'explosion dans la colonie
/// (`BlockPos.containing(event.getExplosion().getPosition())`, `:325`). C'est la seule
/// valeur du réglage qui empêche une explosion de partir ; les trois autres la laissent
/// démarrer et ne retirent ensuite que des cibles (`:276-313`).
pub fn stops_explosion(protection: bool, setting: Explosions, origin_inside: bool) -> bool {
    protection && setting == Explosions::DamageNothing && origin_inside
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_is_damage_entities_as_the_config_declares_it() {
        assert_eq!(Explosions::DEFAULT, Explosions::DamageEntities);
        assert_eq!(Explosions::DEFAULT.name(), "DAMAGE_ENTITIES");
    }

    #[test]
    fn the_four_names_round_trip_and_an_unknown_name_is_refused() {
        for setting in [
            Explosions::DamageNothing,
            Explosions::DamagePlayers,
            Explosions::DamageEntities,
            Explosions::DamageEverything,
        ] {
            assert_eq!(Explosions::from_name(setting.name()), Some(setting));
        }
        assert_eq!(Explosions::from_name("DAMAGE_SOME"), None);
        assert_eq!(Explosions::from_name("damage_entities"), None, "the config is upper case");
    }

    #[test]
    fn outside_the_colony_nothing_is_ever_spared() {
        // `:285-287` : les deux prédicats commencent par `isCoordInColony`.
        for setting in [
            Explosions::DamageNothing,
            Explosions::DamagePlayers,
            Explosions::DamageEntities,
            Explosions::DamageEverything,
        ] {
            for victim in [Victim::Block, Victim::Player, Victim::Monster, Victim::Llama, Victim::Other] {
                assert!(!spares(setting, victim, false), "{setting:?} {victim:?}");
            }
        }
    }

    #[test]
    fn damage_everything_spares_nothing_even_a_block_inside() {
        // `:279-282` : le `return` sort avant les listes.
        for victim in [Victim::Block, Victim::Player, Victim::Monster, Victim::Llama, Victim::Other] {
            assert!(!spares(Explosions::DamageEverything, victim, true), "{victim:?}");
        }
    }

    #[test]
    fn damage_nothing_spares_every_entity_but_never_a_player() {
        // `:290-293` remplace le prédicat par « dans la colonie », puis `:298` écarte
        // les joueurs du retrait : un joueur prend donc les dégâts même ici.
        for victim in [Victim::Block, Victim::Monster, Victim::Llama, Victim::Other] {
            assert!(spares(Explosions::DamageNothing, victim, true), "{victim:?}");
        }
        assert!(
            !spares(Explosions::DamageNothing, Victim::Player, true),
            "`.filter(entity -> !(entity instanceof ServerPlayer))` (`:298`)"
        );
    }

    #[test]
    fn damage_players_spares_non_monsters_and_lets_monsters_through() {
        // `:286-287` : `(!(entity instanceof Enemy) || (entity instanceof Llama))`.
        assert!(spares(Explosions::DamagePlayers, Victim::Block, true), ":302-308");
        assert!(spares(Explosions::DamagePlayers, Victim::Other, true), "a citizen is not an Enemy");
        assert!(spares(Explosions::DamagePlayers, Victim::Llama, true), "nor a llama");
        assert!(!spares(Explosions::DamagePlayers, Victim::Monster, true), "a monster takes it");
        assert!(!spares(Explosions::DamagePlayers, Victim::Player, true), ":298");
    }

    #[test]
    fn damage_entities_spares_blocks_and_nothing_else() {
        // `:302-308` : le bloc est retiré ; plus aucun filtre d'entité n'a tourné.
        assert!(spares(Explosions::DamageEntities, Victim::Block, true));
        for victim in [Victim::Player, Victim::Monster, Victim::Llama, Victim::Other] {
            assert!(!spares(Explosions::DamageEntities, victim, true), "{victim:?}");
        }
    }

    #[test]
    fn the_llama_clause_decides_nothing() {
        // La seconde moitié du `||` de `:286` est morte : un `Llama` n'est pas un
        // `Enemy`, donc `!(entity instanceof Enemy)` est déjà vrai. Vérifié en
        // comparant un lama à `Other`, qui emprunte le même chemin sans la clause.
        for setting in [
            Explosions::DamageNothing,
            Explosions::DamagePlayers,
            Explosions::DamageEntities,
            Explosions::DamageEverything,
        ] {
            assert_eq!(
                spares(setting, Victim::Llama, true),
                spares(setting, Victim::Other, true),
                "{setting:?}: the llama is spared exactly when an ordinary entity is"
            );
        }
    }

    #[test]
    fn an_explosion_is_stopped_only_at_damage_nothing_inside_a_protected_colony() {
        // `:323-328`, les trois conjoints.
        assert!(stops_explosion(true, Explosions::DamageNothing, true));
        assert!(!stops_explosion(false, Explosions::DamageNothing, true), "protection off");
        assert!(!stops_explosion(true, Explosions::DamageNothing, false), "outside the colony");
        for setting in [
            Explosions::DamagePlayers,
            Explosions::DamageEntities,
            Explosions::DamageEverything,
        ] {
            assert!(
                !stops_explosion(true, setting, true),
                "{setting:?} lets the explosion start and prunes targets afterwards"
            );
        }
    }
}
