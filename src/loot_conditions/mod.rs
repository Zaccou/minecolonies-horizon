//! La condition de butin `minecolonies:entity_in_biome_tag` : le genre que le
//! tableau du pêcheur oppose à `minecolonies:research_unlocked`.
//!
//! Java reference: `api/loot/EntityInBiomeTag.java` (86 lignes), genre déclaré
//! `api/loot/ModLootConditions.java:25` et enregistré `:49-50` dans le registre
//! `minecraft:loot_condition_type` (`:23`).
//!
//! | Java | Ici |
//! | --- | --- |
//! | `any()` (`:30-33`) | [`Condition::any`] : pas de tag |
//! | `of(tag)` (`:35-38`) | [`Condition::of`] |
//! | `test(LootContext)` (`:48-62`) | [`Condition::holds`] sur [`Parameters`] |
//! | sérialiseur `tag`, `""` → `null` (`:64-86`) | [`Condition::read`], [`Condition::json`] |
//!
//! # L'écart que ce module comble, mesuré
//!
//! Le genre n'apparaissait qu'en **écriture**, une fois :
//! `src/generation/loot.rs:624`. Aucun lecteur ne le revendiquait — le crochet
//! `loot_condition` sortait tant que le genre n'était pas
//! `research_unlocks::KIND` — donc il répondait faux partout (un genre que
//! personne ne revendique vaut faux), y compris pour le consommateur réel,
//! `data/minecolonies/loot_table/fisherman.json:20-21` : le trésor du pêcheur
//! (`quality: 2`, poids 5) dans un `any_of` avec la recherche, faute de biome
//! océan (`minecraft:is_ocean`). `src/research_unlocks/MANQUANT.md` §4 le
//! nommait déjà. Depuis ce module, `src/lib.rs` dispatche **les deux** genres
//! de `ModLootConditions` ; `research_unlocked` est inchangé.
//!
//! # La règle (`:48-62`), dans son ordre
//!
//! 1. `tag == null` → **vrai**, sans regarder l'entité (`any()`).
//! 2. entité absente (`THIS_ENTITY` à `null`, ou niveau absent) → **faux**.
//! 3. sinon `biome.is(tag)` : le biome de l'entité porte-t-il ce tag.
//!
//! L'ordre est la règle : un comptage d'appels à la couture le prouve dans les
//! tests (les branches 1 et 2 ne consultent jamais le tag).
//!
//! # Ce que le SDK donne, et la couture qu'il reste à brancher
//!
//! Vérifié sur place dans le SDK épinglé : l'événement `loot_condition` porte
//! `ctx` et `tags` (`crates/horizon-mod-vocab/src/hooks/loot_condition.rs`),
//! et `LootContext.biome: Option<String>` existe
//! (`crates/horizon-mod-vocab/src/world/snapshots.rs:123`). En revanche le
//! trait `Tags` de cet événement ne répond pas `biome.is(tag)` :
//! `crates/horizon-mod-vocab/src/world/tags.rs:24` ne porte que des lectures
//! item/bloc/fluid (`is_in_tag`, `items`, `blocks`, `fluids`). La lecture
//! biome existe, mais sur `Host::level_biome_in_tag`
//! (`host/levels.rs:173-179`), et le crochet n'expose aucun `Host`
//! (« No enumeration or full Host is exposed », `hooks/loot_condition.rs:5-8`).
//!
//! Même forme que `research_unlocks::colonies::Colonies` : [`BiomeTags`] est
//! la question que Java pose (`Holder.is(tag)`), en `bool` comme en Java.
//! Le branchement de `src/lib.rs` passe [`Absent`] — il répond faux au seul
//! cas 3 — jusqu'à ce qu'un lecteur adossé à `Host` puisse être passé par le
//! crochet. Les branches 1 et 2, elles, répondent déjà comme Java en jeu.

use mod_api::serde_json::{Map, Value};

