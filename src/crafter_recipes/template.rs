//! `recipe-template` : un fichier décrit **une famille** de recettes, développée en une recette par
//! item d'un tag.
//!
//! Java référence : `CustomRecipe.parseTemplate` (`:402-439`), `parseArrayOrStringFilter`
//! (`:441-460`), `populateTemplate` (`:462-558`), `populateTemplateItem` (`:560-572`), et la
//! substitution elle-même, `ItemStackUtils.parseIdTemplate` (`:845-868`) avec son motif
//! `:66-68`.
//!
//! # La substitution, recopiée
//!
//! ```text
//! [NS]           → le namespace de l'item du tag      (ItemStackUtils.java:856)
//! [PATH]         → son chemin                          (:863)
//! [PATH:a=b]     → son chemin, « a » remplacé par « b » (:861)
//! ```
//!
//! Le motif est `\[PATH(?::([^=]*)=([^]]*))?]` (`:68`) : le `a` ne peut pas contenir `=`, le `b`
//! peut. Le remplacement est un `String.replace` littéral, donc **toutes** les occurrences du `a`
//! y passent — `[PATH:_log=_wood]` sur `stripped_oak_log` donne `stripped_oak_wood`.
//!
//! # Le filtre
//!
//! `filter` est soit un objet `{include, exclude}`, soit une règle d'inclusion seule (`:411-421`).
//! Chaque règle est une chaîne ou un tableau de chaînes, testées par `contains` sur l'id **entière**
//! (`:451-459`) : `"_log"` attrape `minecraft:oak_log` comme `minecraft:stripped_oak_log`, d'où le
//! `exclude` des deux gabarits livrés.
//!
//! Une règle absente vaut « tout » pour `include` et « rien » pour `exclude` (`:443-448`, avec le
//! `defaultResult` que l'appelant passe : `true` en `:414`, `false` en `:415`).
//!
//! # Ce que devient un candidat
//!
//! Pour chaque item du tag qui passe le filtre (`:425-436`) :
//!
//! | propriété | échec de substitution | Java |
//! | --- | --- | --- |
//! | `inputs[].item` | le candidat entier est rejeté | `:470-488` |
//! | `result` | le candidat entier est rejeté | `:490-499` |
//! | `additional-output[].item` | le candidat entier est rejeté | `:501-519` |
//! | `alternate-output[].item` | **seule cette alternative** est retirée | `:521-541` |
//!
//! Puis un candidat sans `result`, sans `loot-table` et sans alternative est rejeté (`:543-551`) —
//! c'est ce qui arrive à un item dont toutes les alternatives ont été retirées.

use super::format::{
    self, ALTERNATE_PROP, FILTER_PROP, INPUTS_PROP, ITEM_PROP, LOOT_TABLE_PROP, RESULT_PROP,
    Refusal, SECONDARY_PROP, TAG_PROP,
};
use super::ItemFacts;
use mod_api::serde_json::Value;
use mod_api::Identifier;

/// Le remplacement du namespace (`ItemStackUtils.java:856`).
pub const NS_PLACEHOLDER: &str = "[NS]";
/// Le début du remplacement de chemin (`ItemStackUtils.java:68`).
pub const PATH_PREFIX: &str = "[PATH";
/// La clé d'inclusion du filtre (`CustomRecipe.java:414`).
pub const INCLUDE_PROP: &str = "include";
/// La clé d'exclusion du filtre (`CustomRecipe.java:415`).
pub const EXCLUDE_PROP: &str = "exclude";

/// Une règle de filtre : une liste de sous-chaînes, ou le défaut de l'appelant.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum FilterRule {
    /// La propriété est absente : la règle est le `defaultResult` de l'appelant
    /// (`CustomRecipe.java:443-448`).
    #[default]
    Default,
    /// Une chaîne ou un tableau : l'id passe dès qu'elle contient une des sous-chaînes
    /// (`:449-459`). Un tableau vide ne laisse rien passer.
    Contains(Vec<String>),
}

