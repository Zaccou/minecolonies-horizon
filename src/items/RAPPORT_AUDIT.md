# Audit de fidélité de `src/items` contre le Java

Relecture complète du module, règle par règle, contre les sources Java de
`/workspace/minecolonies-src/src/main/java/com/minecolonies/` (`core/items/`,
`api/items/`, `core/enchants/`, `api/enchants/`, `apiimp/initializer/`
`ModItemsInitializer.java` et `ModEnchantInitializer.java`).

**Aucune compilation n'a été lancée** (règle 2 de la mission) : les corrections sont des
lectures du Java, pas des passes de `cargo`. L'état « vert » reste à obtenir par
l'orchestrateur.

---

## 1. Méthode

Pour chaque règle du Rust :

1. ouvrir le `fichier.java:ligne` cité, puis le Java à cette ligne ;
2. **re-dériver** la règle depuis le Java avant de relire le Rust (ordre des tests, filtre,
   borne, constante, cas vide) ;
3. comparer ; corriger le Rust **seulement** là où une ligne Java le contredit.

Trois vérifications mécaniques ont été ajoutées, parce qu'elles attrapent ce que l'œil rate :

- **les 60 lignes d'aliments** : un script extrait de `ModItemsInitializer.java` les
  `ModItems.X = new ItemFood|ItemBowlFood(...nutrition(N).saturationMod(S)…, TIER)` et les
  compare ligne à ligne aux `f(...)`/`bowl(...)` de `food.rs`, **numéro de ligne cité
  compris**. Résultat : 60/60, forme (`ItemFood`/`ItemBowlFood`), nutrition, saturation,
  palier et ligne identiques.
- **les 148 enregistrements + les 15 cultures** : pour chaque ligne de `ITEMS`, le script
  ouvre la ligne citée et vérifie que l'id y figure. Résultat : 161/163 exactes ; les 2
  autres sont les deux portes (`gate_iron`, `gate_wood`) dont la ligne passe par
  `IRON_GATE`/`WOODEN_GATE` (`ModItemsInitializer.java:299-300`, commentaire déjà en place).
- **les citations** : un troisième script ouvre **chaque** `fichier.java:ligne` du module et
  signale celles qui pointent un fichier absent, une ligne hors bornes, une ligne vide ou un
  commentaire. C'est lui qui a trouvé les **deux dernières** citations fausses (§4.2).

Ce qui n'a **pas** été fait : lire le Java « en gros ». Chaque affirmation ci-dessous porte
sa ligne, ou est marquée `a verifier`.

---

## 2. Comptage des citations, par script

| Mesure | Valeur |
| --- | ---: |
| occurrences `fichier.java:ligne` dans `src/items` (5 `.rs` + `MANQUANT.md` + `RAPPORT.md`) | **501** |
| citations distinctes (fichier, début, fin) | **376** |
| fichiers Java distincts cités | **68** |
| fichier Java introuvable dans le dépôt | **1** — `x.java:1`, qui est une **ligne de test fabriquée** (`mod.rs`, `tests::an_out_of_range_stack_size_is_refused_by_name`), pas une affirmation sur le mod |
| ligne hors bornes | **2 apparences** — `Constants.java:168` et `:169`, toutes deux correctes : le vérificateur résout par **nom de fichier** et `Constants.java` existe deux fois (`api/util/constant/Constants.java`, 205 lignes — la bonne — et `core/client/gui/questlog/Constants.java`, 53) |
| ligne vide ou commentaire seulement, **après corrections** | **0** |
| citations **fausses avant** cet audit | **9** (10 occurrences), toutes corrigées — voir §4.2 |
| citations fausses restantes | **0**, hors les deux cas expliqués ci-dessus |

Les six fichiers Java les plus cités en citations distinctes :
`ModItemsInitializer.java` (218), `DefaultRecipeProvider.java` (15),
`DefaultBakerCraftingProvider.java` (11), `ItemAssistantHammer.java` (7),
`FoodUtils.java` et `RaiderDamageEnchant.java` (5 chacun).

---

## 3. Tableau de fidélité

Verdicts : **fidèle** (règle identique au Java), **divergent-corrigé** (le Rust disait autre
chose, la ligne Java tranche, le code/le test/la doc est corrigé dans ce lot),
**absent** (le Java fait quelque chose que le port ne porte pas — listé dans `MANQUANT.md`),
**partiel** (le port porte une partie de la règle).

