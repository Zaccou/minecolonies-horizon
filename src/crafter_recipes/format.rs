//! `CustomRecipe.parse` : un objet JSON devient une [`Recipe`], champ par champ.
//!
//! Java référence : `com.minecolonies.core.colony.crafting.CustomRecipe` (1 001 lignes), dont la
//! seule partie portée ici est `parse` (`:253-391`) et les constantes de nom de propriété
//! (`:47-157`). Le reste de la classe lit une colonie, un bâtiment ou une recherche — ce n'est pas
//! de la lecture de fichier, et ce n'est pas ici.
//!
//! # Le fichier, propriété par propriété
//!
//! | propriété | type JSON | défaut | Java | devient |
//! | --- | --- | --- | --- | --- |
//! | `type` | chaîne | `""` | `:47`, lu par l'écouteur `:50` | [`super::manager::load`] |
//! | `crafter` | chaîne | `"unknown"` | `:258-261`, champ `:162` | [`Recipe::crafter`] |
//! | `inputs` | tableau d'objets | vide | `:262-276` | [`Recipe::inputs`] |
//! | `inputs[].item` | chaîne (`id{snbt}`) | — | `ItemStorage.java:154-156` | [`Input::stack`] |
//! | `inputs[].count` | entier | `1` | `ItemStorage.java:157` | [`Stack::count`] |
//! | `inputs[].matchType` | chaîne | `"exact"` | `ItemStorage.java:158` | [`Input::ignore_nbt`] |
//! | `result` | chaîne (`id{snbt}`) | absent | `:278-285` | [`Recipe::result`] |
//! | `count` | entier | `1` | `:341-344` | [`Stack::count`] du résultat |
//! | `loot-table` | id | absent | `:287-290` | [`Recipe::loot_table`] |
//! | `tool` | id | `none` | `:292-296`, champ `:232` | [`Recipe::tool`] |
//! | `additional-output` | tableau d'objets | vide | `:298-317` | [`Recipe::secondary`] |
//! | `alternate-output` | tableau d'objets | vide | `:320-339` | [`Recipe::alt_outputs`] |
//! | `intermediate` | id de bloc | `minecraft:air` | `:345-352` | [`Recipe::intermediate`] |
//! | `research-id` | id ou tableau d'ids | vide | `:353-362` | [`Recipe::research_ids`] |
//! | `not-research-id` | id ou tableau d'ids | vide | `:363-372` | [`Recipe::excluded_research_ids`] |
//! | `min-building-level` | entier | `0` | `:373-376`, champ `:207` | [`Recipe::min_building_level`] |
//! | `max-building-level` | entier | `5` | `:377-380`, champ `:212` | [`Recipe::max_building_level`] |
//! | `must-exist` | booléen | `false` | `:381-384`, champ `:217` | [`Recipe::must_exist`] |
//! | `show-tooltip` | booléen | `false` | `:385-388`, champ `:222` | [`Recipe::show_tooltip`] |
//! | `tag`, `filter`, `recipe` | — | — | `:407-421` | [`super::template`], jamais lus ici |
//!
//! # Une propriété inconnue est ignorée
//!
//! Java lit les propriétés une par une avec `has` et ne visite jamais le reste : un fichier peut
//! porter n'importe quelle propriété de plus sans que rien ne change. Le port ne valide donc **pas**
//! l'ensemble des clés, et un futur champ de MineColonies ne cassera pas une recette portée.
//!
//! # Ce qu'un item inconnu change, et ce qu'il ne change pas
//!
//! Java résout l'id en item **pendant** la lecture (`ItemStackUtils.idToItemStack`, `:791-829`).
//! Trois conséquences, toutes gardées :
//!
//! - un `inputs[]` qui ne nomme aucun item est **retiré** (`ItemStorage.isEmpty` :
//!   `ItemStorage.java:316-319`, testé en `CustomRecipe.java:270-273`) — la recette reste ;
//! - un `result` qui ne nomme aucun item donne une pile vide, et `count` n'est alors **pas**
//!   appliqué (`CustomRecipe.java:341-344`) — la recette reste, sans sortie plaçable ;
//! - un `tool` inconnu retombe sur `none` (`ModEquipmentTypes.getRegistry().getValue`,
//!   `:295`, qui rend la valeur par défaut du registre) — pas un refus.

use super::ItemFacts;
use crate::util::json::string_or;
use mod_api::serde_json::Value;
use mod_api::Identifier;

// Les noms de propriété, recopiés de `CustomRecipe.java:47-157` et `NbtTagConstants.java:725-728`.

