# La carte des manques du port, mesurée

**321 paquets Java** dans `minecolonies-src/src/main/java/com/minecolonies/` (2 105 fichiers, 313 960 lignes) confrontés à **304 962 lignes de Rust au début de la mesure** (593 fichiers, 5 483 attributs `#[test]`) — et **314 099 lignes, 618 fichiers, 5 649 tests à la fin de la session** : d'autres agents écrivaient en parallèle, le dépôt a grossi de 9 137 lignes pendant la mesure. 320 paquets portent au moins une classe ; un n'a qu'un `package-info`.
**81 paquets absents** (30 110 lignes, 9,6 % du Java), 85 partiels, 154 couverts — verdicts obtenus par grep de symboles, jamais par ressemblance de nom de dossier ; **19 des 154 ne tiennent pas** quand on retire les références `Nom.java` (§1.4).
**Trois modules les plus coûteux à porter** (volume Java non couvert) : les modèles clients `core/client/model` (7 933 L), la couche entités de raid `api/core/entity/mobs/**` (≈5 366 L), et la famille de commandes `core/commands/{citizen,general,kill}commands` (2 535 L).

---

## 0. Méthode, et ce que valent ces chiffres

Tout est mesuré dans `/workspace/port-minecolonies` et `/workspace/minecolonies-src`. Les commandes sont citées
avec chaque chiffre. Deux mesures indépendantes par paquet, parce qu'une seule ment :

| Mesure | Commande | Ce qu'elle prouve |
|---|---|---|
| **S** (symbole) | `rg -o -w -F -f <(ls <pkg>/*.java \| xargs -n1 basename \| sed 's/\.java$//') src -g '*.rs' \| cut -d: -f2 \| sort -u \| grep -c .` | le nom de la classe apparaît **comme mot** dans un `.rs` |
| **C** (citation) | idem avec les noms complets `X.java` | le fichier Java est **cité** dans le Rust (en-tête, `source:`, test) |

⚠️ **Défaut mesuré de S, à lire avant tout le reste.** S compte aussi les occurrences où le nom n'apparaît
que dans une référence de fichier, du type `GlobalResearch.java:156` dans un en-tête. Mesuré sur tout
l'arbre :

```
noms uniques de classes : 2061
rg -o -w -F -f <(noms)              src -g '*.rs' | wc -l   → 23896  occurrences « symbole »
rg -o -F -f <(noms | sed 's/$/.java/') src -g '*.rs' | wc -l → 13896  dont simples références Nom.java
                                                              → 58,2 % de contamination
```

Autrement dit **S mesure surtout la documentation de couverture du port**, pas l'implémentation. C'est
pourquoi chaque verdict « couvert » est accompagné au §1.3 d'une preuve dont la nature est explicite
(`[code]` ou non). Les verdicts restent utiles : un paquet dont 0 % des classes sont nommées n'est ni
documenté ni porté. Ils ne disent pas « ça marche ».

Règle de verdict, appliquée mécaniquement :

- **couvert** : S ≥ 0,5 **et** C ≥ 0,6 ;
- **partiel** : S ≥ 0,3 **ou** C ≥ 0,3 ;
- **absent** : les deux en dessous de 0,3.

Le ou les modules Rust en face de chaque paquet ne sont pas devinés : c'est le **classement des répertoires
qui portent réellement les occurrences** (`rg -n … | cut -d: -f1 | sed -E 's|^(src/[^/]+/).*|\1|' | sort | uniq -c | sort -rn | head -2`).

Trois précautions de lecture, dont deux me désavantagent :

1. **Le port renomme.** `api/entity/citizen/happiness/IHappinessModifier.java` n'apparaît nulle part comme
   symbole, alors que `src/citizens/happiness/modifier.rs:4` l'implémente et le cite (`//! Java reference:
   api/entity/citizen/happiness/IHappinessModifier.java:10-48`). La colonne S sous-estime donc la couverture
   des paquets d'interfaces ; la colonne C la rattrape.
2. **Un symbole présent ne dit rien du comportement.** `JobBaker` trouvé en `src/render/models.rs:290` prouve
   qu'un identifiant de métier existe dans une table de modèles, pas que le boulanger cuit. Les paquets de
   **déclaration** (blocks, items, messages, advancements) atteignent « couvert » avec des tables ; c'est
   écrit dans la colonne preuve quand c'est le cas.
3. **Un paquet d'une seule classe ne peut citer qu'un symbole** : ces lignes portent ⁽¹⁾. La preuve y est
   mince par construction, pas par négligence.

Contrôle des « absents » au niveau **méthode**, pour ne pas condamner un paquet simplement renommé :

```
rg -n -w -E 'canAccessWareHouse|upgradeContainers|getUncolonyMessage|WalkToProxy|VisitorCitizen|
             VisitorColonyHandler|AttackingPlayer|MinecoloniesAPI|ModEnchants|IFactoryController|
             IResolverHandler|IRequestHandler|ITokenHandler|IProviderHandler|ITownHall|IWareHouse|
             IBuildingDeliveryman|CrafterJobView|DmanJobView|RotatingItemIcon' src -g '*.rs'
```

→ **0 résultat** sur les 19 symboles. Les paquets que ces symboles représentent (≈15, dont `ITownHall`,
`IWareHouse`, `VisitorCitizen`, `AttackingPlayer`, `ModEnchants`, `WalkToProxy`) sont donc absents **aussi au
niveau méthode**. Les 66 autres paquets absents ne sont mesurés qu'au niveau nom de classe : pour eux,
`à vérifier` au niveau méthode.

Mesures de volume :

```
find src/main/java/com/minecolonies -name '*.java' | wc -l                  → 2105
find src/main/java/com/minecolonies -name '*.java' | xargs cat | wc -l      → 313960
find src -name '*.rs' | wc -l                            → 593 (début) puis 618 (fin)
find src -name '*.rs' | xargs cat | wc -l                → 304962 (début) puis 314099 (fin)
rg -c '#\[test\]' src -g '*.rs' | awk -F: '{s+=$2} END{print s}'  → 5483 (début) puis 5649 (fin)
find src/main/java/com/minecolonies -type d | (au moins un .java) | wc -l    → 321
```

Les verdicts du §1 ont été calculés sur l'arbre du **début** de la session ; les 9 137 lignes ajoutées
ensuite par d'autres agents ne sont donc pas comptées, ce qui rend les verdicts plutôt **pessimistes**
(une classe portée après coup reste marquée « absente »).

⚠️ Le brief annonce **5 492 tests verts** ; ma mesure d'attributs `#[test]` en donne **5 483**. Écart de 9,
non expliqué — `à vérifier` (peut être des tests générés par macro, ou un décompte différent côté `cargo test`).

---

## 1. Le tableau des paquets

Colonnes : `S` = classes retrouvées comme symboles / total · `C` = fichiers Java cités / total ·
module = répertoire Rust qui porte les occurrences · verdict.

### 1.1 `api/` et `apiimp/` — 134 paquets, 75 462 lignes

