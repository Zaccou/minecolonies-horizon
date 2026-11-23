# MANQUANT — ce que les items de MineColonies voudraient et que le port n'a pas

**Rien de manquant du SDK pour lire ces tables.** Le module n'appelle aucune API de l'hôte :
il n'utilise que `std`, `mod_api::{Item, Rarity}` (deux *types de contenu*, constructibles
sans hôte) et `crate::{blocks, building, jobs}`. `cargo horizon-mod sdk diff` reste vide.

Les manques ci-dessous sont ceux du **port**, et chacun est contourné par une valeur nommée,
jamais par une invention silencieuse.

## 1. Déclarer un item : c'est du contenu, et le contenu n'est pas dans ce module

**Ce que je voulais faire** : enregistrer les 163 items depuis `Hooks::register`, comme un
bloc se déclare avec `Registrar::block_key`.

**Ce qui existe** : `Registrar::block_key` pour les blocs
(`crates/horizon-mod-vocab/src/parts/blocks.rs:133`) et **aucun `Registrar::item`**. Un item
est une **déclaration de contenu** — `content::Item`
(`content/content_declarations.rs:244-266`) lue depuis
`data/<namespace>/horizon/item/<name>.json` (`template`, `max_stack_size`, `rarity`,
`components`, `crafting_remainder`, `block`, `arm_pose`).

**Ce que j'ai fait** : `ItemEntry::declaration()` rend le `mod_api::Item` que chaque ligne
demande (`max_stack_size`, `rarity`, `crafting_remainder`, `block`), et refuse par
`Refusal::NoTemplate` les 158 lignes dont le gabarit est une décision d'asset. Écrire les 163
fichiers JSON est la tranche *contenu* (règle 1 : pas de `data/`).

## 2. Aucun hook d'item n'est souscrit

**Ce que je voulais faire** : brancher `ItemAssistantHammer.useOn`, `ItemSpear.releaseUsing`,
`ItemCompost.useOn`, `ItemLargeBottle.use`/`interactLivingEntity`, les cinq parchemins.

**Ce qui existe** : `src/lib.rs` souscrit cinq hooks (`block_entity`, `right_click_block`,
`register_commands`, `run_mod_command`, `entity_join_level`) et rien de la famille `item_*`.
Côté SDK, les déclarations existent (`crates/horizon-mod-vocab/src/hooks/`) ; côté port, le
`Mod` de `src/lib.rs` appartient à un autre agent.

**Ce que j'ai fait** : les règles pures que ces hooks liront, sans les appeler —
`tools::may_assist`, `tools::spear_may_throw`, `materials::bottle_becomes`,
`food::citizen_can_eat`. Aucune n'a besoin d'un monde, d'un tick ni d'un `LevelRef`.

**Trois effets d'usage que ces règles pures ne couvrent pas** (relevés à l'audit du
17/11/2026, `RAPPORT_AUDIT.md` §3) :

| Ce que le Java fait | Ligne | Pourquoi ce n'est pas ici |
| --- | --- | --- |
| les **sons** de l'usage : `TRIDENT_THROW` au lancer de lance (`:72`, `:77`), `ARROW_SHOOT` au scepter du pharaon (`:113-120`), `CHAIN_HIT` une fois sur cinq et le son de pose du bloc pour le marteau (`:384-402`), `COW_MILK`/`getMilkingSound`/`BOTTLE_FILL` pour la grande bouteille (`:62`, `:73`, `:109`) | citées | un son se joue depuis un hook, avec un `LevelRef` ; aucune table ne peut le porter |
| les **deux refus** du marteau qui demandent l'état du monde : plan non chargé (`:102-106`, `:162-168`, message « notloaded ») et « des blocs à poser mais pas d'item » (`:128`, `:183`, message « noitems ») | citées | `tools::may_assist` prend trois booléens ; ces deux cas demandent le plan et l'inventaire |
| les **enchantements du scepter du pharaon** : Puissance (`+0.5 × niveau + 0.5` de dégâts de base, `:83-87`), Frappe (`knockback = niveau`, `:89-93`), Flamme (`setSecondsOnFire(5)`, `:95-98`) | citées | ce sont des lectures sur la flèche tirée, donc du hook `releaseUsing` |