/// L'identifiant du genre, tel que les tableaux de butin l'écrivent :
/// `new ResourceLocation(MOD_ID, "entity_in_biome_tag")`
/// (`ModLootConditions.java:25`).
pub const KIND: &str = "minecolonies:entity_in_biome_tag";

/// Le registre où le genre est déclaré :
/// `DeferredRegister.create(Registries.LOOT_CONDITION_TYPE, MOD_ID)`
/// (`ModLootConditions.java:23`).
pub const REGISTRY: &str = "minecraft:loot_condition_type";

/// La clé du champ qui nomme le tag (`EntityInBiomeTag.java:70`, `:82`).
pub const FIELD_TAG: &str = "tag";

/// Ce que `Holder.is(tag)` demande au monde : le biome `biome` porte-t-il le
/// tag `tag` ? (`:60`, `entity.level().getBiome(pos).is(tag)`.)
///
/// Un biome ou un tag inconnu répond **faux**, comme un `Holder` qui ne
/// porte pas le tag — jamais une absence de réponse : Java répond toujours.
pub trait BiomeTags {
    fn biome_in_tag(&self, biome: &str, tag: &str) -> bool;
}

/// Aucun lecteur biome-tag : répond faux. C'est le lecteur que `src/lib.rs`
/// passe aujourd'hui, faute de lecture biome sur le `Tags` de l'événement
/// (voir l'en-tête du module) — l'équivalent de `colonies::Absent` pour
/// `research_unlocked`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Absent;

impl BiomeTags for Absent {
    fn biome_in_tag(&self, _biome: &str, _tag: &str) -> bool {
        false
    }
}

/// Les deux faits de `LootContext` que `test` lit, et rien d'autre.
///
/// `entity_present` est `THIS_ENTITY` non `null` (`:56`) : dans le SDK,
/// `ctx.entity` est l'instantané de cette entité, capturé pendant le roulé —
/// le « niveau absent » de Java n'a pas de fait séparé, un instantané ne
/// vient que d'une entité en niveau. `biome` est le biome que Java lit par
/// `getBiome(entity.blockPosition())` (`:60`), déjà résolu en identifiant
/// par le contexte (`ctx.biome`).
///
/// Le type est celui du port, pas celui du SDK : `LootContext` et
/// `LootEntity` sont `#[non_exhaustive]`, un mod ne peut pas fabriquer un
/// contexte avec une entité pour tester (même constat que
/// `research_unlocks/MANQUANT.md` §5). Les tests construisent donc ces faits
/// directement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Parameters<'a> {
    /// `THIS_ENTITY` présent au roulé.
    pub entity_present: bool,
    /// Le biome de l'entité, en identifiant plein (`minecraft:deep_ocean`).
    pub biome: Option<&'a str>,
}

impl<'a> Parameters<'a> {
    /// Ce qu'un contexte de butin du SDK apporte à cette condition.
    pub fn of(ctx: &'a mod_api::LootContext) -> Parameters<'a> {
        Parameters {
            entity_present: ctx.entity.is_some(),
            biome: ctx.biome.as_deref(),
        }
    }
}

/// Une condition de butin : un tag de biome optionnel, `@Nullable`
/// (`EntityInBiomeTag.java:21-23`). `None` est le constructeur Java `any()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Condition {
    /// Le tag demandé, en identifiant plein (`minecraft:is_ocean`) ;
    /// `None` pour `any()`.
    pub tag: Option<String>,
}

impl Condition {
    /// `any()` (`:30-33`) : aucun tag, la condition vaut toujours vrai.
    pub fn any() -> Condition {
        Condition { tag: None }
    }

    /// `of(tag)` (`:35-38`). Une chaîne vide redevient `any()` : c'est la
    /// règle du désérialiseur (`:82-83`, `""` → `null`), pas une invention —
    /// Java ne construit jamais d'`EntityInBiomeTag` avec un tag vide.
    pub fn of(tag: impl Into<String>) -> Condition {
        let tag = tag.into();
        Condition {
            tag: if tag.is_empty() { None } else { Some(tag) },
        }
    }