### 3.1 `mod.rs` — les 163 items, leur catégorie, leur pile, leur rareté, leur gabarit

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 1 | 163 lignes dans `ITEMS` | 148 `registry.register` (`ModItemsInitializer.java:97-463`) + 15 `ItemCrop` (`MinecoloniesCropBlock.java:229`) | fidèle |
| 2 | 148 = 130 champs + 18 œufs | 130 champs `Item` (`ModItems.java`) ; 18 `ForgeSpawnEggItem` en ligne (`:386-463`) | fidèle |
| 3 | id et ligne des 148 | script §1 : 148/148 | fidèle |
| 4 | `stack` = `Fixed(1)` des 5 sceptres/bannière | `stacksTo(1)` (`ItemScepterGuard.java:43`, `ItemScepterPermission.java:73`, `ItemScepterLumberjack.java:51`, `ItemScepterBeekeeper.java:52`, `ItemBannerRallyGuards.java:69`) | fidèle |
| 5 | `Fixed(1)` des 2 déployeurs | `ItemSupplyChestDeployer.java:72`, `ItemSupplyCampDeployer.java:51` | fidèle |
| 6 | `Fixed(16)` des 5 parchemins | `stacksTo(16)` (`ModItemsInitializer.java:97,100,103,106,109`) | fidèle |
| 7 | `Fixed(16)` de `colony_banner` | `ItemColonyFlagBanner.java:37` | fidèle |
| 8 | `Fixed(16)` de `magicpotion` | `ItemMagicPotion.java:15` | fidèle |
| 9 | `Fixed(64)` des 11 matériaux | `ItemAncientTome.java:25`, `ItemClipboard.java:46`, `ItemCompost.java:31`, `ItemResourceScroll.java:59`, `ItemQuestLog.java:42`, `ItemColonyMap.java:41`, `ItemMistletoe.java:17`, les 4 pâtes `:17` chacune | fidèle |
| 10 | `EngineDefault` de `adventure_token`, des 4 bouteilles, des 2 portes, de `firearrow`, des 60 `ItemFood` | `new Item.Properties()` sans `stacksTo` (`:280`, `:241-244`, `:299-300`, `:263`, `:143-230`) | fidèle |
| 11 | `Damageable` des 26 (armures, meshes, 2 épées, lance, arbalète, 2 sceptres) | `durability(n)` (`:32`, `:36`, `:43`, `:73`, `:131-134`) et `defaultDurability` d'`ArmorItem` (`ItemPlateArmor.java:18`, `ItemPirateGear.java:16,23`, `ItemSantaHead.java:18`, `ItemBuildGoggles.java:19`) | fidèle (sauf #25) |
| 12 | 2 raretés `UNCOMMON` | `ItemBuildGoggles.java:36`, `ItemScanAnalyzer.java:62` | fidèle |
| 13 | 5 gabarits seulement | `SwordItem` (`ItemChiefSword.java:33`, `ItemIronScimitar.java:19`), `TridentItem` (`ItemSpear.java:26`), `BowItem` (`ItemPharaoScepter.java:27`), `ArrowItem` (`ItemFireArrow.java:17`) | fidèle |
| 14 | 12 catégories, 17/79/14/14/3/1/5/5/2/18/4/1 | comptes recalculés sur la table et sur les classes | fidèle |
| 15 | les 12 catégories sont un découpage du port | Java n'a pas d'équivalent : c'est un choix documenté | fidèle (assumé) |
| 16 | `Category::Document` décrit 5 « menu openers » | `ItemAncientTome` n'ouvre **aucune** fenêtre : il écrit `raid_will_happen` à chaque tick et brille si vrai (`ItemAncientTome.java:29-52`) | **divergent-corrigé** (§4.3) |
| 17 | `Category::Potion` : « ingrédient de brewing stand et rien d'autre » | l'alchimiste le fabrique (`DefaultAlchemistCraftingProvider.java:40-43`) et le **druide** le consomme (`EntityAIDruid.java:55-61`, `DruidCombatAI.java:146`) ; aucun `BrewingRecipe` ne le nomme | **divergent-corrigé** (§4.3) |
| 18 | « les 46 classes de `core/items/` » | 52 fichiers, 50 classes d'items (`ls`) | **divergent-corrigé** (§4.3) |
| 19 | `santa_hat` : « `stacksTo(500 * 11)` de durabilité » | multiplicateur 500 (`ItemSantaHead.java:18`) × unité casque 11 (`MineColoniesArmorMaterial.java:25`) ; aucun `stacksTo` | **divergent-corrigé** (§4.3) |
| 20 | 148 appels cités `:246-467` | les 5 parchemins sont à `:97-109`, le dernier enregistrement à `:463` | **divergent-corrigé** (§4.2) |
| 21 | `StackLimit::Damageable` = « use wears it out » | `durability(0)` : `banner_rally_guards` (`:69`) et `scan_analyzer` (`:62`) ne peuvent **jamais** être endommagés | **divergence gardée** (§5.1, `a verifier`) |

