# Audit de fidélité — `src/colony_buildings`

Deuxième passe, indépendante de la première (celle du 15/11, 48 lignes, dont le
git garde la version). Rien n'a été porté de neuf : chaque règle déjà écrite a été
rouverte **contre le Java**, dans cet ordre — ouvrir le `fichier.java:ligne` cité,
lire le Java à cette ligne, re-dériver la règle (borne, ordre, constante, cas
vide), comparer, corriger seulement si une ligne Java contredit.

## 0. Résultat en une page

| Trouvé | Nombre |
| --- | --- |
| règles **fidèles** (même condition, même valeur, même borne) | 41 |
| règles **divergentes**, corrigées | 5 |
| règles **absentes**, corrigées | 2 |
| règles **absentes**, nommées et non corrigées (il faut un monde ou un registre) | 4, plus le postbox (sans effet) |
| règles **partielles**, avec la moitié manquante nommée | 5 |
| **citations Java fausses** (mauvaise ligne), corrigées | 9 familles, 33 occurrences |
| **prémisses du brief** contredites par le Java | 3 (§3) |

Les sept corrections portent sur : le **plafond de la porte de ville** (5 → 3), le
**rayon de la caserne au niveau 0** (2 → 0), le **filtre du fleuriste aux niveaux
0-1** (une fleur → aucune), le **filtre du fleuriste comme porte de niveau** (il
n'en est pas une), le **plafond du menu du mineur du Nether** (1 → 5 × niveau), le
**refus d'un plat non comestible** (absent) et le **niveau équivalent de la porte
de ville** (absent).

Vérification : **aucune compilation, aucun test lancé** — la consigne de ce brief
l'interdit explicitement (l'hôte a gelé deux fois sur deux builds simultanés), et
le conteneur n'a de toute façon pas de toolchain Rust. Les corrections sont
écrites contre la ligne Java ; c'est l'orchestrateur qui dira si elles compilent.
Les chiffres annoncés ici (5 × niveau, 0/1/5/∞, 1/3/5, 87 lignes) sont calculés à
la main et par script depuis le Java et les tables Rust, pas observés par un test.

## 1. Méthode, et ce que le script a fait à ma place

Deux outils, écrits pour cette passe et jetables (ils vivent dans `/tmp`, pas dans
le dépôt) :

1. **`extract.py` + `compare.py`** — extraient les **157** `ModuleProducer` de
   `BuildingModules.java:43-634` et les **54** entrées de
   `ModBuildingsInitializer.java` avec, pour chacune, la suite exacte de ses
   `addBuildingModuleProducer(...)`, puis comparent ligne à ligne à `catalog.rs`.
   Résultat : **54 lignes, 279 modules, ordre identique, aucune clé inconnue d'un
   côté ni de l'autre, `druid_tower_work` déclarée et jamais enregistrée** — la
   table du catalogue est exacte, et c'est le seul point du module qu'un script
   pouvait trancher à ma place.
2. **`cites.py`** — extrait les **280** citations `fichier.java:ligne` des sept
   fichiers `.rs`, résout chaque fichier dans l'arbre Java, vérifie que la plage
   existe, et signale celles dont la ligne citée est **vide ou un pur
   commentaire** : c'est ce qui a sorti les 11 références fausses (§6). Après
   corrections : 280 citations, 143 couples (fichier, ligne) distincts, **0
   irrésolue, 0 hors bornes, 0 suspecte**.

Le reste est de la lecture : 31 fichiers Java ouverts à la ligne citée, plus les
deux tables (`BuildingModules.java`, `ModBuildingsInitializer.java`) intégralement
lues par script.

## 2. Les règles auditées