    /// Le désérialiseur (`:79-86`) : `GsonHelper.getAsString(json, "tag", "")`
    /// — champ absent et chaîne vide sont le même cas, tous deux `null`.
    /// Deux refus nommés que Java préfère silencieux ou par conversion : un
    /// document qui n'est pas un objet, et un `tag` qui n'est pas une chaîne
    /// (Java le convertit en texte par `getAsString`, comme
    /// `research_unlocks::Condition::read` refuse son `id` non-chaîne).
    pub fn read(json: &Value) -> Result<Condition, Refusal> {
        if !json.is_object() {
            return Err(Refusal::NotAnObject);
        }
        match json.get(FIELD_TAG) {
            None => Ok(Condition::any()),
            Some(Value::String(text)) => Ok(Condition::of(text.clone())),
            Some(other) => Err(Refusal::TagNotAString {
                found: name_of(other),
            }),
        }
    }

    /// Le sérialiseur (`:68-74`) : `tag` écrit seulement s'il n'est pas
    /// `null`. L'aller-retour avec [`Condition::read`] conserve la condition.
    pub fn json(&self) -> Value {
        let mut object = Map::new();
        if let Some(tag) = &self.tag {
            object.insert(FIELD_TAG.to_string(), Value::String(tag.clone()));
        }
        Value::Object(object)
    }

    /// `test(LootContext)` (`:48-62`), dans son ordre — voir l'en-tête.
    pub fn holds(&self, parameters: &Parameters<'_>, tags: &dyn BiomeTags) -> bool {
        let Some(tag) = &self.tag else {
            return true;
        };
        if !parameters.entity_present {
            return false;
        }
        let Some(biome) = parameters.biome else {
            return false;
        };
        tags.biome_in_tag(biome, tag)
    }
}

/// Pourquoi une lecture JSON est refusée. Nommé plutôt que silencieux :
/// un `tag` illisible laisserait la condition retomber sur le défaut du
/// crochet (faux pour un genre revendiqué qui refuse de lire), sans un mot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Pas un objet JSON : la forme de la condition elle-même.
    NotAnObject,
    /// `tag` n'est pas une chaîne : Java le convertit par `getAsString`
    /// (`:82`).
    TagNotAString { found: &'static str },
}

impl Refusal {
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::NotAnObject => "minecolonies:loot-conditions/not-an-object",
            Refusal::TagNotAString { .. } => "minecolonies:loot-conditions/tag-not-a-string",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::NotAnObject => formatter.write_str(self.name()),
            Refusal::TagNotAString { found } => {
                write!(formatter, "{}: {found}", self.name())
            }
        }
    }
}

impl std::error::Error for Refusal {}

