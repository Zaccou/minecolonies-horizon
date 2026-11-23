# RAPPORT_AUDIT — `src/data_listeners` contre le Java de MineColonies

Audit du 18/11/2026. Périmètre : les neuf `SimpleJsonResourceReloadListener` de
`core/datalistener/`, les trois `@SubscribeEvent` qui les câblent
(`DataPackSyncEventHandler`, `FMLEventHandler`, plus `QuestObjectiveEventHandler`
comme lecteur), et les classes consommatrices citées en `feeds`.

---

## 0. Méthode, et d'où vient la liste de travail

`src/data_listeners/RAPPORT.md` existait, `MANQUANT.md` aussi, pas de
`RAPPORT_AUDIT.md`. La liste de travail est donc **la table des neuf de
`RAPPORT.md` §1, les douze refus de §3, les douze trouvailles de §5, et les huit
entrées de `MANQUANT.md`** — plus les citations `fichier.java:ligne` portées par
les doc-comments de chaque fichier.

Vérification faite en deux passes, pas en relecture :

1. un script extrait **toutes** les citations `Foo.java:NNN[-MMM]` des dix fichiers
   Rust et affiche, pour chacune, le texte réel de la ligne visée ;
2. les citations nues (`:NNN`, sans nom de fichier) ont été résolues à la main
   contre le fichier Java nommé dans l'en-tête `//!`.

Les compteurs ont été **remesurés** (`find … | wc -l`, `grep -c`, `json.load`),
jamais repris du rapport précédent.

---

## 1. Le constat qui commande tout le reste : les citations étaient fausses

Ce n'est pas une ligne égarée, c'est un système : dans **six des neuf fichiers**
de domaine (`citizen_names`, `visitors`, `recruitment`, `study_items`,
`crafter_recipes`, `trigger`), la **majorité** des numéros de ligne pointaient une
autre construction — souvent une ligne de javadoc, parfois une ligne vide, une
fois une ligne **au-delà de la fin du fichier**. Les trois autres
(`nbt_keys`, `research_plan`, `timeline`) n'en avaient qu'une à trois. Exemples
mesurés, chacun vérifié :