Verdicts : **fidèle** = même condition, même valeur, même borne ; **divergent →
corrigé** = la règle existait et disait autre chose ; **absent → corrigé** = la
règle n'existait pas ; **partiel** = une moitié est là, nommée.

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 1 | `capacity.rs:230` `PerLevel` (résidence) | `LivingBuildingModule.java:103-106` | fidèle |
| 2 | `capacity.rs:234` `FlatWhenBuilt(4)` (auberge) | `TavernLivingBuildingModule.java:15-18`, `TavernBuildingModule.java:97-106` | fidèle |
| 3 | `capacity.rs:300` (`capacity_on`, `TwiceLevel`) | `CourierAssignmentModule.java:98-101` | fidèle |
| 4 | `capacity.rs:236` `ThreePerLevel` (visiteurs) | `TavernBuildingModule.java:162` | fidèle |
| 5 | `capacity.rs:217` `StockPerLevel` | `MinimumStockModule.java:44`, `:56-61` | fidèle |
| 6 | `capacity.rs:221` `MenuPerLevel` (cuisinier) | `RestaurantMenuModule.java:45`, `:98` | fidèle |
| 7 | `capacity.rs:228` `NetherMinerMenu` | `RestaurantMenuModule.java:98` (même classe), `BuildingModules.java:88-89` | **divergent → corrigé** (était `Flat(1)`) |
| 8 | `capacity.rs:278-289` `EXPECTED_STOCK` / `expected_stock` (neuf) | `RestaurantMenuModule.java:212-215`, `BuildingModules.java:86`, `:89` | **absent → corrigé** |
| 9 | `capacity.rs:153-156` `Recipes` / `ManyRecipes` | `AbstractCraftingBuildingModule.java:87`, `:171-179`, `:1001-1004`, `SimpleCraftingModule.java:46-49` | fidèle |
| 10 | `capacity.rs:242` `KeptStacksPerLevel(64)` | `FurnaceUserModule.java:93-96` | fidèle (ce sont des objets gardés, pas des places — voir §5) |
| 11 | `capacity.rs:240` `HalfLevel` | `BuildingPlantation.java:246-252` | fidèle |
| 12 | `capacity.rs:238` `FarmerFields` | `BuildingFarmer.java:281-284` | fidèle |
| 13 | `capacity.rs:232` `Home` | `HomeBuildingModule.java:19-22` | partiel (Java est un pli de colonie `max(prev, niveau)`) |
| 14 | `capacity.rs:300-313` `capacity_on` (58 lignes d'ouvrier) | `WorkerBuildingModule.java:229-232`, `BuildingModules.java` | fidèle |
| 15 | `capacity.rs:304-306` `One`/`Two` → `Flat` | `BuildingModules.java:568-578`, `:580-585` | fidèle — le piège du brief : `(b) -> 1` à tout niveau |
| 16 | `capacity.rs:300` (ligne d'`employment`, `PerLevel`) | `BuildingModules.java:565-567` | fidèle |
| 17 | `capacity.rs:300` (`QuarryModule.getModuleMax` = 1) | `QuarryModule.java:135-139` | fidèle |
| 18 | `capacity.rs:300` (`TwiceLevel` d'`employment`) | `BuildingModules.java:406`, `:411` | fidèle |
| 19 | `catalog.rs:75-192` 54 lignes / 279 modules / 157 clés | `ModBuildingsInitializer.java` (54 `register`), `BuildingModules.java` (157) | fidèle (script, §1) |
| 20 | `catalog.rs` `max_level` par type | `AbstractBuilding.java:1154-1157` + 6 surcharges | **divergent → corrigé** (porte de ville : 5 → 3) |
| 21 | `catalog.rs` `HutSpec::effect` (26/54) | `ResearchManager.java:135-140`, `AbstractBuilding.java:786` | fidèle |
| 22 | `rules.rs:134` `default_claim_radius` | `AbstractBuilding.java:654-667` | fidèle |
| 23 | `rules.rs:47` `guard_tower_claim_radius` | `BuildingGuardTower.java:52-68` | fidèle |
| 24 | `rules.rs:60` `town_hall_claim_radius` | `BuildingTownHall.java:182-200` | fidèle |
| 25 | `rules.rs:75` `gate_house_claim_radius` | `BuildingGateHouse.java:75-83` | fidèle |
| 26 | `rules.rs:93` `barracks_claim_radius` | `BuildingBarracks.java:162-184` | **divergent → corrigé** (niveau 0, et la signature) |
| 27 | `rules.rs:155` `claim_radius(BarracksTower)` | `BuildingBarracksTower.java:95-98` | fidèle |
| 28 | `rules.rs:118` `level_equivalent` (neuf) | `ICommonBuilding.java:42-45`, `BuildingGateHouse.java:98-107` | **absent → corrigé** |
| 29 | `rules.rs:220` `Hut::stands` | `IBuilding.java:464-467`, `AbstractSchematicProvider.java:142-145` | fidèle, et **plus étroit** exprès (déconstruit) |
| 30 | `rules.rs:265` `may_reach` | `AbstractSchematicProvider.java:480-490` | fidèle (refus silencieux en Java, nommé ici) |
| 31 | `rules.rs:300` `may_upgrade` (recherche) | `AbstractBuilding.java:786-800` | fidèle — moitié recherche seulement |
| 32 | ordre BUILD / UPGRADE / `WARNING_NO_UPGRADE` | `AbstractBuilding.java:803-814` | partiel **ici, entier ailleurs** : `building::behaviour::amelioration::check` |
| 33 | `rules.rs:330` `works_in_the_rain` | `WorkerBuildingModule.java:262-266` | fidèle |
| 34 | `rules.rs:533` `may_sort` | `BuildingWareHouse.java:194-197`, `IBuilding.java:522-525` | fidèle |
| 35 | `rules.rs:555` `may_craft` | `BuildingBaker.java:161-166`, `:217-222` | fidèle |
| 36 | `rules.rs:573` `daily_limit` (concasseur) | `BuildingCrusher.java:88-96` | fidèle |
| 37 | `rules.rs:573` `daily_limit` (tamis) | `BuildingSifter.java:80-88` | fidèle |
| 38 | `rules.rs:594` `flower_filter_limit` (niveaux 0-1) | `FloristFlowerListModuleView.java:49-53` | **divergent → corrigé** (1 fleur → aucune) |
| 39 | `rules.rs:594` (niveaux 2-3) | `:56-60` | fidèle |
| 40 | `rules.rs:594` (niveaux 4 et 5) | `:62-66` | fidèle |
| 41 | `mod.rs:187-205` `gate()` | `FloristFlowerListModuleView.java:46-69` | **divergent → corrigé** (plus de `Gate::Level(4)`) |
| 42 | `rules.rs:352` `may_add_stock` | `MinimumStockModule.java:64-69` | fidèle |
| 43 | `rules.rs:373` `may_add_menu_item` (comestible) | `RestaurantMenuModule.java:92-96` | **absent → corrigé** |
| 44 | `rules.rs:373` (plein) | `:98-101` | fidèle |
| 45 | `rules.rs:401` `may_add_recipe` | `AbstractCraftingBuildingModule.java:147-151` | fidèle |
| 46 | `rules.rs:680` `staff_pool` (gardes) | `GuardBuildingModule.java:77-80` | fidèle |
| 47 | `rules.rs:680` (mine) | `MinerBuildingModule.java:29-32` | fidèle |
| 48 | `rules.rs:680` (écurie, à part) | `StableCavalryBuildingModule.java:34-37` | fidèle |
| 49 | `rules.rs:505` `room_for` / `:522` `hire_room` | `AbstractAssignedCitizenModule.java:57`, `:106-108` | partiel (2 conditions sur 3) |
| 50 | `rules.rs:421` `research_gate` | `WorkerBuildingModule.java:164-175` | fidèle |
| 51 | `mod.rs:195` `gate(NetherWorkerExpedition)` | `ExpeditionLogModule.java:46-56` | fidèle |
| 52 | `rules.rs:480` `seats(Furnace)` | `FurnaceUserModule.java:93-96` | partiel (capacité ≠ places) |
| 53 | `rules.rs:714` `attach` | `AbstractBuilding.java:210-219`, `BuildingEntry.java:139-145` | fidèle |
| 54 | sauvegarde (`building_modules`) | `AbstractBuilding.java:370-392`, `NbtTagConstants.java:15` | **hors de ce fichier** : `building::instance` (voir §5) |
| 55 | `getMaxEquipmentLevel` de la porte | `BuildingGateHouse.java:61-72` | partiel : `jobs::tool` ignore l'équivalent |
| 56 | patrouille / vision / PV d'une garde | `AbstractBuildingGuards.java:487`, `:675`, `:708` | absent (MANQUANT §9bis) |
| 57 | délai de visiteurs de l'auberge | `TavernBuildingModule.java:166` | absent (MANQUANT §9bis) |
| 58 | plantes du fleuriste par niveau | `BuildingFlorist.java:168-187` | absent (MANQUANT §7) |
| 59 | nourriture gardée `2 × niveau` | `AbstractBuilding.java:1136` | absent (MANQUANT §9bis) |
| 60 | `PostBox.getBuildingLevel` forcé à 1 | `PostBox.java:63-74` | absent, sans effet observable |

## 3. Trois prémisses fausses, dites plutôt que contournées

### P1 — « 86 lignes à formule de niveau » : il y en a **87**

Le test `a_row_that_holds_per_level_is_gated_on_the_build_or_on_something_more`
comptait 86 lignes (kind, module) dont la contenance est une formule du niveau.
Ce compte était juste **avec la table fausse** : le menu du mineur du Nether y
était `Flat(1)`, donc hors compte. Le Java dit autre chose.

`addMenuItem` est **une seule méthode, sur une seule classe**, et son test est
`menu.size() >= building.getBuildingLevel() * STOCK_PER_LEVEL`
(`RestaurantMenuModule.java:98`). Le `building -> 1` que le producteur du Nether
passe (`BuildingModules.java:88-89`) n'est pas le nombre de plats : c'est
`expectedStock`, le stock gardé **de chaque plat**, lu par `getExpectedStock()`
(`:212-215`) et multiplié par la taille de pile (`:222`, `:226`). Le cuisinier
reçoit `ICommonBuilding::getBuildingLevel` pour la même fonction
(`BuildingModules.java:85-86`), ce qui donne `niveau` ; le Nether reçoit `1`.

Donc : plats = `5 × niveau` pour les deux menus, stock par plat = `niveau` (cuisinier)
et `1` (Nether). Le port disait « le menu du Nether tient 1 plat », ce que la
classe contredit. Corrigé, et la seconde grandeur a maintenant sa fonction
(`capacity::expected_stock`, `Hut::expected_stock`) au lieu d'être confondue avec
la première. **Le compte passe de 86 à 87, et c'est le test qui change, pas le
Java.**

### P2 — la porte de ville s'arrête au niveau **3**, pas 5

`BuildingGateHouse` déclare `MAX_LEVEL = 3` (`:34`) et le renvoie
(`getMaxBuildingLevel`, `:55-58`). `catalog.rs` disait 5. Conséquence : le port
laissait une porte de ville monter à 5, alors que `setBuildingLevel` refuse tout
niveau au-dessus de 3 (`AbstractSchematicProvider.java:482-485`) — refus
silencieux en Java, nommé ici (`LevelAboveHutMax`). Ce type ne manquait pas au
test des exceptions : la liste assertait **cinq** types alors que son nom disait
« six ». Le Java en a **six** (porte 3, taverne 3, postbox 1, les deux carrières
1, stash 0).

C'est aussi ce qui rend le commentaire du rayon de la porte inexact : son `switch`
n'a pas de branche 4/5 (`:75-83`) **parce qu'elle ne peut pas y arriver**.
`crate::building::behaviour::max_level` répondait déjà 3 pour ce type
(`behaviour/mod.rs:95-97`) : deux vérités, dont une fausse. Corrigé ici, et un
test neuf compare les 54 lignes du catalogue à `behaviour::max_level`.

### P3 — le filtre du fleuriste n'est pas une porte de niveau

`gate(FloristItems) = Gate::Level(4)` disait « la liste s'allume au niveau 4 »,
donc `usable(FloristItems)` refusait un fleuriste de niveau 2. Le Java fait
**une marche d'escalier** dans une seule méthode (`addItem`,
`FloristFlowerListModuleView.java:46-69`) :

| Niveau | Ce que Java fait | Ligne |
| --- | --- | --- |
| 0-1 | refuse **tout** (`TOO_LOW_LEVEL_TO_FILTER_FLORIST`) | `:49-53` |
| 2-3 | une fleur, la 2e refusée (`TOO_MANY_FILTERED_BELOW_LVL4_FLORIST`) | `:56-60` |
| 4 | cinq fleurs, la 6e refusée (`TOO_MANY_FILTERED_FLORIST`) | `:62-66` |
| 5 | aucune borne (`level < MAX_BUILDING_LEVEL` est faux) | `:62` |

Le module est enregistré et utilisable dès que la hutte existe ; seule sa
**taille** change. Le port n'avait pas non plus le premier refus : un fleuriste de
niveau 1 filtrait une fleur. Corrigé aux deux endroits — `Gate::Always` et la
marche entière dans `may_filter_flower`, avec un troisième refus nommé
(`FlowersNotFilterableYet`).

## 4. Corrections, avant / après

### C1 — plafond de la porte de ville

```rust
// avant, catalog.rs
GateHouse: 5, None => [KnightGateWork, ...]
// après
GateHouse: 3, None => [KnightGateWork, ...]   // BuildingGateHouse.java:34, :55-58
```
Effets : `may_reach(GateHouse, 4)` refuse ; `works_in_the_rain` est vrai à 3 ;
`claim_radius(GateHouse, 4)` n'est plus atteignable (la table garde son `default`
comme Java) ; le test des types hors 5 liste six entrées.

### C2 — rayon de la caserne au niveau 0

```rust
// avant
pub fn barracks_claim_radius(tower_levels: &[i32]) -> i32 { ... }
Kind::Barracks => 2,
// après
pub fn barracks_claim_radius(level: i32, tower_levels: &[i32]) -> i32 {
    if level <= 0 { return 0; }              // BuildingBarracks.java:164-167
    ...
}
Kind::Barracks => if level <= 0 { 0 } else { 2 },
```
Java teste `newLevel <= 0` **avant** de regarder les tours ; le port répondait 3
(ou 2) pour une caserne qui n'est qu'un trou.

### C3 — le fleuriste ne filtre rien aux niveaux 0 et 1

```rust
// avant
Some(match self.level() { 0..=3 => 1, 4 => 5, _ => i32::MAX })
// après
Some(match self.level() { 0..=1 => 0, 2 | 3 => 1, 4 => 5, _ => i32::MAX })
```
plus, dans `may_filter_flower`, le premier test de Java :
`if self.level() <= 1 { return Err(Refusal::FlowersNotFilterableYet { .. }) }`
(`FloristFlowerListModuleView.java:49-53`).

### C4 — plus de porte de niveau sur la liste de fleurs

```rust
// avant, mod.rs gate()
ModuleKey::FloristItems => Gate::Level(4),
// après : pas de bras, la clé tombe sur Gate::Always
```
Un test nomme le cas : `gate(Kind::Florist, ModuleKey::FloristItems) == Gate::Always`.

### C5 — le menu du Nether tient 5 × niveau plats, et le stock par plat est autre chose

```rust
// avant
(ModuleKey::NetherMinerMenu, Capacity::Flat(1)),
// après
(ModuleKey::NetherMinerMenu, Capacity::MenuPerLevel),        // RestaurantMenuModule.java:98
pub const EXPECTED_STOCK: &[(ModuleKey, Capacity)] = &[      // :212-215, BuildingModules.java:86, :89
    (ModuleKey::RestaurantMenu, Capacity::PerLevel),
    (ModuleKey::NetherMinerMenu, Capacity::Flat(1)),
];
```
`Hut::expected_stock(key)` rend la seconde grandeur, et refuse `None` pour une clé
qui n'est pas un menu.

### C6 — un plat non comestible est refusé avant le compte

```rust
// avant
pub fn may_add_menu_item(&self, held: i32) -> Result<(), Refusal>
// après
pub fn may_add_menu_item(&self, held: i32, edible: bool) -> Result<(), Refusal> {
    if !edible { return Err(Refusal::NotEdible); }            // :92-96
    ...
}
```
`edible` est un argument parce que le registre d'objets n'est pas dans cette
couche : `crate::items::food` porte le prédicat.

### C7 — le niveau équivalent d'une hutte (absent)

```rust
pub fn level_equivalent(kind: Kind, level: i32) -> i32 {
    match kind {
        Kind::GateHouse => match level { 1 => 1, 2 => 3, 3 => 5, _ => 0 },  // :98-107
        _ => level,                                                          // ICommonBuilding.java:42-45
    }
}
```
plus `Hut::level_equivalent()`. C'est le nombre que Java donne à l'équipement
(`:61-72`), à la vision (`:85-89`), aux PV (`:91-95`) et aux règles de nourriture
(`FoodUtils.java:50`, `:208`) : une porte au niveau 2 compte comme une maison de
niveau 3.

## 5. Ce qui reste partiel ou absent, et pourquoi

| Manque | Pourquoi ce n'est pas corrigé ici |
| --- | --- |
| les deux autres conditions d'`assignCitizen` (`AbstractAssignedCitizenModule.java:57` : « déjà assigné », « null ») | demandent la fiche du citoyen, qui n'est pas dans cette tranche ; `held` et la clé disent le reste |
| `getActiveRecipes` (`AbstractCraftingBuildingModule.java:154-167`) | Java ne compte que les recettes actives (ni désactivées, ni automatiques) ; le port prend le nombre en argument (`held`), donc le filtrage revient à l'appelant |
| le pli `max(prev, niveau)` de `HomeBuildingModule.java:19-22` | c'est une statistique de colonie (`CitizenManager.calculateMaxCitizens`, `:424-452`) ; le port rend la valeur par hutte |
| l'ordre d'agrandissement (`AbstractBuilding.java:803-814`) | déjà écrit **entier** dans `crate::building::behaviour::amelioration::check` (`:291-380`), avec `ParentLevelAhead`. Le réécrire ici en aurait fait une deuxième vérité ; `Hut::may_upgrade` ne porte que la moitié recherche + plafond, et son commentaire le dit |
| `getMaxEquipmentLevel` de la porte (`BuildingGateHouse.java:61-72`) | la formule générique vit dans `crate::jobs::tool` et reçoit le niveau **brut** ; il lui manque `level_equivalent`. Écart mesuré : porte niveau 2 → 2 au lieu de 3. Signalé dans MANQUANT §6, hors de mon dossier |
| `PostBox.getBuildingLevel` forcé à 1 (`:70-74`) | sans effet observable : le postbox est bâti au niveau 1 et `seats` refuse déjà une hutte qui ne tient pas debout |
| `BuildingGateHouse.setBuildingLevel`/`destroy` et le `ConnectionManager` (`:175-188`) | pas de gestionnaire de connexions dans le port |
| patrouille, vision, PV des gardes | demandent des cibles et des entités (MANQUANT §9bis) |
| `getPlantablesForBuildingLevel` du fleuriste | demande le registre d'objets et le tag `#minecraft:small_flowers` (MANQUANT §7) |
| la sauvegarde des modules | faite, mais **dans `crate::building::instance`** (`building_modules`, `AbstractBuilding.java:370-392`) ; cette couche n'a aucun état, donc rien à sauver. Deux clés propres au port y sont déclarées (`level` d'un module, `worker`) |