/// `CustomRecipe.java:47`
pub const TYPE_PROP: &str = "type";
/// `CustomRecipe.java:52`
pub const TYPE_RECIPE: &str = "recipe";
/// `CustomRecipe.java:57`
pub const TYPE_RECIPE_MULTI_OUT: &str = "recipe-multi-out";
/// `CustomRecipe.java:62` — déclaré, et **aucune branche ne le lit** (`CrafterRecipeListener.java:50-63`).
pub const TYPE_RECIPE_MULTI_IN: &str = "recipe-multi-in";
/// `CustomRecipe.java:67`
pub const TYPE_TEMPLATE: &str = "recipe-template";
/// `CustomRecipe.java:72`
pub const TYPE_REMOVE: &str = "remove";
/// `CustomRecipe.java:77`
pub const ID_TO_REMOVE_PROP: &str = "recipe-id-to-remove";
/// `CustomRecipe.java:82`
pub const CRAFTER_PROP: &str = "crafter";
/// `CustomRecipe.java:87`
pub const INPUTS_PROP: &str = "inputs";
/// `CustomRecipe.java:92`
pub const SECONDARY_PROP: &str = "additional-output";
/// `CustomRecipe.java:97`
pub const ALTERNATE_PROP: &str = "alternate-output";
/// `CustomRecipe.java:102`
pub const RESULT_PROP: &str = "result";
/// `CustomRecipe.java:107`
pub const LOOT_TABLE_PROP: &str = "loot-table";
/// `CustomRecipe.java:112`
pub const TOOL_PROP: &str = "tool";
/// `CustomRecipe.java:117`
pub const INTERMEDIATE_PROP: &str = "intermediate";
/// `CustomRecipe.java:122`
pub const RESEARCH_PROP: &str = "research-id";
/// `CustomRecipe.java:127`
pub const EXCLUDED_RESEARCH_PROP: &str = "not-research-id";
/// `CustomRecipe.java:132`
pub const MIN_LEVEL_PROP: &str = "min-building-level";
/// `CustomRecipe.java:137`
pub const MAX_LEVEL_PROP: &str = "max-building-level";
/// `CustomRecipe.java:142`
pub const MUST_EXIST_PROP: &str = "must-exist";
/// `CustomRecipe.java:147`
pub const TOOLTIP_PROP: &str = "show-tooltip";
/// `CustomRecipe.java:152`
pub const TAG_PROP: &str = "tag";
/// `CustomRecipe.java:157`
pub const FILTER_PROP: &str = "filter";
/// `NbtTagConstants.java:725`
pub const COUNT_PROP: &str = "count";
/// `NbtTagConstants.java:726`
pub const ITEM_PROP: &str = "item";
/// `NbtTagConstants.java:727`
pub const MATCH_TYPE_PROP: &str = "matchType";
/// `NbtTagConstants.java:728`
pub const MATCH_NBT_IGNORE: &str = "ignore";

/// Le nom sous lequel une recette sans `crafter` se range (`CustomRecipe.java:162`).
pub const UNKNOWN_CRAFTER: &str = "unknown";

/// Le niveau de bâtiment le plus haut : au-delà, la recette n'est plus valide
/// (`CustomRecipe.java:212`).
pub const MAX_BUILDING_LEVEL: i32 = 5;

/// Une pile d'items : un id, un compte, et le texte SNBT qui suivait l'id, gardé tel quel.
///
/// `ItemStackUtils.idToItemStack` (`:791-829`) coupe au premier `{`, résout l'item, puis pose le
/// tag avec `TagParser`. Le port s'arrête à la coupure : lire le SNBT demande un analyseur que
/// l'API n'expose pas pour un `ItemStorage`, et la chaîne brute suffit à rejouer la recette
/// (`MANQUANT.md` §1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stack {
    /// L'id, normalisé : `oak_log` devient `minecraft:oak_log`.
    pub item: String,
    /// Le compte, `1` quand le fichier n'en donne pas.
    pub count: i32,
    /// Le `{…}` qui suivait l'id, tel qu'écrit, `{` compris.
    pub nbt: Option<String>,
}

/// Un ingrédient consommé : une [`Stack`] et la façon de la comparer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    /// L'item demandé et son compte (`ItemStorage.java:156-157`).
    pub stack: Stack,
    /// `matchType: "ignore"` — `shouldIgnoreNBTValue` (`ItemStorage.java:158`). Le type de dégât,
    /// lui, est **toujours** ignoré (`:159`), d'où l'absence de champ.
    pub ignore_nbt: bool,
}