| paquet | f | lignes | S | C | module(s) Rust | verdict |
|---|---:|---:|---|---|---|---|
| api | 2 | 352 | 1/2 | 0/2 | events | partiel |
| api/advancements | 3 | 227 | 1/3 | 1/3 | advancements | partiel |
| api/advancements/all_towers | 2 | 62 | 1/2 | 1/2 | advancements | partiel |
| api/advancements/army_population | 3 | 120 | 2/3 | 1/3 | advancements | partiel |
| api/advancements/building_add_recipe | 3 | 183 | 1/3 | 1/3 | advancements | partiel |
| api/advancements/citizen_bury | 2 | 60 | 1/2 | 1/2 | advancements | partiel |
| api/advancements/citizen_eat_food | 3 | 146 | 1/3 | 1/3 | advancements | partiel |
| api/advancements/citizen_resurrect | 2 | 60 | 1/2 | 1/2 | advancements | partiel |
| api/advancements/click_gui_button | 3 | 163 | 2/3 | 1/3 | network, ui_window_04 | partiel |
| api/advancements/colony_population | 3 | 116 | 1/3 | 1/3 | advancements | partiel |
| api/advancements/complete_build_request | 3 | 163 | 1/3 | 1/3 | advancements | partiel |
| api/advancements/create_build_request | 3 | 168 | 1/3 | 1/3 | advancements | partiel |
| api/advancements/deep_mine | 2 | 60 | 1/2 | 1/2 | advancements | partiel |
| api/advancements/max_fields | 2 | 60 | 1/2 | 1/2 | advancements | partiel |
| api/advancements/open_gui_window | 3 | 134 | 2/3 | 1/3 | network, network_messages | partiel |
| api/advancements/place_structure | 3 | 137 | 1/3 | 1/3 | advancements | partiel |
| api/advancements/place_supply | 3 | 77 | 1/3 | 1/3 | advancements | partiel |
| api/advancements/undertaker_totem | 2 | 59 | 1/2 | 1/2 | advancements | partiel |
| api/blocks | 12 | 1147 | 9/12 | 8/12 | blocks, client_model | **couvert** |
| api/blocks/decorative | 3 | 757 | 3/3 | 3/3 | blocks, placement | **couvert** |
| api/blocks/huts | 1 | 63 | 1/1 | 1/1 | client_model | **couvert**⁽¹⁾ |
| api/blocks/interfaces | 4 | 86 | 2/4 | 0/4 | game_events, blocks | partiel |
| api/blocks/types | 3 | 274 | 3/3 | 3/3 | tile_entities, blocks | **couvert** |
| api/client | 1 | 40 | 1/1 | 1/1 | game_events | **couvert**⁽¹⁾ |
| api/client/render/modeltype | 8 | 507 | 5/8 | 5/8 | render, client_model | **couvert** |
| api/client/render/modeltype/registry | 1 | 38 | 0/1 | 0/1 | — | **absent** |
| api/colony | 20 | 3446 | 15/20 | 12/20 | advancements, base | **couvert** |
| api/colony/buildingextensions | 1 | 150 | 1/1 | 0/1 | manager_05 | partiel |
| api/colony/buildingextensions/modules | 1 | 16 | 0/1 | 0/1 | — | **absent** |
| api/colony/buildingextensions/plantation | 1 | 440 | 1/1 | 1/1 | ai_work_09 | **couvert**⁽¹⁾ |
| api/colony/buildingextensions/registry | 1 | 208 | 1/1 | 1/1 | manager_02 | **couvert**⁽¹⁾ |
| api/colony/buildings | 12 | 1457 | 4/12 | 4/12 | ui, network | partiel |
| api/colony/buildings/modules | 25 | 1410 | 8/25 | 3/25 | colony_buildings, building | partiel |
| api/colony/buildings/modules/settings | 10 | 495 | 1/10 | 1/10 | ui_window_16 | **absent** |
| api/colony/buildings/modules/stat | 1 | 17 | 0/1 | 0/1 | — | **absent** |
| api/colony/buildings/registry | 3 | 451 | 2/3 | 2/3 | colony_buildings, ui_window_12 | **couvert** |
| api/colony/buildings/views | 2 | 315 | 1/2 | 1/2 | ui, ui_window_04 | partiel |
| api/colony/buildings/workerbuildings | 4 | 105 | 0/4 | 0/4 | — | **absent** |
| api/colony/colonyEvents | 7 | 261 | 4/7 | 4/7 | events, manager_05 | partiel |
| api/colony/colonyEvents/descriptions | 3 | 161 | 1/3 | 1/3 | manager_04 | partiel |
| api/colony/colonyEvents/registry | 2 | 179 | 1/2 | 1/2 | manager_05 | partiel |
| api/colony/connections | 7 | 534 | 7/7 | 7/7 | ui_window_14, manager_04 | **couvert** |
| api/colony/guardtype | 1 | 224 | 1/1 | 1/1 | manager_02, ui_window_01 | **couvert**⁽¹⁾ |
| api/colony/guardtype/registry | 3 | 59 | 2/3 | 2/3 | manager_02 | **couvert** |
| api/colony/interactionhandling | 6 | 508 | 4/6 | 4/6 | ui_window_05, manager_03 | **couvert** |
| api/colony/interactionhandling/registry | 2 | 113 | 0/2 | 0/2 | — | **absent** |
| api/colony/jobs | 5 | 536 | 2/5 | 2/5 | jobs, citizens | partiel |
| api/colony/jobs/registry | 3 | 220 | 2/3 | 1/3 | jobs | partiel |
| api/colony/managers/interfaces | 17 | 1909 | 6/17 | 4/17 | manager_03, research | partiel |
| api/colony/managers/interfaces/views | 1 | 37 | 0/1 | 0/1 | — | **absent** |
| api/colony/modules | 2 | 267 | 0/2 | 0/2 | — | **absent** |
| api/colony/permissions | 7 | 673 | 4/7 | 3/7 | colony, network | partiel |
| api/colony/requestsystem | 1 | 370 | 1/1 | 0/1 | network | partiel |
| api/colony/requestsystem/data | 13 | 224 | 3/13 | 2/13 | colony_requests | **absent** |
| api/colony/requestsystem/factory | 4 | 381 | 0/4 | 0/4 | — | **absent** |
| api/colony/requestsystem/factory/standard | 2 | 177 | 0/2 | 0/2 | — | **absent** |
| api/colony/requestsystem/location | 3 | 101 | 1/3 | 1/3 | base | partiel |
| api/colony/requestsystem/management | 5 | 405 | 0/5 | 0/5 | — | **absent** |
| api/colony/requestsystem/management/update | 1 | 10 | 0/1 | 0/1 | — | **absent** |
| api/colony/requestsystem/manager | 3 | 297 | 1/3 | 1/3 | manager_08 | partiel |
| api/colony/requestsystem/request | 4 | 594 | 2/4 | 1/4 | network, inventory | partiel |
| api/colony/requestsystem/requestable | 13 | 2215 | 11/13 | 4/13 | items, inventory | partiel |
| api/colony/requestsystem/requestable/crafting | 3 | 363 | 3/3 | 2/3 | colony_requests | **couvert** |
| api/colony/requestsystem/requestable/deliveryman | 4 | 508 | 4/4 | 4/4 | ai_build, colony_requests | **couvert** |
| api/colony/requestsystem/requester | 2 | 65 | 1/2 | 1/2 | requests | partiel |
| api/colony/requestsystem/resolver | 4 | 202 | 1/4 | 1/4 | requests | **absent** |
| api/colony/requestsystem/resolver/player | 1 | 9 | 0/1 | 0/1 | — | **absent** |
| api/colony/requestsystem/resolver/retrying | 1 | 57 | 0/1 | 0/1 | — | **absent** |
| api/colony/requestsystem/token | 7 | 328 | 4/7 | 4/7 | colony_requests, manager_07 | partiel |
| api/colony/workorders | 6 | 624 | 5/6 | 3/6 | network, ui_window_03 | partiel |
| api/compatibility | 5 | 1603 | 4/5 | 2/5 | jobs, data_listeners | partiel |
| api/compatibility/candb | 2 | 113 | 0/2 | 0/2 | — | **absent** |
| api/compatibility/dynamictrees | 2 | 374 | 0/2 | 0/2 | — | **absent** |
| api/compatibility/newstruct | 1 | 176 | 1/1 | 1/1 | structures | **couvert**⁽¹⁾ |
| api/compatibility/resourcefulbees | 2 | 61 | 0/2 | 0/2 | — | **absent** |
| api/compatibility/tinkers | 4 | 396 | 1/4 | 0/4 | ai_work_07 | **absent** |
| api/configuration | 5 | 427 | 2/5 | 1/5 | base, founding | partiel |
| api/crafting | 20 | 3352 | 13/20 | 10/20 | crafting, recipes_content | partiel |
| api/crafting/registry | 3 | 152 | 3/3 | 2/3 | crafting | **couvert** |
| api/creativetab | 1 | 199 | 1/1 | 1/1 | items | **couvert**⁽¹⁾ |
| api/enchants | 1 | 25 | 0/1 | 0/1 | — | **absent** |
| api/entity | 2 | 440 | 1/2 | 0/2 | generation | partiel |
| api/entity/ai | 5 | 92 | 2/5 | 2/5 | ui_window_14, citizens | partiel |
| api/entity/ai/combat | 1 | 39 | 1/1 | 1/1 | entity_ai | **couvert**⁽¹⁾ |
| api/entity/ai/combat/threat | 3 | 390 | 0/3 | 0/3 | — | **absent** |
| api/entity/ai/statemachine | 3 | 174 | 3/3 | 2/3 | ai_work_11, ai_gather | **couvert** |
| api/entity/ai/statemachine/basestatemachine | 4 | 598 | 2/4 | 2/4 | ai | partiel |
| api/entity/ai/statemachine/states | 7 | 804 | 6/7 | 5/7 | ai_work_10, entity_ai | **couvert** |
| api/entity/ai/statemachine/tickratestatemachine | 9 | 494 | 5/9 | 5/9 | ai | partiel |
| api/entity/ai/statemachine/transitions | 3 | 73 | 0/3 | 0/3 | — | **absent** |
| api/entity/ai/workers/util | 3 | 213 | 3/3 | 2/3 | blocks, ai_build | **couvert** |
| api/entity/citizen | 4 | 1229 | 4/4 | 3/4 | jobs, network | **couvert** |
| api/entity/citizen/citizenhandlers | 10 | 677 | 1/10 | 0/10 | citizens | **absent** |
| api/entity/citizen/happiness | 10 | 782 | 9/10 | 8/10 | citizens | **couvert** |
| api/entity/mobs | 10 | 1280 | 1/10 | 0/10 | items | **absent** |
| api/entity/mobs/amazons | 6 | 173 | 0/6 | 0/6 | — | **absent** |
| api/entity/mobs/barbarians | 6 | 142 | 1/6 | 0/6 | items | **absent** |
| api/entity/mobs/drownedpirate | 2 | 232 | 1/2 | 0/2 | entity_pathfinding | partiel |
| api/entity/mobs/egyptians | 6 | 164 | 0/6 | 0/6 | — | **absent** |
| api/entity/mobs/pirates | 6 | 208 | 1/6 | 0/6 | render | **absent** |
| api/entity/mobs/registry | 1 | 106 | 0/1 | 0/1 | — | **absent** |
| api/entity/mobs/vikings | 6 | 215 | 1/6 | 1/6 | render | **absent** |
| api/entity/other | 2 | 791 | 1/2 | 0/2 | game_events | partiel |
| api/entity/pathfinding | 5 | 164 | 1/5 | 0/5 | entity_pathfinding | **absent** |
| api/entity/pathfinding/proxy | 1 | 103 | 0/1 | 0/1 | — | **absent** |
| api/entity/pathfinding/registry | 1 | 21 | 0/1 | 0/1 | — | **absent** |
| api/equipment | 1 | 325 | 1/1 | 1/1 | jobs, util | **couvert**⁽¹⁾ |
| api/equipment/registry | 1 | 228 | 1/1 | 0/1 | util | partiel |
| api/eventbus | 3 | 104 | 3/3 | 2/3 | events | **couvert** |
| api/eventbus/events | 4 | 114 | 4/4 | 3/4 | events | **couvert** |
| api/eventbus/events/colony | 8 | 232 | 8/8 | 1/8 | events | partiel |
| api/eventbus/events/colony/buildings | 4 | 111 | 4/4 | 1/4 | events | partiel |
| api/eventbus/events/colony/citizens | 6 | 349 | 6/6 | 4/6 | events | **couvert** |
| api/eventbus/events/colony/permissions | 2 | 146 | 2/2 | 1/2 | events | partiel |
| api/inventory | 2 | 718 | 1/2 | 1/2 | inventory, entity | partiel |
| api/inventory/api | 2 | 393 | 1/2 | 0/2 | util | partiel |
| api/inventory/container | 8 | 2249 | 8/8 | 8/8 | client_gui, ui_window_08 | **couvert** |
| api/items | 10 | 688 | 5/10 | 5/10 | items, ai_work_10 | partiel |
| api/loot | 4 | 327 | 3/4 | 0/4 | game_events | partiel |
| api/network | 2 | 94 | 2/2 | 1/2 | channel, network_messages | partiel |
| api/quests | 17 | 967 | 10/17 | 9/17 | ui_window_14, manager_09 | partiel |
| api/quests/registries | 1 | 210 | 1/1 | 1/1 | quests | **couvert**⁽¹⁾ |
| api/research | 16 | 2219 | 9/15 | 6/15 | research, colony_buildings | partiel |
| api/research/costs | 3 | 292 | 3/3 | 3/3 | research | **couvert** |
| api/research/factories | 4 | 229 | 0/3 | 0/3 | — | **absent** |
| api/research/requirements | 3 | 408 | 2/3 | 2/3 | research | **couvert** |
| api/research/util | 2 | 220 | 2/2 | 2/2 | research, citizens | **couvert** |
| api/sounds | 7 | 429 | 2/7 | 3/7 | manager_01 | partiel |
| api/tileentities | 11 | 1091 | 9/11 | 9/11 | tile_entities | **couvert** |
| api/util | 35 | 11114 | 21/35 | 14/35 | ai_work_11, base | partiel |
| api/util/constant | 22 | 4936 | 19/22 | 19/22 | jobs, entity_ai | **couvert** |
| api/util/constant/translation | 8 | 439 | 5/8 | 4/8 | ui_window_13 | partiel |
| apiimp | 2 | 422 | 0/2 | 0/2 | — | **absent** |
| apiimp/initializer | 24 | 3546 | 18/24 | 16/24 | items, render | **couvert** |

