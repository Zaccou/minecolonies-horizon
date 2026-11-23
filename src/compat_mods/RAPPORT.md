# RAPPORT — les couches de compatibilité

Port de `api/compatibility/{tinkers,dynamictrees,candb,resourcefulbees}/` (MineColonies 1.20.1) vers
`src/compat_mods/` (Horizon 26.3). **944 lignes de Java mesurées, 10 classes, 24 questions, 51
tests.**

---

## 1. La mesure

| Couche | Fichiers Java | Lignes | Questions | Réponse du port |
| --- | --- | --- | --- | --- |
| `tinkers/` | 4 | 396 | 10 | 4 tag, 6 refus |
| `dynamictrees/` | 2 | 374 | 10 | 2 (liste des mods + id de dégât), 8 refus |
| `candb/` | 2 | 113 | 3 | 3 refus |
| `resourcefulbees/` | 2 | 61 | 1 | 1 valeur (miel) |
| **total** | **10** | **944** | **24** | **7 répondues, 17 refus nommés** |

Sur les 24 questions, **7 n'ont aucun appelant** dans l'arbre 1.20.1 (mesuré par `grep` hors
`api/compatibility/`) : `SlimeTreeCheck.isSlimeLeaf`, `isSlimeSapling`, `isSlimeDirtOrGrass`,
`getLeafVariant`, `TinkersToolHelper.checkTinkersBroken` (`getMiningLevelCompatibility` est son seul
consommateur et personne n'appelle celle-ci), `ChiselAndBitsCheck.isChiselAndBitsTileEntity` et
`getBitStacks`. La table `ROWS` de `mod.rs` porte cette colonne, et un test la fige.

Les quatre seuls gardes de l'arbre Java (`DETECTIONS` dans `mod.rs`) :

| Garde | Ligne | Ce qu'il installe |
| --- | --- | --- |
| `isLoaded("resourcefulbees")` | `CompatibilityManager.java:821` | `beeHiveCompat = new ResourcefulBeesCompat()` |
| `isLoaded("tconstruct")` | `CompatibilityManager.java:825` | `tinkersCompat = new TinkersToolHelper()` + `tinkersSlimeCompat = new SlimeTreeCheck()` |
| `isLoaded("dynamictrees")` | `CompatibilityManager.java:830` | `dynamicTreesCompat = new DynamicTreeCompat()` |
| `isLoaded("dynamictrees")` | `DynamicTreesSetting.java:31` | rien : la visibilité d'un réglage de bâtiment |

`chiselsandbits` n'a **aucune** ligne : c'est la prémisse fausse n°2.

---

## 2. Chaque classe Java a son entrée

Les dix classes sont couvertes ; aucune ligne de ce tableau n'est un « non porté ».

| Classe Java | Lignes | Entrée Rust | Ce qui a changé de forme |
| --- | --- | --- | --- |
| `SlimeTreeProxy.java` | 60 | `tinkers::{slime_block, slime_leaves, slime_sapling, slime_dirt_or_grass, leaf_variant}` + `NO_VARIANT` | le proxy et l'implémentation sont **une** fonction : Java choisit par classe installée, le port par `Installation` |
| `SlimeTreeCheck.java` | 129 | les mêmes 5 + les 6 constantes `Tag` | les statiques `new SlimeTreeCheck().x(..)` disparaissent (le double emploi proxy/check ne portait aucune différence, cf. §3) |
| `TinkersToolProxy.java` | 64 | `tinkers::{is_weapon, is_tool, attack_damage, tool_level, broken}` + `NO_DAMAGE`, `NO_TOOL_LEVEL` | idem |
| `TinkersToolHelper.java` | 143 | les mêmes 5 + `UNREAD_DAMAGE` | le `-1` du helper devient une constante, pas une valeur (§3) |
| `DynamicTreeProxy.java` | 131 | `dynamictrees::{present, damage_type, is_dynamic_block, is_dynamic_leaf, is_trunk_shell, is_sapling, leaf_drops, plant_sapling, break_action, same_family}` | 10 fonctions pour 10 méthodes |
| `DynamicTreeCompat.java` | 243 | les mêmes 10 + `TREE_DAMAGE_TYPE`, `SeedDrop`, `BreakRequest`, `break_request` | le `Runnable` devient une donnée (`BreakRequest`), le `Seed` un compte (`SeedDrop`) |
| `AbstractChiselAndBitsProxy.java` | 47 | `chisel::{is_chiselled_block, is_chiselled_entity, bit_stacks}` | 3 fonctions |
| `ChiselAndBitsCheck.java` | 66 | les mêmes 3 + `BitStack` | les statiques `new ChiselAndBitsCheck().x(..)` disparaissent |
| `IBeehiveCompat.java` | 30 | `bees::vanilla_combs` + `Comb`, `HONEYCOMB` | la méthode `default` devient la fonction du repli |
| `ResourcefulBeesCompat.java` | 34 | `bees::hive_combs` | l'override devient l'appel qui refuse, le repli reste `vanilla_combs` |

Hors périmètre (dans `api/compatibility/` mais pas dans les quatre sous-dossiers) : `IJeiProxy.java`
(30 l.), `IFurnaceRecipes.java` (30 l.), `Compatibility.java` (422 l.), `CompatibilityManager.java`
(873 l.), `ICompatibilityManager.java` (248 l.), `newstruct/BlueprintMapping.java` (176 l.). Aucun
n'est une compatibilité avec un mod tiers : JEI est un proxy d'interface, les recettes de fournaise
sont vanilla, et `Compatibility`/`CompatibilityManager` sont les **appelants** de ce module — leur
table (`getItemLevel`, `LEVEL_TO_TIER`, la liste des objets) est déjà portée par
`src/jobs/tool.rs`, qui cite `Compatibility.java:47-54`. Le port ne la duplique pas.

---

## 3. Les prémisses qui tombent (règle 7)

### « Ce sont des couches de compatibilité, donc elles appellent le mod tiers »

**Faux dans cet instantané.** Aucun des quatre ne le fait :

- `SlimeTreeCheck.java:32-84` : les cinq `@Override` réels sont en commentaire de bloc ;
  `TinkersToolHelper.java:8-13` commente six imports ; `gradle/dependencies.gradle:86` et `:90`
  commentent la dépendance elle-même ;
- `ResourcefulBeesCompat.java:16-29` : toute la branche Resourceful Bees est commentée, la méthode
  retombe sur `IBeehiveCompat.super.getCombsFromHive` (`:31`) — **le mod installé et le mod absent
  rendent le même miel** ;
- `ChiselAndBitsCheck.java:49-65` : `false`, `false`, liste vide, sans aucun import du mod.

Seul `DynamicTreeCompat` a des corps vivants (`instanceof`, `FakePlayer`, `Family`) — et c'est la
seule couche dont le port ne peut presque rien répondre. **Ce qui reste à porter n'est donc pas un
adaptateur mais une table de gardes** : la valeur est la liste des questions, la valeur neutre de
chacune, et le refus nommé. C'est ce que fait ce module.

### « Chaque compatibilité est installée quand son mod est présent »

**Faux pour `chiselsandbits`.** `discoverModCompat` teste **trois** mods
(`CompatibilityManager.java:821`, `:825`, `:830`) ; `mods.toml:86-92` est la seule des quatre
dépendances déclarées (`dynamictrees`), et `chiselsandbits` n'y figure pas plus que dans le code.
`ChiselAndBitsCheck`, elle, est appelée concrètement depuis
`GeneralBlockPlacementHandler.java:105`, donc ses corps `false` sont **tout** ce qui tourne : le
bloc à sculpter est toujours requis comme bloc entier (`:97-107`), jamais comme ses bits, et
`getBitStacks` n'a aucun appelant.

Conséquence de port : `chisel::*` refuse même quand `Installation` dit le mod installé. Répondre
`Ok(false)` ferait passer une absence de détection pour une détection négative.

### « Le couple proxy/implémentation protège les sites d'appel »

**Faux pour deux sites.** `TinkersToolHelper.getAttackDamage` rend **`-1`**
(`TinkersToolHelper.java:52`) là où le proxy rend **`0`** (`TinkersToolProxy.java:43`), et deux
sites appellent le **statique** du helper, court-circuitant le champ `Compatibility.tinkersCompat` :

```java
addDmg += TinkersToolHelper.getDamage(heldItem);    // MeleeCombatAI.java:332
damageToDo += TinkersToolHelper.getDamage(sword);   // EntityAIWorkNether.java:430
```

Les deux sont dans le `else` d'un test `SwordItem` : un garde qui tient une pioche, et un ouvrier du
Nether qui tient autre chose qu'une épée, perdent **un point de dégâts**, que Tinkers soit installé
ou non. La version par champ (`Compatibility.getAttackDamage`, `Compatibility.java:264-267`), celle
pour laquelle le couple a été écrit, n'a **aucun appelant**.

Le port rend `NO_DAMAGE = 0.0` (la valeur du proxy, celle du mod absent) et jamais `-1` :
reproduire la fuite donnerait des gardes plus faibles qu'un Horizon sans Tinkers. `UNREAD_DAMAGE`
existe pour qu'un test épingle les deux nombres.

### Deux fausses prémisses plus petites, gardées en commentaire

- `getDropsForLeaf` prend un `fortune` et ne le lit **jamais** (`DynamicTreeCompat.java:96-111`) :
  `Tree.java:256` passe `A_LOT_OF_LUCK` et chaque feuille dynamique lâche la même graine unique.
- `EntityAIWorkBeekeeper.java:375-382` vide la ruche (`LEVEL_HONEY = 0`, `:380`) **hors** de tout
  test sur la liste reçue : une liste vide vide quand même la ruche. Le port ne rajoute pas la garde
  que Java n'a pas.

---

## 4. Ce que le module ajoute, et ce qu'il n'invente pas

**Trois choses que Java ne peut pas dire.**

1. **`Result` au lieu d'une valeur.** Java replie « non » et « je ne sais pas » dans le même
   `false`. Ici `Ok(false)` veut dire *non*, et chaque `Err` nomme sa raison
   (`ModAbsent`, `ReadUnavailable`, `NoIdentifier`, `NeedsModCode`, `NeedsActor`). Un appelant qui
   veut le comportement Java fait `.unwrap_or(<neutre>)`, et chaque fonction documente son neutre.
2. **`None` n'est pas une absence.** `Tags::is_in_tag` documente « an unknown tag is false » et ne
   rend `None` que si les tags ne sont pas disponibles (`world/tags.rs:34-42`, `host/tags.rs:17-21`).
   Un port qui lirait `None` comme « le mod est absent » déclarerait chaque tag inconnu comme un mod
   manquant ; ici la question du mod est celle d'`Installation`, et `None` devient
   `ReadUnavailable`.
3. **La colonne « appelant ».** Sept questions mortes sont écrites comme mortes, avec leur site
   d'appel quand il existe. Un relecteur peut donc voir quelles lignes de Java ne valent pas un
   effort de port et lesquelles en valent un (`is_dynamic_block` : 8 sites).

**Ce que le module n'invente pas.** Aucun identifiant de bloc, d'item ou de tile-entity des quatre
mods n'apparaît dans le code : les seuls identifiants écrits sont les six tags `tconstruct:*`, dont
la dérivation est documentée et testée (`Tag::id` = `<mod>:<constante en minuscules>`), et
`minecraft:honeycomb`. Tout le reste est dans `MANQUANT.md`.

**Le piège des identifiants dérivés, dit franchement.** Les six tags et `dynamictrees:tree` sont
déduits de la convention de leur constante, pas mesurés : les sources des quatre mods ne sont pas
sur cette machine. Ce choix ne peut pas passer pour un succès — un identifiant faux ne rend jamais
`true` par erreur, il rend `false` (membre absent de la vraie tag) ou ne s'égale pas, ce qui est
visible. Aucun de ces identifiants n'est résolu comme une clé de registre.

---

## 5. Comment ça se raccorde (sans modifier les autres modules)

| Question du port | Réponse | Consommateur prévu |
| --- | --- | --- |
| `Installation::scan(ids)` | la liste des mods du chargement de données (`DataLoadContext::mods()`) | capture au hook `add_server_reload_listeners`, portée jusqu'aux hooks |
| `Installation::has_id("dynamictrees")` | le mod est là | `src/building_settings_api/value.rs:139` (`Gate::Mod("dynamictrees")`, `DynamicTreesSetting.java:31`) |
| `tinkers::attack_damage` | `Err`, neutre `0.0` | `src/entity_ai/combat.rs::melee_attack_damage(weapon_bonus: Option<f64>, ..)` (`MeleeCombatAI.java:310-352`) — branche `else` de `:332` |
| `tinkers::is_weapon` | tag `tconstruct:sword` | `ItemStackUtils.java:410` (`doesItemServeAsWeapon`) |
| `tinkers::tool_level` | `Err`, neutre `-1` | `src/jobs/tool.rs` (`TOOL_LEVEL_HAND = -1`, `EquipmentLevelConstants.java:14`) |
| `bees::hive_combs` | `Err`, neutre `vanilla_combs` | `src/ai_work_*/beekeeper` (`EntityAIWorkBeekeeper.java:375`) |
| `dynamictrees::break_action` | `Err(NeedsActor)`, `BreakRequest` | `level_destroy_block` (`host/levels.rs:995-1002`) |

Aucun de ces modules n'est édité par cet agent : le raccordement est une ligne chez eux, et il est
écrit ici pour que la session suivante n'ait pas à redécouvrir la table.

---

## 6. Tests — 51, tous purs

Aucun test ne touche un `Host` : les questions qui lisent une tag passent par `tinkers::BlockProbe`
/ `tinkers::ToolProbe`, et les autres ne lisent rien. Ce qui est figé par les tests :

| Fichier | Tests | Ce qui est figé |
| --- | --- | --- |
| `mod.rs` | 17 | les 4 identifiants, le scan exact (pas de préfixe, pas de casse), l'ordre `discoverModCompat`, les 10 classes, les 24 rangées, les 7 mortes, les 4 gardes, `chiselsandbits` absent de `DETECTIONS`, chaque `Basis` bien formée, chaque appelant vivant avec `file.java:line` |
| `tinkers.rs` | 13 | la dérivation des 6 tags, `0` vs `-1` (la fuite), les 3 questions de slime, `SLIMY_GRASS` qui conclut `true` mais dont l'absence ne conclut pas `false`, la variante jamais inventée, l'épée par tag + pile vide, les 4 actions vanilla, les 5 sortes d'équipement refusées |
| `dynamictrees.rs` | 10 | `present` = liste des mods, l'id de dégât et son neutre `null`, les 3 classes de bloc refusées par nom, `Seed` pour la pousse et la plantation, une graine de compte 1, le `drop = true` du `BreakRequest`, deux familles non comparables, 2 questions répondues sur 10 |
| `chisel.rs` | 5 | la couche nommée, aucun `DETECTIONS`, les 3 neutres, **l'installation ne crée pas de détection**, quel refus nomme quelle question |
| `bees.rs` | 6 | `minecraft:honeycomb` × amount, `amount = 0` → liste vide (écart dit), le repli est une liste, le drain refusé par nom, **installer le mod ne change rien** |

Un test qui échoue se tranche contre le Java : chaque attente du tableau ci-dessus cite sa ligne
dans le commentaire du test ou dans la doc de la fonction testée.