| Citée | Ce que la ligne disait vraiment | Ce qu'il fallait citer |
| --- | --- | --- |
| `StudyItemListener.java:148` | *rien* : le fichier fait 132 lignes | `:107` (`ACTIVE_LIST = …`) |
| `DiseasesListener.java:145` | `*/` (fin d'un javadoc) | `:163` (le `return` qui abandonne) |
| `RecruitmentItemsListener.java:41` | ligne vide | `:35` (`BASE_RECRUIT_LEVEL = 15`) |
| `CustomVisitorListener.java:200-205` | javadoc du champ `recruitCost` | `:255-263` (`Skill.valueOf`) |
| `CustomVisitorListener.java:87-90` | fin de javadoc + `try` | `:158` (l'ajout à `visitorDataPack`) |
| `ItemNbtListener.java:47` | `{` | `:38` (`CHECKED_NBT_KEYS.clear()`) |
| `ItemNbtListener.java:60` | `new HashSet<>()` | `:52` (le cast en tableau) |
| `CrafterRecipeListener.java:48` | `entry.getValue().getAsJsonObject()` | `:42` (`recipeManager.reset()`) |
| `QuestParsingConstants.java:28` | `BRACE_CLOSE` | `:24` (`OR`) |

Les corrections sont appliquées : les doc-comments des dix fichiers, la table
`LISTENERS` (`source` de huit des neuf lignes — seule `QuestJsonListener.java:84-101`
était juste), et les mêmes citations dans `RAPPORT.md` et `MANQUANT.md`. **Aucun
numéro de ligne du Java ne reste faux dans `src/data_listeners/`** — c'est ce que
dit le script de la passe 1 au moment de rendre ce rapport.

---

## 2. Les quatre classes de défauts déjà payées, cherchées en premier

### 2.1 Un compteur faux

**`trigger.rs` — 74 fichiers de quête, c'est deux fois 37.** Les 37 fichiers
existent **deux fois sur disque** :

- `src/main/resources/data/minecolonies/colony/quests/` → 37
- `src/datagen/generated/minecolonies/data/minecolonies/colony/quests/` → les
  **mêmes 37**, noms identiques.

Le rapport précédent a additionné les deux. Conséquence en cascade : les quatre
valeurs de `triggerOrder` étaient comptées ×2 (`"1 || 2"` ×32 au lieu de ×16, etc.)
et la phrase « c'est la branche que prennent 32 des 74 fichiers » était
doublement fausse — 32 était le compte de `"1 || 2"`, et la branche `AND` est
celle des fichiers **qui n'ont pas de champ**. Mesure réelle :

| `triggerOrder` | Fichiers |
| --- | --- |
| `"1 || 2"` | 16 |
| `"1 && (2 || 3)"` | 1 |
| `"(1 || 2) && 3"` | 1 |
| `"6 && ((1 && 4) \|\| (2 && 4 && 1) \|\| (1 && 3 && 4)) && 5"` | 1 |
| absent (→ `order = ""` → la branche `AND`) | 18 |
| **total** | **37** |

**`nbt_keys.rs` — « un tableau d'une trentaine d'entrées » : 1 554.**
`compatibility/itemnbtmatching.json` contient **1 554 entrées**, dont **144**
portent un `checkednbtkeys` (mesuré en `json.load`). Une trentaine était un ordre
de grandeur inventé.

**`RAPPORT.md` §0** portait le même 74 ; corrigé à 37 avec la cause.

### 2.2 Un refus qui ne cite qu'un de ses DEUX sites

Trois cas, tous corrigés :

1. **`ItemNbtListener` : la clé `null` a deux producteurs.**
   `ForgeRegistries.ITEMS.getValue(itemLoc)` peut rendre `null` et ce `null` finit
   comme clé de `CHECKED_NBT_KEYS` à **deux** endroits : `:67` (entrée avec liste
   de clés) et `:71` (entrée sans). Le rapport ne citait que `:70-73`, c'est-à-dire
   la branche `else` seule. Les deux sont désormais nommés (`nbt_keys.rs`,
   `RAPPORT.md` §3, `MANQUANT.md` §2).
2. **`RecruitmentItemsListener` : deux `return`, un seul nommé.**
   `:118` (pack vide) et `:125` (valeur non-objet) abandonnent tous les deux la
   boucle. `mod.rs` (`Verdict::Stop`) et `RAPPORT.md` §5.5 annonçaient **trois**
   sites dans tout le paquet et citaient trois lignes fausses. Il y en a
   **quatre** : `DiseasesListener:163`, `StudyItemListener:96`,
   `RecruitmentItemsListener:118` et `:125`.
3. **`ResearchListener` : le tableau de `remove` est lu deux fois.**
   `:496-505` (ids de **branche**) et `:526-535` (ids de **recherche**).
   `research_plan.rs` ne citait que `:500-504`.

### 2.3 Une doc qui dit l'inverse du champ

**`Report::unchanged` — le cas le plus net du module.**
La doc disait : « Only possible under `BuildThenSwap` and only after an abort: the
one path where Java loses nothing. » L'implémentation était
`self.after == self.before && self.accepted.len() == self.before`.

Sur le seul cas que la doc décrivait (abandon sous `BuildThenSwap`, table
précédente de 2 lignes), `after == before == 2` mais `accepted.len() == 0`
**parce que `load` vide `accepted` quand elle abandonne** : la fonction rendait
donc `false` exactement là où la doc promettait `true`, et `true` dans un cas
qu'elle excluait (deux lignes remplacées par deux autres, même compte). Elle ne
regardait même pas la discipline, alors que la doc en faisait la condition.

Corrigé en fonction de la discipline, avec la ligne Java qui tranche :

```rust
match self.discipline {
    Discipline::BuildThenSwap => self.stopped.is_some(),          // DiseasesListener.java:186 jamais atteint
    Discipline::ClearFirst | Discipline::ResetThenFill => self.before == 0 && self.accepted.is_empty(),
}
```

**`Report::accepted`** disait « the ids the store now holds » : faux après un
abandon, où la table garde les anciennes lignes et `accepted` est vide. Corrigé.

### 2.4 Un argument renommé qui masque la sémantique réelle

Trois cas, chacun avec la ligne qui contredit la prose :

1. **« Every other listener catches `Exception` » (`crafter_recipes.rs`).**
   Faux pour le fichier cité : `DiseasesListener.java:145` est un `*/`, et
   `DiseasesListener` **n'a aucun `catch`** — il abandonne par un `return` nu
   (`:163`). Les quatre fichiers qui attrapent vraiment sont
   `CitizenNameListener:84`, `CustomVisitorListener:160`, `ItemNbtListener:74`,
   `QuestJsonListener:113`. La doc nomme maintenant les deux familles au lieu de
   les confondre — et l'asymétrie de `CrafterRecipeListener:65`
   (`JsonParseException` seul) reste le point du paragraphe.
2. **`trigger.rs` : « `null` est stocké comme fonction de déclenchement, donc la
   quête ne se déclenche jamais ».** Le `null` de `:299` n'est pas inerte : il est
   **appelé** par `QuestTemplate.attemptStart` (`QuestTemplate.java:75`, sans
   vérification), depuis `QuestManager.java:143`. C'est un `NullPointerException`
   dans la boucle de quêtes d'une colonie, pas une quête muette. Corrigé dans
   `trigger.rs` (tableau + doc de `CountMismatch`) et dans `RAPPORT.md` §5.7.
3. **`nbt_keys.rs` : le cast en tableau était décrit comme attrapé par le `catch`
   de `:74-77`.** Ce `catch` est **à l'intérieur** de la boucle ; le cast
   `entry.getValue().getAsJsonArray()` est à `:52`, **hors** du `try`. Un fichier
   objet lève donc `IllegalStateException` qui sort de `tryParse`, puis de
   `apply` (aucun `catch`), et fait échouer le rechargement **avec le magasin déjà
   vidé** à `:38` — la table entière est perdue, pas « une file ». Corrigé dans
   `nbt_keys.rs` et `MANQUANT.md` §1.

---

## 3. Les trois questions de la mission

### 3.1 Le sens de propagation : serveur → client, et il ne va que dans ce sens

Mesuré sur `sendPackets` (`DataPackSyncEventHandler.java:66-74`, cinq envois à
`:69-73`) : compatibilité (les clés NBT), recettes, arbre de recherche, quêtes,
maladies. **Aucun paquet ne remonte vers le serveur** : les trois
« lectures de paquet » de ce domaine (`CompatibilityManager.java:254-264`,
`DiseasesListener.java:88-108`, `QuestJsonListener.java:73-82`) sont des
réceptions client. Trois écouteurs n'ont **aucune** copie client (visiteurs,
étude, recrutement), ce que `Sync::None` porte et qu'un test vérifie.

Une correction de plage par là : `Sync::ParsedRows` citait `DiseasesListener.java:94-125`
pour la reconstruction client ; c'est `:88-108` (l'envoi est `:65-81`).

