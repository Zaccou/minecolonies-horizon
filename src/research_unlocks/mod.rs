//! Ce que déverrouiller une recherche ajoute au butin : la **condition** qui le
//! décide, et les deux **registres** qui disent à quoi une recherche donne accès.
//!
//! Java reference, mesuré le 23/11/2026 :
//!
//! | Fichier | Lignes | Ce qu'il porte |
//! | --- | ---: | --- |
//! | `api/loot/ResearchUnlocked.java` | 140 | la condition de butin, ses trois sources et ses deux bornes |
//! | `apiimp/initializer/ModResearchEffectInitializer.java` | 41 | le registre des genres d'effet : **une** entrée |
//! | `apiimp/initializer/ModResearchCostInitializer.java` | 44 | le registre des genres de coût : **trois** entrées |
//!
//! | Fichier du port | Question |
//! | --- | --- |
//! | [`condition`] | cette recherche est-elle déverrouillée ici, et quelle source a répondu |
//! | [`colonies`] | la force d'un effet pour une colonie, par id ou par position |
//! | [`initializers`] | quelle entrée dans quel registre, sous quelle clé, avec quels lecteurs |
//! | `MANQUANT.md` | ce que le SDK ne donne pas, et ce que ça coûte |
//! | `RAPPORT.md` | le partage avec `research_api`, `research_factories`, `research/cost` et `research::effect` |
//!
//! # Ce que ces trois fichiers ajoutent, en une phrase par famille
//!
//! **Le butin.** `ResearchUnlocked` ne débloque aucun objet : elle **filtre une
//! entrée de tableau**. Le seul tableau livré qui s'en sert est
//! `minecolonies:fisherman` (`DefaultFishermanLootProvider.java:73-92`), où la
//! pêche de trésor (`quality: 2`, poids 5) n'est possible que si la colonie a
//! `minecolonies:effects/fishingtreasure` — soit la recherche
//! `technology/oceanheart`, et **ou** si l'on pêche dans un biome océan, puisque les
//! deux conditions sont dans une `AnyOfCondition` (`:79-84`). [`USED`] est cette
//! ligne, et les tests la relient aux quatre tables qui la portent déjà.
//!
//! **Les coûts.** Les trois entrées disent comment lire un coût de recherche, pas
//! quels coûts existent : ceux-là sont dans `crate::research::tree`
//! (`Cost::Item`, `Cost::Tag`, `Cost::Any`). L'apport propre de l'initialiseur est
//! la **clé de registre** (le chemin, pas l'identifiant) et le jeu de lecteurs par
//! famille.
//!
//! **Les effets.** Une entrée, `minecolonies:global`, qui couvre les 106 catégories
//! de `crate::research::EFFECTS` : elle nomme la classe qui lit un effet, et cette
//! classe est la seule implémentation de `IResearchEffect` de l'arbre.
//!
//! # Ce qui est déjà porté ailleurs, et ce que ce module n'a pas réécrit
//!
//! L'audit `src/api_impl/RAPPORT.md:126-134` laissait ces trois fichiers « à
//! trancher ». La réponse, avec la source :
//!
//! | Question de l'audit | Réponse | Où |
//! | --- | --- | --- |
//! | les **identifiants** des entrées | déjà portés | `research_api::registry` (`GLOBAL_EFFECT_ID`, `CostKind::ALL`) |
//! | leurs **champs** et clés NBT | déjà portés | `research_api::registry` (`item_field`, `nbt_keys`) |
//! | leurs **noms de registre** | déjà portés | `api_impl::registries` (`by_path("researcheffecttypes")`) |
//! | la **règle d'attachement** | **manquait** | [`initializers`] |
//! | le **jeu de lecteurs** par famille et par moment | **manquait** | [`initializers::Entry::reader`] |
//! | la **condition de butin** | **manquait** | [`condition`] |
//! | la **force d'un effet pour une colonie** (le pont) | **manquait** | [`colonies`] |
//!
//! La traduction qui manquait vraiment est celle de [`colonies`] : un effet
//! déverrouillé est rangé sous son id **court** dans `crate::research::Effects`, et
//! la condition le nomme **long**. Un pont qui l'oublie lit 0.0 pour une recherche
//! déverrouillée, et le butin n'arrive jamais — sans une erreur nulle part.
//!
//! # Trois prémisses du brief, dont deux fausses
//!
//! 1. **« `ResearchUnlocked` regarde une entité et remonte à sa colonie »** — vrai
//!    pour le tueur et pour l'entité qui meurt, et **le SDK ne peut pas le faire** :
//!    l'instantané d'entité qu'un contexte de butin porte n'a pas d'id de colonie
//!    (`world/snapshots.rs:145-173`). La règle est portée ([`condition::Subject`]),
//!    le chemin vivant ne l'est pas (`MANQUANT.md` §2).
//! 2. **« les deux initialiseurs attachent au registre les coûts et les effets »** —
//!    ils attachent des **genres**, pas des valeurs : une entrée est
//!    `(identifiant, lecteurs)`, et c'est la même distinction que
//!    `research_api::registry` fait déjà pour les sept `type`. Ce qui manquait
//!    n'était donc pas « la table des coûts » mais la règle de clé et les lecteurs.
//! 3. **« la table des identifiants qu'elle accepte »** — la condition accepte
//!    **n'importe quel** identifiant : la recherche d'une force ne refuse rien, elle
//!    rend 0 (`ResearchEffectManager.java:21-30`). La table qui existe est celle des
//!    identifiants **employés**, et elle a une ligne : [`USED`].
//!
//! # L'appel, branché dans `src/lib.rs`
//!
//! Le SDK offre exactement le crochet qu'il faut : `[[native.hook]]` `loot_condition`
//! (`crates/horizon-mod-vocab/src/hooks/loot_condition.rs:16-19`), dont la cible est
//! `mod_api::loot_callbacks::native_loot_condition`, avec `kind`, le JSON, le
//! contexte et un `holds` à écrire. Le moteur l'appelle pour tout genre hors de
//! `minecraft:` (`horizon-world/src/loot.rs:112-123`), et un genre que personne ne
//! revendique **vaut faux** (`hooks/notes.rs:2273` : « an unclaimed condition fails »).
//! Le crochet est rempli depuis T-0043 : `Hooks::loot_condition` (`src/lib.rs:626-637`)
//! reconnaît [`KIND`], relit la condition par [`Condition::read`], la construit en
//! [`Parameters`] sur le contexte et écrit `holds` depuis [`Condition::evaluate`] —
//! l'équivalent du `test(LootContext)` de Java (`ResearchUnlocked.java:80-92`, genre
//! déclaré `ModLootConditions.java:26`, enregistré `:52-53`). Le lecteur de colonies
//! passé par ce crochet reste [`colonies::Absent`] : sans `Host` ni id de colonie sur
//! l'instantané (`MANQUANT.md` §2), la branche recherche répond donc faux en jeu tant
//! que ce seam n'existe pas — le branchement, lui, est réel et son test
//! (`src/lib.rs:1082`) exerce le hook lui-même.