/// Une recette d'artisan, telle que `CustomRecipe` la tient après `parse`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    /// L'id de la recette : le chemin du fichier, ou l'id dérivé d'un gabarit
    /// (`CustomRecipe.java:430`).
    pub recipe_id: String,
    /// L'artisan qui sait la faire, `"unknown"` sans propriété (`:162`).
    pub crafter: String,
    /// Ce qu'elle consomme, items absents déjà retirés (`:262-276`).
    pub inputs: Vec<Input>,
    /// Les sorties alternatives (`:320-339`).
    pub alt_outputs: Vec<Stack>,
    /// La sortie principale, `None` pour la pile vide de `:284`.
    pub result: Option<Stack>,
    /// Les sorties en plus (`:298-317`).
    pub secondary: Vec<Stack>,
    /// Le bloc intermédiaire, `None` pour `minecraft:air` (`:345-352`).
    pub intermediate: Option<String>,
    /// Les recherches qu'il faut avoir (`:353-362`).
    pub research_ids: Vec<String>,
    /// Celles qui retirent la recette (`:363-372`).
    pub excluded_research_ids: Vec<String>,
    /// Niveau de bâtiment minimal, `0` par défaut (`:207`, `:373-376`).
    pub min_building_level: i32,
    /// Niveau maximal, `5` par défaut (`:212`, `:377-380`).
    pub max_building_level: i32,
    /// Faut-il qu'une recette équivalente soit déjà connue (`:217`, `:381-384`).
    pub must_exist: bool,
    /// Faut-il afficher les prérequis en infobulle (`:222`, `:385-388`).
    pub show_tooltip: bool,
    /// La table de butin des sorties possibles (`:287-290`).
    pub loot_table: Option<String>,
    /// L'outil exigé (`:292-296`).
    pub tool: Option<String>,
}

/// Un fichier de `crafterrecipes/` que le port refuse, avec de quoi le corriger.
///
/// Chaque variante nomme la ligne Java qui, elle, aurait levé : le port refuse **le fichier** et
/// continue sur les suivants, là où Java laisse l'exception sortir de `apply`
/// (`CrafterRecipeListener.java:65-68` n'attrape que `JsonParseException`) et fait tomber toute la
/// rechargée.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Le fichier n'est pas du JSON, ou pas un objet JSON : `getAsJsonObject` (`:48`).
    NotJson {
        /// Le fichier, sous son id de datapack.
        file: String,
        /// Ce que l'analyseur a répondu.
        error: String,
    },
    /// La racine est du JSON valide, mais pas un objet (`:48`).
    NotAnObject {
        /// Le fichier.
        file: String,
    },
    /// `type` n'est pas une des quatre valeurs que l'écouteur traite (`:50-63`, sans `default`).
    UnknownType {
        /// Le fichier.
        file: String,
        /// Ce qu'il écrit, vide quand la propriété manque.
        kind: String,
    },
    /// `type` vaut une valeur **déclarée mais jamais lue** : `recipe-multi-in` (`:61-62`).
    ///
    /// `CrafterRecipeListener.java:50-63` n'a pas de branche pour elle ; un fichier qui l'écrit est
    /// ignoré en silence. Le port le nomme, et ne l'invente pas.
    TypeNotHandled {
        /// Le fichier.
        file: String,
        /// La valeur écrite.
        kind: String,
    },
    /// Une propriété que Java lit comme du texte porte un objet ou un tableau
    /// (`GsonHelper.convertToString` lève, `GsonHelper.java:26-29`).
    NotAString {
        /// Le fichier.
        file: String,
        /// La propriété.
        field: String,
    },
    /// Une propriété qui doit être une id porte autre chose : `new ResourceLocation` lèverait.
    NotAnIdentifier {
        /// Le fichier.
        file: String,
        /// La propriété.
        field: String,
        /// Le texte fautif.
        text: String,
    },
    /// Une propriété que Java lit comme un tableau ne l'est pas : `getAsJsonArray` lève.
    NotAnArray {
        /// Le fichier.
        file: String,
        /// La propriété.
        field: String,
    },
    /// Une propriété que Java lit comme un entier n'en est pas un : `getAsInt` lève.
    NotAnInt {
        /// Le fichier.
        file: String,
        /// La propriété.
        field: String,
    },
    /// Une propriété que Java lit comme un booléen ne l'est pas :
    /// `JsonPrimitive.getAsBoolean` lève sur un objet.
    NotABoolean {
        /// Le fichier.
        file: String,
        /// La propriété.
        field: String,
    },
    /// Un gabarit sans `tag` (`CustomRecipe.java:407`).
    TemplateWithoutTag {
        /// Le fichier.
        file: String,
    },
    /// Un gabarit sans objet `recipe` (`CustomRecipe.java:408`).
    TemplateWithoutRecipe {
        /// Le fichier.
        file: String,
    },
    /// Le texte substitué ne nomme aucun item (`ItemStackUtils.java:866`) : le candidat est
    /// rejeté (`CustomRecipe.java:481-484`), sans que le gabarit le soit.
    NotAnItem {
        /// Le fichier.
        file: String,
        /// La propriété, ou l'item choisi pour [`Refusal::NoOutputs`].
        field: String,
        /// Le texte substitué.
        text: String,
    },
    /// Le candidat ne produit rien : ni `result`, ni `loot-table`, ni sortie alternative
    /// (`CustomRecipe.java:543-551`).
    NoOutputs {
        /// Le fichier.
        file: String,
        /// L'item du tag qui a produit ce candidat.
        item: String,
    },
    /// Un `remove` sans `recipe-id-to-remove` : `new ResourceLocation("")` lèverait
    /// (`CrafterRecipeListener.java:60`).
    RemoveWithoutId {
        /// Le fichier.
        file: String,
    },
}

