# Ce qui manque, et ce que ça coûte

Écrit en portant les fabriques de réglages (`api/colony/buildings/modules/settings/`,
5 interfaces + `ISettingKey` + la vue) et les 13 implémentations de
`core/colony/buildings/modules/settings/SettingsFactories.java`.
Rien ici n'est dans le code : pas de type inventé, pas de valeur devinée.

## 1. Un `BlockItem` est un nom de registre, pas un objet

`IBlockSettingFactory.getNewInstance(BlockItem def, BlockItem current)`
(`IBlockSettingFactory.java:39`) reçoit deux items. Le port reçoit deux **chaînes**
(`Arg::Block(&str)`, `Value::Block(String)`), parce que `mod_api` n'expose ni `BlockItem`
ni `ForgeRegistries.ITEMS` (déjà noté par `building_settings_api/MANQUANT.md` §5 pour le
filtre `BlockFacts`).

**Différence qui compte, et que le port refuse au lieu de la reproduire.**
`BlockSettingFactory.deserialize` fait
`(BlockItem) ForgeRegistries.ITEMS.getValue(new ResourceLocation(nbt.getString("value")))`
(`SettingsFactories.java:267-268`). Un identifiant inconnu rend `null`, le cast passe, et
Java construit `new BlockSetting(null, null)` : un réglage qui existe, dont la valeur est
`null`, et qui lève un `NullPointerException` au premier `render` (`BlockSetting.java:127`
construit un `ItemStack(value)`). Le port refuse une valeur vide
(`value::from_data`, test « an empty item id names no block ») : pas de réglage nul.

**Ce qu'il faudrait** : une capacité de l'hôte qui dise « cet identifiant est-il un item
de bloc, et lequel » — c'est la même que celle réclamée par `BlockFacts`.

## 2. `IStringSetting` est déjà `Value::Choice`, sans les getters nommés

`IStringSetting` (`IStringSetting.java:8-39`) demande `getValue`, `getDefault`,
`getCurrentIndex`, `getSettings`, `set`. Les cinq existent dans
`building_settings_api::Value` : `choice()`, `choices().first()`, l'accès à `index`,
`choices().to_vec()`, `set_choice`. Le port n'ajoute pas de type `StringSetting` par-dessus
— ce serait le même champ deux fois.

Deux règles Java que le port garde et qu'un appelant doit connaître :

- `getDefault` rend **toujours** `settings.get(0)` (`StringSetting.java:77-81`), même quand
  l'indice courant est ailleurs. `seed` (`family.rs`) applique cette règle.
- `set(value)` fait `currentIndex = getSettings().indexOf(value)` (`:195`) : un nom absent
  donne `-1` et le `getValue` suivant lève (`:73-75`). Le port refuse (`NotAChoice`).

**Ce qui manque** : rien côté type ; ce qui manque est l'appelant qui lirait un réglage par
son nom plutôt que par son id de page.

## 3. `ICraftingSetting` a besoin de `IRecipeStorage` et d'`IBuilding`

`ICraftingSetting` (`ICraftingSetting.java:14-47`) : `getValue(IBuilding)`,
`getValue(IBuildingView)` rendent un `IRecipeStorage` ; `getSettings(IBuilding)` rend une
`List<ItemStack>` ; `set(IRecipeStorage)`. Aucun des trois types (`IBuilding`,
`IRecipeStorage`, `ItemStack`) n'est dans ce crate pour ce module : `getValue` lit les
recettes du module de crafting du bâtiment (`RecipeSetting.java:66-79`) et `getSettings`
la sortie principale de chaque recette (`:98-107`).

Le port garde la moitié qui ne dépend de rien : `Value::Recipe { module, token }`,
`Value::set_recipe`, `Value::recipe_token(id, &[Token])` qui rend le jeton ou retombe sur
le premier — exactement `RecipeSetting.getValue` (`:77`) — et `Factory::Recipe` qui refuse
un premier argument qui n'est pas un `IToken`.

**Ce qu'il faudrait** : une couche qui, pour un bâtiment, donne la liste des jetons de son
module de crafting ; c'est le même trou que `building_settings_api/MANQUANT.md` §6.

## 4. `Settings` est une carte fermée, donc la fusion d'écran ne peut ni ajouter ni retirer

`SettingsModuleView.deserialize` fait deux choses que `Settings` ne peut pas faire :

- `settings.putIfAbsent(settingsKey, setting)` (`:52`) **ajoute** une clé que la page ne
  déclare pas ;
- `settings.remove(entry.getKey())` (`:61`) **retire** une clé absente de la charge.

`building_settings_api::Settings` n'expose ni `insert` ni `remove` (ses `entries` sont
prises par `Settings::of`, qui ne construit que les déclarations de la page). `view::merge`
applique donc la moitié « mise à jour » et **rapporte** les deux autres dans
`MergeReport::added` / `removed`, au lieu de les perdre en silence.

**Ce qu'il faudrait** : `Settings::remove(id)` et `Settings::insert(SettingKey, Value)`
dans `src/building_settings_api/module.rs` — dossier d'un autre agent, pas celui-ci.

## 5. `isActive` n'est pas calculable ici

Déjà dit par `building_settings_api/MANQUANT.md` §4 : `isActive` lit un effet de
recherche, un mod chargé, la liste de recettes de la colonie ou un réglage voisin.
`view::to_show` et `view::trigger` prennent donc le prédicat de l'appelant, comme
`getOptionalSetting` le fait de l'intérieur.

## 6. La moitié « tampon réseau » de `IFactory` n'est pas portée

`IFactory` (`IFactory.java:78-90`) demande à chaque fabrique un codec
`FriendlyByteBuf` :

- `serialize(controller, output, buffer)` — un booléen puis un booléen
  (`SettingsFactories.java:70-74`), un index puis les noms (`:166-174`), un item puis un
  item (`:273-278`), deux entiers (`:335-340`), un drapeau + un jeton + un module
  (`:642-650`) ;
- `deserialize(controller, buffer)`.

`FriendlyByteBuf` n'existe pas dans `mod_api`, et le port n'a **qu'un** côté du réseau :
`network::buildings::TriggerSetting` transporte la valeur en octets opaques. Le codec NBT,
lui, est porté (`Value::data`, `value::from_data`), et c'est le seul que `merge` et
`to_show` traversent.

**Conséquence mesurable** : `SettingsModuleView.deserialize` ne peut pas être exercé sur
un vrai flux ; `view::merge` prend la charge déjà décodée en `(SettingKey, Value)`.

## 7. `IFactoryController` et `FactoryVoidInput` ne sont pas des types du port

Les cinq interfaces de fabrique reçoivent un `IFactoryController` et un
`FactoryVoidInput.INSTANCE` (`FactoryVoidInput.java:9`, constructeur privé, singleton).
Le port n'en a pas besoin : le seul service que les fabriques de réglages demandent au
contrôleur est la sérialisation du jeton de recette
(`SettingsFactories.java:622`, `:635`), déjà portée par `value::token_tag`/`token_of`.
`Family::new_instance(context)` prend donc le contexte seul.

**Ce qu'il faudrait** pour un portage littéral : un type jeton vide et un contrôleur qui
sache (dé)sérialiser un `Token` — sans usage dans ce crate, donc non inventé ici.