pub mod colonies;
pub mod condition;
pub mod initializers;

pub use colonies::{Colonies, Held, Server};
pub use condition::{
    Branch, Condition, Decision, Parameters, Step, Subject, KIND, MAX_DEFAULT, MIN_DEFAULT,
    REGISTRY as CONDITION_REGISTRY, block_of,
};
pub use initializers::{
    COST_REGISTRY, EFFECT_REGISTRY, Entry, Moment, Reader, Readers, Table,
};

/// Une ligne de la table des identifiants que les données livrées emploient : un
/// tableau de butin, la condition qu'il porte, la recherche qui la satisfait et le
/// niveau qu'elle demande.
///
/// **Une seule ligne, et c'est une mesure** : `grep -rn research_unlocked data/`
/// rend un fichier (`data/minecolonies/loot_table/fisherman.json:23`), et
/// `grep -rn ResearchUnlocked` dans les sources Java rend trois fichiers, dont un
/// seul appel (`DefaultFishermanLootProvider.java:81`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Used {
    /// L'identifiant plein de l'effet, tel que le JSON l'écrit.
    pub effect: &'static str,
    /// La recherche qui l'accorde, dans la forme de `crate::research::tree`.
    pub research: &'static str,
    /// Le niveau qu'elle demande : la ligne d'effet de son JSON.
    pub level: u8,
    /// Le tableau de butin qui porte la condition.
    pub loot_table: &'static str,
    /// `fichier.java:ligne` des deux constantes qui se rencontrent ici.
    pub source: &'static str,
}