impl Refusal {
    /// Le fichier visé.
    pub fn file(&self) -> &str {
        match self {
            Refusal::NotJson { file, .. }
            | Refusal::NotAnObject { file }
            | Refusal::UnknownType { file, .. }
            | Refusal::TypeNotHandled { file, .. }
            | Refusal::NotAString { file, .. }
            | Refusal::NotAnIdentifier { file, .. }
            | Refusal::NotAnArray { file, .. }
            | Refusal::NotAnInt { file, .. }
            | Refusal::NotABoolean { file, .. }
            | Refusal::TemplateWithoutTag { file }
            | Refusal::TemplateWithoutRecipe { file }
            | Refusal::NotAnItem { file, .. }
            | Refusal::NoOutputs { file, .. }
            | Refusal::RemoveWithoutId { file } => file,
        }
    }

    /// La phrase à lire dans le journal : le fichier, la règle, et ce qui a été lu.
    pub fn reason(&self) -> String {
        match self {
            Refusal::NotJson { file, error } => {
                format!("{file}: pas du JSON ({error})")
            }
            Refusal::NotAnObject { file } => {
                format!("{file}: la racine n'est pas un objet JSON")
            }
            Refusal::UnknownType { file, kind } => format!(
                "{file}: type {kind:?} inconnu — l'écouteur ne traite que \
                 recipe, recipe-multi-out, recipe-template et remove"
            ),
            Refusal::TypeNotHandled { file, kind } => format!(
                "{file}: type {kind:?} déclaré par CustomRecipe mais aucune branche ne le lit \
                 (CrafterRecipeListener.java:50-63)"
            ),
            Refusal::NotAString { file, field } => {
                format!("{file}: {field} doit être du texte, pas un objet ni un tableau")
            }
            Refusal::NotAnIdentifier { file, field, text } => {
                format!("{file}: {field} = {text:?} n'est pas une id")
            }
            Refusal::NotAnArray { file, field } => {
                format!("{file}: {field} doit être un tableau")
            }
            Refusal::NotAnInt { file, field } => {
                format!("{file}: {field} doit être un entier")
            }
            Refusal::NotABoolean { file, field } => {
                format!("{file}: {field} doit être un booléen")
            }
            Refusal::TemplateWithoutTag { file } => {
                format!("{file}: un recipe-template sans tag ne développe rien")
            }
            Refusal::TemplateWithoutRecipe { file } => {
                format!("{file}: un recipe-template sans objet recipe ne développe rien")
            }
            Refusal::NotAnItem { file, field, text } => {
                format!("{file}: {field} = {text:?} ne nomme aucun item")
            }
            Refusal::NoOutputs { file, item } => {
                format!("{file}: {item} ne produit rien (ni result, ni loot-table, ni alternative)")
            }
            Refusal::RemoveWithoutId { file } => {
                format!("{file}: un remove sans {ID_TO_REMOVE_PROP} ne retire rien")
            }
        }
    }
}

/// Le `type` d'un fichier, `""` quand la propriété manque : `getAsString(recipeJson, "type", "")`
/// (`CrafterRecipeListener.java:50`).
pub fn type_of(json: &Value) -> String {
    string_or(json, TYPE_PROP, String::new)
}

/// `CustomRecipe.parse` (`:253-391`).
///
/// `recipe_id` est l'id déjà calculé — le chemin du fichier, ou l'id dérivé d'un gabarit
/// (`:430`) —, `file` le fichier d'où le JSON vient, pour que le refus le nomme quand les deux
/// diffèrent.
///
/// Pas de `unwrap()` : chaque lecture de donnée venue du fichier rend un [`Refusal`] nommé.
pub fn parse(
    recipe_id: &str,
    file: &str,
    json: &Value,
    items: &dyn ItemFacts,
) -> Result<Recipe, Refusal> {
    if !json.is_object() {
        return Err(Refusal::NotAnObject {
            file: file.to_owned(),
        });
    }

    // `:258-261` — le champ vaut "unknown" tant que le fichier ne le remplace pas (`:162`).
    let crafter = string_or(json, CRAFTER_PROP, || UNKNOWN_CRAFTER.to_owned());

    // `:262-276` — un ingrédient qui ne nomme aucun item est retiré, pas refusé.
    let mut inputs = Vec::new();
    for entry in array_of(json, INPUTS_PROP, file)? {
        if !entry.is_object() {
            continue;
        }
        if let Some(input) = input_of(entry, file, items)? {
            inputs.push(input);
        }
    }

    // `:278-285` puis `:341-344` — le compte ne s'applique qu'à une sortie non vide.
    let result = match text_field(json, RESULT_PROP, file)? {
        Some(text) => {
            let mut stack = stack_of_text(&text, file, RESULT_PROP)?;
            if items.is_item(&stack.item) {
                stack.count = int_or(json, COUNT_PROP, 1, file)?;
            }
            Some(stack)
        }
        None => None,
    };

    // `:287-290`
    let loot_table = id_field(json, LOOT_TABLE_PROP, file)?;
    // `:292-296` — un outil que le registre ne connaît pas retombe sur `none`.
    let tool = id_field(json, TOOL_PROP, file)?;
    // `:298-317` et `:320-339`
    let secondary = stacks_of(json, SECONDARY_PROP, file)?;
    let alt_outputs = stacks_of(json, ALTERNATE_PROP, file)?;
    // `:345-352`
    let intermediate = id_field(json, INTERMEDIATE_PROP, file)?;
    // `:353-372`
    let research_ids = id_list(json, RESEARCH_PROP, file)?;
    let excluded_research_ids = id_list(json, EXCLUDED_RESEARCH_PROP, file)?;
    // `:373-380`
    let min_building_level = int_or(json, MIN_LEVEL_PROP, 0, file)?;
    let max_building_level = int_or(json, MAX_LEVEL_PROP, MAX_BUILDING_LEVEL, file)?;

    Ok(Recipe {
        recipe_id: recipe_id.to_owned(),
        crafter,
        inputs,
        alt_outputs,
        result,
        secondary,
        intermediate,
        research_ids,
        excluded_research_ids,
        min_building_level,
        max_building_level,
        // `:381-384`, `:385-388`
        must_exist: bool_or(json, MUST_EXIST_PROP, false, file)?,
        show_tooltip: bool_or(json, TOOLTIP_PROP, false, file)?,
        loot_table,
        tool,
    })
}