**Ce qui est gardé volontairement, avec sa raison :**

- le rayon de la porte garde ses branches 4/5 à 0 même si Java ne peut pas les
  atteindre : c'est la table de Java, recopiée, et un commentaire dit pourquoi
  elle est inatteignable ;
- `catalog::HUTS` garde son `max_level` en `const` alors que
  `behaviour::max_level` répond la même chose : `spec_of` est une table `const`,
  `behaviour::max_level` n'est pas `const fn`. Un test neuf compare les 54
  lignes aux deux, ce qui interdit la divergence qui vient d'être corrigée ;
- `seats(Furnace)` répond « objets gardés » (64 × niveau) et non « places » : le
  module n'assigne personne (`hires()` est faux), et c'est écrit sur la variante.

## 6. Citations fausses, corrigées

Le script signalait 13 citations pointant une ligne vide ou un pur commentaire ;
en remontant chaque famille, c'est **33 occurrences** sur **9 familles** qui
citaient la mauvaise ligne :

| Avant | Après | Ce que la ligne dit vraiment |
| --- | --- | --- |
| `AbstractSchematicProvider.java:64` (×5) | `:52` | `private int buildingLevel = 0;` — la ligne 64 est une javadoc |
| `AbstractBuilding.java:172` | `:875-877` | `isBuilt()` ; 172 est vide |
| `BuildingEntry.java:148-160` (×7) | `:139-145` (`produceBuilding`) / `:141-144` (moitié serveur nulle) | 148-160, c'est `produceBuildingView`, la moitié **cliente** |
| `BuildingEntry.java:204-220` | `:227-230` | `public final String key;` |
| `BuildingEntry.java:216` (`id = ++runtimeIdGenerator`) | `:211` | 216-219 est le `throw` du doublon |
| `BuildingModules.java:565` (gardes de la porte) | `:580-585` | 565, c'est `CAVALRY_STABLE_WORK` |
| `QuarryModule.java:28` | `:30` | la déclaration de classe |
| `BuildingCrusher.java:87-96` (×3) | `:88-96` | 87 est la fin de la javadoc |
| `BuildingSifter.java:79-88` (×3) | `:80-88` | idem |
| florist, trois messages | `:49-53`, `:56-60`, `:62-66` | les bornes avaient dérivé de 2-3 lignes |