### 3.2 Les événements annulables : il n'y en a aucun, et le module n'en prétend aucun

`grep -rn "Cancelable" api/eventbus core/event` → **zéro**. `OnDatapackSyncEvent`,
`TagsUpdatedEvent`, `RecipesUpdatedEvent` sont des événements Forge non
annulables, et `CustomRecipesReloadedEvent extends Event` sans `@Cancelable`
(`:9`). Le module ne revendique donc rien qui soit à corriger ici — c'est un
constat, pas un oubli.

Le seul endroit où une « annulation » aurait un sens est le tirage de visiteur :
`chanceCustomVisitors` ne peut pas refuser, elle **lève** (`Skill.valueOf`,
`CustomVisitorListener.java:257`), et la taverne n'a pas de `try`
(`TavernBuildingModule.java:182`). C'est déjà le sujet de `visitors.rs`.

Une nuance corrigée au passage, sur `CustomRecipesReloadedEvent` : le module disait
que le câbler à un rechargement « annoncerait le mauvais moment ». Le javadoc de
l'événement lui-même dit l'inverse (« whenever data-packs are reloaded »,
`CustomRecipesReloadedEvent.java:6-7`). Les deux sont vrais à des degrés
différents : il part du **gestionnaire de paquet client**
(`CustomRecipeManager.java:438`), donc il annonce l'**arrivée** de la table un cran
après les écouteurs, et il ne part **jamais** pour l'hôte d'une partie solo, que
`sendPackets` saute (`DataPackSyncEventHandler.java:99`). La doc de `timeline`
porte maintenant les deux faits et la conclusion.

### 3.3 Un abonné qui écrit un état que personne ne relit

**Trouvé, et il n'était pas dans le rapport précédent : la copie client des
maladies.** `DiseasesListener.sendGlobalDiseasesPackets` (`:65-81`) part à chaque
connexion et à chaque `/reload` (`DataPackSyncEventHandler.java:73`), et le
client écrit `DISEASES` (`:107`). Or **aucun consommateur n'est côté client** :

- `CitizenDiseaseHandler.java:112` et `:210`, `EntityCitizen.java:499`,
  `BuildingHospital.java:212` — les quatre lecteurs sont des classes serveur ;