/// Un ingrédient, ou `None` quand il ne consomme rien.
///
/// Trois façons de ne rien consommer, toutes de Java :
///
/// - pas de `item` : la pile reste vide et le compte `0` (`ItemStorage.java:161-167`) ;
/// - un `item` qu'aucun registre ne connaît : `ItemStackUtils.idToItemStack` rend une pile vide
///   (`:810-827`) ;
/// - un `count` à zéro ou moins (`CustomRecipe.java:270-273` teste `ItemStorage.isEmpty`, soit
///   `:316-319`).
fn input_of(entry: &Value, file: &str, items: &dyn ItemFacts) -> Result<Option<Input>, Refusal> {
    let Some(text) = text_field(entry, ITEM_PROP, file)? else {
        return Ok(None);
    };
    let stack = stack_of_text(&text, file, ITEM_PROP)?;
    // `ItemStorage.java:157-158`
    let count = int_or(entry, COUNT_PROP, 1, file)?;
    let ignore_nbt = match text_field(entry, MATCH_TYPE_PROP, file)? {
        Some(kind) => kind.eq_ignore_ascii_case(MATCH_NBT_IGNORE),
        None => false,
    };
    let stack = Stack { count, ..stack };
    if !items.is_item(&stack.item) || stack.count <= 0 {
        return Ok(None);
    }
    Ok(Some(Input { stack, ignore_nbt }))
}

/// Les piles d'un tableau de sorties (`:298-317`, `:320-339`) : une entrée sans `item` est sautée
/// (`:305`, `:327`).
fn stacks_of(json: &Value, key: &str, file: &str) -> Result<Vec<Stack>, Refusal> {
    let mut out = Vec::new();
    for entry in array_of(json, key, file)? {
        if !entry.is_object() {
            continue;
        }
        if let Some(text) = text_field(entry, ITEM_PROP, file)? {
            let stack = stack_of_text(&text, file, ITEM_PROP)?;
            out.push(Stack {
                count: int_or(entry, COUNT_PROP, 1, file)?,
                ..stack
            });
        }
    }
    Ok(out)
}

/// Une id, ou un tableau d'ids quand la propriété est un tableau (`:353-372`).
fn id_list(json: &Value, key: &str, file: &str) -> Result<Vec<String>, Refusal> {
    let mut out = Vec::new();
    match json.get(key) {
        None | Some(Value::Null) => {}
        Some(Value::Array(entries)) => {
            for entry in entries {
                let text = text_of(entry, file, key)?;
                out.push(id_of(&text, file, key)?);
            }
        }
        Some(entry) => {
            let text = text_of(entry, file, key)?;
            out.push(id_of(&text, file, key)?);
        }
    }
    Ok(out)
}

/// Une propriété facultative qui doit être une id (`getAsResourceLocation`, `GsonHelper.java:26-29`).
pub(crate) fn id_field(json: &Value, key: &str, file: &str) -> Result<Option<String>, Refusal> {
    match text_field(json, key, file)? {
        Some(text) => Ok(Some(id_of(&text, file, key)?)),
        None => Ok(None),
    }
}

