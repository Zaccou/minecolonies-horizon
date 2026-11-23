# Rapport — les utilitaires de l'API (`src/util_api`)

Mission : porter ce que le port ne couvre pas encore de
`minecolonies-src/src/main/java/com/minecolonies/api/util/` — **35 fichiers, 11 114 lignes** au
premier niveau, plus **22 fichiers, 4 936 lignes** dans `constant/` (mesuré : `ls *.java | wc -l`,
`cat *.java | wc -l`).

**État.** **11 modules**, **914 lignes de code** (hors commentaires et hors tests), **1 268 lignes
de tests** (même mesure), **105 tests**. Toutes les sources citées sont des lignes de
`minecolonies-src`. **Aucune compilation lancée depuis cette session** — voir §8. Le contrôle a rendu
**un** test rouge sur 156 — une attente fausse sur `unset_flag`. La correction **est déjà sur le
disque** : le rouge qui circule est antérieur à elle, et §9 donne la preuve de cet ordre plutôt qu'une
nouvelle réécriture du même test.

---

## 1. Les 35 fichiers, un par un

| Fichier Java | Lignes | État |
| --- | --: | --- |
| `Utils.java` | 220 | **porté** — `util_api::utils` (format `1.2k`, cinq opérations de bits, niveau de blueprint, découpage de chemin, scan en cube) |
| `Vec3Mutable.java` | 93 | **porté** — `util_api::vector` (sentinelle `-∞`, plancher, refus d'un bloc vide) |
| `Pond.java` | 111 | **porté** — `util_api::pond` (5×5×2, `VALID`/`SUBOPTIMAL`/`INVALID`, la coupure à 30 %) |
| `ShapeUtil.java` | 158 | **porté** — `util_api::shapes` (min/max/isEmpty/collision sur des boîtes `BlockShapes`) |
| `BlockStateUtils.java` | 187 | **porté** — `util_api::states` (les quatre comparaisons) |
| `BlockStateStorage.java` | 160 | **porté** — `util_api::states::StateFilter` (les deux modes, le `hashCode` écarté et expliqué) |
| `OptionalPredicate.java` | 175 | **porté** — `util_api::predicate` (les deux tables à neuf cases, les courts-circuits) |
| `LookHandler.java` | 97 | **porté** — `util_api::look` (lacet `−90`, tangage négatif, mémoire de 100 ticks, phase 17) |
| `FireworkUtils.java` | 103 | **porté** — `util_api::firework` (les quatre coins, une explosion, la borne 15) |
| `StatsUtil.java` | 148 | **porté** — `util_api::stats` (la clé `id;nom`, la garde manquante) ; le compteur est `advancements::stats` |
| `BlockPosUtil.java` | 1 243 | **partiel** — les sept distances et la boîte sont dans `base::geom`, les positions NBT dans `blueprint`, le scan en cube dans `utils` ; le reste lit un `Level` |
| `ColonyUtils.java` | 196 | **partiel** — `calculateCorners(AABB)` est `base::geom::BlockBox` ; le reste charge un blueprint Structurize |
| `InventoryUtils.java` | 3 518 | **déjà, en partie** — `inventory::{slots, stack, engine}` ; 142 méthodes `public static`, 19 mentions d'`IBuilding` |
| `ItemStackUtils.java` | 1 001 | **déjà, en partie** — `inventory::stack`, `items` ; trois prédicats de four déjà dans `ai_work_01/facts.rs:143-169` et `ai_work_03/facts.rs` |
| `InventoryFunctions.java` | 249 | **déjà** — les compositions d'`IItemHandler` sont `inventory::slots`/`engine` |
| `FoodUtils.java` | 405 | **déjà** — `items::food` (405 lignes de valeurs) et `citizens::happiness::saturation` ; le reste lit un citoyen |
| `CraftingUtils.java` | 241 | **déjà, en partie** — la profondeur de cycle est `colony_requests::bounds` (`MAX_CRAFTING_CYCLE_DEPTH`) ; le reste est un registre de recettes |
| `MathUtils.java` | 66 | **déjà** — `base::geom` : `square`, `twoDimDistance` (le `hypot` conservé), `clamp` |
| `NBTUtils.java` | 60 | **déjà** — `blueprint::nbt` lit les `ListTag` |
| `Vec2i.java` | 66 | **déjà** — clé `(i32, i32)` (comme `ai_gather/facts.rs:364`) et `base::geom::dist_sqr_2d` |
| `ChunkCapData.java` | 120 | **déjà** — `base::claims::ChunkClaims` (les trois champs du capability, comme valeur) |
| `DamageSourceKeys.java` | 60 | **déjà** — les **47** fichiers de `data/minecolonies/damage_type/` |
| `TagUtils.java` | 47 | **rien** — deux `TagKey.create(id)`, c'est-à-dire un id de contenu |
| `Tuple.java` | 68 | **rien** — `(A, B)` |
| `CompatibilityUtils.java` | 49 | **rien** — trois méthodes d'une ligne, un shim 1.10 → 1.15 |
| `Log.java` | 36 | **rien** — `LogManager.getLogger` |
| `ReflectionUtils.java` | 64 | **rien** — réflexion Java |
| `IHasDirty.java` | 20 | **rien** — le port *rend* le changement au lieu de marquer un drapeau |
| `ChunkLoadStorage.java` | 353 | **non** — journal des claims d'un chunk non chargé ; même trou que `src/util/MANQUANT.md` §4 (pas de capability de chunk) |
| `CreativeBuildingStructureHandler.java` | 185 | **non** — pose un `Blueprint` dans un monde (`placement` le fait) |
| `LoadOnlyStructureHandler.java` | 72 | **non** — idem |
| `EntityUtils.java` | 336 | **non** — `LivingEntity` : regarder, pousser, équiper |
| `WorldUtil.java` | 449 | **non** — `ServerChunkCache`, `ChunkHolder`, `RegistryAccess` |
| `MessageUtils.java` | 408 | **non** — `Component` cliquable + `ServerPlayer` |
| `SoundUtils.java` | 365 | **non** — `ClientboundSoundPacket` |

**Bilan :** **10 fichiers portés en entier** — `Utils`, `Vec3Mutable`, `Pond`, `ShapeUtil`,
`BlockStateUtils`, `BlockStateStorage`, `OptionalPredicate`, `LookHandler`, `FireworkUtils`,
`StatsUtil` — plus **2 fichiers de `constant/`** (`StatisticsConstants` 138, `SchematicTagConstants`
100) et la moitié temporelle de `Constants` et `ColonyConstants` (module `time`), soit **1 690 des
16 050 lignes** de la mission. Ce qui n'est pas porté n'est pas du code de règle, et §2 de
`MANQUANT.md` le montre fichier par fichier.

---

## 2. Les 22 fichiers de `constant/`, un par un

| Fichier | Lignes | État |
| --- | --: | --- |
| `StatisticsConstants.java` | 138 | **porté** — `stats::Stat`, 62 variantes, `ALL`, `id()`, `from_id()` |
| `SchematicTagConstants.java` | 100 | **porté** — `tags` (20) + `ai_work_09::plantation_specific::TAGS` (26, référencés) |
| `Constants.java` | 205 | **partiel** — 12 valeurs dans `time`, 3 dans `base::constants`, `STACKSIZE` dans `items`, `SLOT_PER_LINE` dans `tile_entities::rack`, les slots de four dans `ai_work_01`/`ai_work_03` |
| `ColonyConstants.java` | 112 | **partiel** — les 7 intervalles et l'heure dans `time` ; `NO_COLONY_ID` dans `base` ; `KEEP_LOADED_TYPE` et `EMPTY_SCOREBOARD` sont du moteur |
| `BuildingConstants.java` | 119 | **partiel** — `DEFAULT_REQUIRED_SORT_LEVEL` dans `colony_buildings::rules` ; `NO_WORK_ORDER` et `MIN_SLOTS_FOR_RECOGNITION` n'ont **aucun** foyer, et c'est noté dans `MANQUANT.md` §7 |
| `EquipmentLevelConstants.java` | 75 | **déjà** — `jobs::tool`, `items::tools`, `plantation_specific::tool` |
| `InventoryConstants.java` | 127 | **déjà** — les slots dans `ai_work_01`/`ai_work_03`, les offsets dans `ui_window_*` |
| `HappinessConstants.java` | 88 | **déjà** — `citizens::happiness::modifier`, `citizen_handlers::happiness` |
| `TagConstants.java` | 84 | **déjà** — **38 des 45** tags sont des fichiers de `data/minecolonies/tags/` ; les 7 `tierNblocks` manquent (donnée `IForgeTier`, hors dépôt) ; les 15 noms de métier sont des clés de module |
| `CitizenConstants.java` | 282 | **déjà** — `citizens::needs`, `base::constants` (`RANGE_TO_BE_HOME`) |
| `PathingConstants.java` | 77 | **déjà** — `base::constants`, `entity_pathfinding::parity` (`MAX_JUMP_HEIGHT`) |
| `GuardConstants.java` | 217 | **non mesuré** — relève de `manager_02` |
| `UndertakerConstants.java` | 90 | **non mesuré** — relève de `entity`/`citizens` |
| `RSConstants.java` | 40 | **non mesuré** — relève de `requests` |
| `NbtTagConstants.java` | 790 | **déjà, éclaté** — chaque module nomme ses clés et cite sa ligne (`advancements::stats:49-57`) |
| `SerializationIdentifierConstants.java` | 71 | **non** — 61 identifiants de fabrique du système de requêtes, un registre que le port n'a pas |
| `TypeConstants.java` | 74 | **rien** — des `TypeToken<…>` Java |
| `Suppression.java` | 118 | **rien** — des noms d'avertissements Sonar |
| `NameConstants.java` | 5 | **rien** — vide (la Javadoc annonce des prénoms, le corps ne déclare rien) |
| `WindowConstants.java` | 1 195 | **non** — 296 constantes de mise en page GUI |
| `TranslationConstants.java` | 891 | **non** — 413 clés de traduction, c'est-à-dire du `lang/en_us.json` |
| `ColonyManagerConstants.java` | 67 | **déjà** — `NO_COLONY_ID` dans `base`, les noms de fichiers dans `persistence` |
| `ColonyConstants`/`Constants` : voir ci-dessus | | |

Deux lignes de ce tableau disent **« non mesuré »** plutôt que d'affirmer : cette session n'a pas
rouvert `GuardConstants`, `UndertakerConstants` et `RSConstants` fichier par fichier, et préfère
l'écrire que de recopier une supposition.

---

## 3. Les dix modules portés

| Module | Question | Tests | Java |
| --- | --- | --: | --- |
| `time` | combien de ticks une heure, et quand une colonie a été absente une heure | 9 | `Constants` :21-35, `ColonyConstants` :41-96, `ColonyPackageManager` :143-158, `Colony` :500-506 |
| `utils` | ce que `1 234` imprime, un champ de drapeaux, le niveau d'un nom de fichier, un chemin, un cube | 16 | `Utils` 220 |
| `vector` | une position mutable qui sait qu'elle est vide | 7 | `Vec3Mutable` 93 |
| `pond` | cette eau est-elle un étang | 13 | `Pond` 111 |
| `shapes` | le haut et le bas d'une forme, et si elle collisionne | 7 | `ShapeUtil` 158 |
| `states` | deux états de bloc égaux, dans cette propriété, ou dans toutes sauf une | 11 | `BlockStateUtils` 187, `BlockStateStorage` 160 |
| `predicate` | oui, non, ou « je ne sais pas » | 11 | `OptionalPredicate` 175 |
| `look` | où une tête tourne, et pendant combien de temps | 9 | `LookHandler` 97 |
| `firework` | les quatre coins d'un bâtiment fini, et ce que porte une fusée | 8 | `FireworkUtils` 103 |
| `stats` | les 62 identifiants, et la clé `id;nom` | 8 | `StatisticsConstants` 138, `StatsUtil` 148 |
| `tags` | le vocabulaire de marqueurs d'un blueprint | 6 | `SchematicTagConstants` 100 |

**105 tests** au total. Chacun vérifie une règle nommée, pas une ligne de code : la table de vérité
entière d'`and`/`or` (neuf cases chacune), les quatre coins cardinaux du lacet, le 721ᵉ tick de
l'heure d'absence, la seizième couleur jamais tirée, la borne haute **exclusive** du scan en cube.

---

## 4. Six choses que le Java fait et qu'il valait la peine d'écrire noir sur blanc

1. **`Utils.format` n'arrondit pas, il tronque** (`Utils.java:189-191`) : `1 250 000` s'imprime
   `1.2M`, et `999 999` s'imprime `999k`, jamais `1000k`. Le test le dit pour les deux.
2. **`getBlueprintLevel` ne lit qu'un chiffre** (`:201`) : `house12.blueprint` est un **niveau 2**.
3. **`ShapeUtil.max` répond `0` pour la forme vide**, alors que vanilla répond `-infinity`
   (`ShapeUtil.java:29-33`). Un `AABB` construit sur cette réponse avale le monde ; le port garde
   `0` et nomme `start_y`/`end_y` comme les fonctions qui, elles, prennent un défaut.
4. **`BlockStateStorage.equals` ne compare pas le bloc** (`:102-159`) alors que son `hashCode`
   commence par `state.getBlock().hashCode()` (`:48`) : deux filtres sur deux blocs différents sont
   **égaux avec des hachages différents**. Le port garde `matches` et écarte le hachage ; le test
   `two_filters_on_different_blocks_match_and_would_break_a_map` le fige.
5. **`FireworkUtils` tire `nextInt(15)` sur une liste de seize couleurs** (`:93`) : la seizième —
   noir — n'est **jamais** tirée. Le test vérifie la borne *et* que `DYES[15] == "black"`.
6. **`StatsUtil.trackStatFromFurnace` ne teste pas `isEmpty()`** (`:35`) là où `trackStatByStack`
   le fait (`:69`) : un slot vide écrit `"…;Air"` avec une quantité 0, donc une clé qui existe et
   qui s'affiche. Le port écrit la garde une fois, `should_track`, et prend la plus stricte.

---

## 5. Le gain immédiat : les copies locales que ce module remplace

Ce ne sont pas des hypothèses, ce sont des comptes mesurés dans `src/` :

| Ce qui est recopié | Où | À remplacer par |
| --- | --- | --- |
| `TICKS_SECOND` | **16 modules** : `ai_work_01`…`ai_work_12`, `ai_gather`, `jobs::kinds`, `entity_mobs::constants`, `manager_03::raid`, `manager_04::citizens` | `util_api::time::TICKS_SECOND` (même source, `Constants.java:21`) |
| `STACKSIZE` | **10 modules** en plus de `items` : `ai`, `ai_build`, `ai_gather`, `ai_work_01`…`ai_work_11`, `network_messages` | `items::STACKSIZE` est déjà le foyer ; les dix copies peuvent s'y raccorder |
| `TICKS_HOUR = 72_000` | `manager::lifecycle:36` | `util_api::time::TICKS_HOUR` (`Constants.java:33`) |
| un formateur `1.2k` | **aucun** : le port n'en avait pas | `util_api::utils::format` (`Utils.java:178`) |
| une comparaison d'états de bloc | **aucune** : `placement` recopiait le test à la main | `util_api::states` |

Les deux premières lignes sont les plus rentables : **26 déclarations** de deux constantes qui
existent déjà, avec la même ligne de Java au-dessus de chacune.

---

## 6. Ce qui est écarté, et pourquoi

`MANQUANT.md` le détaille en huit sections. En une ligne chacun :

- les **trois inventaires** (4 768 lignes) demandent un `IItemHandler` ; la moitié décision est déjà
  dans `inventory` (§1) ;
- `BlockPosUtil`, `WorldUtil`, `EntityUtils` demandent un monde ; ce qui est portable l'est déjà
  (§2) ;
- les deux handlers de structure demandent un `Blueprint` posé dans un monde (§3) ;
- `MessageUtils`, `SoundUtils`, `WindowConstants`, `TranslationConstants` sont du **contenu** (§4) ;
- cinq règles écrites ici ont dû prendre une entrée là où Java a un objet : l'identité
  `Shapes.block()`, `Mth.rotateTowards`, `BlockPos.spiralAround`, `DyeColor.getFireworkColor`, la
  définition d'un bloc (§5) ;
- huit fichiers n'ont **rien** à porter (§6) et c'est dit fichier par fichier ;
- les 22 fichiers de `constant/` sont répartis chez leur module, avec la ligne qui le prouve (§7).

---

## 7. Une prémisse du brief qui est fausse

Le brief présente `DamageSourceKeys.java` (60 lignes, 47 clés) et `TagConstants.java` (84 lignes) comme
des tables à porter. **Elles sont déjà livrées en contenu** :

- `data/minecolonies/damage_type/` : **47 fichiers**, exactement les 47 `ResourceKey` ;
- `data/minecolonies/tags/` : **38 des 45** tags de `TagConstants` sont des fichiers du pack ; les
  **7** qui manquent (`tier0blocks`…`tier6blocks`) sont la donnée d'`IForgeTier`, qui n'existe dans
  aucun fichier du dépôt de référence — même trou que `src/util/MANQUANT.md` §2.

Un tableau Rust ici serait une **troisième** copie de la même chaîne. Le brief dit « ne duplique pas
ce qui existe » : c'est cette règle qui a décidé de ne pas les écrire, et le paragraphe §8 de
`MANQUANT.md` donne les comptes pour que la décision soit vérifiable.

---

## 8. Vérification — ce que cette session n'a pas fait

La règle 2 du brief dit : **ne lancer aucune compilation**, l'orchestrateur compile et renvoie les
erreurs exactes. C'est ce qui a été suivi : aucun `cargo`, aucun `port-check`, aucun `ssh deb` de
build depuis cette session. La machine a déjà gelé deux fois sur deux compilations simultanées, et
cinq agents écrivent en même temps.

Ce qui a été fait à la place, dans l'ordre où un compilateur le fera :

1. **Chaque type importé existe** : `crate::blueprint::format::BlockState`
   (`src/blueprint/format.rs:201`), `crate::advancements::stats::{BIRTH, DEATH, BUILD_BUILT,
   BUILD_UPGRADED, FOOD_SERVED, ITEMS_DELIVERED, VISITORS_RECRUITED, VISITORS_ABSCONDED}`
   (`src/advancements/stats.rs:32-46`), `crate::ai_work_09::plantation_specific::TAGS`
   (`src/ai_work_09/plantation_specific/mod.rs:404`), `crate::ui_window_01::banner::DYES`
   (`src/ui_window_01/banner.rs:84`).
2. **Chaque module est déclaré** dans `src/util_api/mod.rs` : `firework`, `look`, `pond`,
   `predicate`, `shapes`, `states`, `stats`, `tags`, `time`, `utils`, `vector`.
3. **Aucun `unwrap()`** hors tests : les seuls `unwrap_or` sont sur des valeurs par défaut
   (`utils::suffix_for`, `firework`'s scripted test) et les refus sont nommés
   (`TimeRefusal`, `StateRefusal`, `FireworkRefusal`).
4. **Aucun caractère non-ASCII dans le code** hors commentaires, pour que les noms de type et de
   fonction ne dépendent pas d'un encodage.
5. **Les chiffres des tests sont recalculés à la main** contre le Java, et deux d'entre eux ont
   corrigé le port pendant l'écriture : l'heure d'absence tombe au **721ᵉ** tick (le test dit
   pourquoi) et `ticks_to_seconds(39)` vaut **1**, pas 0.

Ce qu'un `port-check` doit confirmer ensuite, et que je n'ai pas le droit d'avancer sans lui : que
les onze modules compilent, que les 105 tests passent, et que `cargo horizon-mod sdk diff` reste
vide (aucun module n'appelle le `Host`).

---

## 9. Le rouge du contrôle : une attente fausse sur `unset_flag`, corrigée et **déjà sur le disque**

Le contrôle a rendu **un** test rouge sur 156 :

```text
test util_api::utils::tests::the_bit_operations_agree_with_the_java_examples ... FAILED
  panicked at src/util_api/utils.rs:356:9
  assertion `left == right` failed   left: 32   right: 36
```

### La cause : Java compte les bits **par la gauche**

L'assertion portait sur `unset_flag`, dont le corps Java est (`api/util/Utils.java:143-146`) :

```java
public static long unsetFlag(final long data, final long flag)
{
    return data & ~flag;
}
```

L'exemple de la Javadoc juste au-dessus (`Utils.java:137`) est le seul endroit où un lecteur peut se
tromper, parce qu'il **compte les bits depuis la gauche** de la chaîne de six caractères :

> `Unsets a flag. E.G. - Flag: 000101 - Mask: 100101 - The 4th and 6th bit will be unset, the 1st bit
> is maintained.`

« 4ᵉ et 6ᵉ en partant de la gauche » de `000101`, ce sont les **valeurs 4 et 1** — c'est-à-dire
`flag = 5`, et non `flag = 1`. Partant de là :

| | valeur | binaire |
| --- | --: | --- |
| `data` | 37 | `100101` |
| `flag` | 5 | `000101` |
| `data & ~flag` (`:145`) | **32** | `100000` |

`0b100100`, soit **36**, est ce que donne `flag = 0b000001` : il n'éteint que le bit 0 et garde le
bit 2. L'attente écrite était donc fausse d'un drapeau mal lu, pas d'un décalage.

**Le code n'a pas bougé** : `unset_flag` était déjà `data & !flag`, sur `i64` comme Java sur `long`.
L'hypothèse du brief — « un écart 32/36 sent une taille de mot ou un décalage » — est donc **fausse
ici** : 32 est la bonne réponse, et c'est l'attente qui était en tort. Les six autres assertions du
même test (`mask` `:113`, `set_flag` `:125`, `toggle_flag` `:155`, `test_flag` `:107`) ont été
recalculées une par une contre leur ligne Java et sont justes.

### Ce qui est déjà corrigé, et la preuve que le rouge est antérieur

L'assertion sur le disque attend aujourd'hui `0b100000` **et** `32`, avec la ligne Java recopiée
au-dessus (`utils.rs:370-372`). Le rouge qui circule ne peut donc pas venir de cet état du fichier :
il cite `utils.rs:356:9`, alors que l'assertion est à la **ligne 371** dans la version corrigée. La
différence est exactement ce que la correction a ajouté — le bloc de doc du test et la seconde
assertion décimale —, ce qui date le rouge **avant** la correction et non après.

### Ce que cette session a corrigé, en plus

Deux erreurs de **commentaire** (pas de logique), trouvées en relisant la doc du module contre
`Utils.format` :

1. **L'en-tête de `utils.rs` donnait un résultat impossible.** Il annonçait que `1 250` s'imprime
   `12.5k`. Java ne peut pas l'imprimer : `truncated = 1250 / (1000 / 10) = 12` (`Utils.java:189`,
   division entière, donc plancher), et la branche décimale exige `truncated < 100` (`:190`), ce qui
   borne le nombre affiché **sous dix** dès qu'il porte une décimale. `1 250` donne `1.2k`, comme
   `1 200`, et le test le dit déjà (`utils.rs:304`). Le commentaire porte maintenant la trace juste,
   avec `12 500 000 → 12M` comme cas où la décimale est réellement perdue.
2. **Le test prétendait couvrir les exemples de la Javadoc sans en couvrir un.** Pour `toggleFlag`
   (`Utils.java:149`) la Javadoc prend les **mêmes deux opérandes** que `unsetFlag` (`100101 ^ 000101
   = 100000`, soit 32), alors que le test n'essayait que la paire `0b100111`. L'assertion manquante
   est ajoutée (`utils.rs:376`) : deux opérations différentes qui tombent sur 32 rendent une faute de
   frappe visible au lieu de plausible.

Aucune assertion n'a été **affaiblie** ni réécrite pour passer, aucun test supprimé : 105 tests,
une assertion de plus, et le compte de 156 au contrôle reste atteignable.

**Ce que ça dit du reste.** Une seule attente de tous les tests était fausse, et c'est celle dont
l'arithmétique se vérifie à la main en une ligne : les 104 autres comparent des valeurs que le test
nomme (angles, ticks, indices, clés) et ont été relues contre leur ligne Java. `MANQUANT.md` et les
autres modules sont inchangés — aucune primitive d'API ne manque pour ces quatre opérations, qui
tiennent en `&`, `|`, `& !` et `^`.