Un paquet n'a qu'un `package-info.java` et compte pour 12 lignes sans classe : `core/compatibility/journeymap`
(marqué n/a). `api/research` a 16 fichiers pour 15 classes.

### 1.2 `core/` — 187 paquets, 238 498 lignes

| paquet | f | lignes | S | C | module(s) Rust | verdict |
|---|---:|---:|---|---|---|---|
| core | 2 | 337 | 2/2 | 2/2 | placement, widgets | **couvert** |
| core/blocks | 11 | 2357 | 11/11 | 11/11 | blocks, client_model | **couvert** |
| core/blocks/decorative | 4 | 465 | 4/4 | 4/4 | blocks, client_model | **couvert** |
| core/blocks/huts | 55 | 2072 | 55/55 | 55/55 | blocks, building | **couvert** (déclaration) |
| core/blocks/schematic | 1 | 42 | 1/1 | 1/1 | blocks, placement | **couvert** |
| core/client/gui | 34 | 8222 | 34/34 | 34/34 | ui_window_04, ui_window_01 | **couvert** |
| core/client/gui/blockui | 1 | 113 | 0/1 | 0/1 | — | **absent** |
| core/client/gui/citizen | 7 | 1144 | 7/7 | 7/7 | client_gui, citizens | **couvert** |
| core/client/gui/containers | 8 | 1614 | 8/8 | 8/8 | ui_window_09, ui_window_08 | **couvert** |
| core/client/gui/huts | 4 | 390 | 4/4 | 4/4 | ui, ui_window_10 | **couvert** |
| core/client/gui/map | 5 | 1207 | 5/5 | 5/5 | ui_window_11, client_gui | **couvert** |
| core/client/gui/modules | 4 | 634 | 4/4 | 2/4 | ui_window_05, ui_window_06 | partiel |
| core/client/gui/modules/building | 24 | 5005 | 23/24 | 21/24 | client_gui, ui_window_12 | **couvert** |
| core/client/gui/questlog | 6 | 505 | 6/6 | 6/6 | ui_window_13, ui_window_14 | **couvert** |
| core/client/gui/townhall | 14 | 2888 | 14/14 | 14/14 | ui_window_15, ui_window_16 | **couvert** |
| core/client/model | 86 | 7933 | 16/85 | 16/85 | render | **absent** |
| core/client/model/raiders | 9 | 1235 | 0/9 | 0/9 | — | **absent** |
| core/client/particles | 1 | 114 | 1/1 | 0/1 | network | partiel |
| core/client/render | 16 | 1884 | 14/16 | 14/16 | render | **couvert** |
| core/client/render/mobs | 1 | 43 | 1/1 | 1/1 | render | **couvert** |
| core/client/render/mobs/amazon | 5 | 144 | 4/4 | 4/4 | render | **couvert** |
| core/client/render/mobs/barbarians | 4 | 108 | 2/3 | 2/3 | render | **couvert** |
| core/client/render/mobs/drownedpirates | 4 | 168 | 3/4 | 3/4 | render | **couvert** |
| core/client/render/mobs/egyptians | 5 | 138 | 3/4 | 3/4 | render | **couvert** |
| core/client/render/mobs/norsemen | 5 | 155 | 3/4 | 3/4 | render | **couvert** |
| core/client/render/mobs/pirates | 5 | 183 | 3/4 | 3/4 | render | **couvert** |
| core/client/render/modeltype/registry | 1 | 30 | 0/1 | 0/1 | — | **absent** |
| core/client/render/projectile | 2 | 98 | 2/2 | 2/2 | render | **couvert** |
| core/client/render/worldevent | 11 | 1757 | 11/11 | 8/11 | render, manager_01 | **couvert** |
| core/client/render/worldevent/highlightmanager | 3 | 212 | 2/3 | 1/3 | manager_01 | partiel |
| core/colony | 15 | 8635 | 10/14 | 10/14 | manager, founding | **couvert** |
| core/colony/buildingextensions | 3 | 626 | 3/3 | 3/3 | manager_02 | **couvert** |
| core/colony/buildingextensions/modules | 1 | 31 | 1/1 | 1/1 | manager_02 | **couvert**⁽¹⁾ |
| core/colony/buildingextensions/registry | 1 | 111 | 1/1 | 1/1 | manager_02 | **couvert**⁽¹⁾ |
| core/colony/buildings | 8 | 4472 | 7/7 | 4/7 | building, colony_buildings | partiel |
| core/colony/buildings/modules | 41 | 7061 | 41/41 | 26/41 | building, colony_buildings | **couvert** |
| core/colony/buildings/modules/expedition | 1 | 402 | 0/1 | 0/1 | — | **absent** |
| core/colony/buildings/modules/settings | 15 | 2221 | 6/15 | 3/15 | ui_window_16 | partiel |
| core/colony/buildings/moduleviews | 35 | 3022 | 27/35 | 15/35 | ui_window_12, ui_window_16 | partiel |
| core/colony/buildings/registry | 3 | 126 | 2/2 | 2/2 | manager_02 | **couvert** |
| core/colony/buildings/utils | 3 | 316 | 1/2 | 1/2 | ui_window_11 | partiel |
| core/colony/buildings/views | 5 | 974 | 3/4 | 3/4 | ui, ui_window_04 | **couvert** |
| core/colony/buildings/workerbuildings | 50 | 9670 | 48/49 | 45/49 | jobs, building | **couvert** |
| core/colony/buildings/workerbuildings/plantation | 1 | 181 | 1/1 | 1/1 | jobs | **couvert**⁽¹⁾ |
| core/colony/buildings/workerbuildings/plantation/modules/generic | 5 | 1035 | 5/5 | 5/5 | ai_work_09 | **couvert** |
| core/colony/buildings/workerbuildings/plantation/modules/specific | 13 | 977 | 0/13 | 0/13 | — | **absent** |
| core/colony/crafting | 11 | 3025 | 8/11 | 7/11 | crafting, compatibility | **couvert** |
| core/colony/eventhooks | 1 | 86 | 1/1 | 1/1 | manager_04 | **couvert**⁽¹⁾ |
| core/colony/eventhooks/buildingEvents | 5 | 433 | 1/5 | 1/5 | manager_04 | **absent** |
| core/colony/eventhooks/citizenEvents | 6 | 561 | 5/6 | 5/6 | manager_04 | **couvert** |
| core/colony/events/raid | 4 | 2519 | 4/4 | 3/4 | manager_03, events | **couvert** |
| core/colony/events/raid/amazonevent | 1 | 173 | 0/1 | 0/1 | — | **absent** |
| core/colony/events/raid/barbarianEvent | 2 | 263 | 0/2 | 0/2 | — | **absent** |
| core/colony/events/raid/egyptianevent | 1 | 181 | 0/1 | 0/1 | — | **absent** |
| core/colony/events/raid/norsemenevent | 2 | 255 | 1/2 | 1/2 | manager_03 | partiel |
| core/colony/events/raid/pirateEvent | 5 | 986 | 2/5 | 1/5 | util, manager_03 | partiel |
| core/colony/interactionhandling | 8 | 1371 | 8/8 | 4/8 | manager_03, ui_window_05 | partiel |
| core/colony/interactionhandling/registry | 3 | 66 | 1/2 | 1/2 | manager_03 | partiel |
| core/colony/jobs | 49 | 4532 | 48/48 | 46/48 | render, jobs | **couvert** |
| core/colony/jobs/guard | 6 | 464 | 6/6 | 6/6 | jobs, entity_ai | **couvert** |
| core/colony/jobs/registry | 2 | 97 | 1/1 | 1/1 | manager_03 | **couvert**⁽¹⁾ |
| core/colony/jobs/views | 3 | 211 | 0/3 | 0/3 | — | **absent** |
| core/colony/managers | 15 | 5520 | 14/14 | 14/14 | manager_05, manager_04 | **couvert** |
| core/colony/managers/views | 1 | 164 | 0/1 | 0/1 | — | **absent** |
| core/colony/permissions | 3 | 2097 | 3/3 | 2/3 | persistence, ui_window_15 | **couvert** |
| core/colony/pvp | 1 | 154 | 0/1 | 0/1 | — | **absent** |
| core/colony/requestable | 1 | 164 | 1/1 | 0/1 | ai_work_04 | partiel |
| core/colony/requestsystem/data | 9 | 1754 | 4/9 | 4/9 | colony_requests, manager_07 | partiel |
| core/colony/requestsystem/init | 2 | 132 | 0/2 | 0/2 | — | **absent** |
| core/colony/requestsystem/locations | 2 | 506 | 2/2 | 2/2 | base | **couvert** |
| core/colony/requestsystem/management | 1 | 43 | 0/1 | 0/1 | — | **absent** |
| core/colony/requestsystem/management/handlers | 5 | 1311 | 5/5 | 4/5 | colony_requests, manager_08 | **couvert** |
| core/colony/requestsystem/management/handlers/update | 1 | 20 | 0/1 | 0/1 | — | **absent** |
| core/colony/requestsystem/management/handlers/update/implementation | 4 | 109 | 4/4 | 4/4 | manager_07 | **couvert** |
| core/colony/requestsystem/management/manager | 2 | 830 | 2/2 | 2/2 | manager_07, manager_08 | **couvert** |
| core/colony/requestsystem/management/manager/wrapped | 3 | 356 | 3/3 | 3/3 | manager_08 | **couvert** |
| core/colony/requestsystem/requesters | 2 | 145 | 0/2 | 0/2 | — | **absent** |
| core/colony/requestsystem/requesters/factories | 1 | 79 | 0/1 | 0/1 | — | **absent** |
| core/colony/requestsystem/requests | 3 | 2674 | 3/3 | 2/3 | manager_08, colony_requests | **couvert** |
| core/colony/requestsystem/resolvers | 13 | 1790 | 7/13 | 6/13 | colony_requests, requests | partiel |
| core/colony/requestsystem/resolvers/core | 5 | 1167 | 4/5 | 4/5 | requests, colony_requests | **couvert** |
| core/colony/requestsystem/resolvers/factory | 12 | 1223 | 0/12 | 0/12 | — | **absent** |
| core/colony/workorders | 7 | 2129 | 6/6 | 3/6 | colony, manager_08 | partiel |
| core/colony/workorders/view | 5 | 493 | 0/5 | 0/5 | — | **absent** |
| core/commands | 5 | 343 | 3/5 | 3/5 | commands | **couvert** |
| core/commands/arguments | 4 | 608 | 2/4 | 2/4 | commands | partiel |
| core/commands/citizencommands | 10 | 1079 | 1/10 | 1/10 | events | **absent** |
| core/commands/colonycommands | 22 | 1997 | 10/22 | 7/22 | commands, wiring.rs | partiel |
| core/commands/colonycommands/requestsystem | 2 | 93 | 0/2 | 0/2 | — | **absent** |
| core/commands/commandTypes | 3 | 211 | 2/3 | 2/3 | commands | **couvert** |
| core/commands/generalcommands | 9 | 1050 | 0/9 | 0/9 | — | **absent** |
| core/commands/killcommands | 7 | 313 | 0/7 | 0/7 | — | **absent** |
| core/compatibility | 1 | 619 | 1/1 | 1/1 | compatibility | **couvert**⁽¹⁾ |
| core/compatibility/jei | 12 | 1863 | 9/11 | 9/11 | compatibility | **couvert** |
| core/compatibility/jei/transfer | 7 | 661 | 0/7 | 0/7 | — | **absent** |
| core/compatibility/journeymap | 1 | 12 | — | — | — | n/a (package-info seul) |
| core/compatibility/journeymap/v5 | 6 | 1271 | 6/6 | 6/6 | compatibility | **couvert** |
| core/compatibility/journeymap/v6 | 6 | 1269 | 6/6 | 6/6 | compatibility | **couvert** |
| core/datalistener | 9 | 2156 | 9/9 | 9/9 | data_listeners | **couvert** |
| core/datalistener/model | 1 | 75 | 1/1 | 1/1 | citizens | **couvert**⁽¹⁾ |
| core/debug | 1 | 70 | 1/1 | 1/1 | manager_09 | **couvert**⁽¹⁾ |
| core/debug/command | 1 | 82 | 1/1 | 1/1 | manager_09 | **couvert**⁽¹⁾ |
| core/debug/gui | 1 | 62 | 1/1 | 0/1 | client_gui | partiel |
| core/debug/messages | 4 | 283 | 4/4 | 4/4 | manager_09, channel | **couvert** |
| core/enchants | 1 | 41 | 0/1 | 0/1 | — | **absent** |
| core/entity/ai | 1 | 17 | 1/1 | 1/1 | entity_ai | **couvert**⁽¹⁾ |
| core/entity/ai/cavalry | 2 | 508 | 2/2 | 2/2 | entity_ai | **couvert** |
| core/entity/ai/combat | 3 | 609 | 3/3 | 3/3 | entity_ai | **couvert** |
| core/entity/ai/minimal | 11 | 3376 | 10/11 | 10/11 | entity_ai, citizens | **couvert** |
| core/entity/ai/visitor | 1 | 275 | 1/1 | 1/1 | entity_ai | **couvert**⁽¹⁾ |
| core/entity/ai/workers | 8 | 5139 | 8/8 | 7/8 | ai, jobs | **couvert** |
| core/entity/ai/workers/builder | 1 | 340 | 1/1 | 1/1 | ai, jobs | **couvert**⁽¹⁾ |
| core/entity/ai/workers/crafting | 17 | 3959 | 17/17 | 17/17 | ai_work_02, ai_work_04 | **couvert** |
| core/entity/ai/workers/education | 4 | 791 | 4/4 | 4/4 | ai_work_06 | **couvert** |
| core/entity/ai/workers/guard | 10 | 3162 | 10/10 | 10/10 | entity_ai, jobs | **couvert** |
| core/entity/ai/workers/guard/training | 3 | 751 | 3/3 | 3/3 | entity_ai, jobs | **couvert** |
| core/entity/ai/workers/production | 4 | 3771 | 4/4 | 4/4 | ai_gather, ai_work_07 | **couvert** |
| core/entity/ai/workers/production/agriculture | 6 | 3592 | 6/6 | 6/6 | ai_work_08, jobs | **couvert** |
| core/entity/ai/workers/production/herders | 7 | 2279 | 7/7 | 7/7 | ai_work_10, ai_work_09 | **couvert** |
| core/entity/ai/workers/service | 5 | 2703 | 5/5 | 5/5 | ai_work_12, ai_work_11 | **couvert** |
| core/entity/ai/workers/util | 10 | 3293 | 7/10 | 7/10 | research, ai_work_12 | **couvert** |
| core/entity/citizen | 2 | 2125 | 1/2 | 1/2 | citizens, entity | partiel |
| core/entity/citizen/citizenhandlers | 11 | 2178 | 8/10 | 7/10 | citizens, jobs | **couvert** |
| core/entity/mobs | 5 | 1072 | 1/4 | 1/4 | ui_window_17 | **absent** |
| core/entity/mobs/aitasks | 6 | 672 | 0/5 | 0/5 | — | **absent** |
| core/entity/mobs/camp/amazons | 3 | 91 | 0/3 | 0/3 | — | **absent** |
| core/entity/mobs/camp/barbarians | 4 | 89 | 0/3 | 0/3 | — | **absent** |
| core/entity/mobs/camp/drownedpirates | 3 | 117 | 0/3 | 0/3 | — | **absent** |
| core/entity/mobs/camp/egyptians | 4 | 92 | 0/3 | 0/3 | — | **absent** |
| core/entity/mobs/camp/norsemen | 4 | 91 | 0/3 | 0/3 | — | **absent** |
| core/entity/mobs/camp/pirates | 4 | 90 | 0/3 | 0/3 | — | **absent** |
| core/entity/mobs/registry | 1 | 173 | 0/1 | 0/1 | — | **absent** |
| core/entity/mobs/raider/amazons | 3 | 91 | 0/3 | 0/3 | — | **absent** |
| core/entity/mobs/raider/barbarians | 4 | 90 | 0/3 | 0/3 | — | **absent** |
| core/entity/mobs/raider/drownedpirates | 3 | 117 | 0/3 | 0/3 | — | **absent** |
| core/entity/mobs/raider/egyptians | 4 | 91 | 0/3 | 0/3 | — | **absent** |
| core/entity/mobs/raider/norsemen | 4 | 113 | 0/3 | 0/3 | — | **absent** |
| core/entity/mobs/raider/pirates | 4 | 89 | 0/3 | 0/3 | — | **absent** |
| core/entity/other | 7 | 1568 | 3/7 | 2/7 | ai_work_06, entity_ai | partiel |
| core/entity/other/cavalry | 1 | 1182 | 1/1 | 1/1 | ai_work_10 | **couvert**⁽¹⁾ |
| core/entity/pathfinding | 8 | 1864 | 8/8 | 7/8 | pathfinding, entity_pathfinding | **couvert** |
| core/entity/pathfinding/navigation | 5 | 2836 | 3/5 | 2/5 | entity_ai, entity_pathfinding | partiel |
| core/entity/pathfinding/pathjobs | 17 | 3907 | 15/17 | 13/17 | entity_pathfinding, pathfinding | **couvert** |
| core/entity/pathfinding/pathresults | 3 | 422 | 1/3 | 1/3 | entity_pathfinding | partiel |
| core/entity/pathfinding/proxy | 3 | 679 | 0/3 | 0/3 | — | **absent** |
| core/entity/pathfinding/registry | 1 | 38 | 0/1 | 0/1 | — | **absent** |
| core/entity/pathfinding/world | 2 | 497 | 2/2 | 0/2 | entity_pathfinding | partiel |
| core/entity/visitor | 2 | 701 | 0/2 | 0/2 | — | **absent** |
| core/event | 11 | 2779 | 10/10 | 10/10 | game_events | **couvert** |
| core/event/capabilityproviders | 3 | 172 | 3/3 | 3/3 | game_events | **couvert** |
| core/generation | 9 | 1091 | 7/9 | 7/9 | generation | **couvert** |
| core/generation/defaults | 19 | 6180 | 19/19 | 13/19 | generation | **couvert** |
| core/generation/defaults/workers | 21 | 2601 | 21/21 | 10/21 | game_events, generation | partiel |
| core/items | 52 | 6108 | 44/51 | 35/51 | items | **couvert** |
| core/loot | 1 | 84 | 0/1 | 0/1 | — | **absent** |
| core/network | 2 | 582 | 2/2 | 2/2 | channel | **couvert** |
| core/network/messages | 1 | 724 | 1/1 | 1/1 | network, network_messages | **couvert** |
| core/network/messages/client | 25 | 2323 | 25/25 | 25/25 | network, network_messages | **couvert** |
| core/network/messages/client/colony | 17 | 1710 | 17/17 | 17/17 | network | **couvert** |
| core/network/messages/server | 20 | 2287 | 20/20 | 20/20 | network, network_messages | **couvert** |
| core/network/messages/server/colony | 18 | 1566 | 18/18 | 18/18 | network | **couvert** |
| core/network/messages/server/colony/building | 21 | 1776 | 21/21 | 21/21 | network | **couvert** |
| core/network/messages/server/colony/building/builder | 1 | 60 | 1/1 | 1/1 | network | **couvert**⁽¹⁾ |
| core/network/messages/server/colony/building/enchanter | 1 | 76 | 1/1 | 1/1 | network | **couvert**⁽¹⁾ |
| core/network/messages/server/colony/building/fields | 5 | 414 | 5/5 | 5/5 | network, ui_window_09 | **couvert** |
| core/network/messages/server/colony/building/guard | 1 | 93 | 1/1 | 1/1 | ui_window_12 | **couvert**⁽¹⁾ |
| core/network/messages/server/colony/building/home | 1 | 132 | 1/1 | 1/1 | ui_window_01 | **couvert**⁽¹⁾ |
| core/network/messages/server/colony/building/miner | 2 | 112 | 2/2 | 2/2 | ui_window_12, network | **couvert** |
| core/network/messages/server/colony/building/postbox | 1 | 81 | 1/1 | 1/1 | ui_window_05 | **couvert**⁽¹⁾ |
| core/network/messages/server/colony/building/university | 1 | 98 | 1/1 | 1/1 | ui_window_06 | **couvert**⁽¹⁾ |
| core/network/messages/server/colony/building/warehouse | 2 | 126 | 2/2 | 2/2 | network_messages, network | **couvert** |
| core/network/messages/server/colony/building/worker | 5 | 537 | 5/5 | 5/5 | ui_window_12, ui_window_08 | **couvert** |
| core/network/messages/server/colony/citizen | 5 | 509 | 5/5 | 5/5 | network, network_messages | **couvert** |
| core/network/messages/splitting | 1 | 155 | 1/1 | 1/1 | channel | **couvert**⁽¹⁾ |
| core/placementhandlers | 21 | 2148 | 21/21 | 20/21 | placement | **couvert** |
| core/placementhandlers/main | 2 | 465 | 2/2 | 2/2 | placement | **couvert** |
| core/quests | 4 | 884 | 4/4 | 4/4 | quests | **couvert** |
| core/quests/objectives | 12 | 1512 | 10/12 | 9/12 | quests | **couvert** |
| core/quests/rewards | 8 | 507 | 8/8 | 8/8 | quests | **couvert** |
| core/quests/sideeffects | 3 | 141 | 3/3 | 3/3 | quests | **couvert** |
| core/quests/triggers | 8 | 419 | 8/8 | 8/8 | quests | **couvert** |
| core/recipes | 4 | 432 | 4/4 | 4/4 | crafting | **couvert** |
| core/research | 11 | 2234 | 11/11 | 11/11 | research | **couvert** |
| core/structures | 2 | 240 | 2/2 | 2/2 | worldgen | **couvert** |
| core/tileentities | 14 | 4098 | 14/14 | 14/14 | tile_entities | **couvert** |
| core/util | 22 | 3747 | 21/21 | 18/21 | util | **couvert** |
| core/util/citizenutils | 1 | 357 | 1/1 | 1/1 | util | **couvert**⁽¹⁾ |