### 3.2 `tools.rs` — durabilités, allonge, dégâts, armure

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 22 | 3 marteaux 200/400/1000, allonge 1/2/3 | `ModItemsInitializer.java:66-68` | fidèle |
| 23 | cooldown 5 ticks | `addCooldown(this, 5)` (`ItemAssistantHammer.java:236`) | fidèle |
| 24 | usure 1 par bloc posé | `damageItem(…, 1, …)` (`:189`) | fidèle |
| 25 | une pose par usage, retour immédiat | `return new BuildAttemptResult(true, true)` (`:404`), après le filtre « un seul `ItemStack` requis » (`:286`) | fidèle |
| 26 | 1 usage sur 20 encourage le bâtisseur | `rand.nextInt(20) == 0` (`:359`) | fidèle |
| 27 | `positions()` = boule fermée (7/33/123) | boucle `currentDistance 0..=reach` + `distanceSq <= currentDistance²` (`:238-250`) | fidèle |
| 28 | ordre des refus : colonie → ordre de bâtisseur → dégagement | `:88-91` puis `:94-101` puis `:154-159` | fidèle |
| 29 | les refus cités `:106`, `:110-116`, `:155-160` | `:106` est un `return;` de chargement de plan, `:110-116` un contrôle de module, `:155-160` rate la ligne du test | **divergent-corrigé** (§4.2) |
| 30 | 3 refus | Java a **5** sorties sans pose : silencieuse (`:88-91`), « notloaded » (`:162-168`), « onlyactive » (`:135-138`), « notcleared » (`:154-159`), « noitems » (`:128`, `:183`) | **partiel** (`MANQUANT.md` §2) |
| 31 | lance : durabilité 250, charge ≥ 10 ticks, dégâts de base 3 | `:32`, `:55`, `:28` | fidèle |
| 32 | refus au dernier point d'usure | `getDamageValue() >= getMaxDamage() - 1` (`:86-89`) | fidèle |
| 33 | épée du chef : `DIAMOND, 3, -2.4f` | `ItemChiefSword.java:33` | fidèle |
| 34 | lévitation 200 ticks, amplificateur 2 | `:23`, `:24`, appliqués `:51` | fidèle |
| 35 | lueur 600 ticks / 60 blocs sur les barbares | `Constants.java:168-169`, lus `ItemChiefSword.java:41-42` | fidèle |
| 36 | cimeterre : `IRON, 3, -2.4f` | `ItemIronScimitar.java:19` | fidèle |
| 37 | unités de durabilité d'armure 13/15/16/11 (bottes, jambières, plastron, casque) | `MineColoniesArmorMaterial.java:21-26` | fidèle |
| 38 | durabilité = unité × multiplicateur | `:59` | fidèle |
| 39 | 5 matériaux (mult., protection, enchantement, robustesse) | `ItemPlateArmor.java:18-23`, `ItemPirateGear.java:16-21` et `:23-28`, `ItemSantaHead.java:18-23`, `ItemBuildGoggles.java:19-24` | fidèle |
| 40 | protection 3/6/8/3, 2/5/6/2, 3/6/8/3, 0, 0 | mêmes lignes | fidèle |
| 41 | meshes 500/1000/1500/2000 + `setNoRepair` | `ModItemsInitializer.java:131-134` | fidèle |
| 42 | sceptre de garde / de permission : durabilité 2 | `:43`, `:73` | fidèle |
| 43 | bannière et scanner : durabilité 0 | `:69`, `:62` | fidèle sur le nombre, voir #21 |
| 44 | scepter du pharaon : durabilité 384, vitesse `× 3.0` | `:36`, `:77` | fidèle |
| 45 | « une fois et demie l'arc vanilla » (doc) | aucune ligne du dépôt ne porte `BowItem` | **divergent-corrigé** (§4.3, devenu `a verifier`) |
| 46 | Power/Punch/Flame lus sur l'arc (`+0.5×n+0.5`, knockback = n, 5 s de feu) | `ItemPharaoScepter.java:83-98` | **absent** (`MANQUANT.md` §2) |
| 47 | `canPerformAction` : la lance accepte les actions d'épée | `:103-107` | **absent** (pas de hook `tool_action`) |
| 48 | total des dégâts d'une épée (3 + 3 + bonus de palier) | la formule est vanilla (`SwordItem#createAttributes`), absente de ce dépôt | **absent** assumé (`MANQUANT.md` §3) |
| 49 | `ToolStats.damage` décrit « bonus par rapport à la main vide » | c'est l'argument `attackDamageModifier` de `SwordItem`, pas un total | **divergent-corrigé** (§4.3) |
| 50 | sons du marteau, de la lance, de la bouteille | `:384-402`, `:72/:77`, `:62/:73/:109` | **absent** (`MANQUANT.md` §2) |