## 3. Quatre nombres vanilla que ce dépôt ne contient pas

Quatre valeurs sont de **vanilla**, pas de MineColonies, et sont donc déclarées comme telles
et non citées d'un fichier du dépôt :

| Valeur | D'où elle vient | Où elle sert ici |
| --- | --- | --- |
| `Item.getUseDuration` d'un mangeable = **32 ticks** | `net.minecraft.world.item.Item` | `food::ITEM_USE_TICKS`, multiplié par le palier (`ItemFood.java:75`) |
| la saturation ajoutée = `nutrition × saturationMod × 2` | `net.minecraft.world.food.FoodData#add` | `food::saturation_points` |
| la durabilité d'une épée de `Tiers.DIAMOND` / `Tiers.IRON` (1561 / 250) | `net.minecraft.world.item.Tiers` | **pas** écrite : `ToolStats.durability` reste `None` pour les deux épées, et `tier` dit laquelle |
| `durability(0)` ne rend pas un item « cassable » : `maxDamage = 0` ⇒ il ne peut jamais être endommagé | `net.minecraft.world.item.Item.canBeDepleted` | `a verifier` — la table marque `banner_rally_guards` et `scan_analyzer` comme `Damageable`, ce qui n'y lit que « déclare une durabilité » (voir `RAPPORT_AUDIT.md` §3) |

Les deux premières sont assumées dans le code avec un commentaire qui nomme la classe
vanilla ; la troisième n'est **pas** écrite du tout, parce qu'un chiffre absent est plus
honnête qu'un chiffre deviné. Une assertion vérifie que la durabilité des deux épées est
`None`. La quatrième est la seule qui **change une lecture** (le drapeau `Damageable` de deux
lignes) : elle reste marquée `a verifier` plutôt que d'ajouter un état à `StackLimit` sur une
règle que je ne peux pas citer ici (audit, §5.1).

## 4. Un `ItemName` `const`

**Ce que je voulais faire** : `ItemEntry { id: ItemName, … }` pour qu'un id refusé le soit à
la compilation.

**Ce qui existe** : `crate::inventory::ItemName` (`src/inventory/stack.rs:34`) valide le
format mais possède une `String` et se construit par `ItemName::new`, donc pas dans une
`const`.