/// Un texte qui doit être une id, normalisé (`new ResourceLocation`, qui lèverait).
///
/// Une id sans deux-points prend le namespace vanilla — `Identifier::parse` et `ResourceLocation`
/// s'accordent là-dessus (`horizon-core/src/identifier.rs:55-65`) — et une id dont le chemin est
/// vide est refusée, comme `ResourceLocation.isValidPath` la refuse.
fn id_of(text: &str, file: &str, field: &str) -> Result<String, Refusal> {
    match Identifier::parse(text) {
        Ok(id) if !id.path().is_empty() => Ok(id.to_string()),
        _ => Err(Refusal::NotAnIdentifier {
            file: file.to_owned(),
            field: field.to_owned(),
            text: text.to_owned(),
        }),
    }
}

/// Une pile depuis le texte du fichier : l'id jusqu'au premier `{`, le reste est le tag
/// (`ItemStackUtils.java:791-796`).
fn stack_of_text(text: &str, file: &str, field: &str) -> Result<Stack, Refusal> {
    let (id, nbt) = split_nbt(text);
    Ok(Stack {
        item: id_of(id, file, field)?,
        count: 1,
        nbt: nbt.map(str::to_owned),
    })
}

/// `ItemStackUtils.idToItemStack` coupe au premier `{` (`:794-796`) : ce qui précède est l'id, ce
/// qui suit — accolade comprise — est le tag.
pub(crate) fn split_nbt(text: &str) -> (&str, Option<&str>) {
    match text.find('{') {
        // `{` est ASCII : la coupure tombe sur une frontière de caractère.
        Some(at) => (&text[..at], Some(&text[at..])),
        None => (text, None),
    }
}

/// Une propriété de texte, ou `None` quand elle manque (`JsonElement.getAsString` sur une
/// primitive ; `GsonHelper.java:21-24` pour le défaut).
fn text_field(json: &Value, key: &str, file: &str) -> Result<Option<String>, Refusal> {
    match json.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(entry) => Ok(Some(text_of(entry, file, key)?)),
    }
}

/// Le texte d'une valeur déjà lue : une primitive se lit, un objet ou un tableau lève en Java.
fn text_of(entry: &Value, file: &str, field: &str) -> Result<String, Refusal> {
    match entry {
        Value::String(text) => Ok(text.clone()),
        Value::Number(number) => Ok(number.to_string()),
        Value::Bool(value) => Ok(value.to_string()),
        Value::Null | Value::Array(_) | Value::Object(_) => Err(Refusal::NotAString {
            file: file.to_owned(),
            field: field.to_owned(),
        }),
    }
}

/// Un tableau, ou un tableau vide quand la propriété manque (`getAsJsonArray` lèverait sur autre
/// chose qu'un tableau).
fn array_of<'a>(json: &'a Value, key: &str, file: &str) -> Result<&'a [Value], Refusal> {
    match json.get(key) {
        None | Some(Value::Null) => Ok(&[]),
        Some(Value::Array(entries)) => Ok(entries),
        Some(_) => Err(Refusal::NotAnArray {
            file: file.to_owned(),
            field: key.to_owned(),
        }),
    }
}

/// Un entier, ou le défaut quand la propriété manque (`GsonHelper.getAsInt`).
fn int_or(json: &Value, key: &str, default: i32, file: &str) -> Result<i32, Refusal> {
    match json.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(entry) => match entry.as_i64() {
            Some(value) if i32::try_from(value).is_ok() => Ok(value as i32),
            _ => Err(Refusal::NotAnInt {
                file: file.to_owned(),
                field: key.to_owned(),
            }),
        },
    }
}