### 3.3 `food.rs` — les 79 mangeables

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 51 | 60 lignes `f`/`bowl` : nutrition, saturation, palier, forme, ligne | `ModItemsInitializer.java:143-230` | fidèle (script : 60/60) |
| 52 | 8 `ItemBowlFood` | `:145,162,163,171,184,187,206,225` | fidèle |
| 53 | les 4 pains : 5/0.6/1, 6/0.7/1, 5/0.6/1, 5/2.0/2 `alwaysEat` | `ItemMilkyBread.java:30-31`, `ItemSugaryBread.java:31-32`, `ItemGoldenBread.java:31-32`, `ItemChorusBread.java:32-34` | fidèle |
| 54 | `CureAll` / `CurePoison` / `Heal(4)` / téléport surface | `:52`, `:54`, `:53`, `:55` (respectivement) | fidèle |
| 55 | effet `speed` 600 ticks, amplificateur 0, chance 1.0 | `ItemSugaryBread.java:33` | fidèle |
| 56 | bol rendu à un joueur seulement | `ItemBowlFood.java:43-64` | fidèle |
| 57 | 15 cultures : 1 / 0.3, pas de palier | `ItemCrop.java:49` | fidèle |
| 58 | `saturation_points` = `nutrition × mod × 2` | formulaire vanilla (`FoodData#add`), absent du dépôt | fidèle, assumé (`MANQUANT.md` §3) |
| 59 | durée d'usage = 32 × palier | `ItemFood.java:75`, `ItemBowlFood.java:70` | fidèle |
| 60 | `in_all_foods` : 59 items, `fried_rice` exclu | `getAllFoods()` liste **60** entrées, `fried_rice` en dernière position (`ModItems.java:253`) | **divergent-corrigé** (§4.1) |
| 61 | `compost_chance("fried_rice")` = `None` | la boucle compost enregistre tout `getAllFoods()` à facteur 6 (`ModItemsInitializer.java:477-480`, `:490`) | **divergent-corrigé** (§4.1) |
| 62 | 4 pains compostés à la main, facteur 6 | `:468-471` | fidèle |
| 63 | `mistletoe` = 0.25 | `:482` | fidèle |
| 64 | ingrédients : rien, faute de `FoodProperties` | `:487-488` (`food != null`) | fidèle |
| 65 | `poisonousfood` = 4 items vanilla | `ModTags.java:70` + `DefaultItemTagsProvider.java:178-182` + le tag généré | fidèle |
| 66 | refus citoyen : poison → culture → `niveau + 1` | `FoodUtils.java:45`, `:62-65`, `:67-73` | fidèle |
| 67 | `EDIBLE` = `ISFOOD && !ISCOOKABLE`, testé **avant** le poison | `FoodUtils.java:36`, `:45` | **partiel** (jamais modélisé : `citizen_can_eat` part d'un `&Food`) |
| 68 | `workBuilding.canEat(stack)` | `FoodUtils.java:51` | **absent** (règle de bâtiment) |
| 69 | `building_level_for_food` = `max(2, min(n-1, 5))` | `FoodUtils.java:82` | fidèle |

### 3.4 `materials.rs` — les 14 matériaux et les 4 bouteilles

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 70 | 7 ingrédients, dans l'ordre | `ModItems.java:172-182` | fidèle |
| 71 | les 4 pâtes ne sont dans aucune liste | `:233-239` vs `getAllIngredients` | fidèle |
| 72 | 14 lignes, 1 `Use` par recette citée | script : **22/22** lignes `craft`/`at` nomment bien l'item attendu | fidèle |
| 73 | 14 `source` de matériau | script : 14/14 (dont `ItemCompost.java:31`, `ItemMistletoe.java:17`, `ItemAdventureToken.java:28`) | fidèle |
| 74 | `craft_remainder` sur 3 bouteilles | `ModItemsInitializer.java:242-244` | fidèle |
| 75 | `bottle_becomes` : vache/chèvre → lait (200 t), eau → eau (20 t), bébé et air refusés | `ItemLargeBottle.java:50-53`, `:60-69`, `:71-80`, `:91-94`, `:107-117` | fidèle |
| 76 | « seulement la bouteille vide est un outil » cité `:53-55` | c'est `:50-53` (et `:91-94` pour `use`) | **divergent-corrigé** (§4.2) |
| 77 | cooldown actif = pas de remplissage | `player.getCooldowns().isOnCooldown(this)` (`:55`) | **partiel** (non modélisé) |
| 78 | `block_of` = les 3 objets-blocs | `:299-301` et `crate::blocks` | fidèle |
| 79 | `job_consumers`/`job_producers` lisent `kinds` | `kinds::ferme.rs:208` (6 compost) | fidèle (test croisé) |
| 80 | `ItemCompost.useOn` : pousse une culture ou bonemeal | `:44-80` | **absent** (`MANQUANT.md` §2) |

### 3.5 `enchant.rs` — `raider_damage_enchant`

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 81 | id, chemin, `VERY_RARE`, `WEAPON`, `MAINHAND` | `ModEnchantInitializer.java:17`, `RaiderDamageEnchant.java:6`, `:15`, `ModEnchants.java:14` | fidèle |
| 82 | `getMinCost` = 10, `getMaxCost` = 50, à tout niveau | `:21`, `:27` (argument ignoré) | fidèle |
| 83 | `getMinLevel` = 1, `getMaxLevel` = 2 | `:33`, `:39` | fidèle |
| 84 | `getMinLevel` présenté comme « la plus petite puissance de table » | c'est la borne basse du **niveau** ; la puissance de table, c'est `getMinCost` | **divergent-corrigé** (§4.3) |
| 85 | `1 + niveau / 5` en flottant | `AbstractEntityMinecoloniesRaider.java:472` | fidèle |
| 86 | condition : serveur + vrai joueur + main principale ; `FakePlayer` exclu | `:428`, `:451`, `:460`, `:467` | fidèle |
| 87 | `Enchantment.Rarity` ≠ `mod_api::Rarity` (`VeryRare` → `None`) | `:17` + `content_declarations.rs:227-236` | fidèle |
| 88 | enregistrer l'enchantement | aucun `Registrar` pour un enchantement | **absent** (`MANQUANT.md` §8) |

### 3.6 Une prémisse de la mission : « les enchantements par défaut »

**Aucun item de MineColonies n'arrive enchanté.** Ce n'est pas une omission du port, c'est ce
que le Java dit : un `grep` de `Enchantments.` dans `core/items/` et `api/items/` ne rend que
**trois** lignes, toutes dans `ItemPharaoScepter.java` (`:83`, `:89`, `:95`), et toutes les
trois sont des **lectures** au tir (`POWER_ARROWS`, `PUNCH_ARROWS`, `FLAMING_ARROWS`), jamais
une écriture. Le mod n'ajoute donc aucun enchantement à un `ItemStack` de sa fabrication ;
le seul enchantement qu'il **déclare** est `raider_damage_enchant` (§3.5), et il ne l'équipe
sur rien.

| # | Rust | Java | Verdict |
| ---: | --- | --- | --- |
| 89 | aucune notion d'enchantement par défaut | `core/items/` + `api/items/` : trois lectures (`ItemPharaoScepter.java:83-98`), zéro écriture | fidèle (rien à porter) |

---

## 4. Divergences corrigées, avec avant / après

### 4.1 `fried_rice` est dans `getAllFoods()` — code, deux tests et doc

**Ce que le Rust affirmait** : « `getAllFoods()` en liste 59 sur 60, et la manquante est
`fried_rice` : c'est **le seul aliment non compostable** » (`food.rs`, en-tête §2), et en
conséquence :

```rust
// avant
pub fn in_all_foods(item: &str) -> bool {
    of(item).is_some()
        && of(item).map(|food| food.form) != Some(FoodForm::Crop)
        && !matches!(item, "fried_rice" | "milky_bread" | "sugary_bread" | "golden_bread" | "chorus_bread")
}
pub fn compost_chance(item: &str) -> Option<f64> {
    …
    if matches!(item, "fried_rice") { return None; }
    …
}
```

et deux tests qui tenaient l'attente fausse (`listed.len() == 59`,
`compost_chance("fried_rice") == None`).