### 1.3 Preuves : deux symboles par paquet « couvert » (mesurés)

Chaque cellule donne un symbole Java et la **première ligne mesurée** dans le Rust
(`rg -n -w -F "<Symbole>" src -g '*.rs' | head -1`). `[code]` signifie que la ligne est un item Rust
(`struct`, `enum`, `const`, `use`, champ de table) et non un commentaire — mesuré séparément en filtrant
les lignes qui commencent par `//`, `///`, `//!` ou `*`. **Sans `[code]`, la ligne est l'en-tête du fichier
Rust qui nomme le Java porté** : c'est la déclaration de couverture du port lui-même, pas une preuve
d'exécution. Les paquets de déclaration de 1 à 3 fichiers ne figurent pas ici : leur preuve est la ligne
du tableau du §1 (S et C au maximum), et ils portent la mention « (déclaration) ».

| paquet | symboles retrouvés |
|---|---|
| api/blocks | `AbstractBlockBarrel` → `src/blocks/decoration.rs:80` [code] · `AbstractBlockHut` → `src/colony_world/guard.rs:113` [code] |
| api/blocks/decorative | `AbstractBlockGate` → `src/client_model/table.rs:1400` [code] · `AbstractBlockMinecoloniesConstructionTape` → `src/blocks/chantier.rs:34` [code] |
| api/blocks/types | `BarrelType` → `src/blocks/decoration.rs:435` [code] · `RackType` → `src/ui_window_10/rack.rs:477` [code] |
| api/colony | `ColonyState` → `src/advancements/state.rs:163` [code, `pub struct`] · `ColonyView` → `src/network/views.rs:127` [code, `pub struct`] |
| api/colony/buildings/registry | `BuildingEntry` → `src/persistence/format.rs:450` [code] · `ModBuildingsInitializer` → `src/building/kind.rs:165` [code] |
| api/colony/connections | `ColonyConnection` → `src/manager_04/connections.rs:204` · `DiplomacyStatus` → `src/ui_window_14/alliance.rs:818` [code] |
| api/colony/guardtype/registry | `GuardType` → `src/manager_02/mod.rs:85` [code, `pub use`] · `GUARDS` → `src/manager_02/mod.rs:85` [code] |
| api/colony/interactionhandling | `ChatPriority` → `src/ui_window_05/interaction.rs:70` [code, `pub enum`] · `AbstractInteractionResponseHandler` → `src/manager_03/interaction.rs:7` |
| api/colony/requestsystem/requestable/crafting | `AbstractCrafting` → `src/colony_requests/chain.rs:61` · `IStackBasedTask` → `src/ui_window_06/request.rs:104` [code] |
| api/colony/requestsystem/requestable/deliveryman | `AbstractDeliverymanRequestable` → `src/requests/request.rs:7` · `Delivery` → `src/events/mod.rs:64` [code] |
| api/crafting/registry | `ClassicRecipe` → `src/crafting/kinds.rs:511` [code] · `ModCraftingTypes` → `src/ui_window_08/brewing.rs:59` |
| api/entity/ai/statemachine | `IState` → `src/citizens/state.rs:304` · `AIWorkerState` → `src/ai_work_12/state.rs:107` [code] |
| api/entity/ai/statemachine/states | `CitizenAIState` → `src/citizens/state.rs:420` [code] · `AIWorkerState` → `src/ai_work_12/state.rs:107` [code] |
| api/entity/ai/workers/util | `IBuilderUndestroyable` → `src/blocks/ressource.rs:428` [code] · `CitizenItemUtils` → `src/ai_work_10/state.rs:308` |
| api/entity/citizen | `AbstractEntityCitizen` → `src/jobs/kinds/mod.rs:272` [code] · `Skill` → `src/jobs/kinds/mod.rs:66` [code, `use`] |
| api/entity/citizen/happiness | `IHappinessModifier` → `src/citizens/happiness/modifier.rs:4` · `TimeBasedHappinessModifier` → `src/citizens/happiness/modifier.rs:7` — **couvert par citation** : le Rust renomme en `Modifier` + `Kind` (aucune occurrence de symbole hors commentaire) |
| api/eventbus | `EventBus` → `src/events/tests.rs:175` [code] · `DefaultEventBus` → `src/events/bus.rs:41` [code] |
| api/eventbus/events | `AbstractModEvent` → `src/events/tests.rs:103` [code] · `ColonyManagerLoadedModEvent` → `src/events/topic.rs:149` [code] |
| api/eventbus/events/colony/citizens | `AbstractCitizenModEvent` → `src/events/tests.rs:106` [code] · `CitizenAddedModEvent` → `src/events/topic.rs:181` [code] |
| api/inventory/container | `ContainerBuildingInventory` → `src/ui_window_08/mod.rs:247` [code] · `ContainerCraftingFurnace` → `src/ui_window_09/mod.rs:260` [code] |
| api/research/costs | `IResearchCost` → `src/research/cost.rs:3` · `ModResearchCosts` → `src/research/cost.rs:7` |
| api/research/requirements | `ModResearchRequirements` → `src/research/cost.rs:7` [code] · `IResearchRequirement` → **0 occurrence** (le Rust nomme le type `Requirement`) |
| api/research/util | `ResearchConstants` → `src/research/mod.rs:87` · `ILocalResearchTree` → `src/ui_window_06/research.rs:7` |
| api/tileentities | `AbstractTileEntityColonyBuilding` → `src/ui_window_08/pane.rs:35` · `AbstractTileEntityGrave` → `src/manager_05/graves.rs:697` [code] |
| api/util/constant | `CitizenConstants` → `src/jobs/kinds/mod.rs:270` [code] · `ColonyConstants` → `src/persistence/format.rs:163` [code] |
| apiimp/initializer | `ModBlocksInitializer` → `src/blocks/mod.rs:592` [code] · `ModBuildingsInitializer` → `src/building/kind.rs:165` [code] |
| core/blocks/huts | `BlockHutAlchemist` → `src/blocks/huts.rs:51` [code] · `BlockHutBaker` → `src/blocks/huts.rs:63` [code] |
| core/client/gui | `AbstractBuildingWindow` → `src/ui_window_11/mod.rs:198` [code] · `AbstractWindowSkeleton` → `src/ui_window_17/mod.rs:488` [code] |
| core/client/gui/modules/building | `AbstractModuleWindow` → `src/ui_window_11/builder.rs:80` [code] · `WindowStatsModule` → `src/ui_window_13/stats.rs:36` [code, `const JAVA`] |
| core/colony | `ColonyView` → `src/network/views.rs:127` [code] · `ColonyManager` → `src/manager/persist.rs:465` |
| core/colony/buildings/modules | `AbstractAssignedCitizenModule` → `src/entity/worker.rs:445` [code] · `AnimalHerdingModule` → `src/building/behaviour/modules.rs:196` [code] |
| core/colony/buildings/workerbuildings | `BuildingAlchemist` → `src/ai_work_01/mod.rs:165` [code] · `BuildingArchery` → `src/jobs/kinds/militaire.rs:224` [code] |
| core/colony/jobs | `JobStoneSmeltery` → `src/ai_work_05/crafting_shop.rs:559` [code] · `JobStonemason` → `src/ai_work_05/crafting_shop.rs:548` [code] |
| core/colony/managers | `CitizenManager` → `src/manager_04/mod.rs:63` [code] · `EventDescriptionManager` → `src/manager_04/events.rs:616` [code] |
| core/colony/permissions | `Permissions` → `src/founding/found.rs:125` · `PermissionsView` → `src/network/permissions.rs:138` [code] |
| core/colony/requestsystem/requests | `RequestState` → `src/network/work.rs:53` [code, `pub enum`] · `Request` → `src/requests/request.rs:130` [code, `pub struct`] |
| core/colony/crafting | `CustomRecipe` → `src/crafting/kinds.rs:168` [code] · `CustomRecipeManager` → `src/data_listeners/timeline.rs:70` [code] |
| core/colony/events/raid | `RaidManager` → `src/manager_03/raid.rs:4` · `IRaiderManager` → `src/manager_03/raid.rs:5` |
| core/entity/ai/workers/crafting | `AbstractEntityAICrafting` → `src/ai_work_07/tests.rs:49` [code] · `EntityAIConcreteMixer` → `src/jobs/kinds/mine.rs:121` [code] |
| core/entity/ai/workers/guard | `AbstractEntityAIGuard` → `src/entity/death.rs:476` [code] · `DruidCombatAI` → `src/jobs/kinds/militaire.rs:343` [code] |
| core/entity/ai/workers/production/agriculture | `EntityAIWorkBeekeeper` → `src/jobs/kinds/bois.rs:98` [code] · `EntityAIWorkFarmer` → `src/jobs/job.rs:261` [code] |
| core/entity/pathfinding | `Pathfinding` → `src/pathfinding/mod.rs:1` · `PathingOptions` → `src/entity_pathfinding/parity.rs:186` [code] |
| core/entity/pathfinding/pathjobs | `AbstractPathJob` → `src/pathfinding/search.rs:842` [code] · `PathJobMoveToLocation` → `src/entity_pathfinding/job.rs:1702` [code] |
| core/items | `ItemBuildGoggles` → `src/items/tools.rs:506` [code] · `ItemBannerRallyGuards` → `src/items/tools.rs:346` [code] |
| core/network/messages/client | `BlockParticleEffectMessage` → `src/channel/registry.rs:277` [code] · `CompostParticleMessage` → `src/channel/registry.rs:278` [code] |
| core/network/messages/server | `AbstractColonyServerMessage` → `src/network/census.rs:29` [code] · `ClickGuiButtonTriggerMessage` → `src/ui_window_13/mod.rs:77` [code] |
| core/network/messages/server/colony/building | `AddMinimumStockToBuildingModuleMessage` → `src/channel/registry.rs:253` [code] · `AssignFilterableEntityMessage` → `src/channel/registry.rs:261` [code] |
| core/placementhandlers | `BarracksTowerHandler` → `src/placement/table.rs:154` [code] · `BeehivePlacementHandler` → `src/placement/table.rs:159` [code] |
| core/quests/objectives | `BreakBlockObjectiveTemplate` → `src/quests/mod.rs:39` · `IResearchObjectiveTemplate` → `src/game_events/table.rs:422` [code] |
| core/research | `GlobalResearch` → `src/research/gate.rs:3` · `GlobalResearchTree` → `src/research/mod.rs:48` |
| core/tileentities | `TileEntityColonyBuilding` → `src/founding/terrain.rs:12` · `TileEntityBarrel` → `src/jobs/kinds/ferme.rs:210` [code] |
| core/util | `ChunkDataHelper` → `src/colony_world/mark.rs:263` [code] · `BackUpHelper` → `src/game_events/table.rs:403` [code] |
| core/event | `ClientEventHandler` → `src/game_events/mod.rs:154` [code] · `ClientRegistryHandler` → `src/render/entities.rs:195` [code] |
| core/datalistener | `CitizenNameListener` → `src/game_events/table.rs:398` [code] · `CrafterRecipeListener` → `src/game_events/table.rs:398` [code] |
| core/compatibility/jei | `FishermanRecipeCategory` → `src/compatibility/recipes.rs:84` [code] · `FloristRecipeCategory` → `src/compatibility/recipes.rs:87` [code] |
| core/generation/defaults | `DefaultBiomeTagsProvider` → `src/game_events/gather_data.rs:72` [code] · `DefaultBlockLootTableProvider` → `src/game_events/gather_data.rs:61` [code] |
| core/entity/citizen/citizenhandlers | `CitizenExperienceHandler` → `src/jobs/kinds/mod.rs:287` [code] · `CitizenHappinessHandler` → `src/citizens/happiness/saturation.rs:307` [code] |
| core/recipes | `ArchitectsCutterCraftingType` → `src/crafting/kinds.rs:569` [code] · `BrewingCraftingType` → `src/crafting/kinds.rs:567` [code] |
| core/commands | `EntryPoint` → `src/game_events/table.rs:332` [code] · `/colony` → `src/commands/mod.rs:4` |

