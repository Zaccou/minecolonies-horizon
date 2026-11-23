//! La table des recettes d'artisan : ce que `CustomRecipeManager` tient, et ce que
//! `CrafterRecipeListener` en fait.
//!
//! Java référence : `CustomRecipeManager` (un singleton, ~400 lignes) pour la table, et
//! `CrafterRecipeListener.apply` (`:43-73`) pour la lecture du dossier.
//!
//! # La table, en trois morceaux
//!
//! | morceau | question | Java |
//! | --- | --- | --- |
//! | par artisan | que sait faire `baker_smelting` ? | `recipeMap`, `:46`, `:152-157` |
//! | par sortie | qui produit `minecraft:bread` ? | `recipeOutputMap`, `:51`, `:172-233` |
//! | à retirer | quelles recettes un `remove` a-t-il retirées ? | `removedRecipes`, `:57`, `:249-275` |
//!
//! Et deux choses **différées**, dans l'ordre où Java les diffère :
//!
//! 1. les **gabarits** (`recipeTemplates`, `:67`, `:128-132`) attendent que les tags soient
//!    chargés : `resolveTemplates` (`:282-297`) est appelé juste après les écouteurs de données,
//!    côté serveur seulement (`DataPackSyncEventHandler.java:56`) ;
//! 2. les **retraits** (`:115-121`) ne s'appliquent qu'au premier accès à la table (`:154`,
//!    `removeRecipes`), parce qu'un `remove` peut viser une recette d'un autre pack, lu plus tard.
//!
//! # L'ordre d'un passage
//!
//! `apply` (`:43-69`) fait un seul passage sur les fichiers et bascule sur `type` (`:50-63`) :
//! `recipe` et `recipe-multi-out` vont à `parse`/`addRecipe`, `recipe-template` à
//! `addRecipeTemplate`, `remove` à `removeRecipe`, et **rien** ne traite `recipe-multi-in` — la
//! constante existe (`CustomRecipe.java:62`) mais aucune branche ne la lit.
//!
//! Une erreur de lecture est attrapée par fichier (`:65-68`) et le passage continue : c'est déjà
//! la règle du port, étendue aux refus que Java laisse sortir de `apply` (voir
//! [`super::format::Refusal`]).
//!
//! # Une divergence assumée : l'index par sortie
//!
//! Java indexe par **item résolu** (`:51`, `:96-108`), donc toute sortie qui n'existe pas dans le
//! jeu atterrit sous `minecraft:air` — deux recettes aux sorties inconnues et différentes se
//! retrouvent sous la même clé. Le port indexe par **l'id écrit** : l'index reste lisible, et la
//! différence ne porte que sur des recettes qui ne produisent rien de plaçable de toute façon.
//!
//! Java ne dédoublonne pas non plus cet index : une recette dont deux alternatives partagent un item
//! y figure deux fois. Le port fait pareil (recopié, pas corrigé).

use super::format::{self, Recipe, Refusal};
use super::template::{self, Template};
use super::ItemFacts;
use mod_api::serde_json::Value;
use mod_api::Identifier;
use std::collections::BTreeMap;

/// Un fichier du dossier, tel que l'écouteur le reçoit.
///
/// `id` est l'id de datapack, `crafterrecipes/` retiré — `minecolonies:lumberjack/strip_logs` pour
/// `data/minecolonies/crafterrecipes/lumberjack/strip_logs.json` : c'est ce que
/// `SimpleJsonResourceReloadListener` construit (`CrafterRecipeListener.java:27-32`) et ce que
/// `ServerReloadContext::list` rend (`…/world/server_reload.rs:57-64`).
#[derive(Clone, Copy, Debug)]
pub struct DataFile<'a> {
    /// L'id de datapack du fichier.
    pub id: &'a str,
    /// Son contenu.
    pub text: &'a str,
}