**Ce que le Java dit** : `getAllFoods()` est une liste de **60** entrées,
19 (palier 1, `ModItems.java:190-208`) + 23 (palier 2, `:211-233`) + 18 (palier 3,
`:236-253`), et **`fried_rice` en est la dernière** (`ModItems.java:253`). La boucle du
compost parcourt cette liste avec le facteur 6 (`ModItemsInitializer.java:477-480`) et
`Math.min(1, 13/6)` vaut 1.0 (`:490`). `fried_rice` est donc compostable **à 100 %**.

**Après** :

```rust
pub fn in_all_foods(item: &str) -> bool {
    of(item).is_some()
        && of(item).map(|food| food.form) != Some(FoodForm::Crop)
        && !matches!(item, "milky_bread" | "sugary_bread" | "golden_bread" | "chorus_bread")
}
```

`compost_chance` perd sa branche `fried_rice` ; les tests deviennent
`the_food_list_names_the_sixty_foods_and_not_the_four_breads` (60, et
`in_all_foods("fried_rice")` vrai) et
`the_composter_takes_every_food_including_fried_rice_and_the_ingredients_not`
(`Some(1.0)`). Le compte des 4 pains non listés, lui, était juste et reste : c'est
`ModItemsInitializer.java:468-471` qui les enregistre à la main.