impl FilterRule {
    /// `parseArrayOrStringFilter` (`:441-460`).
    pub fn parse(rule: Option<&Value>) -> Self {
        match rule {
            None | Some(Value::Null) => FilterRule::Default,
            Some(Value::Array(entries)) => FilterRule::Contains(
                entries
                    .iter()
                    .filter_map(|entry| entry.as_str().map(str::to_owned))
                    .collect(),
            ),
            Some(Value::String(text)) => FilterRule::Contains(vec![text.clone()]),
            // Java lève sur un objet (`JsonElement.getAsString`) ; une règle illisible ne laisse
            // rien passer plutôt que de tout laisser passer.
            Some(_) => FilterRule::Contains(Vec::new()),
        }
    }

    /// `id.contains(…)` pour une sous-chaîne, `default` quand la règle est absente.
    pub fn matches(&self, id: &str, default: bool) -> bool {
        match self {
            FilterRule::Default => default,
            FilterRule::Contains(needles) => needles.iter().any(|needle| id.contains(needle.as_str())),
        }
    }
}

/// Le filtre d'un gabarit : `include.test(id) && !exclude.test(id)` (`CustomRecipe.java:416`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// La règle d'inclusion, « tout » par défaut.
    pub include: FilterRule,
    /// La règle d'exclusion, « rien » par défaut.
    pub exclude: FilterRule,
}

impl Filter {
    /// `CustomRecipe.java:411-421`.
    pub fn parse(filter: Option<&Value>) -> Self {
        match filter {
            Some(Value::Object(map)) => Filter {
                include: FilterRule::parse(map.get(INCLUDE_PROP)),
                exclude: FilterRule::parse(map.get(EXCLUDE_PROP)),
            },
            // Pas d'objet : la valeur entière sert de règle d'inclusion (`:420`).
            other => Filter {
                include: FilterRule::parse(other),
                exclude: FilterRule::Default,
            },
        }
    }

    /// L'id passe-t-il ?
    pub fn accepts(&self, id: &str) -> bool {
        self.include.matches(id, true) && !self.exclude.matches(id, false)
    }
}

/// Un `recipe-template` lu, avant développement.
#[derive(Clone, Debug, PartialEq)]
pub struct Template {
    /// L'id du gabarit : le chemin du fichier (`minecolonies:lumberjack/strip_logs`).
    pub id: String,
    /// Le fichier, pour nommer un refus.
    pub file: String,
    /// Le tag dont les items deviennent les recettes (`CustomRecipe.java:407`).
    pub tag: String,
    /// Le corps de recette, recopié pour chaque item (`:408`).
    pub recipe: Value,
    /// Le filtre d'ids (`:411-421`).
    pub filter: Filter,
}

/// Une recette développée : l'id qu'elle prend et le JSON substitué, prêt pour
/// [`format::parse`].
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    /// `namespace:chemin-du-gabarit/namespace/item` (`CustomRecipe.java:430`).
    pub recipe_id: String,
    /// Le corps de recette, propriétés substituées.
    pub json: Value,
}

/// Ce qu'un gabarit donne sur une liste d'items.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Expansion {
    /// Les recettes produites.
    pub recipes: Vec<Candidate>,
    /// Les candidats rejetés — une entrée nommée par item.
    pub refused: Vec<Refusal>,
    /// Les alternatives retirées d'un candidat gardé (`CustomRecipe.java:533-537`).
    pub dropped_alternates: Vec<Refusal>,
}

