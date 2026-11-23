# manager_09 — audit de fidélité contre le Java de MineColonies

Date : 18/11/2026. Périmètre : `src/manager_09/` seul (`mod.rs`, `quests.rs`, `loot.rs`,
`debug.rs`, `nbt.rs`, `MANQUANT.md`). Aucune écriture hors de ce dossier, aucune compilation
lancée.

## 0. Deux prémisses du brief qui ne tiennent pas

1. **Il n'y a pas de `RAPPORT.md` dans ce dossier.** Le dossier ne contenait que `MANQUANT.md`
   (et pas de `RAPPORT_AUDIT.md` non plus). La liste de travail a donc été reconstituée depuis
   `MANQUANT.md` §1-§5 et depuis les en-têtes `//!` et doc-comments de `mod.rs`, `quests.rs`,
   `loot.rs`, `debug.rs`, `nbt.rs` — qui sont, eux, bourrés d'affirmations citant
   `fichier.java:ligne`. C'est ce corpus que j'ai vérifié ligne à ligne.
2. **Le brief interdit de compiler, `port-minecolonies/AGENTS.md` l'impose** (« Tu n'as pas fini
   tant que ce n'est pas vert »). J'ai suivi le brief : aucune commande `cargo`, aucun
   `port-check`. La commande que j'aurais lancée est en §5.

Les quatre classes de défauts cherchées ont toutes été trouvées, dont une qui n'était pas
seulement documentaire (§1).

## 1. Le seul écart de comportement : `onDeletion` rappelle le gestionnaire

**Java.** `QuestManager.onColonyTick` purge une quête invalide en trois temps :
`onDeletion()` (`QuestManager.java:155` et `:165`), puis `remove(key)` (`:156`, `:166`), puis
`markDirty()` (`:157`, `:167`).

**Ce que ce `onDeletion` fait vraiment.** `QuestInstance.onDeletion` (`QuestInstance.java:162-183`)
a trois effets, pas deux :

- le donneur et les participants oublient la quête (`:164-175`) ;
- l'objectif courant est annulé (`:177-181`) ;
- **il rappelle le gestionnaire** : `colony.getQuestManager().deleteQuest(this.questTemplateID)`
  (`:182`), et `deleteQuest` enlève l'id de **deux** maps (`QuestManager.java:175-177`).

**Conséquence observable.** Une quête peut être dans `availableQuests` *et* `inProgressQuests`
sous le même id — `injectAvailableQuest` après un `accept` le fait, et le module construisait
déjà cet état dans son test `available_wins_over_in_progress_for_the_same_id`. Java, en purgeant
l'entrée *available*, supprimait aussi l'entrée *in-progress* au passage (`:182` → `:176`). Le
port, lui, ne retirait que la map scannée : l'entrée in-progress survivait.