- `grep -rln "Disease" core/client api/client core/ui` → **aucun fichier**.

Le paquet est envoyé, la table est stockée, personne ne la lit. C'est écrit au
point où un lecteur le cherchera (doc de `Sync::ParsedRows`), et gardé comme fait
plutôt que supprimé du port.

Deuxième cas, déjà connu mais mal cité : `voiceProfile` est lu puis jeté
(`CustomVisitorListener.java:265-268` ; le rapport citait `:207-210`, la
déclaration du champ). Ligne corrigée dans `visitors.rs`, `MANQUANT.md` §8 et
`RAPPORT.md` §5.9.

---

## 4. Corrections appliquées, fichier par fichier

### `mod.rs`
- `Discipline::ClearFirst` : `CustomVisitorListener:87`→`:76`, `ItemNbtListener:47`→`:38`.
- `Discipline::ResetThenFill` : `CrafterRecipeListener:48`→`:42` ; ajout du fait que
  les deux `reset` ne sont **pas au même endroit** (recettes : avant la boucle ;
  recherches : phase 4, `ResearchListener.java:568`), donc qu'une exception levée
  pendant la lecture des recherches laisse l'**ancien arbre intact** — ce que
  `load` ne modélise pas (renvoi vers `MANQUANT.md` §9).
- `Discipline::BuildThenSwap` : `DiseasesListener:180`→`:186`,
  `StudyItemListener:148`→`:107`, `RecruitmentItemsListener:169`→`:158`.
- `Sync::TableScan` : précision que seuls les **ids** traversent le réseau, les
  lignes venant du pack du client.
- `Sync::ParsedRows` : `:60-75`→`:65-81`, `:94-125`→`:88-108` ; ajout du fait
  mesuré de §3.3.
- `Listener.source` : huit des neuf lignes corrigées (voir §1) ; `feeds` inchangés,
  tous vérifiés bons (`Colony.java:1949`, `ItemStackUtils.java:580`,
  `TavernBuildingModule.java:182` et `:196`, `QuestObjectiveEventHandler.java:76`,
  `BuildingLibrary.java:53`, `EntityAIStudy.java:124`,
  `AbstractCraftingBuildingModule.java:296`, `CitizenDiseaseHandler.java:112`,
  `ResearchManager.java:38`).
- `Verdict::Stop` : les quatre sites réels, avec les deux de `RecruitmentItemsListener`.
- `Report::accepted` / `Report::unchanged` : sémantique et implémentation (§2.3).
- `load` : commentaire `DiseasesListener:180`→`:186`, avec la mention que `:107`
  est la seconde écriture (côté client).

### `timeline.rs`
- Paquets `:68-73`→`:69-73` ; `discoverCompatLists` appelé à `:93` (pas `:92`,
  qui est le commentaire).
- **Ajout mesuré** : `REGISTERED`, les neuf ajoutés par `FMLEventHandler.java:48-56`.
  Le module affirmait « neuf » sans jamais citer où Java les déclare ; c'est
  maintenant une constante comparable à `LISTENERS` par un test.

### `citizen_names.rs`
- `CitizenData.java:626-690`→`:626-678` ; `parts` stocké en `:58` (pas `:63`),
  `NameOrder.valueOf` en `:59` (pas `:64`), nom d'un seul mot en `:660-662`
  (pas `:655-658`, qui est la branche `parts == 2`), récursion en `:666-675`
  (pas `:660-670`, qui est la branche mononyme), `compose` conforme à `:633-664`.