/// Ce qu'un passage sur un dossier a fait.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoadReport {
    /// Fichiers présentés.
    pub files: usize,
    /// Recettes ajoutées à la table.
    pub recipes: usize,
    /// Gabarits mis de côté, à développer par [`CrafterRecipes::resolve_templates`].
    pub templates: usize,
    /// Ordres de retrait enregistrés.
    pub removals: usize,
    /// Fichiers refusés, un refus nommé chacun.
    pub skipped: Vec<Refusal>,
}

/// Ce qu'un développement de gabarits a donné.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resolution {
    /// Recettes ajoutées à la table.
    pub added: usize,
    /// Candidats refusés.
    pub refused: Vec<Refusal>,
    /// Alternatives retirées d'un candidat gardé : une sortie qui n'existe pas dans cette version
    /// du jeu (`CustomRecipe.java:533-537`), pas une erreur.
    pub dropped_alternates: Vec<Refusal>,
}

/// Les recettes d'artisan chargées, rangées comme `CustomRecipeManager` les range.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CrafterRecipes {
    /// `recipeMap` (`:46`) : artisan → id → recette.
    by_crafter: BTreeMap<String, BTreeMap<String, Recipe>>,
    /// `recipeOutputMap` (`:51`) : id d'item → ids de recettes, doublons compris.
    by_output: BTreeMap<String, Vec<String>>,
    /// `removedRecipes` (`:57`) : les retraits qui attendent le premier accès.
    removed: Vec<String>,
    /// `recipeTemplates` (`:67`) : les gabarits qui attendent les tags.
    templates: Vec<Template>,
}

impl CrafterRecipes {
    /// Une table vide (`reset`, `:138-145`).
    pub fn new() -> Self {
        Self::default()
    }

    /// Ajoute une recette (`addRecipe`, `:87-109`).
    pub fn add_recipe(&mut self, recipe: Recipe) {
        let id = recipe.recipe_id.clone();
        let crafter = recipe.crafter.clone();
        // `:96-108` — la sortie principale, puis chaque alternative. Pas de doublon retiré.
        if let Some(result) = &recipe.result {
            self.by_output
                .entry(result.item.clone())
                .or_default()
                .push(id.clone());
        }
        for alt in &recipe.alt_outputs {
            self.by_output
                .entry(alt.item.clone())
                .or_default()
                .push(id.clone());
        }
        // `:89-94` — une recette déjà connue sous le même id est remplacée.
        self.by_crafter
            .entry(crafter)
            .or_default()
            .insert(id, recipe);
    }

    /// Met un gabarit de côté (`addRecipeTemplate`, `:128-132`).
    pub fn add_template(&mut self, template: Template) {
        self.templates.push(template);
    }

    /// Enregistre un retrait (`removeRecipe`, `:115-121`), appliqué au premier accès.
    pub fn remove_recipe(&mut self, id: String) {
        if !self.removed.contains(&id) {
            self.removed.push(id);
        }
    }

    /// Développe les gabarits en attente, une fois les tags connus (`resolveTemplates`,
    /// `:282-297`), puis vide la liste — comme le `recipeTemplates.clear()` de `:297`.
    pub fn resolve_templates(&mut self, items: &dyn ItemFacts) -> Resolution {
        let mut resolution = Resolution::default();
        for template in std::mem::take(&mut self.templates) {
            let expansion = template::expand(&template, items);
            resolution.refused.extend(expansion.refused);
            resolution.dropped_alternates.extend(expansion.dropped_alternates);
            for candidate in expansion.recipes {
                match format::parse(&candidate.recipe_id, &template.file, &candidate.json, items) {
                    Ok(recipe) => {
                        self.add_recipe(recipe);
                        resolution.added += 1;
                    }
                    Err(refusal) => resolution.refused.push(refusal),
                }
            }
        }
        resolution
    }

    /// Les recettes d'un artisan (`getRecipes`, `:152-157`), retraits appliqués.
    ///
    /// Java rend un `HashSet` — donc sans ordre. Le port rend l'ordre des ids, stable, ce qui rend
    /// une comparaison possible.
    pub fn recipes(&mut self, crafter: &str) -> Vec<&Recipe> {
        self.apply_removals();
        self.by_crafter
            .get(crafter)
            .map(|recipes| recipes.values().collect())
            .unwrap_or_default()
    }

