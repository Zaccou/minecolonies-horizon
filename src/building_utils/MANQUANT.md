# MANQUANT — ce que les utilitaires de bâtiment réclament et que l'API n'a pas

Écrit pour `src/building_utils/`. Chaque entrée dit **ce que je voulais faire**, **ce que le port fait à
la place**, et **ce que ça coûte**. Rien de ce qui suit n'est simulé dans le code.

## 0. À réconcilier : la cascade d'états existe à deux endroits

`BuildingBuilderResource.getAvailabilityStatus` (`BuildingBuilderResource.java:95-118`) et son énumération
(`:194-201`) sont portées **deux fois** :

| Où | Quoi | Depuis quand |
| --- | --- | --- |
| `ui_window_06/resources.rs` | `Availability`, `status()`, `missing_from_player()`, `ORDER` | avant ce module |
| `src/building_utils/resource.rs` | `Availability`, `BuilderResource::availability()`, `ResourceOrder` | ce module |

Ce n'est pas un choix : la fenêtre a porté la règle la première, et `ui_window_11/builder.rs:75` la réexporte
déjà depuis elle. La place de cette règle est `building_utils` — Java la déclare dans
`BuildingBuilderResource` et **deux fenêtres l'importent** (`WindowResourceList.java:20`,
`WarehouseOptionsModuleWindow.java:14`), donc une fenêtre n'est pas son propriétaire.

**Ce qu'il faudrait :** dans `ui_window_06/resources.rs`, remplacer les définitions par
`pub use crate::building_utils::resource::{Availability, …};` et faire de `Row::status()` un appel à
`BuilderResource::availability`. Deux fichiers, ~30 lignes supprimées, aucun appelant à changer (`ui_window_11`
réexporte déjà `ui_window_06::resources::…`).

**Pourquoi ce n'est pas fait :** ces deux fichiers sont hors du périmètre d'écriture de cet agent (une
écriture concurrente les casserait). En attendant, `tests::le_port_et_la_fenetre_disent_la_meme_chose` compare
les deux implémentations ligne à ligne : une divergence casse un test.

## 1. Le nom affiché d'un item

`getName()` rend `getItemStack().getHoverName().getString()` (`:89-93`), et le tri à état égal compare **ce
nom** (`:231`). Le port n'a pas de table de langue pour les items : `crate::inventory::ItemName` est un
identifiant de registre, pas un nom traduit.

**Ce que le port fait :** `BuilderResource::named(label)` laisse l'appelant fournir le nom ; sans lui, le tri
compare l'identifiant (`minecraft:oak_planks`).

**Ce que ça coûte :** deux ressources de même état sont triées par identifiant anglais au lieu du nom français.
Sur une liste de build, l'ordre alphabétique peut donc différer de celui de MineColonies. Ce n'est pas un bug
silencieux : `sort_name()` est public et testé.

**Ce qu'il faudrait :** une lecture de `lang` par item côté hôte (`ItemName` → nom affiché). Aucun outil du SDK
ne la donne aujourd'hui : `.horizon/sdk/api/crates/` n'expose pas de table de traduction d'items.

## 2. L'identité d'item complète

`ItemStorage.equals` compare l'item **et** les dégâts **et** le NBT
(`api/crafting/ItemStorage.java:255-269`), parce que `BuildingBuilderResource` passe `false` pour
`ignoreDamageValue` (`:47`). Sa clé de `HashMap` inclut le hash du tag
(`BuildingResourcesModule.java:205-206`).

**Ce que le port fait :** `BuilderResource` ne connaît que `ItemName`. Le couple `(id, hash de tag)` existe
dans `crate::ai_build::NeedKey` et sert de clé à `BuilderBucket`, mais ce n'est pas l'identité de la ressource :
deux `BuilderResource` du même item avec deux NBT différents sont **égaux** dans le port, différents en Java.

**Ce que ça coûte :** un build qui demande un item enchanté et un item nu les fusionne en une ligne. Rare
(les blueprints posent des blocs, pas des objets à NBT), mais réel.

**Ce qu'il faudrait :** un composant dans `ItemName`, ou un type d'identité d'item à deux moitiés comme
`NeedKey`, exposé par `crate::inventory`.

## 3. `Item.getId()` et `getDamageValue()` dans `toString`

`BuildingBuilderResource.toString()` (`:75-87`) écrit `Item.getId(getItem())` et `getDamageValue()`. Le port
n'a ni identifiant numérique, ni dégât : pas de `Display` sur `BuilderResource` plutôt qu'un `Display` qui
mentirait. Si un journal a besoin d'une ligne, `Statistics` du SDK donne des compteurs, pas des ids d'item.

## 4. Le plafond de cases du sac

`BuilderBucket` ne vérifie pas son propre plafond : Java le vérifie dans le module
(`BuildingResourcesModule.java:223-225`), avec `slots - 9` de l'inventaire du citoyen (neuf cases de barre
rapide exclues, en dur dans cette ligne). Ce module ne porte ni le citoyen ni son inventaire, donc ce plafond
reste chez le consommateur.

**Ce qu'il faudrait :** `crate::inventory::Inventory::len()` existe, mais « combien de cases un citoyen a »
(`InventoryCitizen`, 27 + armure, `api/inventory/InventoryCitizen.java:30-58`) n'est pas porté. Le `9` de la
barre rapide est un nombre de Java recopié nulle part et à re-citer le jour où le module de ressources arrive.