Ce que cette table montre aussi, en creux : 58 paquets y figurent, 116 symboles cités, et **33 de ces
symboles ne sont que des en-têtes `//!`** ; 8 paquets n'ont **aucune** preuve au niveau code. Le port est
donc mieux documenté qu'il n'est prouvé par ses symboles — c'est le point le plus important du §4.

### 1.4 Contrôle dur : 135 couverts sur 154 tiennent

Même mesure que S, mais **après suppression de toute référence `Nom.java`** dans la ligne
(`sed -E 's/[A-Za-z0-9_]+\.java//g'` avant de compter). Un paquet tient si la moitié au moins de ses classes
apparaît encore comme identifiant. Résultat sur les 154 paquets marqués « couvert » :

**135 tiennent, 19 tombent à « partiel ».** Les 19, avec leur ratio propre :

| paquet | S propre | ce que la chute révèle |
|---|---:|---|
| core/blocks/huts | 8/55 | les 55 classes de hutte existent comme **lignes de table** (`"core/blocks/huts/BlockHutAlchemist.java:11"` en `src/blocks/huts.rs:51`), pas comme types Rust |
| core/colony/jobs | 23/48 | 25 métiers ne vivent que dans des tables de modèles/jobs, cités en `source:` |
| core/items | 25/51 | idem : `ItemX.java` en chaîne de caractères, pas d'identifiant `ItemX` |
| apiimp/initializer | 9/24 | les initialiseurs sont **décrits** (registres) plus que nommés |
| api/blocks | 4/12 | les 12 blocs abstraits sont des règles, pas des types |
| api/blocks/decorative | 1/3 | `AbstractBlockGate` n'existe qu'en `AbstractBlockGate.java` |
| core/blocks/decorative | 1/4 | idem |
| core/colony/buildings/workerbuildings/plantation | 0/1 | cité seulement |
| core/colony/buildingextensions/modules | 0/1 | cité seulement |
| core/blocks/schematic | 0/1 | cité seulement |
| core/debug/command | 0/1 | cité seulement |
| core/colony/requestsystem/management/handlers/update/implementation | 0/4 | cité seulement |
| core/colony/requestsystem/resolvers/core | 1/5 | cité seulement |
| api/creativetab | 0/1 | cité seulement |
| api/quests/registries | 0/1 | cité seulement |
| api/research/requirements | 1/3 | renommé (`Requirement`) |
| api/colony/buildings/registry | 1/3 | renommé |
| core/colony/eventhooks/citizenEvents | 2/6 | partiellement cité |
| core/commands | 1/5 | la commande existe (`src/commands/`), les classes Java non |