/// `CustomRecipe.parseTemplate` en deux temps : lire le gabarit (`:402-421`), puis le développer.
///
/// `id` est l'id du fichier (`minecolonies:lumberjack/strip_logs`), `file` le fichier lui-même :
/// Java ne les distingue pas, le port si, pour qu'un refus nomme le fichier que l'auteur ouvre.
pub fn parse_template(id: &str, file: &str, json: &Value) -> Result<Template, Refusal> {
    // `:407` — `GsonHelper.getAsString(templateJson, RECIPE_TAG)` lève quand la clé manque, et
    // `JsonParseException` est attrapée par l'écouteur : le fichier est sauté, la rechargée tient.
    let Some(tag_text) = json.get(TAG_PROP) else {
        return Err(Refusal::TemplateWithoutTag {
            file: file.to_owned(),
        });
    };
    let tag = match tag_text.as_str() {
        Some(text) => text.to_owned(),
        None => {
            return Err(Refusal::NotAString {
                file: file.to_owned(),
                field: TAG_PROP.to_owned(),
            });
        }
    };
    let tag = match Identifier::parse(&tag) {
        Ok(parsed) if !parsed.path().is_empty() => parsed.to_string(),
        _ => {
            return Err(Refusal::NotAnIdentifier {
                file: file.to_owned(),
                field: TAG_PROP.to_owned(),
                text: tag,
            });
        }
    };
    // `:408` — `GsonHelper.getAsJsonObject` lève de même quand `recipe` manque.
    let Some(recipe) = json.get(format::TYPE_RECIPE) else {
        return Err(Refusal::TemplateWithoutRecipe {
            file: file.to_owned(),
        });
    };
    if !recipe.is_object() {
        return Err(Refusal::TemplateWithoutRecipe {
            file: file.to_owned(),
        });
    }
    Ok(Template {
        id: id.to_owned(),
        file: file.to_owned(),
        tag,
        recipe: recipe.clone(),
        filter: Filter::parse(json.get(FILTER_PROP)),
    })
}

/// `CustomRecipe.parseTemplate` (`:402-439`), développement compris.
///
/// L'ordre des items est celui des [`ItemFacts::tag_items`] de l'appelant : Java parcourt la
/// collection du tag (`:425`), le port ne retrie rien.
pub fn expand(template: &Template, items: &dyn ItemFacts) -> Expansion {
    let mut expansion = Expansion::default();
    let base = match Identifier::parse(&template.id) {
        Ok(id) if !id.path().is_empty() => id,
        _ => {
            expansion.refused.push(Refusal::NotAnIdentifier {
                file: template.file.clone(),
                field: "id".to_owned(),
                text: template.id.clone(),
            });
            return expansion;
        }
    };

    for item in items.tag_items(&template.tag) {
        // `:427-428` — hors filtre, l'item ne donne rien.
        if !template.filter.accepts(&item) {
            continue;
        }
        // `:430` — l'id se construit sur le namespace et le chemin du gabarit, puis sur ceux de
        // l'item : `minecolonies:lumberjack/strip_logs/minecraft/oak_log`.
        let recipe_id = match Identifier::parse(&item) {
            Ok(parsed) if !parsed.path().is_empty() => format!(
                "{}:{}/{}/{}",
                base.namespace(),
                base.path(),
                parsed.namespace(),
                parsed.path()
            ),
            _ => {
                expansion.refused.push(Refusal::NotAnIdentifier {
                    file: template.file.clone(),
                    field: "item".to_owned(),
                    text: item.clone(),
                });
                continue;
            }
        };

        let mut dropped = Vec::new();
        match populate(template, &item, items, &mut dropped) {
            // `:431-435` — le candidat devient une recette par `parse`.
            Ok(json) => expansion.recipes.push(Candidate { recipe_id, json }),
            Err(refusal) => expansion.refused.push(refusal),
        }
        expansion.dropped_alternates.extend(dropped);
    }
    expansion
}