**Correction appliquée.** `quests::QuestBook::tick` applique `QuestBook::delete(&instance.id())`
juste après `actor.deleted(instance)`, dans les deux boucles de purge. La ré-entrance n'est pas
modélisable (l'acteur est emprunté par le livre), donc l'effet net est appliqué à la place ; le
doc-comment de `Actor::deleted` et celui de `tick` nomment les trois effets et la raison.

## 2. Compteurs faux

| Où | Ce qui était écrit | Ce que dit le Java | Correction |
| --- | --- | --- | --- |
| `quests.rs`, doc de `ReadError` | « Java throws … for all **three** of these (`:257`, `:273`, `:290`, `:298`) » — trois, quatre lignes citées | quatre listes construisent une `ResourceLocation` : `QuestManager.java:257`, `:273`, `:290`, `:298` | « each of the four lists », chacune nommée |
| `loot.rs`, doc de `Refusal` | `// exhaustive: the three ways getLootTable fails` sur **deux** variantes | trois sorties vers `EMPTY` : exception (`:64-67`), `loadLootTable` qui rend `null` (`:56-61`), et le parse (`:55`) | commentaire réécrit : exhaustif *pour ce port*, la troisième sortie (codec absent) nommée ; `MANQUANT.md` §4 |
| `mod.rs` §« Nothing here is wired » | « ticked **ninth** in `worldTickSlow` » | `questManager.onColonyTick()` est la **8e** des huit `onColonyTick` de `Colony.java:488-497` (et la 10e instruction) | « last of the eight `onColonyTick` calls (`:497`) » |
| `mod.rs`, fin | « The **three** gaps that remain » | `MANQUANT.md` en décrit **cinq** | « The five gaps », les deux derniers nommés |
| `nbt.rs`, en-tête | « this is a **fifth** copy … the **four** others: `requests`, **`persistence`**, `manager_04`, `manager_07` » ; et « two differences from `manager_07`, both deliberate » avec la seconde énoncée « like manager_07's » | `src/persistence/nbt.rs` **n'existe pas** ; sept autres modules portent le même couple `text`/`int` : `building`, `colony`, `manager_04`, `manager_05`, `manager_06`, `research`, `tile_entities` ; la « seconde différence » est un accord, pas une différence | liste vraie, « one difference, one agreement » |
| `debug.rs`, en-tête | « its **five** callers » | **six** sites d'appel : `CommandToggleDebug.java:38`, `DebugEnableMessage.java:54` (les deux qui écrivent), et quatre lecteurs `EntityCitizen.java:407`, `AbstractWindowCitizen.java:61`, `QueryCitizenAIHistoryMessage.java:54`, `DebugEnablePathfindingMessage.java:59` | six, séparés en deux écrivains / quatre lecteurs |
| `quests.rs`, en-tête | « the **six** `QuestInstance` fields » | sept champs persistés (`QuestInstance.java:262-287`) | sept |
| `MANQUANT.md` §2 | « `QuestInstance.java`, **700** lignes » | 360 | 360 |
| `MANQUANT.md` §4 | « `LootTableAnalyzer.toDrops`, **468** lignes » | le fichier en fait 535, et `toDrops` a trois surcharges (`:56`, `:69`, `:93`) | 535 + les trois lignes |
| `loot.rs`, en-tête | « the **four** answers Java gives » | trois : une table, `EMPTY` après exception, `EMPTY` après refus du codec | trois, nommées |

## 3. Refus / affirmation qui ne cite qu'un de ses sites

| Où | Affirmation | Réalité Java | Correction |
| --- | --- | --- | --- |
| `debug.rs` §« The tracking map has no writer in the shipped source » | « `DebugPlayerManager` is its only mention — the code that would fill it is not in the 1.20.1 tree » | **faux** : `PathfindingUtils.java:51` déclare la map, et trois classes l'écrivent — `CommandCitizenTrack.java:76` (put) / `:69` (remove), `CommandEntityTrack.java:63` / `:56`, `DebugEnablePathfindingMessage.java:72` / `:76` ; deux lecteurs de plus (`PathResult.java:254-262`, `MinecoloniesAdvancedPathNavigate.java:734`) | paragraphe réécrit : la map appartient aux commandes de suivi, le gestionnaire n'en a qu'une ligne (`:43`), et `crate::commands::citizen_admin` (`MANQUANT.md` §8) déclare déjà `track` manquante |
| `loot.rs`, en-tête | « Its two callers are datagen providers (`DefaultSifterCraftingProvider.java:47`, `DefaultNetherWorkerLootProvider.java:50`) » | `:47` et `:50` sont les **paramètres de constructeur** ; les appels sont `:284` et `:238`, tous deux via `LootTableAnalyzer.toDrops(lootTableManager, ..)` | lignes des vrais appels, + 535 lignes du fichier d'analyse |
| `mod.rs` | « `QuestManager` is created per colony (`Colony.java:366`) » | deux constructeurs le créent : `:366` (avec `BlockPos`) et `:377` (de base) | les deux |
| `mod.rs` (×2) et `quests.rs` | écrit sous `quest_manager` à `Colony.java:955` | `:956` (`compound.put(TAG_QUEST_MANAGER, ..)`) | `:956` |
| `nbt.rs`, en-tête | « `QuestManager` has one place where "the file says zero" and "the file says nothing" differ (… `:290` reads it and **`:288` writes it**) » | `:288` est l'en-tête de la boucle ; l'écriture est `:232` (`finishedTag.putInt(TAG_QUANTITY, ..)`) ; et le port **efface** la distinction qu'il prétend garder, puisque `read` fait `unwrap_or(0)` | `:232`, et la doc dit maintenant qui applique le défaut de Java et où |
| `MANQUANT.md` §3, `debug.rs` | les réponses de chat sont en `CommandToggleDebug.java:40-66` | `:40-62` (les deux `if`/`else`) ; `:64-65` est `return 1` | `:40-62` |
| `mod.rs` §`ResearchEffectManager` | `getEffectStrength` répond `0` pour un id **absent** (`:21-30`) | aussi `0` pour un effet **présent** qui n'est pas un `GlobalResearchEffect` (`:24` → `:28`) ; branche inatteignable car `GlobalResearchEffect.java:15` est la seule implémentation de `IResearchEffect` | les deux causes, et pourquoi la seconde est sans objet ici |
| `mod.rs` §`ResearchEffectManager` | `clear` « cites `:57-60` » | `removeAllEffects` est `:49-52` — `ResearchEffectManager.java` fait 53 lignes | `:49-52` / `:51` |

## 4. Doc qui dit l'inverse de ce qu'elle décrit

| Où | Ce qui était écrit | Ce que fait le code | Correction |
| --- | --- | --- | --- |
| `nbt.rs`, `compounds` | « An absent **or corrupt** list is empty — `getList(key, TAG_COMPOUND)` answers an empty list for both, and so does this » | sur une liste **mixte**, Java rend une liste vide (le type d'élément ne correspond pas) alors que le port garde les compounds — le test du module l'affirme | divergence nommée : `Tag::List` ne porte pas de type d'élément (`.horizon/sdk/api/crates/horizon-core/src/nbt.rs:42`), donc c'est inatteignable depuis un fichier (une liste NBT écrite n'a qu'un type), mais la doc ne prétend plus l'égalité |
| `nbt.rs`, `int` | « `CompoundTag.getInt`: an integer in whichever width it was saved » | ne couvre que `Int`/`Short`/`Byte` ; Java, lui, rétrécit aussi `Float`/`Double` (tout tag numérique) | la limite est écrite, et reportée en §6 plutôt que devinée |
| `loot.rs`, `path` | « Where the table lives **inside the pack** … which resolves to `data/<namespace>/loot_tables/<path>.json` » | la fonction rend `"<namespace>:loot_tables/<path>.json"` — pas de préfixe `data/` | les deux formes sont dites : la `ResourceLocation` demandée à la `Source`, et le chemin de pack qui la stocke |
| `loot.rs`, `misses` | « How many **reads** failed » | compte aussi le document lu qui n'est pas un objet (`:55`) | « lookups came back a refusal » |
| `quests.rs`, `serialize` | « the five keys, in Java's **insertion order** » | Java parcourt un `HashMap` : l'ordre est arbitraire, pas d'insertion | dit tel quel : ordre arbitraire en Java, fixe ici, invisible pour un lecteur |
| `loot.rs`, `PACK` | « spelled the way the helper's `PackType` enum does: server data is `data/` » | `"server_data"` est le nom de la constante, `data` est le répertoire du pack | les deux distingués |

## 5. Citations hors sujet (ligne voisine, pas la ligne)

- `quests.rs` : `attemptStart` `IQuestTemplate.java:23` → `:20` (23 est un `@return`).
- `quests.rs` : `getParents()` `:66` → `:67` ; `getQuestTimeout()` `:25` → `:26`.
- `quests.rs` : `onDeletion` « `QuestInstance.java:162-190` » → `:162-183`.
- `quests.rs` : `Colony.worldTickSlow` cité `:487` pour « Called every 500 ticks » → `:481-482`
  (487 est l'accolade ouvrante).
- `nbt.rs` : `getCompound` « unlike the request manager **two lines earlier** at `:863` » — `:783`
  et `:863-866` sont à 80 lignes d'écart, et `:863` est bien le garde `contains` du request manager.

## 6. Tests ajoutés

Aucun test supprimé, aucun attendu réécrit. Deux tests, tous deux réglés **contre le Java**, avec
les lignes en commentaire :

1. `quests::tests::read_refuses_a_malformed_id_in_each_of_the_four_lists` — un id malformé dans
   **chacune** des quatre listes (`QuestManager.java:257`, `:273`, `:290`, `:298`) doit rendre
   `ReadError::MalformedId` avec **son** nom de liste. C'est le test qui tient le compteur corrigé
   en §2 (le module n'en testait qu'une, `finishedquests`).
2. `quests::tests::purging_a_quest_drops_its_id_from_the_other_map_too` — l'écart de comportement
   de §1 : quête tenue dans les deux maps, invalide, une purge vide les deux
   (`QuestInstance.java:182` → `QuestManager.java:175-177`). Sans la correction, l'assertion finale
   échoue (`in_progress` reste à 1).

Les autres règles du module étaient déjà tenues : ordre refus/écriture (`:72-73`), cache des
quêtes finies invalidé hors du `if` (`:113`), `deleteQuest`/`unlockQuest` toujours sales
(`:175-177`, `:199`), drapeau effacé dans les trois cas (`:306-311`), asymétrie des deux mutateurs
de debug (`:43` contre `:59-69`), `!production` (`:29`), échec de loot non mis en cache (`:59`
dans le `try`, `:64-69` dehors).

## 7. Ce que je n'ai pas pu vérifier

- **Compilation et tests** : interdits par le brief (§0.2). Rien n'est prouvé vert, tout est prouvé
  par lecture. Commande prévue :
  `ssh deb 'cd /home/zaccou/opencode-server/workspace/port-minecolonies && PATH=$HOME/.cargo/bin:$PATH cargo test -j 2 manager_09'`
- **`CompoundTag.getInt` sur `Float`/`Double`** : je n'ai pas la source vanilla 1.20.1 sous la main
  (l'arbre ne contient que MineColonies). J'ai écrit la limite de `nbt::int` sans la corriger,
  parce que la corriger supposerait que `getInt` accepte tous les tags numériques
  (`TAG_ANY_NUMERIC`), ce que je n'ai pas lu ici. Si c'est confirmé, la correction est de deux
  branches dans `nbt::int`.
- **`ExistingFileHelper.getResource`** : le préfixe `data/` du chemin de pack est décrit d'après
  l'abstraction `PackType.SERVER_DATA`, pas lu dans le code Forge (absent de l'arbre). Ce que la
  `Source` reçoit réellement est testé, la forme du fichier sur disque non.
- **`LootTable.EMPTY`** : irréproductible sans le codec. `Tables::or_empty` rend un objet JSON vide
  et l'égalité avec `EMPTY` est une intention documentée, pas une preuve.
- **La réutilisation d'instance de `QuestManager.deserializeNBT`** (`:260`, `:276` : Java
  re-désérialise dans l'instance déjà tenue) : lue, pas modélisée (le port lit dans un carnet
  neuf), et je n'ai pas pu observer ce que la réutilisation préserve réellement — il faudrait
  `QuestInstance` pour le tester.
- **Les lecteurs de `trackingMap` hors debug** (`PathResult.java:254-262` ajoute les joueurs
  suiveurs à un résultat de chemin, `MinecoloniesAdvancedPathNavigate.java:734` met `isTracking`) :
  ils appartiennent au module de pathfinding, hors de mon dossier. Je les signale sans les porter.
- **`Colony.java:1054`** dans `if (eventHandler == null)` : lu, pas exécuté — la nuance « une
  colonie dont le handler existe déjà ne prévient jamais ses quêtes » est donc une lecture, pas une
  mesure.