C'est le résultat le plus utile de cette carte : sur 154 paquets « couverts », **19 ne sont couverts qu'en
documentation**. Le port décrit plus de Java qu'il n'en déclare.

---

## 2. Les absents, nommés

**81 paquets absents = 30 110 lignes**, soit **9,6 % du Java** (313 960 mesurées). Pour comparaison :
154 paquets couverts portent 211 184 lignes, 85 partiels 72 654 lignes (mesuré, même boucle que le §1).
Contrôle : ≈15 de ces paquets sont vérifiés **au niveau méthode** (§0), les 66 autres seulement au niveau
nom de classe — c'est dit ligne par ligne quand c'est le cas.

### 2.1 Ce qui a disparu par blocs entiers

| paquet | classes représentatives (chemin, volume) | L |
|---|---|---:|
| core/client/model | `core/client/model/FemaleAlchemistModel.java` 123 · `FemaleApiaryModel.java` 81 · `FemaleArcherModel.java` 89 | 7 933 |
| core/client/model/raiders | `raiders/ModelAmazon.java` 115 · `ModelAmazonChief.java` 205 · `ModelAmazonSpearman.java` 112 | 1 235 |
| api/entity/mobs | `api/entity/mobs/AbstractEntityMinecoloniesMonster.java` 422 · `AbstractEntityMinecoloniesRaider.java` 551 · `IArcherMobEntity.java` 9 | 1 280 |
| core/entity/mobs | `core/entity/mobs/EntityMercenary.java` · `EntityMercenaryAI.java` · `AnimalColonyHandler.java` (1 072 L au total) | 1 072 |
| core/entity/mobs/aitasks | `aitasks/CampWalkAI.java` 57 · `EntityAIBreakDoor.java` 159 · `RaiderMeleeAI.java` 97 | 672 |
| core/entity/mobs/registry | `registry/MobAIRegistry.java` 173 | 173 |
| core/colony/requestsystem/resolvers/factory | `factory/BuildingRequestResolverFactory.java` 89 · `DeliveryRequestResolverFactory.java` 89 · `PickupRequestResolverFactory.java` 92 | 1 223 |
| api/colony/requestsystem/factory | `factory/IFactoryController.java` 254 · `IFactory.java` 91 · `FactoryVoidInput.java` 15 | 381 |
| api/colony/requestsystem/factory/standard | `standard/TypeTokenFactory.java` 104 · `IntegerFactory.java` 73 | 177 |
| api/colony/buildings/modules/settings | `settings/ICraftingSetting.java` 47 · `IBlockSettingFactory.java` 40 · `IBoolSettingFactory.java` 39 | 495 |
| api/colony/buildings/workerbuildings | `workerbuildings/ITownHallView.java` 31 · `ITownHall.java` 22 · `IBuildingDeliveryman.java` 10 | 105 |
| api/entity/ai/statemachine/transitions | `transitions/IStateMachineTransition.java` 40 · `IStateMachineEvent.java` 17 · `IStateMachineOneTimeEvent.java` 16 | 73 |
| core/commands/generalcommands | `generalcommands/CommandBackup.java` 42 · `CommandGetRanks.java` 143 · `CommandHelp.java` 51 | 1 050 |
| core/commands/citizencommands | `citizencommands/CommandCitizenInfo.java` 179 · `CommandCitizenKill.java` 88 · `CommandCitizenList.java` 168 | 1 079 |
| core/colony/buildings/workerbuildings/plantation/modules/specific | `specific/BambooPlantModule.java` 79 · `CactusPlantModule.java` 46 · `CocoaPlantModule.java` 87 | 977 |
| core/entity/visitor | `core/entity/visitor/VisitorCitizen.java` 636 · `VisitorColonyHandler.java` 65 | 701 |
| core/entity/pathfinding/proxy | `proxy/AbstractWalkToProxy.java` 320 · `EntityCitizenWalkToProxy.java` 303 · `GeneralEntityWalkToProxy.java` 56 | 679 |
| core/compatibility/jei/transfer | `transfer/AbstractTeachingGuiHandler.java` 111 · `BrewingCraftingGuiHandler.java` 82 · `CraftingGuiHandler.java` 85 | 661 |
| core/colony/workorders/view | `view/AbstractWorkOrderView.java` 312 · `WorkOrderBuildingView.java` 81 · `WorkOrderDecorationView.java` 42 | 493 |
| core/colony/eventhooks/buildingEvents | `buildingEvents/AbstractBuildingEvent.java` 124 · `BuildingBuiltEvent.java` 76 · `BuildingDeconstructedEvent.java` 78 | 433 |
| apiimp | `apiimp/CommonMinecoloniesAPIImpl.java` 400 · `ClientMinecoloniesAPIImpl.java` 22 | 422 |
| core/colony/buildings/modules/expedition | `modules/expedition/ExpeditionLog.java` 402 | 402 |
| api/compatibility/tinkers | `tinkers/SlimeTreeCheck.java` 129 · `SlimeTreeProxy.java` 60 · `TinkersToolHelper.java` 143 | 396 |
| api/entity/ai/combat/threat | `threat/ThreatTable.java` 280 · `ThreatTableEntry.java` 96 · `IThreatTableEntity.java` 14 | 390 |
| api/compatibility/dynamictrees | `dynamictrees/DynamicTreeCompat.java` 243 · `DynamicTreeProxy.java` 131 | 374 |
| core/commands/killcommands | `killcommands/CommandKillAnimal.java` 45 · `CommandKillChicken.java` 42 · `CommandKillCow.java` 41 | 313 |
| api/colony/modules | `api/colony/modules/IModuleContainer.java` 226 · `IBuildingModuleContainer.java` 41 | 267 |
| api/research/factories | `factories/IGlobalResearchFactory.java` · `ILocalResearchFactory.java` · `IResearchEffectFactory.java` | 229 |
| api/colony/requestsystem/data | `data/IAssignmentDataStore.java` · `data/IDataStore.java` · `IDataStoreManager.java` | 224 |
| core/colony/jobs/views | `views/CrafterJobView.java` 59 · `DefaultJobView.java` 93 · `DmanJobView.java` 59 | 211 |
| core/colony/requestsystem/requesters | `requesters/BuildingBasedRequester.java` 125 · `IBuildingBasedRequester.java` 20 | 145 |
| core/colony/managers/views | `views/RegisteredStructureManagerView.java` 164 | 164 |
| core/colony/pvp | `pvp/AttackingPlayer.java` 154 | 154 |
| core/colony/requestsystem/init | `init/StandardFactoryControllerInitializer.java` 100 · `init/RequestSystemInitializer.java` 32 | 132 |
| api/colony/interactionhandling/registry | `registry/InteractionResponseHandlerEntry.java` 83 · `IInteractionResponseHandlerDataManager.java` 30 | 113 |
| core/client/gui/blockui | `blockui/RotatingItemIcon.java` 113 | 113 |
| api/compatibility/candb | `candb/AbstractChiselAndBitsProxy.java` 47 · `ChiselAndBitsCheck.java` 66 | 113 |
| core/commands/colonycommands/requestsystem | `requestsystem/CommandRSReset.java` 54 · `CommandRSResetAll.java` 39 | 93 |
| core/loot | `core/loot/SupplyLoot.java` 84 | 84 |
| core/colony/requestsystem/requesters/factories | `requesters/factories/BuildingBasedRequesterFactory.java` 79 | 79 |
| api/compatibility/resourcefulbees | `resourcefulbees/IBeehiveCompat.java` 27 · `ResourcefulBeesCompat.java` 34 | 61 |
| core/enchants | `enchants/RaiderDamageEnchant.java` 41 | 41 |
| core/colony/requestsystem/management | `management/IStandardRequestManager.java` 43 | 43 |
| api/client/render/modeltype/registry | `registry/IModelTypeRegistry.java` 38 | 38 |
| core/entity/pathfinding/registry | `registry/PathNavigateRegistry.java` 38 | 38 |
| api/colony/managers/interfaces/views | `views/IRegisteredStructureManagerView.java` 37 | 37 |
| core/client/render/modeltype/registry | `registry/ModelTypeRegistry.java` 30 | 30 |
| api/enchants | `api/enchants/ModEnchants.java` 25 | 25 |
| api/entity/pathfinding/registry | `registry/IPathNavigateRegistry.java` 21 | 21 |
| api/colony/buildings/modules/stat | `modules/stat/IStat.java` 17 | 17 |
| api/colony/buildingextensions/modules | `modules/IBuildingExtensionModule.java` 16 | 16 |
| api/colony/requestsystem/management/update | `update/IUpdateHandler.java` 10 | 10 |
| api/colony/requestsystem/resolver/retrying | `retrying/IRetryingRequestResolver.java` 57 | 57 |
| core/colony/requestsystem/management/handlers/update | `handlers/update/IUpdateStep.java` 20 | 20 |
| api/colony/requestsystem/resolver/player | `player/IPlayerRequestResolver.java` 9 | 9 |

