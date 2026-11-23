# MANQUANT — les recettes d'artisan : ce que le port ne peut pas encore faire

Écrit à la main, avec la ligne qui le prouve. Rien ici n'est du code fictif : chaque manque dit
quelle signature l'API devrait offrir, et ce qui est lu par le port en attendant.

## 1. Un item avec son tag SNBT

`ItemStackUtils.idToItemStack` (`ItemStackUtils.java:791-829`) coupe l'id au premier `{`
(`:794-796`), résout l'item, puis pose le tag avec `TagParser.parseTag` (`:816`). Le port
**garde le texte** du tag (`Stack::nbt`, `format.rs`) et ne le lit pas.

Aucune primitive du SDK ne construit une pile depuis `(id, tag)`. `ItemsHost::item_from_snbt`
(`crates/horizon-mod-vocab/src/host/items.rs:63-70`) prend un **compound SNBT complet**
(`{id:"minecraft:diamond_sword",count:1,...}`), pas un couple.

Signature proposée, à côté de `item_from_snbt` :

```rust
/// La pile d'un id et du texte de son tag, `{…}` compris, comme `ItemStackUtils.idToItemStack`
/// (`ItemStackUtils.java:791-829`) : `None` pour un item absent ou un tag illisible
/// (`TagParser` lève, `:818`, et Java jette alors le tag en gardant l'item, `:819-822`).
fn item_stack_with_nbt(&self, id: &Identifier, nbt: Option<&str>) -> Option<ItemStack>;
```

En attendant : `format::Stack { item, count, nbt }` porte les trois, et un consommateur qui a
besoin de la pile réelle peut appeler `item_from_snbt` en assemblant lui-même le compound. Les 163
fichiers portés n'ont **aucun** tag SNBT (mesuré), donc rien n'est perdu aujourd'hui.

## 2. La liste des items d'un tag d'items

`CustomRecipe.parseTemplate` parcourt `ForgeRegistries.ITEMS.tags().getTag(ItemTags.create(tagId))`
(`CustomRecipe.java:425`). Le port ne peut pas le faire : `TagsHost`
(`crates/horizon-mod-vocab/src/host/tags.rs:6-29`) expose `block_in_tag` (`:21`) et
`fluid_in_tag` (`:40`), et **rien** pour énumérer les items d'un tag d'items.

C'est pour ça que [`ItemFacts::tag_items`](../src/crafter_recipes/mod.rs) est un paramètre : le
côté hôte rend la liste, le chargeur ne l'invente pas.

Signature proposée :

```rust
/// Les items du tag `tag` (`minecraft:logs`), dans l'ordre d'enregistrement du registre, comme
/// `ITag#getTag` les rend côté Forge (`CustomRecipe.java:425`). Un tag inconnu rend une liste
/// vide : zéro recette, pas une erreur.
fn items_in_tag(&self, tag: &str) -> Vec<Identifier>;
```

Conséquence tant que la méthode manque : les **2 gabarits** (`lumberjack/strip_logs.json`,
`lumberjack/strip_stems.json`) sont chargés, comptés et validés, mais se développent en **zéro
recette** — exactement ce que Java fait quand un tag est vide.

## 3. L'écouteur n'est pas branché

Le chargeur est prêt (`manager::load` + `CrafterRecipes::resolve_templates`), mais rien ne
l'appelle : `lib.rs` n'est pas dans le périmètre de cette tranche. Le point d'accroche existe :

- `add_server_reload_listeners` (`crates/horizon-mod-vocab/src/hooks/add_server_reload_listeners.rs:11-17`) ;
- `ServerReloadListeners::add_listener(id, FileToIdConverter::json(…), …)`
  (`crates/horizon-mod-vocab/src/world/server_reload.rs:99-107`) ;
- la lecture : `ServerReloadContext::list`/`read` (`:57-65`).

Ce qu'il reste à écrire, une fois `lib.rs` ouvert :

```rust
// lib.rs
fn add_server_reload_listeners(&self, event: &mut AddServerReloadListenersEvent<'_>) {
    crafter_recipes::register(event.listeners());
}

// src/crafter_recipes/mod.rs
/// Enregistre `data/minecolonies/crafterrecipes/` (`CrafterRecipeListener.java:27-32`).
pub fn register(listeners: &mut dyn ServerReloadListeners) -> Result<(), ReloadOrderError>;
```

Le `FileToIdConverter` doit être `FileToIdConverter::json("crafterrecipes")` : c'est le nom de
dossier que Java passe à `SimpleJsonResourceReloadListener` (`CrafterRecipeListener.java:31`).

## 4. Lu, gardé, mais pas encore consommé

Rien de tout cela n'est perdu : chaque donnée est dans `format::Recipe`.

| donnée | Java | ce qu'il faudrait pour l'exploiter |
| --- | --- | --- |
| `tool` (`requirements.tool`) | `ModEquipmentTypes.getRegistry().getValue` (`:295`) | la table des types d'équipement du port ; aujourd'hui l'id est gardé tel quel |
| `loot-table` | `getLootTable` (`:671-674`), drops analysés par `CustomRecipeManager.buildLootData` (`:302-337`) | un lecteur de `data/minecolonies/loot_table/recipes/` (les tables sont portées) |
| `research-id` / `not-research-id` | `isValidForBuilding` (`:717-733`) | l'arbre de recherche et ses effets (`IGlobalResearchTree`, `:740-764`) |
| `must-exist` | `isPrecursorRecipeMissing` (`:771-796`) | un `RecipeStorage` comparable (`IColonyManager.getRecipeManager`), c'est-à-dire le système de requêtes |
| `inputs[].count` et `matchType` | `ItemStorage` (`ItemStorage.java:152-168`) | la comparaison de piles d'un consommateur ; le port garde `count` et `ignore_nbt` |

## 5. Ce que le port ne copie pas, et pourquoi

- `CustomRecipe.serialize` / `deserialize` (`:886-968`) : c'est l'envoi au client par paquets
  (`CustomRecipeManagerMessage`), pas de la lecture de fichier. Il faudra le refaire le jour où le
  port aura un client à qui envoyer les recettes.
- `CustomRecipeManager.sendCustomRecipeManagerPackets` (`:354-…`) : même raison.
- `CustomRecipe.equals`/`hashCode` (`:828-855`) : la comparaison se fait sur des `ItemStack` et des
  `Set<ResourceLocation>` ; le port dérive `PartialEq` sur ses propres types, ce qui suffit au
  chargeur et se trancherait contre le Java si un consommateur en dépendait.