**Ce que j'ai fait** : `id: &'static str`, identique à `crate::jobs::kinds::Accepted.item` et
à `crate::blocks::Block.name` — trois tables, une convention. La validation du charset est un
test, pas un type (`tests::no_item_has_two_rows_and_every_row_names_itself`).

## 5. Un accès aux *tags* d'items

**Ce que je voulais faire** : dire « les quatre `poisonousfood` » par le tag plutôt que par
quatre noms, et « les quatre mailles » par le tag `minecolonies:meshes`.

**Ce qui existe** : `Host::entity_type_in_tag` (`host/items.rs`) pour les **entités** ; aucun
appel d'hôte ne lit un tag d'**item**, et `crate::blocks` n'en porte pas non plus (ses tags de
blocs vivent en données, `data/minecraft/tags/block/`).

**Ce que j'ai fait** : des listes nommées et leur source — `food::POISONOUS_FOOD`
(`[&str; 4]`) et `tools::MESH_DURABILITIES` (`[i32; 4]`). Le jour où `item_in_tag` arrive, la
liste de quatre reste la source et le tag la vérifie.

## 6. La recette comme objet

**Ce que je voulais faire** : `materials::Material { made_by_recipe: Recipe, … }` avec les
ingrédients.

**Ce qui existe** : `data/minecolonies/recipe/` (154 fichiers) et
`crate::jobs::kinds::Output::Recipe` — un `Product` qui dit « la recette décide » sans nommer
l'item. Aucun type `Recipe` dans le port, et `MANQUANTS.md` à la racine compte déjà les 143
items que ces recettes nomment sans déclaration.

**Ce que j'ai fait** : `Material::uses: &[Use]` avec l'**id de recette** et la **ligne du
datagen** qui la déclare, plus `job_consumers`/`job_producers` qui lisent
`crate::jobs::kinds` au lieu de le recopier.

## 7. Ce qui manque côté Java, et qui n'est donc pas porté

- **le contenu des 163 fichiers de déclaration** : il n'existe pas dans le dépôt Java, il est
  à écrire depuis ces tables (§1).
- **les modèles et textures** : `assets/` est une autre tranche, et aucune déclaration n'en
  nomme un.
- **les composants** (`minecraft:food`, `minecraft:max_damage`, les attributs de dégâts) :
  une déclaration les prend en `Vec<(String, Option<Tag>)>`, et un `Tag` n'a pas de
  constructeur accessible depuis une table `const`. Les nombres sont donc ici, les composants
  sont à générer depuis eux.

## 8. Déclarer un enchantement : le SDK n'a pas de registre pour ça

**Ce que je voulais faire** : enregistrer `minecolonies:raider_damage_enchant` comme
`ModEnchants.java:14` (`DeferredRegister<Enchantment>` sous `Constants.MOD_ID`) rempli par
`ModEnchantInitializer.java:17` — un `RegistryObject` qui porte la rareté `VERY_RARE`, la
catégorie `WEAPON` et le tableau `EquipmentSlot[] {MAINHAND}`.

**Ce qui existe**, et pourquoi aucun ne convient :

| Piste | Ce qu'elle fait | Pourquoi elle ne déclare pas un enchantement |
| --- | --- | --- |
| `Registrar::block_key` (`crates/horizon-mod-vocab/src/parts/blocks.rs:133`) | déclare un **bloc** | la famille `parts/` n'a aucun équivalent enchantement (`grep enchant parts/` : vide) |
| `Registrar::declare_datapack_registry` (`parts/datapack_registries.rs:43-64`) | ouvre un registre **du mod** (`example:spell`) | le registre visé ici est celui du jeu, `minecraft:enchantment` ; la fonction refuse une clé hors du namespace du mod |
| `Hooks::register_enchantment_damage_effects` (`generated/mod_api_generated.rs:1385`, `:6851-6860`) | enregistre un **nœud d'effet** nommé par une définition | il présuppose la définition déjà chargée (`item/enchantment_damage.rs:1`, `:35-43`) : « Unknown identifiers reject the enchantment with a diagnostic » |
| `Host::enchantments_compatible` (`host/items.rs:43-45`), `Game::native_enchantments()` (`hooks/notes.rs:2734`) | **lit** le registre | lecture seule : ni création, ni `RegistryObject` |
| `mod_api::EnchantmentInfo` (`item/types.rs:52-66`) | ce qu'un **lecteur de recettes** reçoit du registre (`id`, `max_level`, `curse`) | trois champs sur les onze que `enchant::RAIDER_DAMAGE` porte, et il est produit par l'hôte, jamais par le mod |

**Ce que j'ai fait** : `enchant::RAIDER_DAMAGE` porte les **dix** valeurs que les deux
fichiers Java énoncent (id, chemin, rareté, catégorie, créneaux, `getMinLevel`,
`getMaxLevel`, `getMinCost`, `getMaxCost`, source), `Definition::damage_multiplier` porte le
`1 + level / 5` lu par `AbstractEntityMinecoloniesRaider.java:472`, `enchant::applies` porte
la condition d'application (`:428`, `:451`, `:460`, `:467`), et `enchant::get`/`require`
répondent par nom. Aucun de ces objets n'appelle l'hôte : ce sont des valeurs.

**La signature qui fermerait le manque** (une proposition, pas une invention — elle suit
`Registrar::block_key`) : `EnchantmentRarity`, `EnchantmentCategory` et
`EnchantmentKey` seraient à **ajouter** au vocabulaire de contenu, aucun n'existant
aujourd'hui sous ce nom.

```rust
/// Déclare un enchantement du jeu. `path` dans le namespace du mod
/// (`raider_damage_enchant` de `minecolonies`), `rarity` et `slots` comme le
/// constructeur Java les prend, `category` comme un prédicat sur les items.
fn enchantment_key(&mut self, namespace: &str, path: &str) -> EnchantmentDeclaration;

