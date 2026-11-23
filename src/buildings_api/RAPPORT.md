# RAPPORT — `buildings_api`

**Surface publique des bâtiments.** Source : `minecolonies-src/src/main/java/com/minecolonies/api/colony/buildings/`
— **12 fichiers, 1 457 lignes** (mesuré : `wc -l` sur ce dossier, `total 1457`).

| Fichier | Ce qu'il répond ici |
| --- | --- |
| `mod.rs` | le quoi, la table `CLASSES` (12 lignes), les quatre prémisses fausses |
| `refusal.rs` | `Refusal` — 9 variantes, aucune inventée, plus l'enveloppe de `colony_buildings::Refusal` |
| `identity.rs` | `Identity`, `display_name` — `ICommonBuilding` + les deux noms de `IBuilding` |
| `schematic.rs` | `Rotation` (le sentinelle `-1` refusé), `Schematic` — `ISchematicProvider` |
| `tags.rs` | `SchematicTag` (18 noms), `PLANTATION_TAGS` (13 paires), `Locations` — `getLocationsFromTag` |
| `workers.rs` | métier, compétences, pluie, embauche — `IBuildingWorker(Module\|View)` + `HiringMode` |
| `surface.rs` | `Surface`, `Production`, `SingleBlock` — `IBuilding` par composition |
| `tests.rs` | **59 tests**, chacun citant sa ligne Java |

---

## 1. Ce que j'ai trouvé en mesurant, et qui contredit la commande

### 1.1 « 5 citées » est juste — et le manque n'est pas une réécriture

`grep -rl "<fichier>.java" src/` sur le port donne : `IBuilding` 16 fichiers, `ICommonBuilding` 7,
`IGuardBuilding` 6, `ModBuildings` 16, `HiringMode` 4 — **5 cités**, les 7 autres jamais.

Mais les **règles** de ces 7 fichiers existaient déjà ailleurs : `claim_radius` et les sièges dans
`colony_buildings::rules`, le poste de garde et la ronde dans `buildings_core::guards`, les 54 types dans
`building::kind`, les 157 clés de module dans `colony_buildings::key`. Ce qui n'existait nulle part, c'est
**l'objet unique** que Java a (`AbstractBuilding` implémente les trois interfaces) : la réponse était
éparpillée sur six modules et quatre types d'enregistrement.

`Surface` est donc une **composition**, pas un second modèle : chaque méthode appelle le module
propriétaire. C'est écrit en tête de `surface.rs`, et la règle de lecture est « si un chiffre ici contredit
le module d'origine, c'est ce fichier le bug ».

### 1.2 `IBuildingWorkerView.hasEnoughWorkers` n'a **aucune** implémentation

`grep -rn "hasEnoughWorkers" minecolonies-src` → **1 résultat**, la déclaration
(`IBuildingWorkerView.java:53`). Aucune classe de `core/` ne la surcharge. Java peut se le permettre :
personne ne l'appelle. Un port Rust ne peut pas laisser une méthode de contrat sans corps, donc le port
**choisit** : `assigned >= getModuleMax`, la comparaison que fait déjà
`AbstractAssignedCitizenModule.isFull` (`:105-109`). C'est `workers::has_enough_workers`, et `MANQUANT.md`
M-1 le déclare.

### 1.3 `IBuildingWorker.getJobName` : même cas

`grep -rn "getJobName" minecolonies-src` → **2 résultats, les deux déclarations**
(`IBuildingWorker.java:66`, `IBuildingWorkerView.java:67`). Le frère qui, lui, est implémenté est
`getJobDisplayName` : `Component.translatable(jobEntry.getTranslationKey())`
(`WorkerBuildingModule.java:250-253`). `workers::job_name` répond donc le chemin du métier et
`job_display_key` la clé de traduction — les deux sans traducteur, qui vit dans `assets/`.

### 1.4 `getRotation()` n'est pas un quart de tour : c'est `-1` ou `0..=3`

`getRotationFromBlueprint` a **cinq `return -1`** — bloc non chargé, blueprint absent, offset primaire
invalide deux fois, exception — et sa vraie réponse est `(4 + worldRotation - structureRotation) % 4`
(`core/util/BuildingUtils.java:124-152`). Un `int` nu fait de « inconnu » et de « nord » le même nombre.
`Rotation::of` refuse le sentinelle par nom (`Refusal::RotationUnknown { value }`), et le test
`minus_one_is_unknown_and_not_north` le tient.