fn name_of(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::serde_json::Value;
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    /// Le tableau de butin livré, tel qu'il est sur le disque : c'est la
    /// donnée que la condition doit lire, pas une reconstruction.
    const FISHERMAN: &str = include_str!("../../data/minecolonies/loot_table/fisherman.json");

    /// Un lecteur biome-tag qui compte ses appels : la preuve que les
    /// branches tag-absent et entité-absente répondent sans consulter le tag,
    /// comme Java (`:51-58` avant `:60`).
    #[derive(Default)]
    struct Counting {
        answers: BTreeMap<(String, String), bool>,
        calls: RefCell<Vec<(String, String)>>,
    }

    impl Counting {
        fn grants(&mut self, biome: &str, tag: &str) {
            self.answers.insert((biome.into(), tag.into()), true);
        }
    }

    impl BiomeTags for Counting {
        fn biome_in_tag(&self, biome: &str, tag: &str) -> bool {
            self.calls.borrow_mut().push((biome.into(), tag.into()));
            self.answers
                .get(&(biome.to_string(), tag.to_string()))
                .copied()
                .unwrap_or(false)
        }
    }

    fn parameters(entity_present: bool, biome: Option<&'static str>) -> Parameters<'static> {
        Parameters {
            entity_present,
            biome,
        }
    }

    /// `any()` et `of(tag)` (`:30-38`) : `any()` ne porte aucun tag, `of`
    /// porte le sien, et `of("")` retombe sur `any()` (règle du
    /// désérialiseur, `:83`).
    #[test]
    fn constructors_mirror_any_and_of() {
        assert_eq!(Condition::any().tag, None);
        assert_eq!(
            Condition::of("minecraft:is_ocean").tag.as_deref(),
            Some("minecraft:is_ocean")
        );
        assert_eq!(Condition::of(""), Condition::any());
    }

    /// Le désérialiseur (`:82-85`) : champ absent et chaîne vide sont `null`,
    /// donc `any()` ; une chaîne pleine est le tag.
    #[test]
    fn read_maps_absent_and_empty_tag_to_any() {
        assert_eq!(
            Condition::read(&Value::Object(Map::new())),
            Ok(Condition::any())
        );
        let empty = serde_json_value(r#"{"tag":""}"#);
        assert_eq!(Condition::read(&empty), Ok(Condition::any()));
        let ocean = serde_json_value(r#"{"tag":"minecraft:is_ocean"}"#);
        assert_eq!(
            Condition::read(&ocean),
            Ok(Condition::of("minecraft:is_ocean"))
        );
    }

    /// Les refus nommés : pas un objet, et un `tag` qui n'est pas une chaîne.
    #[test]
    fn read_refuses_a_non_object_and_a_non_string_tag() {
        assert_eq!(
            Condition::read(&Value::Array(vec![])),
            Err(Refusal::NotAnObject)
        );
        let numeric = serde_json_value(r#"{"tag":42}"#);
        assert_eq!(
            Condition::read(&numeric),
            Err(Refusal::TagNotAString { found: "number" })
        );
    }

    /// Le sérialiseur (`:68-74`) : `any()` n'écrit rien, un tag écrit `tag`,
    /// et les deux se relisent à l'identique.
    #[test]
    fn json_round_trips_both_shapes() {
        assert_eq!(Condition::any().json(), Value::Object(Map::new()));
        let condition = Condition::of("minecraft:is_ocean");
        assert_eq!(
            condition.json(),
            serde_json_value(r#"{"tag":"minecraft:is_ocean"}"#)
        );
        assert_eq!(Condition::read(&condition.json()), Ok(condition));
    }

    /// Branche 1 (`:51-54`) : pas de tag → vrai, même sans entité ni biome,
    /// et le lecteur de tag n'est pas consulté.
    #[test]
    fn absent_tag_holds_without_consulting_the_seam() {
        let tags = Counting::default();
        assert!(Condition::any().holds(&parameters(false, None), &tags));
        assert!(tags.calls.borrow().is_empty());
    }

    /// Branche 2 (`:56-62`) : entité absente → faux, même si un biome est
    /// présent et porterait le tag — Java ne va jamais chercher le biome sans
    /// entité. Le lecteur n'est pas consulté.
    #[test]
    fn absent_entity_fails_without_consulting_the_seam() {
        let mut tags = Counting::default();
        tags.grants("minecraft:deep_ocean", "minecraft:is_ocean");
        let condition = Condition::of("minecraft:is_ocean");
        assert!(!condition.holds(&parameters(false, Some("minecraft:deep_ocean")), &tags));
        assert!(tags.calls.borrow().is_empty());
    }

    /// Entité présente mais biome inconnu du contexte : Java lirait le biome
    /// du niveau, le SDK ne le donne pas — faux, et toujours sans consulter
    /// un tag qu'on ne saurait pas appliquer.
    #[test]
    fn absent_biome_fails_without_consulting_the_seam() {
        let tags = Counting::default();
        let condition = Condition::of("minecraft:is_ocean");
        assert!(!condition.holds(&parameters(true, None), &tags));
        assert!(tags.calls.borrow().is_empty());
    }

    /// Branche 3 (`:60`) : le biome de l'entité porte le tag → vrai, et la
    /// couture reçoit exactement `(biome, tag)` tels qu'écrits.
    #[test]
    fn biome_in_tag_holds_and_asks_the_seam_once() {
        let mut tags = Counting::default();
        tags.grants("minecraft:deep_ocean", "minecraft:is_ocean");
        let condition = Condition::of("minecraft:is_ocean");
        assert!(condition.holds(&parameters(true, Some("minecraft:deep_ocean")), &tags));
        assert_eq!(
            *tags.calls.borrow(),
            vec![(
                "minecraft:deep_ocean".to_string(),
                "minecraft:is_ocean".to_string()
            )]
        );
    }

    /// Branche 3, réponse négative : un biome hors du tag ne vaut pas.
    #[test]
    fn biome_outside_tag_fails() {
        let tags = Counting::default();
        let condition = Condition::of("minecraft:is_ocean");
        assert!(!condition.holds(&parameters(true, Some("minecraft:plains")), &tags));
    }

    /// Le lecteur de production passé par `lib.rs` répond faux au cas 3 :
    /// c'est le seam nommé dans l'en-tête, pas un oubli — les branches 1 et 2
    /// répondent déjà selon Java à travers lui.
    #[test]
    fn absent_seam_answers_false_only_at_the_third_branch() {
        let ocean = parameters(true, Some("minecraft:deep_ocean"));
        assert!(!Condition::of("minecraft:is_ocean").holds(&ocean, &Absent));
        assert!(Condition::any().holds(&ocean, &Absent));
    }

    /// `Parameters::of` sur le seul contexte qu'un mod peut fabriquer
    /// (`LootContext::new`, sans entité ni biome) : branche 2 pour un tag,
    /// branche 1 pour `any()` — exactement les deux branches atteignables
    /// sans fabriquer d'entité (cf. `research_unlocks/MANQUANT.md` §5).
    #[test]
    fn parameters_of_an_empty_context_reach_only_the_first_two_branches() {
        let ctx = mod_api::LootContext::new(7);
        let parameters = Parameters::of(&ctx);
        assert_eq!(parameters, Parameters::default());
        assert!(Condition::any().holds(&parameters, &Absent));
        assert!(!Condition::of("minecraft:is_ocean").holds(&parameters, &Absent));
    }

    /// Le consommateur réel : le tableau livré nomme ce genre une fois, avec
    /// `minecraft:is_ocean`, dans le même `any_of` que `research_unlocked`
    /// (`fisherman.json:19-23`), et cette condition se relit en [`Condition::of`].
    #[test]
    fn the_shipped_loot_table_names_this_kind_with_the_ocean_tag() {
        let document = serde_json_value(FISHERMAN);
        let mut found = Vec::new();
        collect_kind(&document, KIND, &mut found);
        assert_eq!(found.len(), 1, "one condition of this kind in the table");
        assert_eq!(
            Condition::read(&found[0]),
            Ok(Condition::of("minecraft:is_ocean"))
        );

        let treasure = document["pools"][0]["entries"]
            .as_array()
            .expect("entries is a list")
            .iter()
            .find(|entry| entry["value"] == "minecolonies:fisherman/treasure")
            .expect("the treasure entry exists");
        let terms = treasure["condition"]["terms"]
            .as_array()
            .expect("terms is a list");
        assert_eq!(terms.len(), 2);
        assert!(
            terms
                .iter()
                .any(|term| term["type"] == crate::research_unlocks::KIND),
            "the research is the other way in"
        );
    }

    fn serde_json_value(text: &str) -> Value {
        mod_api::serde_json::from_str(text).expect("a literal in a test is valid JSON")
    }

    /// Les conditions d'un document qui portent ce `type`, où qu'elles soient.
    fn collect_kind(value: &Value, kind: &str, found: &mut Vec<Value>) {
        match value {
            Value::Object(object) => {
                if object.get("type").and_then(Value::as_str) == Some(kind) {
                    found.push(value.clone());
                }
                for nested in object.values() {
                    collect_kind(nested, kind, found);
                }
            }
            Value::Array(items) => {
                for item in items {
                    collect_kind(item, kind, found);
                }
            }
            _ => {}
        }
    }
}
