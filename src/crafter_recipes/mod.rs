//! Les recettes des colons artisan (`data/minecolonies/crafterrecipes/`), un système propre à
//! MineColonies.
//!
//! Ce ne sont pas des recettes vanilla : elles ne se chargent pas par le chargeur du moteur.
//! Le format et l'ordre de chargement se lisent dans les sources Java citées en tête de chaque
//! fichier porté.
//!
//! # Pourquoi ce dossier n'est pas `data/minecolonies/recipe/`
//!
//! Un fichier de `recipe/` est lu par le chargeur de recettes du moteur, qui **refuse toute la
//! table** dès qu'un fichier nomme un sérialiseur que personne n'a enregistré
//! (`crates/horizon-client/src/crafting.rs:1622-1632`, voir `MANQUANTS.md` §« Recettes mises de
//! côté »). Un `crafterrecipes/` n'a pas ce problème : le moteur ne lit **que** les dossiers qu'un
//! `FileToIdConverter` lui demande.
//!
//! - `crates/horizon-client/src/game/world/packs/mod.rs:887-900` : `reload_files` liste
//!   `pack.list_under(top, &[converter.directory()])` — un seul nom de dossier par écouteur.
//! - `crates/horizon-assets/src/resource_source.rs:558-597` : `list_under` ne visite que les
//!   `kinds` demandés ; `data/minecolonies/crafterrecipes/…` n'en est jamais un.
//! - `crates/horizon-mod-package/src/content.rs:1117-1155` : le contrôle de contenu d'un `.hmod`
//!   ne classe que `data/<namespace>/horizon/…` (`:1130-1138`) ; tout autre chemin est sauté
//!   (`continue`). C'est **sous `horizon/`** qu'un dossier inconnu est refusé (`:1148-1152`).
//!
//! Donc `data/minecolonies/crafterrecipes/` est inerte tant qu'aucun écouteur ne le demande, et
//! c'est exactement le dossier que [`manager::load`] sait remplir quand un écouteur le demande
//! (`add_server_reload_listeners` : `…/hooks/add_server_reload_listeners.rs:11-17`, puis
//! `ServerReloadListeners::add_listener(id, FileToIdConverter::json("crafterrecipes"), …)`,
//! `…/world/server_reload.rs:99-107` : `ServerReloadContext::list`/`read` rendent les octets).
//!
//! # Les trois fichiers
//!
//! | Question | Réponse | Java |
//! | --- | --- | --- |
//! | un fichier `type: recipe` devient quoi ? | [`format`] — `CustomRecipe.parse`, champ par champ | `CustomRecipe.java:253-391` |
//! | un `recipe-template` devient quoi ? | [`template`] — substitution `[NS]`/`[PATH]` et filtre | `CustomRecipe.java:402-572`, `ItemStackUtils.java:845-868` |
//! | où vont les recettes, et que fait un `remove` ? | [`manager`] — la table par artisan et par sortie | `CustomRecipeManager.java`, `CrafterRecipeListener.java:43-73` |
//!
//! # Deux règles du port
//!
//! 1. **Un refus porte un nom.** Java *lève* sur une donnée de datapack (une id malformée dans
//!    `result`, un `count` qui n'est pas un nombre) et `CrafterRecipeListener` n'attrape que
//!    `JsonParseException` (`:65-68`) : l'exception sort de `apply` et la rechargée de données
//!    entière tombe. Le port refuse **le fichier**, nomme la propriété fautive
//!    ([`format::Refusal`]) et continue — c'est la seule divergence de comportement du module, et
//!    chaque variante de refus dit quelle ligne Java aurait levé.
//! 2. **Un item absent n'est pas un refus.** Java laisse passer une recette dont l'item n'existe
//!    pas (la pile devient vide, la recette reste dans la table et ne produit rien de plaçable) ;
//!    le port fait pareil : [`format::Recipe`] garde l'id tel quel et le résolveur d'items
//!    ([`ItemFacts`]) ne tranche que là où Java le fait.

pub mod format;
pub mod manager;
pub mod template;

pub use format::{Input, Recipe, Refusal, Stack};
pub use manager::{CrafterRecipes, DataFile, LoadReport, Resolution, load};
pub use template::{Candidate, Expansion, Filter, FilterRule, Template};

/// Les deux questions que Java pose au registre d'items pendant la lecture, et rien de plus.
///
/// Le port ne peut pas les poser lui-même : l'écouteur de rechargée reçoit des identifiants et des
/// octets, pas un registre (`…/world/server_reload.rs:44-65`). Le côté hôte les répond —
/// `ItemsHost::item_key` pour [`is_item`](ItemFacts::is_item) — et la liste d'un tag d'items vient
/// de qui la détient, `TagsHost` n'ayant pas de « items de ce tag » (`MANQUANT.md` §2).
pub trait ItemFacts {
    /// `ForgeRegistries.ITEMS.containsKey` — l'id nomme-t-il un item ?
    ///
    /// `ItemStackUtils.java:866` : c'est ce test qui accepte ou rejette un candidat de gabarit, et
    /// c'est lui qui vide une pile (`ItemStackUtils.java:810-827`, `stack.isEmpty()` une fois
    /// l'item résolu).
    fn is_item(&self, id: &str) -> bool;

    /// Les items du tag, dans l'ordre que le registre rend.
    ///
    /// `CustomRecipe.java:425` : `ForgeRegistries.ITEMS.tags().getTag(ItemTags.create(tagId))`.
    /// Un tag que personne ne définit rend une liste vide — donc zéro recette, sans erreur.
    fn tag_items(&self, tag: &str) -> Vec<String>;
}

/// Les deux registres que les tests prêtent au chargeur.
///
/// Ils existent pour que chaque test dise ce que le jeu aurait répondu : `is_item` décide quels
/// items existent, `tag_items` quels items un tag contient. Le dossier réel se compte avec
/// [`AnyItem`], qui ne retire rien — le port n'a pas encore tous les items de MineColonies, et ce
/// n'est pas la question d'un test de chargement.
#[cfg(test)]
pub(crate) mod fixtures {
    use super::ItemFacts;

    /// Un registre de test : les items qui existent, et les tags.
    pub(crate) struct Items {
        items: Vec<&'static str>,
        tags: Vec<(&'static str, Vec<&'static str>)>,
    }

    impl Items {
        /// Un registre qui connaît `items` et aucun tag.
        pub(crate) fn new(items: &[&'static str]) -> Self {
            Self {
                items: items.to_vec(),
                tags: Vec::new(),
            }
        }

        /// Le même registre, avec un tag de plus.
        pub(crate) fn with_tag(mut self, tag: &'static str, items: &[&'static str]) -> Self {
            self.tags.push((tag, items.to_vec()));
            self
        }
    }

    impl ItemFacts for Items {
        fn is_item(&self, id: &str) -> bool {
            self.items.iter().any(|item| *item == id)
        }

        fn tag_items(&self, tag: &str) -> Vec<String> {
            self.tags
                .iter()
                .filter(|(name, _)| *name == tag)
                .flat_map(|(_, items)| items.iter().map(|item| (*item).to_owned()))
                .collect()
        }
    }

    /// Un registre qui connaît tous les items et n'a aucun tag.
    pub(crate) struct AnyItem;

    impl ItemFacts for AnyItem {
        fn is_item(&self, _: &str) -> bool {
            true
        }

        fn tag_items(&self, _: &str) -> Vec<String> {
            Vec::new()
        }
    }
}
