//! Les hooks de tick qui existent réellement dans le SDK, et ce qu'ils donnent.
//!
//! **La question posée était : y a-t-il un `block_entity_tick` ? La réponse est
//! oui, et il est exactement celui qu'il faut.** Les déclarations sont lues dans
//! `.horizon/sdk/api/crates/horizon-mod-vocab/src/hooks/`, la copie du SDK que ce
//! dépôt compile (`.horizon/sdk/api/crates/`, `Cargo.toml:13-14`) :
//!
//! | Hook | Portée | Ce qu'il donne | Fichier |
//! | --- | --- | --- | --- |
//! | `block_entity_tick` | **une block entity** (`scope = "block_entity"`, `key = "entity"`) | `pos`, `nbt`, `items`, `data`, `reply` | `hooks/block_entity_tick.rs:7-30` |
//! | `block_entity_ticks` | la déclaration « ce bloc tique » | `ticks: bool` à poser | `hooks/block_entity_ticks.rs:7-20` |
//! | `server_tick` | le serveur, en deux phases | rien : pas de portée colonie | `hooks/server_tick.rs:6-18` |
//! | `level_tick_pre` / `level_tick_post` | un niveau | l'identifiant du niveau | `hooks/level_tick_pre.rs:6-13` |
//! | `entity_tick_pre` / `entity_tick_post` | **toutes** les entités qui tiquent | le type, l'id, le niveau | `hooks/entity_tick_pre.rs:7-26` |
//! | `general_entity_tick` | une ligne d'entité **du mod** | les attachments de la ligne | `hooks/general_entity_tick.rs:5-25` |
//!
//! **Ce qui n'existe pas, et qu'aucune lecture ne peut fabriquer.**
//!
//! 1. **Pas de hook par colonie.** Rien ne donne « la colonie X tique » : la
//!    colonie n'est pas une entité du moteur. `server_tick` est global et sans
//!    niveau (`server_tick.rs:9-12` : « which level `self.world` holds here is not
//!    defined »), donc il ne peut pas non plus servir de tick par colonie.
//! 2. **Pas de tick par citoyen.** Le citoyen du port est un
//!    `minecraft:wandering_trader` (`src/lib.rs:31-33`), une famille vanilla :
//!    `general_entity_tick` ne voit que les lignes déclarées par un mod
//!    (`general_entity_tick.rs:19-21`, « Told only for general entity types:
//!    vanilla families tick their own paths »), et `entity_tick_pre` est global —
//!    il faut en plus `entity_tick_listened` (`hooks/entity_tick_listened.rs:5-16`)
//!    pour qu'il soit appelé, et il l'est pour **chaque** entité de la famille à
//!    chaque tick (`entity_tick_pre.rs:19-23`).
//! 3. **La boucle native ne donne pas l'entité.** `[[native.loop]]
//!    block_entities.tick` (`src/loops/hut_tick.rs:15-24`) reçoit un
//!    `BlockEntityTick` mais le port n'en garde qu'un compteur (`hut::note_mod_tick`).
//!
//! D'où la forme de ce module : [`super::tick_colony`] est une **fonction**
//! appelable par un hôte, et [`super::hut::route`] est le corps que la Part de la
//! hutte doit appeler depuis `block_entity_tick` — la souscription manquante est
//! dans `src/hut.rs`, hors du dossier de cet agent (`MANQUANT.md` §2).

/// Un hook de tick, tel que le SDK le déclare.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les sept hooks de tick de horizon-mod-vocab/src/hooks/
pub enum TickHook {
    /// `block_entity_tick` : une block entity, avec son compound.
    BlockEntity,
    /// `block_entity_ticks` : la déclaration qu'un bloc tique.
    BlockEntityTicks,
    /// `server_tick` : le serveur, deux phases, sans niveau.
    Server,
    /// `level_tick_pre` / `level_tick_post` : un niveau.
    Level,
    /// `entity_tick_pre` / `entity_tick_post` : toutes les entités.
    Entity,
    /// `general_entity_tick` : les lignes d'entité du mod seulement.
    GeneralEntity,
}

