# Ce qui manque, et ce que ça coûte

Écrit en portant `api/colony/buildings/modules/settings/` (10 fichiers, 495 lignes) et
le contrat des valeurs de `core/colony/buildings/modules/settings/` (14 fichiers).
Rien ici n'est dans le code : pas de type inventé, pas de valeur par défaut devinée.

## 1. `building::Module` n'a pas de charge utile, donc un réglage ne se sauve pas sur le bâtiment

`Settings::attach` pose bien le module sur le bâtiment, avec la bonne clé
(`townhall_settings`, `farmer_settings`, …), donc « ce bâtiment a une page de réglages » est
vrai. Ce qui ne suit pas, c'est le contenu : `building::Module` (src/building/instance.rs:120-135)
ne sauve que son niveau, alors que Java sauve sous la clé du module le compound
`settingslist` que `Settings::to_compound` construit.

**Ce qu'il faudrait** : un champ opaque sur `Module` —

```rust
pub struct Module { key: String, level: i32, data: Option<Compound> }
```

avec `to_compound`/`from_compound` qui écrivent `data` sous la clé du module, et
`Module::with_data(key, level, data)`. C'est une modification de `src/building`, que cet
agent n'a pas le droit de faire. En attendant, l'appelant garde le `Settings` à côté du
bâtiment et le relit avec `apply_compound`.

## 2. La liste des modes du builder vient de Structurize

`BuilderModeSetting` prend ses noms dans `StructureIterators.getKeySet()`
(`BuilderModeSetting.java:33`, `:45`), un registre de Structurize, et trie par
`String::compareToIgnoreCase`. Le crate ne dépend pas de Structurize et ne peut pas
deviner ces noms : `page` déclare la clé `minecolonies:buildmode` avec
`Initial::External`, c'est-à-dire une liste vide. `Settings::cycle` répond
`Refusal::NoChoices` tant que personne n'a appelé `Value::adopt_choices` avec les noms.

**Ce qu'il faudrait** : une source de noms côté hôte (une capacité du jeu qui expose le
registre des itérateurs) ou une liste figée dans les données du mod.

## 3. Le côté client du module n'est pas porté

`SettingsModule.serializeToView` (`SettingsModule.java:96-104`) et
`SettingsModuleView.deserialize` (`:40-69`) envoient chaque réglage par le même
`StandardFactoryController` que le NBT, avec un `int` de taille puis
`ResourceLocation` + valeur par entrée. Le port n'a **qu'un côté**, comme le reste du
crate : `network::buildings::TriggerSetting` transporte déjà la valeur en octets
opaques, et c'est là que ce module se raccordera quand le décodeur existera.

Conséquence mesurable : la fusion « le serveur a une liste plus courte que le client »
(`:56-68`) n'est portée que pour le chemin NBT (`Settings::apply_one`), pas pour un flux
réseau.

## 4. `isActive` n'est pas calculable ici

`ISetting.isActive` reçoit le module et lit, selon la classe, un effet de recherche
(`CrafterRecipeSetting.java:49-52`, `BuilderModeSetting.java:68-77`), un mod chargé
(`DynamicTreesSetting.java:29-32`), la liste de recettes de la colonie
(`RecipeSetting.java:184-195`) ou un réglage voisin (`GuardFollowModeSetting.java:42`).
Le port nomme la condition (`value::Gate`) mais ne peut pas l'évaluer : il n'y a ni
recherche, ni registre de mods, ni module de crafting dans ce crate.

`Settings::get_if(id, active)` prend donc le prédicat de l'appelant — c'est exactement
ce que `getOptionalSetting` fait de l'intérieur, sorti à la frontière.

## 5. Le filtre de bloc demande au jeu

`BlockSetting`'s filtre (`BlockSetting.java:129-142`) interroge `BlockItem`,
`EntityBlock`, `FallingBlock`, `BlockTags.LEAVES`, la forme de collision et
`blocksMotion()`. Aucun des six n'est dans `mod_api` : `BlockFacts` les reçoit en
booléens. Un appelant qui ne les connaît pas ne peut pas valider un bloc — il peut
seulement stocker l'identifiant, ce que `Value::Block` permet sans filtre.

## 6. Un réglage de recette n'a pas de liste de recettes

`RecipeSetting.getSettings(building)` lit les recettes du module de crafting
(`RecipeSetting.java:98-118`) et `getValue` retombe sur la première
(`:66-96`). Le port prend la liste en argument (`Value::recipe_token(id, &[Token])`)
parce que `crate::crafter_recipes` ne donne pas la liste d'un bâtiment à partir de son
`Settings`. À raccorder quand l'inventaire des recettes d'un hut sera adressable.

## 7. Deux défauts de Java non reproduits (choix explicite)

- `StringSetting.set` stocke `index = -1` pour un nom absent (`:193-196`) et
  `getValue` lève ensuite (`:73-75`). Le port refuse (`NotAChoice`).
- `StringSetting.trigger` remet `currentIndex = 0` quand aucun indice n'est autorisé,
  même si 0 est refusé (`:157-161`). Le port refuse (`NoAllowedChoice`) et laisse
  l'indice en place.

Ces deux-là sont dans le code du port **et** dans son rapport : ce ne sont pas des
oublis.