### 2.2 Les douze paquets de camps et de raiders (1 161 lignes, tous absents)

Deux familles symétriques, trois classes de combat chacune, six peuples. Aucune n'existe côté Rust.

| paquet | classes | L |
|---|---|---:|
| core/entity/mobs/camp/amazons | `EntityAmazonChief.java` · `EntityAmazonSpearman.java` · `EntityArcherAmazon.java` | 91 |
| core/entity/mobs/camp/barbarians | `EntityBarbarian.java` · `EntityChiefBarbarian.java` · `EntityArcherBarbarian.java` | 89 |
| core/entity/mobs/camp/drownedpirates | `EntityDrownedPirate.java` · `EntityDrownedCaptainPirate.java` · `EntityDrownedArcherPirate.java` | 117 |
| core/entity/mobs/camp/egyptians | `EntityMummy.java` · `EntityPharao.java` · `EntityArcherMummy.java` | 92 |
| core/entity/mobs/camp/norsemen | `EntityShieldmaiden.java` · `EntityNorsemenChief.java` · `EntityNorsemenArcher.java` | 91 |
| core/entity/mobs/camp/pirates | `EntityPirate.java` · `EntityCaptainPirate.java` · `EntityArcherPirate.java` | 90 |
| core/entity/mobs/raider/amazons | `EntityAmazonChiefRaider.java` · `EntityAmazonSpearmanRaider.java` · `EntityArcherAmazonRaider.java` | 91 |
| core/entity/mobs/raider/barbarians | `EntityBarbarianRaider.java` · `EntityChiefBarbarianRaider.java` · `EntityArcherBarbarianRaider.java` | 90 |
| core/entity/mobs/raider/drownedpirates | `EntityDrownedPirateRaider.java` · `EntityDrownedCaptainPirateRaider.java` · `EntityDrownedArcherPirateRaider.java` | 117 |
| core/entity/mobs/raider/egyptians | `EntityMummyRaider.java` · `EntityPharaoRaider.java` · `EntityArcherMummyRaider.java` | 91 |
| core/entity/mobs/raider/norsemen | `EntityShieldmaidenRaider.java` · `EntityNorsemenChiefRaider.java` · `EntityNorsemenArcherRaider.java` | 113 |
| core/entity/mobs/raider/pirates | `EntityPirateRaider.java` · `EntityCaptainPirateRaider.java` · `EntityArcherPirateRaider.java` | 89 |

### 2.3 Les absents « d'interface », la famille des six peuples, et trois événements de raid

Le même motif se répète côté API : aucune de ces interfaces n'est retrouvée comme symbole.

| paquet | classes | L |
|---|---|---:|
| api/entity/mobs/amazons | `AbstractEntityAmazon.java` · `AbstractEntityAmazonRaider.java` · `IAmazonChief.java` | 173 |
| api/entity/mobs/barbarians | `AbstractEntityBarbarian.java` · `IArcherBarbarianEntity.java` · `IMeleeBarbarianEntity.java` | 142 |
| api/entity/mobs/egyptians | `AbstractEntityEgyptian.java` · `AbstractEntityEgyptianRaider.java` · `IArcherMummyEntity.java` | 164 |
| api/entity/mobs/pirates | `AbstractEntityPirate.java` · `AbstractEntityPirateRaider.java` · `IArcherPirateEntity.java` | 208 |
| api/entity/mobs/vikings | `AbstractEntityNorsemen.java` · `AbstractEntityNorsemenRaider.java` · `IArcherNorsemenEntity.java` | 215 |
| api/entity/mobs/registry | `api/entity/mobs/registry/IMobAIRegistry.java` 106 | 106 |
| api/entity/pathfinding | `IMinecoloniesNavigator.java` · `IPathJob.java` · `IStuckHandler.java` · `IDynamicHeuristicNavigator.java` | 164 |
| api/entity/pathfinding/proxy | `api/entity/pathfinding/proxy/IWalkToProxy.java` 103 | 103 |
| core/colony/events/raid/amazonevent | `amazonevent/AmazonRaidEvent.java` 173 | 173 |
| core/colony/events/raid/barbarianEvent | `barbarianEvent/BarbarianRaidEvent.java` · `Horde.java` | 263 |
| core/colony/events/raid/egyptianevent | `egyptianevent/EgyptianRaidEvent.java` 181 | 181 |

> Les événements de raid `pirateEvent` (986 L) et `norsemenevent` (255 L) sont **partiels** : la règle est
> portée (`src/manager_03/raid.rs`), pas la partie monde.

---

## 3. Les 20 prochains modules, classés par valeur pour le joueur

**Base des estimations.** Le port écrit environ **1,0 à 1,6 ligne de Rust par ligne de Java** sur les
modules de règle déjà faits — trois ancres mesurées : `core/colony/jobs` 4 532 L Java → `src/jobs` 7 089 L
Rust (×1,56) ; `core/network/messages/**` ≈12 780 L Java → `src/network` + `src/network_messages` + `src/channel`
= 14 032 L (×1,09) ; `…/production/agriculture` 3 592 L → `src/ai_work_08` 3 384 L (×0,94). Les colonnes
« Rust estimé » ci-dessous appliquent **×0,8 à ×1,5** à ce volume, et le disent : ce sont des ordres de
grandeur, pas des mesures. Le code lié au monde (`Level`, rendu, modèles) est en général **refusé** par le
port et n'est donc pas compté comme du Rust à écrire.