impl TickHook {
    /// Ce que ce hook permet de ticker, en une phrase.
    pub fn scope(self) -> &'static str {
        match self {
            TickHook::BlockEntity => "une block entity de mod, par position",
            TickHook::BlockEntityTicks => "la déclaration « ce bloc tique »",
            TickHook::Server => "le serveur entier, sans niveau ni colonie",
            TickHook::Level => "un niveau, tous bloc entities et entités confondus",
            TickHook::Entity => "toutes les entités qui tiquent, famille vanilla comprise",
            TickHook::GeneralEntity => "les lignes d'entité déclarées par un mod",
        }
    }

    /// Le fichier du SDK qui déclare ce hook.
    pub fn source(self) -> &'static str {
        match self {
            TickHook::BlockEntity => "hooks/block_entity_tick.rs:7-30",
            TickHook::BlockEntityTicks => "hooks/block_entity_ticks.rs:7-20",
            TickHook::Server => "hooks/server_tick.rs:6-18",
            TickHook::Level => "hooks/level_tick_pre.rs:6-13",
            TickHook::Entity => "hooks/entity_tick_pre.rs:7-26",
            TickHook::GeneralEntity => "hooks/general_entity_tick.rs:5-25",
        }
    }

    /// Ce hook peut-il ticker **une** hutte de ce port ? Un seul, et c'est
    /// [`TickHook::BlockEntity`] : il porte la position et le compound, les deux
    /// choses dont [`super::hut::route`] a besoin pour router.
    pub fn ticks_a_hut(self) -> bool {
        self == TickHook::BlockEntity
    }

    /// Ce hook peut-il ticker **un** citoyen de ce port ? **Aucun.**
    ///
    /// Le citoyen est un `minecraft:wandering_trader` (`src/lib.rs:31-33`), donc
    /// `general_entity_tick` ne le voit pas (`general_entity_tick.rs:19-21`), et
    /// les deux seuls autres candidats ne répondent pas à la question : `Entity`
    /// est global (il ne dit pas lequel des citoyens), `Server` et `Level` ne
    /// donnent aucune entité. La réponse est donc constante, et c'est le fait, pas
    /// un oubli de paramètre.
    pub fn ticks_a_citizen(self) -> bool {
        false
    }

    /// Qui doit souscrire dans le port, aujourd'hui.
    pub fn subscriber(self) -> &'static str {
        match self {
            TickHook::BlockEntity => "src/hut.rs (part à ajouter, voir MANQUANT.md §2)",
            TickHook::BlockEntityTicks => "src/hut.rs (idem)",
            _ => "personne : aucun module du port ne souscrit",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_wagon_du_tick_par_block_entity_existe_et_c_est_le_seul_qui_voit_une_hutte() {
        assert!(TickHook::BlockEntity.ticks_a_hut());
        for hook in [
            TickHook::BlockEntityTicks,
            TickHook::Server,
            TickHook::Level,
            TickHook::Entity,
            TickHook::GeneralEntity,
        ] {
            assert!(!hook.ticks_a_hut(), "{hook:?} ne donne pas la position");
        }
    }

    #[test]
    fn aucun_hook_ne_ticke_un_citoyen_du_port() {
        assert!(
            !TickHook::GeneralEntity.ticks_a_citizen(),
            "general_entity_tick.rs:19-21 : les familles vanilla ne passent pas par là"
        );
        assert!(
            !TickHook::Entity.ticks_a_citizen(),
            "entity_tick_pre.rs:19-23 : global, un appel par entité et par tick"
        );
        assert!(!TickHook::Server.ticks_a_citizen());
        assert!(!TickHook::Level.ticks_a_citizen());
        assert!(!TickHook::BlockEntity.ticks_a_citizen());
    }

    #[test]
    fn chaque_hook_nomme_son_fichier_et_sa_portee() {
        for hook in [
            TickHook::BlockEntity,
            TickHook::BlockEntityTicks,
            TickHook::Server,
            TickHook::Level,
            TickHook::Entity,
            TickHook::GeneralEntity,
        ] {
            assert!(hook.source().starts_with("hooks/"), "{hook:?}");
            assert!(!hook.scope().is_empty(), "{hook:?}");
            assert!(!hook.subscriber().is_empty(), "{hook:?}");
        }
    }
}