/// `populateTemplate` (`:462-558`) : le corps de recette substitué pour `item`, ou le refus qui
/// rejette ce candidat.
///
/// `dropped` reçoit les alternatives retirées d'un candidat **gardé** (`:521-541`) : ce n'est pas
/// un refus du fichier, seulement une sortie qui n'existe pas dans cette version du jeu.
fn populate(
    template: &Template,
    item: &str,
    items: &dyn ItemFacts,
    dropped: &mut Vec<Refusal>,
) -> Result<Value, Refusal> {
    let base = match Identifier::parse(item) {
        Ok(id) => id,
        Err(_) => {
            return Err(Refusal::NotAnItem {
                file: template.file.clone(),
                field: "item".to_owned(),
                text: item.to_owned(),
            });
        }
    };
    let mut json = template.recipe.clone();

    // `:470-488` — un ingrédient qui ne se substitue pas en item rejette le candidat.
    substitute_array(&mut json, INPUTS_PROP, &base, items, template, None)?;
    // `:490-499` — la sortie principale aussi.
    if let Err(text) = substitute_property(&mut json, RESULT_PROP, &base, items) {
        return Err(Refusal::NotAnItem {
            file: template.file.clone(),
            field: RESULT_PROP.to_owned(),
            text,
        });
    }
    // `:501-519` — les sorties en plus aussi.
    substitute_array(&mut json, SECONDARY_PROP, &base, items, template, None)?;
    // `:521-541` — une alternative qui ne se substitue pas est retirée, le candidat reste.
    substitute_array(
        &mut json,
        ALTERNATE_PROP,
        &base,
        items,
        template,
        Some(dropped),
    )?;

    // `:543-551` — rien à produire : le candidat est rejeté.
    let has_result = json.get(RESULT_PROP).is_some();
    let has_loot = json.get(LOOT_TABLE_PROP).is_some();
    let no_alternates = json
        .get(ALTERNATE_PROP)
        .and_then(Value::as_array)
        .is_none_or(|entries| entries.is_empty());
    if !has_result && !has_loot && no_alternates {
        return Err(Refusal::NoOutputs {
            file: template.file.clone(),
            item: item.to_owned(),
        });
    }

    Ok(json)
}

/// Substitue `prop` dans chaque objet d'un tableau (`:470-488`, `:501-519`, `:521-541`).
///
/// Avec `dropped`, une entrée qui ne nomme aucun item est **retirée** du tableau et notée dans
/// `dropped` ; sans, elle rejette le candidat.
fn substitute_array(
    json: &mut Value,
    prop: &str,
    base: &Identifier,
    items: &dyn ItemFacts,
    template: &Template,
    dropped: Option<&mut Vec<Refusal>>,
) -> Result<(), Refusal> {
    let Some(entries) = json.get_mut(prop).and_then(Value::as_array_mut) else {
        return Ok(());
    };
    match dropped {
        None => {
            for entry in entries.iter_mut() {
                if !entry.is_object() {
                    continue;
                }
                if let Err(text) = substitute_property(entry, ITEM_PROP, base, items) {
                    return Err(Refusal::NotAnItem {
                        file: template.file.clone(),
                        field: prop.to_owned(),
                        text,
                    });
                }
            }
        }
        Some(dropped) => {
            let mut kept = Vec::with_capacity(entries.len());
            for mut entry in entries.drain(..) {
                if !entry.is_object() {
                    kept.push(entry);
                    continue;
                }
                match substitute_property(&mut entry, ITEM_PROP, base, items) {
                    Ok(_) => kept.push(entry),
                    Err(text) => dropped.push(Refusal::NotAnItem {
                        file: template.file.clone(),
                        field: prop.to_owned(),
                        text,
                    }),
                }
            }
            *entries = kept;
        }
    }
    Ok(())
}

/// `populateTemplateItem` (`:560-572`) : remplace `prop` par le texte substitué.
///
/// `Ok(None)` quand la propriété manque (Java rend `(true, null)` sans rien écrire), `Ok(Some)` avec
/// le texte écrit, `Err` avec le texte substitué quand il ne nomme aucun item — c'est le
/// `(false, …)` de `parseIdTemplate` (`ItemStackUtils.java:866`).
fn substitute_property(
    object: &mut Value,
    prop: &str,
    base: &Identifier,
    items: &dyn ItemFacts,
) -> Result<Option<String>, String> {
    let Some(map) = object.as_object_mut() else {
        return Ok(None);
    };
    let Some(current) = map.get(prop) else {
        return Ok(None);
    };
    let text = match current {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        Value::Bool(value) => value.to_string(),
        // Un objet ou un tableau ne peut pas être une id : Java lève ici.
        Value::Null | Value::Array(_) | Value::Object(_) => return Ok(None),
    };
    let substituted = substitute(&text, base);
    let (id, _nbt) = format::split_nbt(&substituted);
    let names_item = match Identifier::parse(id) {
        Ok(parsed) if !parsed.path().is_empty() => items.is_item(&parsed.to_string()),
        _ => false,
    };
    if !names_item {
        return Err(substituted);
    }
    map.insert(prop.to_owned(), Value::String(substituted.clone()));
    Ok(Some(substituted))
}