### 1.5 `canBeBuiltByBuilder` se demande à la hutte **du constructeur**

Java l'appelle sur `this` = le bâtiment à construire (`AbstractBuilding.java:459-463`), mais la seule
surcharge qui répond `true` est `BuildingBuilder.java:189-192` — donc sur la hutte **du constructeur**, et
la règle est « je monte d'un niveau au-dessus du mien ». Le port garde ce sens :
`Surface::can_be_built_by_builder(4)` est vrai depuis un constructeur de niveau 3, et faux partout ailleurs
(`AbstractBuilding.java:534-537` renvoie `false` par défaut).

### 1.6 `LOCKED` n'est pas « on ne peut plus changer le mode »

`BuildingHiringModeMessage.java:82-88` écrit n'importe quel mode sans test. Ce que `LOCKED` veut dire est
dans les deux lecteurs : un module d'habitation verrouillé **ne compte plus ses lits libres** dans le
plafond de population (`CitizenManager.java:440-448`) et il est **sauté** par la recherche de lit libre
(`RegisteredStructureManager.java:499-508`). Et Java écrit lui-même, dans
`WindowHireWorker.java:167-172`, « only homes can be locked, not workplaces ». D'où
`mode_takes_new_citizens(mode) = mode != Locked` et `lockable(kind) = la hutte porte un module
`Resident`` — pas un refus inventé « le mode est verrouillé ».

### 1.7 `isPendingConstruction` et `NO_WORK_ORDER = -1`

`BuildingConstants.java:16` : `NO_WORK_ORDER = -1`, pas `0`. Et Java garde l'ordre **sur le bâtiment**
(`AbstractBuilding.java:584-587`), alors qu'une colonie du port en tient une liste : la surface vérifie
donc la position **et** que l'ordre est vivant (`OrderState::is_live`), parce que Java a déjà retiré
l'ordre fini de sa map (`WorkManager.java:80-95`).

---

## 2. Décisions de portage

1. **Une seule enveloppe de refus.** Neuf variantes propres (kind inconnu, clé de module inconnue, hutte
   sans métier, hutte sans garde, pas un bloc unique, tag sans position, module sans métier, rotation
   inconnue), plus `Refusal::Building(colony_buildings::Refusal)` pour tout ce que l'autre module nomme
   déjà. `Refusal::name()` délègue au refus enveloppé : `building.module.refusal.not_on_this_hut` garde
   une seule orthographe (test `a_module_the_hut_lacks_refuses_by_the_other_modules_name`).
2. **`HiringMode` n'est pas redéclaré.** `crate::network::buildings::HiringMode` existe (il voyage dans un
   paquet) ; `buildings_api` le ré-exporte et ajoute les quatre clés de traduction, parce qu'une clé est une
   donnée de surface et jamais un octet de paquet.
3. **Les tags : liste vide ≠ refus.** Java répond `getOrDefault(tag, emptyList())` pour un tag inconnu et
   `@Nullable` pour le premier. Le port garde les deux : `all()` rend une tranche vide, `first()` refuse en
   nommant le tag. Un `BlockPos.ZERO` de remplacement aurait été indistinguable d'une vraie position.
4. **`Locations` est une carte que personne ne remplit encore** : le lecteur de blueprints du port ne lit
   pas le composé de tags de Structurize (`MANQUANT.md` M-6). La surface ne ment pas pour autant — une carte
   vide répond vide.
5. **Pas d'`unwrap` hors tests.** Les seuls `expect` sont dans `tests.rs`, sur des données construites par
   le test lui-même.

---

## 3. État de compilation — vérifié

```
ssh deb '/home/zaccou/bin/port-check buildings_api'
…
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 8957 filtered out
port-check: VERT — tu peux terminer.
```

**59 tests verts, 0 rouge.** Trois corrections ont été nécessaires, toutes les trois dans mon
dossier :