    /// Toutes les recettes, par artisan (`getAllRecipes`, `:162-165`).
    pub fn all(&self) -> &BTreeMap<String, BTreeMap<String, Recipe>> {
        &self.by_crafter
    }

    /// Les recettes qui produisent cet item, en sortie principale ou alternative
    /// (`getRecipeByOutput`, `:172-233`), retraits appliqués.
    ///
    /// Java compare aussi le compte et le NBT (`ItemStack.matches`, `:192`) ; le port s'arrête à
    /// l'item, cette comparaison appartenant au système de requêtes qui, lui, tient des
    /// `ItemStorage`.
    pub fn by_output(&mut self, item: &str) -> Vec<&Recipe> {
        self.apply_removals();
        let Some(ids) = self.by_output.get(item) else {
            return Vec::new();
        };
        ids.iter().filter_map(|id| self.find(id)).collect()
    }

    /// Le nombre de recettes en table (`:71-72`).
    pub fn len(&self) -> usize {
        self.by_crafter.values().map(BTreeMap::len).sum()
    }

    /// Vrai quand la table est vide.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Les gabarits qui attendent encore les tags.
    pub fn pending_templates(&self) -> usize {
        self.templates.len()
    }

    /// Les retraits qui attendent le premier accès.
    pub fn pending_removals(&self) -> usize {
        self.removed.len()
    }

    /// Une recette par son id, quel que soit son artisan.
    fn find(&self, id: &str) -> Option<&Recipe> {
        self.by_crafter.values().find_map(|recipes| recipes.get(id))
    }

    /// `removeRecipes` (`:249-275`) : le premier artisan qui connaît l'id perd la recette, et ses
    /// sorties sortent de l'index.
    fn apply_removals(&mut self) {
        for id in std::mem::take(&mut self.removed) {
            // `:255-258` — un seul artisan, le premier trouvé.
            let Some(crafter) = self
                .by_crafter
                .iter()
                .find(|(_, recipes)| recipes.contains_key(&id))
                .map(|(crafter, _)| crafter.clone())
            else {
                continue;
            };
            let Some(recipe) = self
                .by_crafter
                .get_mut(&crafter)
                .and_then(|recipes| recipes.remove(&id))
            else {
                continue;
            };
            // `:262-268` — les sorties aussi, une entrée chacune (`List.remove`).
            if let Some(result) = &recipe.result {
                remove_one(&mut self.by_output, &result.item, &id);
            }
            for alt in &recipe.alt_outputs {
                remove_one(&mut self.by_output, &alt.item, &id);
            }
        }
    }
}

/// `List.remove(Object)` : la **première** occurrence, pas toutes.
fn remove_one(index: &mut BTreeMap<String, Vec<String>>, item: &str, id: &str) {
    if let Some(ids) = index.get_mut(item)
        && let Some(at) = ids.iter().position(|existing| existing == id)
    {
        ids.remove(at);
    }
}