C'est **le seul endroit où une valeur de table était fausse** : partout ailleurs, le nombre
écrit était le bon.

### 4.2 Neuf citations fausses (`fichier.java:ligne`) — 10 occurrences

Trouvées par le script (§1) et vérifiées à la main. Aucune ne change un comportement : elles
rendaient seulement la règle **invérifiable**.

| Où | Avant | Après | Ce qu'il y a réellement à la ligne |
| --- | --- | --- | --- |
| `food.rs` | `ItemBowlFood.java:15` | `:22` | `:15` est vide ; la déclaration de classe est `:22` |
| `tools.rs` | `ItemAssistantHammer.java:69` | `:72-75` | `:69` est une ligne de javadoc ; `this.reach = reach` est `:75` |
| `tools.rs` | `NotAColony` = `:106` | `:88-91` | `:106` est un `return;` de chargement de plan ; le test colonie/permission est `:88` |
| `tools.rs` | `NoBuilderOrder` = `:110-116` | `:94-101` (+ message `:135-138`) | `:110-116` contrôle un module de bâtiment ; la boucle et ses trois conditions sont `:94-101` |
| `tools.rs` | `StillClearing` = `:155-160` | `:154-159` | le test `stage == CLEAR \|\| CLEAR_NON_SOLIDS` est `:154` |
| `materials.rs` | `ItemLargeBottle.java:53-55` | `:50-53` (+ `:91-94`) | `:50` est le `if (this != large_empty_bottle)` de `interactLivingEntity` |
| `mod.rs` (2×) | `ModItemsInitializer.java:246-467` | `:97-463` | les 5 parchemins sont enregistrés `:97-109`, le dernier item `:463` |
| `mod.rs` | `ModItemsInitializer.java:96-108` | `:97-109` | les 5 `registry.register` des parchemins, dont le dernier est `:109` |
| `food.rs` | `ModItems.java:196-246` | `:188-254` | les trois listes de `getAllFoods` |

### 4.3 Dix affirmations de prose fausses, corrigées sans toucher au code