| Ce qui a échoué | Pourquoi | Correction |
| --- | --- | --- |
| `workers.rs:195` | `Result<bool, colony_buildings::Refusal>` rendu là où la signature dit `buildings_api::Refusal` | `.map_err(Refusal::from)` — l'enveloppe existe pour ça |
| `a_builder_learns_two_to_the_level_recipes_and_a_furnace_none` | **mon attente était fausse** : j'avais écrit qu'un forgeron porte un module `furnace`. Le four est celui du **cuisinier** et du boulanger (`baker_smelt`) — la table du port (`crate::building::behaviour::modules`, ligne du `Cook`) le dit, et `crate::colony_buildings::modules_of(Kind::Blacksmith)` ne contient pas `furnace` | le test demande maintenant le four au cuisinier ; le code, lui, refusait correctement |
| `a_data_module_declares_nothing_about_rain` | **mon attente était fausse** : `works_in_rain` passe par `work_module`, donc une liste de stock (qui n'est pas une ligne d'ouvrier) est `NoJob`, pas `Ok(None)`. Le `Ok(None)` est pour les **trois** lignes que Java déclare sans `WorkerBuildingModule` — les deux carrières et les courriers d'entrepôt | le test utilise `SimpleQuarry` (`works_in_rain = Ok(None)`) et vérifie en plus que `MinStock` est `NoJob` |

Les deux erreurs d'attente sont tranchées **contre la source**, pas en réécrivant l'attente pour qu'elle
passe : le commentaire de chaque test porte désormais la ligne qui prouve la bonne réponse.

**Ce que le vert ne couvre pas.** Le port des autres modules continue d'évoluer pendant que j'écris :
`port-check` a rendu du rouge tant que `src/colony_commands/` (deux erreurs : `module kind is private`,
`Members::to_text`) et `src/path_results/`, `src/advancements_api/`, `src/building_utils/` étaient cassés —
aucune de ces erreurs ne citait `src/buildings_api/`. Le vert ci-dessus est postérieur à leur correction.

**Un piège d'infrastructure, noté pour le prochain agent.** Pendant une heure, `port-check` a rendu
« 0 passed, 8957 filtered out » puis « VERT » sur le même code : le binaire de test vit dans
`target/debug/build/ported-minecolonies/<hash>/out/`, et il était servi **périmé** (construit pendant une
écriture concurrente de `src/lib.rs` par l'orchestrateur). Un `touch src/buildings_api/mod.rs` a forcé la
recompilation et les 59 tests sont apparus. **Si `port-check` dit VERT avec `0 passed`, ce n'est pas vert :
c'est un binaire périmé** — toucher un fichier du dossier et relancer.

**Ce que les 59 tests couvrent** : la table des 12 fichiers et leurs 1 457 lignes, la règle de nom, l'identité,
quatre quarts de tour et le sentinelle, le nom de schéma sur les 54 types, les plafonds par type, la
rotation, les tags (vide / refusé / remplacé / paires de plantation), les quatre modes d'embauche, `LOCKED`,
le métier et les compétences, la pluie au niveau max, `hasEnoughWorkers`, les sièges, la construction,
`can_assign_citizens`, `isInBuilding` avec sa marge d'un bloc, le niveau équivalent de la maison de garde,
`canBeBuiltByBuilder`, les ordres de travail (position, état, `NO_WORK_ORDER`), les modules de la table,
la clé de module sauvée, la production (recettes `2^niveau`, ×5, zéro, stock de plat), les deux marqueurs,
la garde, le plafond d'équipement et le rayon de claim.

---

## 4. Volume

| Fichier | Lignes |
| --- | ---: |
| `mod.rs` | 182 |
| `refusal.rs` | 143 |
| `identity.rs` | 96 |
| `schematic.rs` | 179 |
| `tags.rs` | 225 |
| `workers.rs` | 198 |
| `surface.rs` | 497 |
| `tests.rs` | 822 |
| **total** | **2 342**, dont **822 de tests** |

C'est **au-dessus des 600–900 visés** pour le code (≈1 520 lignes hors tests). La raison est mesurable :
la source est 1 457 lignes d'interfaces, chaque méthode publique porte sa ligne Java et son refus nommé, et
`surface.rs` répond à 24 méthodes de contrat. Si la cible de lignes primait, les candidates à la coupe sont
`Schematic::base_path` (utilitaire du port, pas un contrat — 20 lignes) et des blocs de documentation ; je ne
les ai pas coupés parce qu'ils expliquent des pièges réels (`-1`, `NO_WORK_ORDER`, « only homes can be
locked »).