### `visitors.rs`
- `:254-262`→`:280-291` (`chanceCustomVisitors`), `:256`→`:284` (le test),
  `:87-90`+`:146`→`:158` (l'ajout) et `:77-80` (la boucle), `:137-144`→`:148-156`
  (le genre), `:139`→`:150`, `:118-124`→`:125-131` (le compte), `:119`→`:127`
  (le garde), `:200-205`→`:255-263` (`Skill.valueOf`), `:196-198`→`:250-253`
  (`RecruitmentInteraction`), `:188-192`/`:219`→`:270`/`:237`,
  `:207-210`→`:265-268` (la voix), `:135-138`→`:229-232` (`setGender`),
  `:72-105`→`:174-215` (les valeurs par défaut), `:82`→`:189` (`chance = 0`).
- `Refusal::UnknownItem` : « Java construit la pile quand même » remplacé par ce
  qui se passe (`ItemStackUtils.java:810-811` passe `null` à `new ItemStack`).

### `recruitment.rs`
- Les **trois** constantes sources étaient sur des lignes vides : `:41`→`:35`,
  `:46`→`:40`, `:51`→`:45`.
- Formules `:158`→`:144`, `:159`→`:145`, bottes `:72-82`→`:66-76`,
  `Items.AIR` `:146-150`→`:132-136`, rareté `:152-156`→`:138-142`, pack vide
  `:134-138`→`:115-119`, le `get` qui lève `:101`→`:107` (et le `null` en `:106`),
  `min(maxStackSize, …)` `:205`→`:208`, `RecruitCost` `:167-172`→`:167-171`.
- `boots()` : doc précise que seul `1..=9` est une question que Java peut poser.

### `study_items.rs`
- Défaut 0 `:127-128`→`:102-103` (le `0` littéral est en `:119`), clamp
  `:131-143`/`:134-142`→`:117-131`, `Mth.clamp` `:132`→`:120`, `ITEM.get` qui rend
  AIR `:120`→`:101`, `put` sous l'id du fichier `:146`→`:105`,
  `isStudyItem` `:84-88`→`:80-83`, record `StudyItem` `:66-70`→`:52-54`.

### `nbt_keys.rs`
- Cast en tableau `:60`→`:52` (+ le fait qu'il est **hors** du `try`, §2.4),
  `checkednbtkeys` optionnel `:64-71`→`:58-72`, clé `null` `:70-73`→`:67` **et**
  `:71`, sync client `:210-218`→`:254-264` (le `put` est en `:263`).
- Compteur corrigé : 1 554 entrées, 144 avec liste de clés.

### `crafter_recipes.rs`
- `switch` `:53-66`→`:50-63` (partout), `addRecipe` `:55`→`:54`,
  `addRecipeTemplate` `:58`→`:57`, `catch` `:63`→`:65`, `reset` `:48`→`:42`,
  `removeRecipe` `:115-122`→`:115-121`, `reset()` `:138-146`→`:138-145`,
  `resolveTemplates` `:280-302`/`:282-302`→`:282-300`, `clear()` `:301`→`:299`,
  `CustomRecipe` « cinq types `:52-62` »→`:52-72`, le défaut `""` `:52`→`:50`.
- « Every other listener catches `Exception` » corrigé (§2.4).

### `research_plan.rs`
- `RemoveValue::Array` : les **deux** sites `:496-505` et `:526-535`.
- Le reste du fichier était juste : `:158-186`, `:564-624`, `:573-610`,
  `:583-587`, `:588-603`, `:594-597`, `:598-603`, `:641-643`, `:555`, `:265`,
  `:490`, `:548-552`. Vérifié ligne à ligne, rien à corriger.

### `trigger.rs`
- Compteurs (§2.1), symboles `QuestParsingConstants` `:26-31`→`:24-28` et
  `OR :28`→`:24`, `AND :29`→`:25`, `NOT :30`→`:26`.
- Le `null` appelé (§2.4), dans le tableau et dans `CountMismatch`.
- Un avertissement ajouté sur le double comptage des deux répertoires, pour que
  le chiffre ne se « refausse » pas à la prochaine relecture.

### `RAPPORT.md` / `MANQUANT.md`
- Bandeau en tête de `RAPPORT.md` renvoyant ici ; compteurs, table §3, §5.5, §5.7,
  §5.9, §5.11 et la liste des disciplines corrigés aux mêmes lignes réelles.
- `MANQUANT.md` : §1 (cast hors `try`), §2 (les trois refus d'item, avec les deux
  sites de `ItemNbtListener`), §8 (`:265-268`), et **§9 ajouté** : une exception
  qui sort de `apply` n'est pas modélisée, avec la position du `reset` comme
  raison mesurable.

---

## 5. Tests

**65 tests** (61 avant), aucun supprimé, aucun désactivé, aucun réécrit pour
passer. Les quatre ajouts et les trois compléments portent leurs lignes Java en
commentaire :

| Test | Ce qu'il fixe | Java |
| --- | --- | --- |
| `build_then_swap_keeps_the_whole_previous_table_when_the_pack_aborts` (assertion ajoutée) | l'abandon est le seul chemin qui ne touche pas la table | `DiseasesListener.java:186` jamais atteint |
| `a_clear_first_reload_that_replaces_every_row_is_not_unchanged` (nouveau) | même taille, même compte, lignes différentes ⇒ **pas** « unchanged » | `CitizenNameListener.java:40` |
| `an_empty_clear_first_reload_leaves_an_empty_table_alone` (nouveau) | table vide restée vide | idem |
| `the_nine_registered_by_java_are_the_nine_of_the_table` (nouveau) | les neuf de `REGISTERED` = les neuf de `LISTENERS` | `FMLEventHandler.java:48-56` |
| `a_pack_longer_than_the_rolls_stops_where_the_rolls_stop` (nouveau) | un tirage manquant arrête la marche, comme Java | `CustomVisitorListener.java:282-290` |
| `eastern_puts_the_surname_first_and_drops_the_initial` (extension) | `EASTERN` ignore `parts` : `parts: 4` est accepté | `CitizenData.java:645-649` |
| `remove_false_is_an_error_and_not_a_no_op` (extension) | `remove: false` est une faute aussi sur un fichier de branche | `ResearchListener.java:548-552` |

---

## 6. Compilation

**Je n'ai lancé aucune compilation** (le verrou et la famine E/S). La commande que
j'aurais lancée, et que l'orchestrateur doit lancer :

```sh
/home/zaccou/bin/port-check data_listeners
```

L'orchestrateur a renvoyé une erreur sur mon ajout, et elle était juste :

```
src/data_listeners/mod.rs:534 -> error[E0283]: type annotations needed for `data_listeners::Report<_>`
let report = load(Discipline::ClearFirst, Vec::new(), &mut s);
```

`Vec::new()` ne fixe pas `R`, donc `R: Refused` reste ambigu. Corrigé en annotant
le paquet, sans toucher au reste :

```rust
let pack: Vec<(&'static str, Verdict<i32, Why>)> = Vec::new();
let report = load(Discipline::ClearFirst, pack, &mut s);
```

C'est le seul retour de compilation reçu ; **l'état final des tests n'est pas
mesuré par moi**, il l'est par `port-check`.

---

## 7. Ce que je n'ai pas pu vérifier

1. **Que ça compile et que les 65 tests passent** — voir §6. Je ne peux pas
   l'affirmer, seulement l'attendre.
2. **`research::MAX_DEPTH is 6`** (`research_plan.rs`, doc de `MAX_PASSES`) :
   appartient à `src/research/`, un autre agent. J'ai vérifié que la constante
   existe et vaut 6 (`src/research/mod.rs:90`), pas que 6 vaille la borne du Java
   (`ResearchListener` n'a pas de plafond de profondeur ; la borne vient de
   `api/research/util/ResearchConstants.java:74`, que je n'ai pas ouverte).
3. **Le comportement de `getCitizenNameFile()` sur un client dédié**
   (`ColonyView.java:1365` lit la `static` de `CitizenNameListener`, que le client
   ne remplit que depuis **son propre** pack). J'en ai déduit que la copie vient du
   pack du client, pas du réseau — c'est cohérent avec le fait que seuls les ids
   sont synchronisés (`:316-317`), mais je ne l'ai pas observé en jeu.
4. **Le poids du tirage de maladie.** `Disease implements WeightedEntry` et
   `getWeight()` rend `Weight.of(rarity)` (`model/Disease.java:71-74`) : le
   `rarity` n'est pas qu'une étiquette, c'est le **poids**, et `Weight.of(0)`
   lève. Le module liste `DiseasesListener` mais ne porte pas sa lecture (le modèle
   est dans `citizens::happiness::disease`), donc rien ici n'est faux — mais ce
   fait n'était documenté nulle part, et il décide de l'ordre de tirage.
5. **La réduction `Table` de `crafter_recipes`.** Java retire un id du **premier**
   map d'artisan qui le contient (`findFirst`, `CustomRecipeManager.java:255-258`) ;
   le port retire l'id partout (`retain`). La différence est inatteignable tant
   qu'un id de recette n'appartient qu'à un artisan, ce que le format garantit
   (l'id est le chemin du fichier, et un fichier nomme un seul artisan). Déclaré
   comme réduction dans la doc du type, pas corrigé.
6. **`Markers::is_research` et le champ `remove`.** Java n'exclut pas un fichier
   `remove` par le test de `:240-244` ; il l'écarte plus loin, faute de `branch`
   (`:259-263`). Le port l'exclut dès la classification. Même résultat, chemin
   différent : écrit dans l'audit, pas changé, parce que changer la classification
   ferait perdre le refus nommé.