/// Ce que la recherche déverrouille dans le butin livré. Une ligne.
pub const USED: &[Used] = &[Used {
    effect: "minecolonies:effects/fishingtreasure",
    research: "technology/oceanheart",
    level: 1,
    loot_table: "minecolonies:fisherman",
    source: "DefaultFishermanLootProvider.java:81 (ResearchConstants.java:170)",
}];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::research::{Tree, effect};
    use crate::research_api::registry::effect_id_of;
    use mod_api::serde_json::Value;

    /// Le tableau de butin livré, tel qu'il est sur le disque : c'est la donnée que
    /// la condition doit lire, pas une reconstruction.
    const FISHERMAN: &str = include_str!("../../data/minecolonies/loot_table/fisherman.json");

    fn json(text: &str) -> Value {
        mod_api::serde_json::from_str(text).expect("a literal in a test is valid JSON")
    }

    /// Les conditions du genre `minecolonies:research_unlocked` d'un document, où
    /// qu'elles soient : c'est la forme que le moteur cherche.
    fn research_conditions(value: &Value, found: &mut Vec<Value>) {
        match value {
            Value::Object(object) => {
                if object.get("type").and_then(Value::as_str) == Some(KIND) {
                    found.push(value.clone());
                }
                for nested in object.values() {
                    research_conditions(nested, found);
                }
            }
            Value::Array(items) => {
                for item in items {
                    research_conditions(item, found);
                }
            }
            _ => {}
        }
    }

    /// La ligne de [`USED`] est celle du disque : le tableau de butin livré nomme ce
    /// genre, une fois, avec cet identifiant, et il se relit en [`Condition`].
    #[test]
    fn the_shipped_loot_table_names_this_kind_and_this_id() {
        let mut found = Vec::new();
        research_conditions(&json(FISHERMAN), &mut found);
        assert_eq!(found.len(), 1, "one condition of this kind in the table");
        let read = Condition::read(&found[0]).expect("the shipped condition reads");
        assert_eq!(read.id, USED[0].effect);
        assert_eq!(
            read,
            Condition::effect(USED[0].effect),
            "no bounds written: both are Java's defaults"
        );
    }

    /// La pêche au trésor n'est pas seulement conditionnée par la recherche : la
    /// condition est dans une `any_of` avec le biome océan. Une ligne de [`USED`]
    /// qui laisserait croire le contraire serait fausse.
    #[test]
    fn the_condition_is_an_alternative_to_the_ocean_biome() {
        let document = json(FISHERMAN);
        let pool = &document["pools"][0];
        let treasure = pool["entries"]
            .as_array()
            .expect("entries is a list")
            .iter()
            .find(|entry| entry["value"] == "minecolonies:fisherman/treasure")
            .expect("the treasure entry exists");
        assert_eq!(treasure["quality"].as_i64(), Some(2));
        assert_eq!(treasure["weight"].as_i64(), Some(5));
        let condition = &treasure["condition"];
        assert_eq!(condition["type"].as_str(), Some("minecraft:any_of"));
        let terms = condition["terms"].as_array().expect("terms is a list");
        assert_eq!(terms.len(), 2);
        assert!(
            terms.iter().any(|term| term["type"] == KIND),
            "the research is one of the two ways in"
        );
        assert!(
            terms.iter().any(|term| term["type"] == "minecolonies:entity_in_biome_tag"),
            "the ocean biome is the other"
        );
    }

    /// L'identifiant de [`USED`] est celui que la dérivation du port produit — avec le
    /// namespace du mod, celui que la constante Java écrit explicitement
    /// (`new ResourceLocation(Constants.MOD_ID, "effects/fishingtreasure")`,
    /// `ResearchConstants.java:170`).
    ///
    /// Et le piège, gardé ici parce qu'il s'est manifesté : un **nom nu** part chez
    /// vanilla (`research_api/registry.rs:474-478`, « a bare name is in the vanilla
    /// namespace »), donc `effect_id_of("fishingtreasure")` rend
    /// `minecraft:effects/fishingtreasure`, qui n'est l'identifiant d'aucun effet de ce
    /// mod. Trois orthographes coexistent — la clé courte `fishingtreasure`, l'id long
    /// `minecolonies:effects/fishingtreasure`, et cette dérivation à namespace vanilla —
    /// et une seule est l'id de la condition.
    #[test]
    fn the_used_id_is_what_the_derivation_produces() {
        assert_eq!(
            effect_id_of("minecolonies:fishingtreasure").expect("a block derives its effect id"),
            USED[0].effect
        );
        assert_eq!(
            effect_id_of("fishingtreasure").expect("a bare block name is legal"),
            "minecraft:effects/fishingtreasure",
            "the short key is not the id"
        );
    }

    /// La recherche nommée existe, accorde cet effet à ce niveau, et la catégorie
    /// donne 1.0 à ce niveau — donc la force qu'une colonie rangera.
    #[test]
    fn the_research_grants_the_effect_at_the_level_named() {
        let tree = Tree::load().expect("the shipped table loads");
        let research = tree.get(USED[0].research).expect("oceanheart is in the tree");
        let unlock = research
            .effects
            .iter()
            .find(|unlock| unlock.effect == "fishingtreasure")
            .expect("it grants fishingtreasure");
        assert_eq!(unlock.level, USED[0].level);
        assert_eq!(research.depth, 4, "researchLevel in its JSON");
        let category = effect::category(USED[0].effect.strip_prefix("minecolonies:effects/").expect("an effect id"))
            .expect("a category declares it");
        assert_eq!(category.strength(unlock.level), Ok(1.0));
    }

    /// La chaîne complète, sans passer par une colonie : la recherche appliquée à un
    /// [`crate::research::Effects`] rend 1.0, et la condition par défaut l'accepte.
    #[test]
    fn the_unlocked_research_satisfies_the_condition() {
        let tree = Tree::load().expect("the shipped table loads");
        let mut effects = crate::research::Effects::new();
        effects.apply_research(tree.get(USED[0].research).expect("oceanheart is in the tree"));
        assert_eq!(effects.strength("fishingtreasure"), 1.0);
        assert!(Condition::effect(USED[0].effect).admits(1.0));
        assert!(
            !Condition::effect(USED[0].effect).admits(effects.strength("air")),
            "a research that is not done is 0.0, and 0.0 is not unlocked"
        );
    }

    /// Une colonie sans la recherche répond 0.0 par la voie du port, et la condition
    /// par défaut refuse — le cas « la recherche n'est pas faite », de bout en bout.
    #[test]
    fn a_colony_without_the_research_fails_the_condition() {
        let mut held = Held::new();
        held.insert(7, crate::research::Effects::new());
        assert_eq!(
            held.get(7).map(|effects| effects.strength("fishingtreasure")),
            Some(0.0)
        );
        assert!(!Condition::effect(USED[0].effect).admits(0.0));
    }

    /// Le genre et son registre, tels que `api/loot/ModLootConditions.java:23-26` les
    /// déclare — et le registre que ce module-là tient est celui de vanilla.
    #[test]
    fn the_kind_is_declared_in_the_vanilla_condition_type_registry() {
        assert_eq!(KIND, "minecolonies:research_unlocked");
        assert_eq!(CONDITION_REGISTRY, "minecraft:loot_condition_type");
        assert!(
            KIND.starts_with("minecolonies:"),
            "a mod kind is what the engine hands to the hook"
        );
    }

    /// Les deux registres de recherche sont les deux que ce module remplit, et les
    /// trois autres familles de `research_api` n'en ont pas ici.
    #[test]
    fn this_module_fills_exactly_two_of_the_three_research_registries() {
        let effects = Table::effects().expect("researcheffecttypes exists");
        let costs = Table::costs().expect("researchcosttypes exists");
        assert_eq!(effects.registry(), EFFECT_REGISTRY);
        assert_eq!(costs.registry(), COST_REGISTRY);
        assert_eq!(effects.len() + costs.len(), 4, "one effect and three costs");
        assert!(
            crate::api_impl::registries::by_path("researchrequirementtypes").is_some(),
            "the third one exists but is not this module's: research::cost cites it"
        );
    }
}
