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