/// `CrafterRecipeListener.apply` (`:43-69`) : un passage sur un dossier.
///
/// Ne développe **pas** les gabarits : Java attend que les tags soient chargés
/// (`DataPackSyncEventHandler.java:56`). L'appelant enchaîne avec
/// [`CrafterRecipes::resolve_templates`].
pub fn load(files: &[DataFile<'_>], items: &dyn ItemFacts) -> (CrafterRecipes, LoadReport) {
    let mut table = CrafterRecipes::new();
    let mut report = LoadReport {
        files: files.len(),
        ..LoadReport::default()
    };

    for file in files {
        // L'id du fichier lui-même : une id invalide ne peut pas venir d'un chemin de pack, mais
        // le port ne suppose rien d'une donnée d'entrée.
        let id = match Identifier::parse(file.id) {
            Ok(id) if !id.path().is_empty() => id.to_string(),
            _ => {
                report.skipped.push(Refusal::NotAnIdentifier {
                    file: file.id.to_owned(),
                    field: "id".to_owned(),
                    text: file.id.to_owned(),
                });
                continue;
            }
        };

        // `:48` — `entry.getValue().getAsJsonObject()` ; `:65-68` attrape l'échec de lecture.
        let json: Value = match mod_api::serde_json::from_str(file.text) {
            Ok(json) => json,
            Err(error) => {
                report.skipped.push(Refusal::NotJson {
                    file: id,
                    error: error.to_string(),
                });
                continue;
            }
        };
        if !json.is_object() {
            report.skipped.push(Refusal::NotAnObject { file: id });
            continue;
        }

        // `:50` — `GsonHelper.getAsString(recipeJson, RECIPE_TYPE_PROP, "")`.
        match format::type_of(&json).as_str() {
            // `:52-55` — les deux types passent par `parse` puis `addRecipe` ; `parse` ne lit
            // jamais `type`, donc `recipe-multi-out` se comporte exactement comme `recipe`.
            format::TYPE_RECIPE | format::TYPE_RECIPE_MULTI_OUT => {
                match format::parse(&id, &id, &json, items) {
                    Ok(recipe) => {
                        table.add_recipe(recipe);
                        report.recipes += 1;
                    }
                    Err(refusal) => report.skipped.push(refusal),
                }
            }
            // `:56-58`
            format::TYPE_TEMPLATE => match template::parse_template(&id, &id, &json) {
                Ok(template) => {
                    table.add_template(template);
                    report.templates += 1;
                }
                Err(refusal) => report.skipped.push(refusal),
            },
            // `:59-62` — `new ResourceLocation(getAsString(json, "recipe-id-to-remove", ""))`
            // lève sur la chaîne vide : un `remove` sans cible est un fichier fautif.
            format::TYPE_REMOVE => {
                match format::id_field(&json, format::ID_TO_REMOVE_PROP, &id) {
                    Ok(Some(target)) => {
                        table.remove_recipe(target);
                        report.removals += 1;
                    }
                    Ok(None) => report.skipped.push(Refusal::RemoveWithoutId { file: id }),
                    Err(refusal) => report.skipped.push(refusal),
                }
            }
            // `:61-62` déclare le type ; `:50-63` ne le traite pas.
            format::TYPE_RECIPE_MULTI_IN => report.skipped.push(Refusal::TypeNotHandled {
                file: id,
                kind: format::TYPE_RECIPE_MULTI_IN.to_owned(),
            }),
            // Aucune branche : Java ne dit rien, le port nomme le fichier.
            other => report.skipped.push(Refusal::UnknownType {
                file: id,
                kind: other.to_owned(),
            }),
        }
    }

    (table, report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafter_recipes::fixtures::AnyItem;

    /// Un fichier, écrit dans le test.
    fn file<'a>(id: &'a str, text: &'a str) -> DataFile<'a> {
        DataFile { id, text }
    }

    #[test]
    fn un_type_inconnu_est_nomme() {
        let files = [file(
            "minecolonies:test/bizarre",
            r#"{"type": "recette", "crafter": "baker_crafting"}"#,
        )];
        let (table, report) = load(&files, &AnyItem);
        assert_eq!(
            report.skipped,
            vec![Refusal::UnknownType {
                file: "minecolonies:test/bizarre".to_owned(),
                kind: "recette".to_owned()
            }]
        );
        assert!(table.is_empty());
        assert_eq!(report.recipes, 0);
    }

    #[test]
    fn un_type_declare_mais_jamais_lu_est_nomme() {
        // `CustomRecipe.java:62` déclare `recipe-multi-in`, `CrafterRecipeListener.java:50-63`
        // ne le traite pas : Java l'ignore en silence, le port le nomme.
        let files = [file(
            "minecolonies:test/multi",
            r#"{"type": "recipe-multi-in", "crafter": "baker_crafting"}"#,
        )];
        let (_, report) = load(&files, &AnyItem);
        assert_eq!(
            report.skipped,
            vec![Refusal::TypeNotHandled {
                file: "minecolonies:test/multi".to_owned(),
                kind: "recipe-multi-in".to_owned()
            }]
        );
    }

    #[test]
    fn un_fichier_qui_n_est_pas_du_json_est_nomme() {
        let files = [file("minecolonies:test/casse", "{\"type\": ")];
        let (_, report) = load(&files, &AnyItem);
        assert_eq!(report.skipped.len(), 1);
        match &report.skipped[0] {
            Refusal::NotJson { file, error } => {
                assert_eq!(file, "minecolonies:test/casse");
                assert!(!error.is_empty(), "l'erreur de l'analyseur est citée");
            }
            other => panic!("refus inattendu : {other:?}"),
        }
    }

    #[test]
    fn un_remove_sans_cible_est_nomme() {
        let files = [file("minecolonies:test/retrait", r#"{"type": "remove"}"#)];
        let (_, report) = load(&files, &AnyItem);
        assert_eq!(
            report.skipped,
            vec![Refusal::RemoveWithoutId {
                file: "minecolonies:test/retrait".to_owned()
            }]
        );
    }

    #[test]
    fn un_remove_retire_la_recette_et_ses_sorties_au_premier_acces() {
        let files = [
            file(
                "minecolonies:test/pain",
                r#"{"type": "recipe", "crafter": "baker_smelting",
                    "inputs": [{"item": "minecraft:wheat"}], "result": "minecraft:bread"}"#,
            ),
            file(
                "minecolonies:test/retrait",
                r#"{"type": "remove", "recipe-id-to-remove": "minecolonies:test/pain"}"#,
            ),
        ];
        let (mut table, report) = load(&files, &AnyItem);
        assert_eq!(report.recipes, 1);
        assert_eq!(report.removals, 1);
        assert_eq!(table.len(), 1, "le retrait attend le premier accès");
        assert_eq!(table.pending_removals(), 1);

        assert!(table.recipes("baker_smelting").is_empty());
        assert_eq!(table.pending_removals(), 0, "appliqué une fois");
        assert!(table.by_output("minecraft:bread").is_empty());
        assert_eq!(table.len(), 0);
    }

    #[test]
    fn la_table_range_par_artisan_et_indexe_les_alternatives() {
        let files = [
            file(
                "minecolonies:test/pain",
                r#"{"type": "recipe", "crafter": "baker_smelting",
                    "inputs": [{"item": "minecraft:wheat"}], "result": "minecraft:bread"}"#,
            ),
            file(
                "minecolonies:test/gateau",
                r#"{"type": "recipe-multi-out", "crafter": "baker_crafting",
                    "inputs": [{"item": "minecraft:wheat"}], "result": "minecraft:cake",
                    "alternate-output": [{"item": "minecraft:bread"}]}"#,
            ),
        ];
        let (mut table, report) = load(&files, &AnyItem);
        assert_eq!(report.recipes, 2);
        assert!(report.skipped.is_empty());
        assert_eq!(table.len(), 2);
        assert_eq!(table.recipes("baker_smelting").len(), 1);
        assert_eq!(table.recipes("baker_crafting").len(), 1);
        assert_eq!(
            table.by_output("minecraft:bread").len(),
            2,
            "la sortie principale de l'une et l'alternative de l'autre"
        );
        assert_eq!(table.by_output("minecraft:cake").len(), 1);
        assert!(table.by_output("minecraft:inconnu").is_empty());
    }

    /// Le registre que le dossier réel consulte pour ses gabarits : huit items de `minecraft:logs`,
    /// dont deux que 26.3 n'a pas (`crimson_wood` et sa version écorcée) — c'est ce qui fait tomber
    /// deux alternatives de `strip_stems`.
    struct LogsAndStems;

    const LOGS: [&str; 8] = [
        "minecraft:oak_log",
        "minecraft:stripped_oak_log",
        "minecraft:oak_wood",
        "minecraft:stripped_oak_wood",
        "minecraft:crimson_stem",
        "minecraft:stripped_crimson_stem",
        "minecraft:crimson_hyphae",
        "minecraft:stripped_crimson_hyphae",
    ];

    impl ItemFacts for LogsAndStems {
        fn is_item(&self, id: &str) -> bool {
            LOGS.iter().any(|item| *item == id)
        }

        fn tag_items(&self, tag: &str) -> Vec<String> {
            if tag == "minecraft:logs" {
                LOGS.iter().map(|item| (*item).to_owned()).collect()
            } else {
                Vec::new()
            }
        }
    }

    /// Le dossier livré, lu du disque : `data/minecolonies/crafterrecipes/`, avec l'id de datapack
    /// que `SimpleJsonResourceReloadListener` construirait pour chaque fichier.
    fn real_folder() -> Vec<(String, String)> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("data/minecolonies/crafterrecipes");

        fn walk(dir: &std::path::Path, prefix: &str, out: &mut Vec<(String, String)>) {
            let mut entries: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
                .expect("le dossier des crafterrecipes est livré")
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .collect();
            entries.sort();
            for path in entries {
                let name = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or_default()
                    .to_owned();
                if path.is_dir() {
                    walk(&path, &format!("{prefix}{name}/"), out);
                    continue;
                }
                let Some(stem) = name.strip_suffix(".json") else {
                    continue;
                };
                let text = std::fs::read_to_string(&path).expect("un fichier livré se lit");
                out.push((format!("minecolonies:{prefix}{stem}"), text));
            }
        }

        let mut out = Vec::new();
        walk(&root, "", &mut out);
        out
    }

    #[test]
    fn le_dossier_reel_se_charge_et_se_compte() {
        let files = real_folder();
        assert_eq!(
            files.len(),
            163,
            "la source Java donne 163 fichiers (161 datagen + 2 dans main/resources)"
        );
        let data: Vec<DataFile<'_>> = files
            .iter()
            .map(|(id, text)| DataFile {
                id: id.as_str(),
                text: text.as_str(),
            })
            .collect();

        let (mut table, report) = load(&data, &AnyItem);
        assert_eq!(report.files, 163);
        assert_eq!(report.recipes, 161, "161 fichiers de type recipe");
        assert_eq!(report.templates, 2, "2 fichiers de type recipe-template");
        assert_eq!(report.removals, 0);
        assert!(
            report.skipped.is_empty(),
            "aucun fichier refusé : {:?}",
            report.skipped.iter().map(Refusal::reason).collect::<Vec<_>>()
        );
        assert_eq!(table.len(), 161);
        assert_eq!(table.pending_templates(), 2);

        {
            // Un point de contrôle nommé, pour que le compte ne soit pas le seul témoin.
            let pain = table
                .recipes("baker_smelting")
                .into_iter()
                .find(|recipe| recipe.recipe_id == "minecolonies:baker/bread")
                .expect("la recette du pain est là");
            assert_eq!(pain.result.as_ref().map(|out| out.item.as_str()), Some("minecraft:bread"));
            assert_eq!(pain.intermediate.as_deref(), Some("minecraft:furnace"));
            assert!(pain.inputs.iter().any(|input| input.stack.item == "minecolonies:bread_dough"));
        }

        let resolution = table.resolve_templates(&LogsAndStems);
        assert!(
            resolution.refused.is_empty(),
            "aucun candidat refusé : {:?}",
            resolution.refused.iter().map(Refusal::reason).collect::<Vec<_>>()
        );
        assert_eq!(resolution.added, 2, "un item par gabarit passe le filtre");
        assert_eq!(
            resolution.dropped_alternates.len(),
            2,
            "crimson_wood et stripped_crimson_wood n'existent pas en 26.3"
        );
        assert_eq!(table.len(), 163);
        assert_eq!(table.pending_templates(), 0);

        let ids: Vec<&str> = table
            .all()
            .values()
            .flat_map(|recipes| recipes.keys())
            .map(String::as_str)
            .collect();
        assert!(
            ids.contains(&"minecolonies:lumberjack/strip_logs/minecraft/oak_log"),
            "l'id d'un candidat suit `CustomRecipe.java:430`"
        );
        assert!(ids.contains(&"minecolonies:lumberjack/strip_stems/minecraft/crimson_stem"));
    }
}