Aucune de ces corrections ne change un comportement : ce sont des sources qui ne
menaient pas à la ligne qu'elles prétendaient citer.

## 7. Ce que je n'ai pas pu vérifier

- **Aucune compilation, aucun test lancé** (consigne du brief, qui prime sur le
  `port-check` de l'`AGENTS.md` du dépôt). Les corrections sont écrites contre la
  ligne Java ; les compteurs de tests et de lignes ci-dessous sont des comptes de
  fichiers, pas des exécutions.
- **Les valeurs de force de recherche** viennent de `crate::research::effect` tel
  qu'il est déjà encodé ; je n'ai pas relu les JSON d'effets un par un, seulement
  vérifié que chaque identifiant cité existe.
- **Le rayon de la caserne** ne se vérifie qu'avec les niveaux de ses tours :
  la fonction les prend en argument, mais rien dans le port ne tient la liste des
  tours d'une caserne (MANQUANT §6).
- **Les 58 lignes d'`employment`** sont la table d'un autre module : j'ai vérifié
  que chacune des 15 lignes citées ici correspond au lambda Java
  (`(b) -> 1`, `(b) -> 2 * b.getBuildingLevel()`, `ICommonBuilding::getBuildingLevel`…),
  pas que la table entière est juste.
- **Le menu du Nether** : je conclus de la classe que `addMenuItem` y applique
  `5 × niveau`. Je n'ai pas ouvert l'écran client
  (`moduleviews/RestaurantMenuModuleView.java:73`, qui refait le même test) pour
  confirmer qu'aucun autre chemin n'ajoute un plat.

## 8. État après audit

| | Avant | Après |
| --- | --- | --- |
| tests dans `src/colony_buildings` (hors `expedition_log`) | 79 | **84** |
| citations Java | 246 | **280** |
| citations suspectes (ligne vide/commentaire) | 13 | **0** |
| lignes (type, module) à formule de niveau | 86 | **87** (§3, P1) |
| formules de niveau du paquet Java couvertes | 13 sur 21 | **15 sur 21** (MANQUANT §9bis) |
| refus nommés | 14 | **16** |
| types dont le plafond est faux | 1 | **0** |

Les cinq tests ajoutés : `the_ceiling_of_a_kind_is_the_one_the_level_rules_already_state`,
`both_menus_take_five_dishes_a_level_and_keep_one_level_of_each_dish`,
`the_claim_tables_of_this_module_are_the_ones_the_level_rules_state`,
`a_gatehouse_is_worth_one_then_three_then_five`,
`a_menu_refuses_a_stack_that_is_not_food_before_it_counts` — plus la réécriture de
`the_four_level_gates_…` (devenue `the_three_level_gates_…`),
`a_florist_filters_one_flower_…` (devenue `a_florist_filters_nothing_then_one_flower_…`),
`every_kind_that_overrides_its_claim_radius_…`, `an_existing_stock_entry_…`,
`a_hut_refuses_a_level_above_its_kinds_ceiling` et
`a_hut_at_its_kinds_top_level_works_in_the_rain`.

Deux trouvailles de méthode, à garder : le **compte de lignes à formule de
niveau** (86 → 87) a bougé parce qu'une ligne était mal classée, pas parce que
Java a changé ; et le **nom** d'un test (`six_kinds_…` assertant cinq entrées) a
menti pendant une passe entière avant que le Java ne tranche. Un test vert ne
tranche rien : c'est la lecture de la ligne qui tranche.