| Où | Avant | Java qui tranche |
| --- | --- | --- |
| `tools.rs` (cooldown marteau) | « cinq blocs par seconde » | 5 ticks = un quart de seconde ⇒ **quatre** par seconde (`ItemAssistantHammer.java:236`) ; le test du même fichier disait déjà `20 / 5 == 4` |
| `tools.rs` (`PHARAO_ARROW_VELOCITY`) | « une fois et demie l'arc vanilla » | `speed * 3.0F` (`ItemPharaoScepter.java:77`) ; **aucune** ligne du dépôt ne porte `BowItem`, donc le rapport à vanilla est devenu `a verifier` |
| `tools.rs` (`ToolStats::damage`) | « les dégâts d'attaque bonus par rapport à la main vide » | c'est le 3ᵉ argument de `SwordItem` (`ItemChiefSword.java:33`), que vanilla ajoute à sa base et au palier — pas un total |
| `mod.rs` (« 46 classes ») | 46 | 52 fichiers, **50** classes d'items (`ls core/items/*.java`, moins `package-info` et `MineColoniesArmorMaterial`) |
| `mod.rs` (`Category::Document`) | `ItemAncientTome` ouvre un menu | il écrit `raid_will_happen` dans son NBT et brille (`ItemAncientTome.java:29-52`) ; les quatre autres ouvrent bien une fenêtre (`ItemClipboard.java:131`, `ItemQuestLog.java:125`, `ItemColonyMap.java:119`, `ItemResourceScroll.java:68`) |
| `mod.rs` (`Category::Potion`) | ingrédient de brewing stand et rien d'autre | fabriqué par l'alchimiste (`DefaultAlchemistCraftingProvider.java:40-43`), consommé par le druide (`EntityAIDruid.java:55-61`) ; aucun `BrewingRecipe` ne le nomme |
| `enchant.rs` + `MANQUANT.md` §8 | `getMinLevel` = « la plus petite puissance de table » | c'est la borne basse du **niveau** ; la puissance de table est `getMinCost` (`RaiderDamageEnchant.java:21` vs `:33`). Le code (`accepts_level`) était déjà juste, seule la prose inversait les deux |
| `mod.rs` (santa) | « `stacksTo(500 * 11)` de durabilité » | multiplicateur 500 (`ItemSantaHead.java:18`) × unité casque 11 (`MineColoniesArmorMaterial.java:25`) = 5 500 ; aucun `stacksTo` |
| `materials.rs` + `RAPPORT.md` §3.5 (porcher) | « son bâtiment ne mange que des carottes » | c'est l'inverse : `canEat` **refuse** la carotte (`if (stack.getItem() == Items.CARROT) return false;`, `BuildingSwineHerder.java:57-60`) puis délègue à `super.canEat` (`:61`). La conclusion — aucun compost — reste juste, mais elle repose sur `kinds`, pas sur cette ligne |
| `materials.rs` (`MaterialKind::Catalyst`) | « une herbe de brasserie » | le gui n'entre dans **aucune** potion de brassage (`grep PotionBrewing` : la seule usine à potions citée est le conteneur générique `ContainerCraftingBrewingstand`) : l'alchimiste en fait la potion magique (`DefaultAlchemistCraftingProvider.java:40-43`) que le druide consomme (`EntityAIDruid.java:55-61`) — devenu « réactif d'alchimiste » |

**Traçabilité ajoutée** : 11 lignes de `ITEMS` déclaraient une taille de pile de 64 ou 16
avec, pour seule source, la ligne `registry.register` — qui ne porte pas le nombre. La ligne
de classe qui le porte est maintenant citée en commentaire au-dessus de chacune
(`ItemAncientTome.java:25`, `ItemClipboard.java:46`, `ItemCompost.java:31`,
`ItemResourceScroll.java:59`, `ItemQuestLog.java:42`, `ItemColonyMap.java:41`,
`ItemMistletoe.java:17`, les 4 pâtes `:17`, `ItemColonyFlagBanner.java:37`,
`ItemMagicPotion.java:15`, `ItemSupplyCampDeployer.java:51`).

---

## 5. Divergences gardées, et pourquoi

### 5.1 `durability(0)` compté comme `Damageable` — **gardé, marqué `a verifier`**

`mod.rs` classe `banner_rally_guards` (`ItemBannerRallyGuards.java:69`) et `scan_analyzer`
(`ItemScanAnalyzer.java:62`) en `StackLimit::Damageable`, donc `is_damageable() == true`.
Or `durability(0)` donne `maxDamage = 0` : en vanilla (`Item.canBeDepleted`), l'item ne peut
**jamais** être endommagé — c'est bien ce que dit par ailleurs `tools.rs` (« une durabilité
zéro, c'est “ne casse jamais”, pas “casse tout de suite” »).

Pourquoi ne pas avoir changé la table : les deux lignes Java prouvent `durability(0)` et
l'absence de `stacksTo`, mais la **conséquence** (0 ⇒ non endommageable, et pile à 64 par
défaut) est du code vanilla que ce dépôt ne contient pas. La remplacer par
`EngineDefault` + « non endommageable » demanderait d'ajouter un état à `StackLimit` sur une
règle que je ne peux pas citer ici. Le choix fait : la doc de `StackLimit::Damageable` dit
maintenant que, pour ces deux lignes, `is_damageable()` signifie « déclare une durabilité » et
non « s'use à l'usage », et `MANQUANT.md` §3 porte la ligne vanilla manquante. **Ni la taille
de pile ni le comportement d'un hook ne changent** : `damage` reste `0` dans `tools.rs`, donc
rien ne pourra l'user.

### 5.2 `may_assist` à trois refus sur cinq — **gardé**