impl EnchantmentDeclaration {
    fn rarity(self, rarity: mod_api::EnchantmentRarity) -> Self;
    fn category(self, category: mod_api::EnchantmentCategory) -> Self;
    fn slots(self, slots: &[EquipmentSlot]) -> Self;
    fn levels(self, min: u32, max: u32) -> Self;
    /// `10` à tous les niveaux ici : la formule est une **constante**, pas une
    /// fonction de niveau, et `Enchantment.getMinCost` de vanilla, lui, prend le
    /// niveau en argument.
    fn costs(self, min: i32, max: i32) -> Self;
    fn build(self) -> EnchantmentKey;
}
```

**Deux vocabulaires qui ne se recouvrent pas**, et que le port refuse de confondre :

- `Enchantment.Rarity` a quatre valeurs dont `VERY_RARE` ; `mod_api::Rarity` — la rareté
  d'**item** qu'une déclaration de contenu accepte
  (`crates/horizon-mod-vocab/src/content/content_declarations.rs:227-241`) — a quatre
  valeurs dont `Epic`. Trois noms communs, un quatrième qui n'existe que d'un côté. C'est
  pourquoi `EnchantmentRarity::to_item_rarity` répond `None` pour `VeryRare` au lieu de la
  rabattre sur `Epic`.
- `EnchantmentCategory.WEAPON` (`RaiderDamageEnchant.java:6`) est, en vanilla, un
  **prédicat sur les items** (`SwordItem`, `AxeItem`, …). Ce prédicat est du code vanilla que
  ce dépôt ne contient pas : le port garde le nom de la catégorie, pas le test d'item.

**Deux sémantiques vanilla, non écrites dans les deux fichiers portés** :
`Enchantment.getMinCost(level)`/`getMaxCost(level)` = la plage de **puissance de table**
pour un niveau donné, et `Enchantment.getMinLevel`/`getMaxLevel` = les bornes du **niveau**
de l'enchantement lui-même (1 à 2 ici, les niveaux étant numérotés à partir de 1). Les
littéraux (10, 50, 1, 2) sont cités du fichier ; leur **sens** est vanilla et assumé comme tel
dans la doc de `enchant.rs` — une version antérieure de ce paragraphe inversait les deux
(`getMinLevel` présenté comme une puissance de table), voir `RAPPORT_AUDIT.md` §4.

**Ce qui n'est pas ici, et qui appartient à d'autres tranches** :

- **la table de butin de l'enchanter** : `raider_damage_enchant` y apparaît à poids 15 au
  niveau 1 (`DefaultEnchanterCraftingProvider.java:198`) et à poids 1 au niveau 2
  (`:358`) ; c'est de la datagen (`generation`), pas une règle de l'enchantement.
- **le `hurt` du raider** : `MIN(damage, 7)`, `HP_PERCENT_PER_DMG = 0.03f`
  (`AbstractEntityMinecoloniesRaider.java:49`, `:54`) et le facteur de l'enchantement se
  composent sur la ligne `:472` ; le port de l'entité raider est celui de `entity_mobs`, et
  c'est là que `enchant::damage_multiplier` sera appelé.