/// Un booléen, ou le défaut quand la propriété manque.
///
/// `JsonPrimitive.getAsBoolean` est la règle recopiée : une primitive booléenne se lit, toute
/// autre primitive passe par `Boolean.parseBoolean` de son texte (`"true"` est vrai, `"1"` est
/// faux), et un objet ou un tableau lève — d'où le refus.
fn bool_or(json: &Value, key: &str, default: bool, file: &str) -> Result<bool, Refusal> {
    match json.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::Bool(value)) => Ok(*value),
        Some(entry @ (Value::String(_) | Value::Number(_))) => {
            Ok(text_of(entry, file, key)?.eq_ignore_ascii_case("true"))
        }
        Some(_) => Err(Refusal::NotABoolean {
            file: file.to_owned(),
            field: key.to_owned(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafter_recipes::fixtures::{AnyItem, Items};
    use mod_api::serde_json::from_str;

    /// Le fichier que ces tests font semblant de lire.
    const FILE: &str = "minecolonies:test/recette";
    /// Un fichier qui n'existe dans aucun pack : il ne sert qu'à nommer un refus.
    const TEMPLATE: &str = "minecolonies:test/gabarit";

    fn json(text: &str) -> Value {
        from_str(text).expect("un littéral de test est du JSON")
    }

    fn parses(text: &str, items: &dyn ItemFacts) -> Recipe {
        parse(FILE, FILE, &json(text), items).expect("la recette se lit")
    }

    #[test]
    fn une_racine_qui_n_est_pas_un_objet_est_refusee() {
        let refusal = parse(FILE, FILE, &json("[]"), &AnyItem)
            .expect_err("un tableau n'est pas une recette");
        assert_eq!(
            refusal,
            Refusal::NotAnObject {
                file: FILE.to_owned()
            }
        );
    }

    #[test]
    fn une_propriete_de_texte_en_objet_est_refusee() {
        let refusal = parse(FILE, FILE, &json(r#"{"result": {}}"#), &AnyItem)
            .expect_err("un objet ne peut pas être une id");
        assert_eq!(
            refusal,
            Refusal::NotAString {
                file: FILE.to_owned(),
                field: RESULT_PROP.to_owned()
            }
        );
        assert!(refusal.reason().contains(RESULT_PROP));
    }

    #[test]
    fn une_id_malformee_est_refusee_avec_son_texte() {
        let refusal = parse(FILE, FILE, &json(r#"{"result": "pas une id!"}"#), &AnyItem)
            .expect_err("une id ne contient ni espace ni point d'exclamation");
        assert_eq!(
            refusal,
            Refusal::NotAnIdentifier {
                file: FILE.to_owned(),
                field: RESULT_PROP.to_owned(),
                text: "pas une id!".to_owned()
            }
        );
        // Le texte fautif est dans la phrase, sinon l'auteur ne sait pas quoi corriger.
        assert!(refusal.reason().contains("pas une id!"));
    }

    #[test]
    fn un_tableau_attendu_qui_n_en_est_pas_un_est_refuse() {
        let refusal = parse(FILE, FILE, &json(r#"{"inputs": 3}"#), &AnyItem)
            .expect_err("un nombre n'est pas un tableau");
        assert_eq!(
            refusal,
            Refusal::NotAnArray {
                file: FILE.to_owned(),
                field: INPUTS_PROP.to_owned()
            }
        );
        // Un tableau absent, lui, n'est pas une erreur : zéro ingrédient.
        assert!(parses(r#"{"type": "recipe"}"#, &AnyItem).inputs.is_empty());
    }

    #[test]
    fn un_entier_attendu_qui_n_en_est_pas_un_est_refuse() {
        let refusal = parse(
            FILE,
            FILE,
            &json(r#"{"result": "minecraft:bread", "count": "beaucoup"}"#),
            &AnyItem,
        )
        .expect_err("un compte est un entier");
        assert_eq!(
            refusal,
            Refusal::NotAnInt {
                file: FILE.to_owned(),
                field: COUNT_PROP.to_owned()
            }
        );
    }

    #[test]
    fn un_booleen_attendu_qui_n_en_est_pas_un_est_refuse() {
        let refusal = parse(FILE, FILE, &json(r#"{"show-tooltip": {}}"#), &AnyItem)
            .expect_err("un objet n'est pas un booléen");
        assert_eq!(
            refusal,
            Refusal::NotABoolean {
                file: FILE.to_owned(),
                field: TOOLTIP_PROP.to_owned()
            }
        );
        // Une chaîne passe par `Boolean.parseBoolean`, comme `JsonPrimitive.getAsBoolean`.
        assert!(parses(r#"{"must-exist": "true"}"#, &AnyItem).must_exist);
        assert!(!parses(r#"{"must-exist": "1"}"#, &AnyItem).must_exist);
    }

    #[test]
    fn les_defauts_sont_ceux_de_java() {
        let recipe = parses(r#"{"type": "recipe"}"#, &AnyItem);
        assert_eq!(recipe.crafter, UNKNOWN_CRAFTER);
        assert_eq!(recipe.result, None);
        assert_eq!(recipe.min_building_level, 0);
        assert_eq!(recipe.max_building_level, MAX_BUILDING_LEVEL);
        assert!(!recipe.must_exist);
        assert!(!recipe.show_tooltip);
        assert_eq!(recipe.intermediate, None);
        assert!(recipe.loot_table.is_none());
        assert!(recipe.tool.is_none());
        assert!(recipe.inputs.is_empty());
        assert!(recipe.alt_outputs.is_empty());
        assert!(recipe.secondary.is_empty());
        assert!(recipe.research_ids.is_empty());
        assert!(recipe.excluded_research_ids.is_empty());
    }

    #[test]
    fn le_compte_ne_s_applique_qu_a_une_sortie_connue() {
        let known = Items::new(&["minecraft:bread"]);
        let recipe = parses(r#"{"result": "minecraft:bread", "count": 3}"#, &known);
        assert_eq!(recipe.result.expect("une sortie").count, 3);

        // `CustomRecipe.java:341-344` ne pose le compte que sur une pile non vide.
        let unknown = Items::new(&[]);
        let recipe = parses(r#"{"result": "minecraft:bread", "count": 3}"#, &unknown);
        assert_eq!(recipe.result.expect("la recette garde l'id écrit").count, 1);
    }

    #[test]
    fn un_ingredient_sans_item_inconnu_ou_vide_est_retire() {
        let items = Items::new(&["minecraft:bread"]);
        let recipe = parses(
            r#"{"inputs": [
                {"count": 2},
                {"item": "minecraft:inconnu"},
                {"item": "minecraft:bread", "count": 0},
                {"item": "minecraft:bread", "count": 2}
            ]}"#,
            &items,
        );
        assert_eq!(recipe.inputs.len(), 1, "seul l'ingrédient valable reste");
        assert_eq!(recipe.inputs[0].stack.item, "minecraft:bread");
        assert_eq!(recipe.inputs[0].stack.count, 2);
    }

    #[test]
    fn match_type_ignore_se_lit_et_le_defaut_compare_le_nbt() {
        let items = Items::new(&["minecraft:ancienttome"]);
        let recipe = parses(
            r#"{"inputs": [
                {"item": "minecraft:ancienttome", "matchType": "ignore"},
                {"item": "minecraft:ancienttome"}
            ]}"#,
            &items,
        );
        assert!(recipe.inputs[0].ignore_nbt, "matchType ignore");
        assert!(!recipe.inputs[1].ignore_nbt, "matchType exact par défaut");
    }

    #[test]
    fn une_sortie_en_plus_porte_son_compte_et_une_entree_sans_item_est_sautee() {
        let recipe = parses(
            r#"{"additional-output": [{"item": "minecraft:wheat_seeds", "count": 4}, {"count": 2}]}"#,
            &AnyItem,
        );
        assert_eq!(recipe.secondary.len(), 1);
        assert_eq!(recipe.secondary[0].count, 4);
    }

    #[test]
    fn une_recherche_se_lit_en_texte_comme_en_tableau() {
        let single = parses(r#"{"research-id": "minecolonies:effects/crushing11unlock"}"#, &AnyItem);
        assert_eq!(
            single.research_ids,
            vec!["minecolonies:effects/crushing11unlock".to_owned()]
        );
        let many = parses(
            r#"{"not-research-id": ["minecolonies:a", "minecolonies:b"]}"#,
            &AnyItem,
        );
        assert_eq!(
            many.excluded_research_ids,
            vec!["minecolonies:a".to_owned(), "minecolonies:b".to_owned()]
        );
    }

    #[test]
    fn une_id_sans_namespace_prend_minecraft_et_le_tag_reste_attache() {
        let recipe = parses(r#"{"result": "bread"}"#, &AnyItem);
        assert_eq!(recipe.result.expect("une sortie").item, "minecraft:bread");

        let recipe = parses(r#"{"result": "minecraft:stone{Damage: 1}"}"#, &AnyItem);
        let stack = recipe.result.expect("une sortie");
        assert_eq!(stack.item, "minecraft:stone");
        assert_eq!(stack.nbt.as_deref(), Some("{Damage: 1}"));
    }

    #[test]
    fn le_type_absent_vaut_la_chaine_vide() {
        assert_eq!(type_of(&json(r#"{"type": "recipe"}"#)), "recipe");
        assert_eq!(type_of(&json(r#"{}"#)), "");
    }

    #[test]
    fn chaque_refus_nomme_son_fichier() {
        let refusals = [
            Refusal::NotJson {
                file: FILE.to_owned(),
                error: "expected value".to_owned(),
            },
            Refusal::NotAnObject {
                file: FILE.to_owned(),
            },
            Refusal::UnknownType {
                file: FILE.to_owned(),
                kind: "recette".to_owned(),
            },
            Refusal::TypeNotHandled {
                file: FILE.to_owned(),
                kind: TYPE_RECIPE_MULTI_IN.to_owned(),
            },
            Refusal::NotAString {
                file: FILE.to_owned(),
                field: RESULT_PROP.to_owned(),
            },
            Refusal::NotAnIdentifier {
                file: FILE.to_owned(),
                field: RESULT_PROP.to_owned(),
                text: "x".to_owned(),
            },
            Refusal::NotAnArray {
                file: FILE.to_owned(),
                field: INPUTS_PROP.to_owned(),
            },
            Refusal::NotAnInt {
                file: FILE.to_owned(),
                field: COUNT_PROP.to_owned(),
            },
            Refusal::NotABoolean {
                file: FILE.to_owned(),
                field: MUST_EXIST_PROP.to_owned(),
            },
            Refusal::TemplateWithoutTag {
                file: FILE.to_owned(),
            },
            Refusal::TemplateWithoutRecipe {
                file: TEMPLATE.to_owned(),
            },
            Refusal::NotAnItem {
                file: FILE.to_owned(),
                field: ITEM_PROP.to_owned(),
                text: "minecraft:x".to_owned(),
            },
            Refusal::NoOutputs {
                file: TEMPLATE.to_owned(),
                item: "minecraft:oak_log".to_owned(),
            },
            Refusal::RemoveWithoutId {
                file: FILE.to_owned(),
            },
        ];
        for refusal in &refusals {
            assert!(
                refusal.reason().contains(refusal.file()),
                "la phrase cite le fichier : {}",
                refusal.reason()
            );
        }
    }
}