| # | module à porter | ce que la colonie ne peut pas faire sans lui | classe Java de référence | module du port qui doit l'accueillir | Java mesuré | Rust estimé |
|---|---|---|---:|---:|---:|
| 1 | Entités de raid + camps | **aucun raid ne peut se produire** : la règle est portée (`src/manager_03/raid.rs`), mais il n'existe aucune entité à faire apparaître, donc aucune défense, aucun dégât, aucun butin | `api/entity/mobs/AbstractEntityMinecoloniesRaider.java:551`, `core/entity/mobs/raider/pirates/EntityPirateRaider.java` | nouveau `src/entity_mobs/` + `src/game_events/` (enregistrement d'entités) | 5 366 | 4 500 – 7 000 |
| 2 | `VisitorCitizen` | pas de tavernier qui reçoit, pas de visiteur qui s'assoit, donc **pas de recrutement par visite** ni de dialogue de taverne | `core/entity/visitor/VisitorCitizen.java:636`, `VisitorColonyHandler.java:65` | `src/manager_07/` (données déjà là) + `src/entity/` | 701 | 700 – 1 000 |
| 3 | Table de menace | les gardes **choisissent mal leur cible** : sans `ThreatTable`, le garde tape ce qui est le plus proche, pas ce qui frappe le citoyen | `api/entity/ai/combat/threat/ThreatTable.java:280`, `ThreatTableEntry.java:96` | `src/entity_ai/` | 390 | 350 – 550 |
| 4 | Proxies de marche | le citoyen **ne sait pas contourner** un obstacle précis (porte, échelle, clôture) : il s'arrête ou tourne en rond au lieu de passer | `core/entity/pathfinding/proxy/AbstractWalkToProxy.java:320`, `EntityCitizenWalkToProxy.java:303` | `src/entity_pathfinding/` | 679 | 550 – 850 |
| 5 | Fabriques de résolveurs | toute demande dont le résolveur n'est pas construit **reste dans la file** : livraison, ramassage, construction ne trouvent pas preneur | `resolvers/factory/BuildingRequestResolverFactory.java`, `DeliveryRequestResolverFactory.java`, `PickupRequestResolverFactory.java` | `src/manager_08/` + `src/colony_requests/` | 1 223 | 1 000 – 1 500 |
| 6 | Commandes citoyen | impossible d'inspecter, lister, tuer ou téléporter un citoyen : **le débogage d'une colonie cassée se fait à l'aveugle** | `citizencommands/CommandCitizenInfo.java:179`, `CommandCitizenList.java:168`, `CommandCitizenKill.java:88` | `src/commands/` | 1 079 | 900 – 1 400 |
| 7 | Commandes générales | pas de `/mc backup`, de `/mc ranks`, d'aide : **sauvegarde et administration absentes** | `generalcommands/CommandBackup.java`, `CommandGetRanks.java:143`, `CommandHelp.java` | `src/commands/` | 1 050 | 800 – 1 300 |
| 8 | Commandes de kill | impossible de vider les animaux fragiles qui laggent la colonie | `killcommands/CommandKillAnimal.java`, `CommandKillChicken.java`, `CommandKillCow.java` | `src/commands/` | 313 | 200 – 350 |
| 9 | Modules de plantation spécifiques | la plantation **ne plante que du générique** : ni bambou, ni cactus, ni cacao, ni nether wart | `plantation/modules/specific/BambooPlantModule.java`, `CactusPlantModule.java`, `CocoaPlantModule.java` | `src/ai_work_09/` + `src/jobs/kinds/` | 977 | 800 – 1 200 |
| 10 | Modèles de citoyens | les citoyens **ne ressemblent à rien** : le port les dessine en `minecraft:wandering_trader` (README, *What is not there yet*) | `core/client/model/FemaleAlchemistModel.java`, `…/FemaleArcherModel.java` | `src/client_model/` + `src/render/` | 7 933 | 3 000 – 5 000 (rendu en partie refusé) |
| 11 | Modèles de raiders | les raiders seraient des blocs invisibles ; **aucune lisibilité du combat** | `core/client/model/raiders/ModelAmazonChief.java:205`, `ModelAmazonSpearman.java:112` | `src/client_model/` | 1 235 | 500 – 900 |
| 12 | Transfert JEI | impossible de **poser une recette depuis JEI** dans une hutte d'artisan : il faut la composer à la main | `jei/transfer/CraftingGuiHandler.java`, `AbstractTeachingGuiHandler.java` | `src/compatibility/` | 661 | 500 – 800 |
| 13 | Journal d'expédition | pas d'expédition : la fonctionnalité entière manque | `modules/expedition/ExpeditionLog.java:402` | `src/colony_buildings/` | 402 | 350 – 500 |
| 14 | Événements de bâtiment | la colonie **ne réagit pas** à « bâtiment construit / détruit » : pas de message, pas de déblocage | `buildingEvents/BuildingBuiltEvent.java`, `BuildingDeconstructedEvent.java` | `src/manager_04/` | 433 | 350 – 550 |
| 15 | Vues de work order | la file du constructeur **n'est pas affichable** : le joueur ne voit pas ce qui est planifié | `workorders/view/AbstractWorkOrderView.java:312`, `WorkOrderBuildingView.java` | `src/colony/` + `src/ui_window_03/` | 493 | 400 – 650 |
| 16 | Vues de métier | les écrans de hutte **n'affichent pas les données du métier** | `jobs/views/DefaultJobView.java:93`, `CrafterJobView.java`, `DmanJobView.java` | `src/ui_window_01/` + `src/ui_window_12/` | 211 | 200 – 300 |
| 17 | `BuildingBasedRequester` | une demande **ne peut pas naître d'un bâtiment** : les modules ne savent pas demander | `requesters/BuildingBasedRequester.java:125`, `IBuildingBasedRequester.java:20` | `src/manager_07/` | 145 | 120 – 200 |
| 18 | `AttackingPlayer` (PvP) | les dégâts **joueur → citoyen** sont mal attribués : pas de journal, pas de règle de garde | `core/colony/pvp/AttackingPlayer.java:154` | `src/game_events/` | 154 | 130 – 220 |
| 19 | Enchant de dégât raider | les raiders **ne portent pas leur enchantement** de dégât : combat déséquilibré par défaut | `core/enchants/RaiderDamageEnchant.java:41`, `api/enchants/ModEnchants.java:25` | `src/items/` | 66 | 60 – 120 |
| 20 | Compatibilité tierce (C&B, Dynamic Trees, Tinkers, Resourceful Bees) | avec ces mods installés, **la colonie casse** : un chiseled block n'est pas reconnu, un arbre dynamique n'est pas abattu | `candb/ChiselAndBitsCheck.java`, `dynamictrees/DynamicTreeCompat.java:243`, `tinkers/SlimeTreeCheck.java:129` | `src/compatibility/` | 944 | 700 – 1 100 |

**Hors classement**, parce qu'invisible au joueur mais bloquant pour l'écosystème : `apiimp`
(`CommonMinecoloniesAPIImpl.java:400`) — la surface d'API publique que les addons appellent, 422 L, estimée
350–450 L de Rust. C'est le module qui décide si **d'autres mods** peuvent parler à ce port.

Le total des 20 postes : **24 455 lignes de Java**, estimation **≈16 100 à 25 500 lignes de Rust** — à
comparer aux ~310 000 déjà écrites. Autrement dit le manque de *règles* est modeste ; c'est la couche
**entités et rendu** qui pèse (postes 1, 2, 10, 11 = 15 235 L, **62 % du total**).

---

## 4. Ce que cette carte ne dit pas

### 4.1 Comportement présent mais faux — invisible ici

Un symbole retrouvé prouve un nom, jamais une règle. Trois exemples mesurés dans ce dépôt :

- `JobBaker` existe en `src/render/models.rs:290` : c'est une **ligne de table de modèles**, pas une preuve
  que le boulanger cuit. Le métier lui-même vit dans `src/jobs/kinds/`, et un test peut y être vert tout en
  contredisant `JobBaker.java` sur un tick de production.
- `core/blocks/huts` est « couvert » à 55/55 : les 55 blocs sont **déclarés**. Leur comportement (clic,
  placement, destruction) est mutualisé dans `src/blocks/huts.rs`, dont l'en-tête (`:1-16`) cite
  `AbstractColonyBlock.java` et ses règles — `:174-231` pour le clic, `:235-239` pour le placement,
  `:105-115` pour la destruction. Une erreur dans *un* bloc ne se verrait pas dans ce tableau.
- `api/entity/citizen/happiness` est « couvert » alors que **zéro** symbole n'y apparaît hors commentaire :
  le port a renommé (`IHappinessModifier` → `crate::citizens::happiness::Modifier`). Le verdict repose sur la
  citation `src/citizens/happiness/modifier.rs:4-8`, pas sur une preuve d'exécution.

Taux de preuve réel de ce rapport : la table du §1.3 couvre **58 paquets** et cite **116 symboles**, dont
**33 seulement sont des en-têtes `//!`** (fichier `symbole` non trouvé sur une ligne de code) ; 8 de ces
paquets n'ont **aucune** preuve au niveau code. La couverture par symbole est donc un **majorant** : le port
*nomme* plus de Java qu'il n'en *exécute*. Le contrôle dur du §1.4 chiffre le même phénomène à l'échelle des
154 paquets couverts : **19 d'entre eux n'existent qu'en documentation**.

### 4.2 Code présent et jamais appelé

Mesure faite : **aucun** module déclaré dans `src/lib.rs` n'est orphelin —
`rg -c "crate::<mod>" src --glob '!src/<mod>/**'` renvoie au moins une occurrence pour les 99 modules
déclarés (`grep -c '^pub mod' src/lib.rs` → 99).
Mais cela ne couvre que la racine : un `pub fn` sans appelant dans un module vivant reste invisible à cette
mesure. Le cas connu du dépôt est `src/crafting/`, déclaré avec un commentaire d'excuse dans `src/lib.rs`
(*« une erreur de type à trancher (crafter.rs:503 / register.rs:37) »*) : le code existe, il compile, et
personne ne dit si la branche est atteinte. `à vérifier` module par module.

### 4.3 Pièces qui dépendent d'une API absente

Le port refuse explicitement la couche `Level`. Conséquence : plusieurs paquets « absents » ne sont pas des
oublis mais des **refus assumés**, et le sont deux fois :

- `src/manager_03/raid.rs:5-12` le dit noir sur blanc : la moitié « monde » de `RaidManager` (recherche du
  point de spawn, choix de l'événement par biome) **n'est pas portée**. Le paquet `core/colony/events/raid`
  est pourtant marqué « couvert » : c'est la **règle** qui l'est, pas l'effet.
- Les 12 paquets `camp/` et `raider/` sont absents. L'explication **probable** est qu'une entité demanderait
  une API d'enregistrement d'entité absente du SDK utilisé — je ne l'ai pas prouvé, la seule chose mesurée
  est qu'aucun de leurs symboles ni de leurs noms de méthode n'apparaît : `à vérifier`.

### 4.4 Ce que la mesure ne peut structurellement pas voir

1. **Les renommages.** `api/research/requirements` est classé « couvert » avec `IResearchRequirement` à
   **0 occurrence** : le Rust nomme le type `Requirement`. Tout paquet d'interfaces est sous-estimé.
2. **Les paquets d'une classe.** `⁽¹⁾` en marque 34 : un seul symbole suffit à atteindre « couvert », ce qui
   est une preuve faible par construction.
3. **Les faux positifs de noms génériques.** `Action`, `Rank`, `Constants`, `Delivery`, `Stack` apparaissent
   partout ; je les ai gardés comme symboles seulement quand la ligne portait un contexte Java explicite
   (ex. `ColonyPlayer` en `src/events/tests.rs:222`, qui est un **commentaire de test**, pas du code).
4. **Le contenu n'est pas mesuré ici.** 154 recettes, 146 tables de butin, 98 tags, 9 515 blueprints vivent
   dans `data/` et `assets/` : cette carte ne dit rien de leur exactitude (elle se vérifie par `diff`, pas
   par `grep`).
5. **Les tests ne sont pas comptés par module.** 5 483 attributs `#[test]` pour 5 492 annoncés : l'écart
   n'est pas expliqué ; et un module très testé peut l'être sur des cas faux.
6. **`api/util` (11 114 L, 21/35 symboles)** est le plus gros paquet du mod et il est « partiel » : 14 classes
   d'utilitaires manquantes, que **tous** les autres modules utilisent. Le tableau le montre, il ne dit pas
   lesquelles sont remplacées par du Rust idiomatique et lesquelles laissent un trou.

### 4.5 Ce qu'il faudrait mesurer pour aller plus loin

- Un **test de comportement par paquet** : pour chaque paquet « couvert », un cas Java rejoué dans le Rust
  et comparé (le port a déjà ce réflexe, avec `fichier.java:ligne` en commentaire).
- Le **taux d'appel** : nombre de `pub fn` avec au moins un appelant hors tests, par module.
- Une **seconde passe de mapping par method-name** (pas seulement par nom de classe) sur les 81 absents,
  pour distinguer les refus assumés des vrais trous.

---

*Mesures du 2026-11-17, dans `/workspace/port-minecolonies` et `/workspace/minecolonies-src`. Aucune
compilation lancée, aucune écriture hors de ce fichier.*

*Le dépôt bougeait sous la mesure : d'autres agents écrivaient dans `src/` pendant la session
(`src/tile_entities/`, `src/wire_tick/` entre autres, modifiés dans l'heure). Les chiffres ci-dessus sont un
instantané ; les volumes Rust et le nombre de tests peuvent avoir changé depuis.*