Les deux refus manquants (plan non chargé, « pas d'item ») demandent le plan du chantier et
l'inventaire du joueur : `may_assist(in_colony, claimed_builder_order, cleared)` est une
fonction pure sur trois booléens, et l'étendre est un travail de hook, pas de table. C'est
listé en `partiel` (§3.2 #30) et dans `MANQUANT.md` §2, avec les deux lignes Java.

### 5.3 Les 4 pâtes hors `getAllIngredients` — **gardé**

C'est contre-intuitif mais vrai (`ModItems.java:172-182` ne les nomme pas, elles ne
contiennent ni `bread_dough`, ni `cookie_dough`, ni `cake_batter`, ni `raw_pumpkin_pie`), et
`materials.rs` a un test qui le tient. Rien à corriger.

### 5.4 Le porcher ne produit pas de compost — **gardé**

`kinds::ferme.rs:208` (six par recette, `api/crafting/CompostRecipe.java:31`) reste le seul
producteur ; la doc de `materials.rs` explique pourquoi le porcher n'y est pas, et la ligne
qu'elle citait a été corrigée : c'est `canEat` qui **refuse** les carottes
(`BuildingSwineHerder.java:57-60`), et non « un bâtiment qui ne mange que des carottes ». La
conclusion tient parce qu'aucune ligne de `kinds` ne donne de compost au porcher, pas parce
qu'il mange.

---

## 6. Ce que je n'ai pas pu vérifier

Tout ce qui suit est du **vanilla**, absent de ce dépôt, et reste marqué `a verifier`
là où le module s'appuie dessus :

1. `FoodData#add` et la saturation `nutrition × saturationMod × 2` (`food::saturation_points`).
2. `Item.getUseDuration` = 32 ticks pour un mangeable (`food::ITEM_USE_TICKS`).
3. les durabilités de `Tiers.DIAMOND` / `Tiers.IRON` (1561 / 250) : **volontairement non
   écrites**, `ToolStats.durability` reste `None` pour les deux épées.
4. `Item.Properties.durability` / `Item.canBeDepleted` pour `durability(0)` (§5.1).
5. le sens vanilla de `Enchantment.getMinLevel`/`getMinCost` et le prédicat
   `EnchantmentCategory.WEAPON` (`MANQUANT.md` §8).
6. que `BowItem` multiplie aussi par `3.0F` (la doc ne l'affirme plus).
7. **le SDK** : la compilation. Les noms utilisés ont été vérifiés par lecture de
   `.horizon/sdk/api/crates` — `mod_api::Item` (`content/content_declarations.rs:244-264`,
   champs `id`, `template`, `max_stack_size`, `rarity`, `crafting_remainder`, `block`),
   `Item::new` (`:311-319`), `Rarity` (`:227-236`), `EquipmentSlot`
   (`horizon-core/src/equipment_slot.rs`, variantes `MainHand`/`OffHand`),
   `Host::max_stack_size` (`host/items.rs:12`) — mais c'est un **grep**, pas le compilateur.
8. **les 148 items un par un quant au comportement** : l'audit couvre l'identité, la pile, la
   rareté, le gabarit et les nombres ; les interactions (`ItemClipboard` qui ouvre une
   fenêtre, `ItemScrollGuardHelp` qui pose des gardes, `ItemBannerRallyGuards` qui rallie)
   ne sont pas portées du tout — elles sont dans `MANQUANT.md` §2, pas dans une table.

---

## 7. État des fichiers du module après l'audit

| Fichier | Lignes | Tests | Ce qui a changé |
| --- | ---: | ---: | --- |
| `mod.rs` | 1130 | 20 | doc (50 classes, `Category::Document`, `Category::Potion`, santa, `Damageable`), 3 citations, 12 commentaires de traçabilité |
| `tools.rs` | 852 | 20 | doc (cooldown, allonge, `AssistRefusal`, vitesse du scepter, `damage`), 4 citations |
| `food.rs` | 951 | 27 | **`in_all_foods`, `compost_chance`**, 2 tests réécrits, doc (§2, poisons), 2 citations |
| `materials.rs` | 634 | 18 | doc (porcher, `Catalyst`, bouteille), 2 citations |
| `enchant.rs` | 664 | 10 | doc (`getMinLevel`, 2 endroits) |
| `MANQUANT.md` | — | — | §2 (sons, refus du marteau, enchantements de l'arc), §3 (`durability(0)` + « quatre »), §5 (`[i32; 4]`), §8 (`getMinLevel`) |
| `RAPPORT.md` | — | — | comptes §1, vérifications §5, porcher §3.5, §8 (renvoi vers cet audit) |

Aucun test n'a été supprimé ; **deux attentes de test fausses ont été corrigées** contre
`ModItems.java:253` et `ModItemsInitializer.java:477-480` (§4.1), et aucun test n'a été
réécrit pour faire passer une implémentation.