/// `ItemStackUtils.parseIdTemplate` (`:845-868`), sans le test de registre.
///
/// Le texte rendu garde son tag SNBT, comme celui que Java réécrit dans le JSON (`:867`) : la
/// coupure se fait sur le texte d'origine, avant substitution (`:853-854`).
pub fn substitute(value: &str, base: &Identifier) -> String {
    let (head, nbt) = format::split_nbt(value);
    let head = head.replace(NS_PLACEHOLDER, base.namespace());
    let mut out = replace_path(&head, base.path());
    if let Some(nbt) = nbt {
        out.push_str(nbt);
    }
    out
}

/// Le remplacement de chemin, motif `\[PATH(?::([^=]*)=([^]]*))?]` (`ItemStackUtils.java:68`).
///
/// Un `[PATH` qui n'est suivi ni de `]` ni de `:` ne correspond pas au motif et reste tel quel,
/// comme `Matcher.replaceAll` laisse intact ce qu'il n'a pas reconnu.
fn replace_path(text: &str, path: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(PATH_PREFIX) {
        out.push_str(&rest[..at]);
        let after = &rest[at + PATH_PREFIX.len()..];
        if let Some(tail) = after.strip_prefix(']') {
            out.push_str(path);
            rest = tail;
        } else if let Some(after_colon) = after.strip_prefix(':') {
            let Some(equal) = after_colon.find('=') else {
                // Pas de `=` : le motif ne correspond pas (`[^=]*` ne peut pas finir la branche).
                out.push_str(PATH_PREFIX);
                rest = after;
                continue;
            };
            let from = &after_colon[..equal];
            let tail = &after_colon[equal + 1..];
            let Some(close) = tail.find(']') else {
                out.push_str(PATH_PREFIX);
                rest = after;
                continue;
            };
            out.push_str(&path.replace(from, &tail[..close]));
            rest = &tail[close + 1..];
        } else {
            out.push_str(PATH_PREFIX);
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafter_recipes::fixtures::Items;
    use mod_api::serde_json::from_str;

    /// Un gabarit qui n'existe dans aucun pack : il ne sert qu'à nommer un refus.
    const TEMPLATE: &str = "minecolonies:test/gabarit";

    /// Les deux gabarits que le port livre, lus tels quels : ce sont eux que le jeu chargera.
    const STRIP_LOGS: &str =
        include_str!("../../data/minecolonies/crafterrecipes/lumberjack/strip_logs.json");
    const STRIP_STEMS: &str =
        include_str!("../../data/minecolonies/crafterrecipes/lumberjack/strip_stems.json");

    fn json(text: &str) -> Value {
        from_str(text).expect("un littéral de test est du JSON")
    }

    fn base() -> Identifier {
        Identifier::parse("minecraft:oak_log").expect("une id")
    }

    fn items_of(candidate: &Value, property: &str) -> Vec<String> {
        candidate
            .get(property)
            .and_then(Value::as_array)
            .expect("un tableau d'entrées")
            .iter()
            .filter_map(|entry| entry.get(ITEM_PROP).and_then(Value::as_str))
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn le_namespace_et_le_chemin_se_substituent() {
        assert_eq!(substitute("[NS]:[PATH]", &base()), "minecraft:oak_log");
    }

    #[test]
    fn un_remplacement_de_chemin_ne_touche_que_le_morceau_demande() {
        assert_eq!(
            substitute("[NS]:[PATH:_log=_wood]", &base()),
            "minecraft:oak_wood"
        );
        assert_eq!(
            substitute("[NS]:stripped_[PATH:_log=_wood]", &base()),
            "minecraft:stripped_oak_wood"
        );
        // `String.replace` remplace **toutes** les occurrences, comme Java.
        assert_eq!(
            substitute("[NS]:[PATH:oak=fir]", &base()),
            "minecraft:fir_log"
        );
    }

    #[test]
    fn un_chemin_incomplet_reste_tel_quel() {
        assert_eq!(substitute("[NS]:[PATHfoo]", &base()), "minecraft:[PATHfoo]");
        // Pas de `=` : le motif ne correspond pas.
        assert_eq!(substitute("[NS]:[PATH:a", &base()), "minecraft:[PATH:a");
    }

    #[test]
    fn le_tag_snbt_reste_attache() {
        assert_eq!(
            substitute("[NS]:[PATH]{Damage: 1}", &base()),
            "minecraft:oak_log{Damage: 1}"
        );
    }

    #[test]
    fn un_filtre_absent_prend_tout_et_n_exclut_rien() {
        let filter = Filter::parse(None);
        assert!(filter.accepts("minecraft:oak_log"));
        assert!(filter.accepts("minecolonies:nimporte_quoi"));
    }

    #[test]
    fn le_filtre_des_gabarits_livres_choisit_les_bons_items() {
        // strip_logs : {"include": ["_log"], "exclude": ["stripped_"]}
        let logs = parse_template("minecolonies:lumberjack/strip_logs", "minecolonies:lumberjack/strip_logs", &json(STRIP_LOGS))
            .expect("le gabarit livré se lit")
            .filter;
        assert!(logs.accepts("minecraft:oak_log"));
        assert!(!logs.accepts("minecraft:stripped_oak_log"), "exclude");
        assert!(!logs.accepts("minecraft:oak_wood"), "include");
        assert!(!logs.accepts("minecraft:crimson_stem"), "include");

        // strip_stems : {"include": "_stem", "exclude": "stripped_"} — deux chaînes, pas deux tableaux.
        let stems = parse_template("minecolonies:lumberjack/strip_stems", "minecolonies:lumberjack/strip_stems", &json(STRIP_STEMS))
            .expect("le gabarit livré se lit")
            .filter;
        assert!(stems.accepts("minecraft:crimson_stem"));
        assert!(!stems.accepts("minecraft:stripped_crimson_stem"));
        assert!(!stems.accepts("minecraft:oak_log"));
    }

    #[test]
    fn un_gabarit_sans_tag_est_refuse() {
        let refusal = parse_template(
            TEMPLATE,
            TEMPLATE,
            &json(r#"{"type": "recipe-template", "recipe": {}}"#),
        )
        .expect_err("un gabarit sans tag ne développe rien");
        assert_eq!(
            refusal,
            Refusal::TemplateWithoutTag {
                file: TEMPLATE.to_owned()
            }
        );
    }

    #[test]
    fn un_gabarit_sans_recette_est_refuse() {
        let refusal = parse_template(
            TEMPLATE,
            TEMPLATE,
            &json(r#"{"type": "recipe-template", "tag": "minecraft:logs"}"#),
        )
        .expect_err("un gabarit sans recipe ne développe rien");
        assert_eq!(
            refusal,
            Refusal::TemplateWithoutRecipe {
                file: TEMPLATE.to_owned()
            }
        );
    }

    #[test]
    fn un_candidat_qui_ne_produit_rien_est_refuse() {
        let template = parse_template(
            TEMPLATE,
            TEMPLATE,
            &json(
                r#"{"tag": "minecraft:logs",
                    "recipe": {"crafter": "lumberjack_custom", "inputs": [{"item": "[NS]:[PATH]"}]}}"#,
            ),
        )
        .expect("le gabarit se lit");
        let items = Items::new(&["minecraft:oak_log"]).with_tag("minecraft:logs", &["minecraft:oak_log"]);
        let expansion = expand(&template, &items);
        assert!(expansion.recipes.is_empty());
        assert_eq!(
            expansion.refused,
            vec![Refusal::NoOutputs {
                file: TEMPLATE.to_owned(),
                item: "minecraft:oak_log".to_owned()
            }]
        );
    }

    #[test]
    fn un_ingredient_qui_ne_nomme_aucun_item_rejette_le_candidat() {
        let template = parse_template(
            TEMPLATE,
            TEMPLATE,
            &json(
                r#"{"tag": "minecraft:logs",
                    "recipe": {"inputs": [{"item": "[NS]:pas_[PATH]"}], "result": "[NS]:[PATH]"}}"#,
            ),
        )
        .expect("le gabarit se lit");
        let items = Items::new(&["minecraft:oak_log"]).with_tag("minecraft:logs", &["minecraft:oak_log"]);
        let expansion = expand(&template, &items);
        assert!(expansion.recipes.is_empty());
        match &expansion.refused[0] {
            Refusal::NotAnItem { field, text, .. } => {
                assert_eq!(field, INPUTS_PROP);
                assert_eq!(text, "minecraft:pas_oak_log");
            }
            other => panic!("refus inattendu : {other:?}"),
        }
    }

    #[test]
    fn un_gabarit_livre_se_developpe_avec_son_id_complet() {
        let template = parse_template(
            "minecolonies:lumberjack/strip_logs",
            "minecolonies:lumberjack/strip_logs",
            &json(STRIP_LOGS),
        )
        .expect("le gabarit livré se lit");
        let items = Items::new(&[
            "minecraft:oak_log",
            "minecraft:stripped_oak_log",
            "minecraft:oak_wood",
            "minecraft:stripped_oak_wood",
        ])
        .with_tag(
            "minecraft:logs",
            &["minecraft:oak_log", "minecraft:oak_wood", "minecraft:stripped_oak_log"],
        );
        let expansion = expand(&template, &items);
        assert_eq!(expansion.recipes.len(), 1, "seul oak_log passe le filtre");
        assert!(expansion.refused.is_empty());
        assert!(expansion.dropped_alternates.is_empty());

        let candidate = &expansion.recipes[0];
        assert_eq!(
            candidate.recipe_id,
            "minecolonies:lumberjack/strip_logs/minecraft/oak_log"
        );
        assert_eq!(
            items_of(&candidate.json, ALTERNATE_PROP),
            vec!["minecraft:stripped_oak_log", "minecraft:oak_wood", "minecraft:stripped_oak_wood"]
        );
    }

    #[test]
    fn une_alternative_sans_item_est_retiree_et_le_candidat_reste() {
        let template = parse_template(
            "minecolonies:lumberjack/strip_stems",
            "minecolonies:lumberjack/strip_stems",
            &json(STRIP_STEMS),
        )
        .expect("le gabarit livré se lit");
        // Le monde réel n'a ni `crimson_wood` ni `stripped_crimson_wood` : deux alternatives tombent.
        let items = Items::new(&[
            "minecraft:crimson_stem",
            "minecraft:stripped_crimson_stem",
            "minecraft:crimson_hyphae",
            "minecraft:stripped_crimson_hyphae",
        ])
        .with_tag("minecraft:logs", &["minecraft:crimson_stem"]);
        let expansion = expand(&template, &items);
        assert_eq!(expansion.recipes.len(), 1);
        assert_eq!(
            items_of(&expansion.recipes[0].json, ALTERNATE_PROP),
            vec![
                "minecraft:stripped_crimson_stem",
                "minecraft:crimson_hyphae",
                "minecraft:stripped_crimson_hyphae"
            ]
        );
        assert_eq!(expansion.dropped_alternates.len(), 2);
        for dropped in &expansion.dropped_alternates {
            assert!(matches!(dropped, Refusal::NotAnItem { .. }), "{dropped:?}");
        }
    }
}
