# RAPPORT — les camps de raid et leurs peuples (`src/camps`)

Portage de `core/entity/mobs/camp/` et `core/entity/mobs/raider/` :
**44 fichiers Java, 1 161 lignes**, dont 8 `package-info` et **36 classes concrètes**
(18 de raid, 18 de camp), réparties en 12 paquets (6 peuples × 2 côtés).

## 1. Fichiers livrés

| Fichier | Lignes | Ce qu'il porte |
| --- | --- | --- |
| `mod.rs` | 133 | la doctrine, le tableau des six peuples en une page, le raccord des trois modules existants, `CELLULES` / `CLASSES_JAVA` |
| `peuples.rs` | 723 | `Peuple` (6), `Classe` (3), `Cote` (2), `Troupe` (18 cellules), `FICHIERS` (**36 fichiers avec plage de lignes**), `Ecart`, `Refus` |
| `camp.rs` | 396 | `camp_stats_pour` (l'appelant qui manquait à `stats::camp_stats`), `despawn_ticks`, `camp_marche`, `OEUFS` (18), `types_de_degats`, `attributs_par_defaut`, `taille_de_la_boite` |
| `tests.rs` | 1037 | **66 tests** |
| `RAPPORT.md` | 236 | ce fichier |
| `MANQUANT.md` | 143 | les trous, et à qui ils appartiennent |

## 2. Les prémisses du brief, vérifiées une par une

| Prémisse | Verdict | Mesure |
| --- | --- | --- |
| « 12 paquets, environ 1 161 lignes » | **vraie, au chiffre près** | `find camp -name '*.java' \| wc -l` = 22, `cat` = 570 lignes ; idem `raider` = 22 / 591. Somme : 1 161. 8 `package-info` + 36 classes. |
| « six peuples : amazones, barbares, pirates noyés, égyptiens, nordiques, pirates » | **vraie** | six dossiers de chaque côté. Mais `RaiderType` n'a que **cinq** valeurs : les noyés répondent `PIRATE` (`AbstractDrownedEntityPirateRaider.java:108-111`). |
| « ces classes sont courtes et quasi identiques d'un peuple à l'autre » | **vraie** | la plus longue fait 44 lignes (`raider/norsemen/EntityNorsemenChiefRaider.java`), la plus courte 23 (`raider/amazons/EntityAmazonSpearmanRaider.java`). 18 des 36 n'ont que leur constructeur. |
| « la table complète avec ses différences » | **vraie comme besoin, fausse comme manque** | la table existait **déjà**, en trois modules (§3). Ce qui manquait vraiment est la clé `(peuple, classe)` et le côté camp. |
| « le camp auquel il appartient » | **fausse** | il n'existe aucun objet camp (§5). |
| « chef, combattant, archer » | **vraie, avec une exception qui compte** | le combattant amazone est un **lanceur** (`IAmazonSpearman`), donc `IRangedMobEntity` : il a les deux buts de combat. |

## 3. Ce qui était déjà porté — et donc pas refait

Le brief suppose que la table manquait. Mesure : elle était dans **trois** modules,
et `src/camps` les joint au lieu de les recopier.

| Question du brief | Où la réponse existait | Ce que `src/camps` ajoute |
| --- | --- | --- |
| le type d'entité | `entity_mobs::types::KINDS` (36 lignes) | la clé `(peuple, classe)`, `Troupe::kind` |
| la vie, les dégâts, l'armure | `entity_mobs::stats` (T1) | **un appelant** : `camp_stats_pour` |
| la vitesse | `entity_mobs::stats::movement_speed` (0,25 ; 0,30 dès 2,4 de difficulté) | `attributs_par_defaut`, l'absence d'écriture côté camp |
| la portée de tir | `entity_mobs_behaviour::fight::ranged_reach` = `20 × max(d, 2)` | `a_camp_archer_fires_at_forty_blocks_whatever_the_world_difficulty` (9 cellules) |
| l'équipement par défaut | `entity_mobs::equipment::equipment_of` | un test de non-régression par cellule |
| le camp d'appartenance | *n'existe pas* | `camp_marche` (la boîte), `OEUFS` (la seule entrée) |
| les 36 fichiers de classe | *n'existaient pas* | `FICHIERS`, la demande littérale du brief |

`entity_mobs/mod.rs` annonçait d'ailleurs que « les 36 classes `raider/` et `camp/`
n'ont que leur constructeur, leur `initStatsFor` et leur équipement : les trois sont
**déjà portés** ». C'était exact. `stats::camp_stats` disait de son côté : « the 18
camp types belong to T8. This function is here so that whoever writes T8 finds the
rule measured ». C'est ce que cette tranche fait.

## 4. Les 36 classes, une ligne chacune

Ordre : `Peuple::TOUS` × `Classe::TOUTES`, côté raid puis côté camp. La colonne
« porte » dit ce que le fichier contient — constructeur seul, `initStatsFor`,
`MovementHandler`, ou les trois lignes de fantaisie.

| Peuple | Classe | Côté | Fichier | Lignes | Ce qu'elle porte |
| --- | --- | --- | --- | --- | --- |
| amazones | chef | raid | `raider/amazons/EntityAmazonChiefRaider.java` | 15-39 | `initStatsFor` : armure de chef doublée |
| amazones | chef | camp | `camp/amazons/EntityAmazonChief.java` | 15-37 | idem, même règle |
| amazones | combattant | raid | `raider/amazons/EntityAmazonSpearmanRaider.java` | 11-23 | constructeur seul (lance) |
| amazones | combattant | camp | `camp/amazons/EntityAmazonSpearman.java` | 12-24 | constructeur seul |
| amazones | archer | raid | `raider/amazons/EntityArcherAmazonRaider.java` | 11-29 | `getAttackDelayModifier()` → 2 (**jamais lue**) |
| amazones | archer | camp | `camp/amazons/EntityArcherAmazon.java` | 11-29 | idem |
| barbares | chef | raid | `raider/barbarians/EntityChiefBarbarianRaider.java` | 15-39 | `initStatsFor` : chef |
| barbares | chef | camp | `camp/barbarians/EntityChiefBarbarian.java` | 15-37 | idem |
| barbares | combattant | raid | `raider/barbarians/EntityBarbarianRaider.java` | 11-24 | constructeur seul |
| barbares | combattant | camp | `camp/barbarians/EntityBarbarian.java` | 11-24 | constructeur seul |
| barbares | archer | raid | `raider/barbarians/EntityArcherBarbarianRaider.java` | 11-24 | constructeur seul |
| barbares | archer | camp | `camp/barbarians/EntityArcherBarbarian.java` | 11-23 | constructeur seul |
| pirates noyés | chef | raid | `raider/drownedpirates/EntityDrownedCaptainPirateRaider.java` | 16-42 | `initStatsFor` + 2 % « Davy Jones » |
| pirates noyés | chef | camp | `camp/drownedpirates/EntityDrownedCaptainPirate.java` | 16-42 | idem |
| pirates noyés | combattant | raid | `raider/drownedpirates/EntityDrownedPirateRaider.java` | 13-36 | `MovementHandler` + `initStatsFor` |
| pirates noyés | combattant | camp | `camp/drownedpirates/EntityDrownedPirate.java` | 13-36 | idem |
| pirates noyés | archer | raid | `raider/drownedpirates/EntityDrownedArcherPirateRaider.java` | 12-39 | `penetrateFluids()` + `initStatsFor` |
| pirates noyés | archer | camp | `camp/drownedpirates/EntityDrownedArcherPirate.java` | 12-39 | idem |
| égyptiens | chef | raid | `raider/egyptians/EntityPharaoRaider.java` | 15-39 | `initStatsFor` : vie × 4,5 |
| égyptiens | chef | camp | `camp/egyptians/EntityPharao.java` | 15-39 | idem |
| égyptiens | combattant | raid | `raider/egyptians/EntityMummyRaider.java` | 12-26 | `MovementHandler` seul |
| égyptiens | combattant | camp | `camp/egyptians/EntityMummy.java` | 12-26 | idem |
| égyptiens | archer | raid | `raider/egyptians/EntityArcherMummyRaider.java` | 11-23 | constructeur seul |
| égyptiens | archer | camp | `camp/egyptians/EntityArcherMummy.java` | 12-24 | constructeur seul |
| nordiques | chef | raid | `raider/norsemen/EntityNorsemenChiefRaider.java` | 15-44 | `initStatsFor` + 2 constantes exportées |
| nordiques | chef | camp | `camp/norsemen/EntityNorsemenChief.java` | 15-38 | `initStatsFor` : chef, **sans** les 15 d'armure |
| nordiques | combattant | raid | `raider/norsemen/EntityShieldmaidenRaider.java` | 15-34 | `initStatsFor` : vie ÷ 1,25, armure 15 |
| nordiques | combattant | camp | `camp/norsemen/EntityShieldmaiden.java` | 12-25 | **constructeur seul** → divergence |
| nordiques | archer | raid | `raider/norsemen/EntityNorsemenArcherRaider.java` | 13-32 | `initStatsFor` : vie ÷ 1,25 |
| nordiques | archer | camp | `camp/norsemen/EntityNorsemenArcher.java` | 12-25 | **constructeur seul** → divergence |
| pirates | chef | raid | `raider/pirates/EntityCaptainPirateRaider.java` | 14-37 | `initStatsFor` : armure −1, +2 dégâts |
| pirates | chef | camp | `camp/pirates/EntityCaptainPirate.java` | 14-37 | idem |
| pirates | combattant | raid | `raider/pirates/EntityPirateRaider.java` | 12-26 | `MovementHandler` seul |
| pirates | combattant | camp | `camp/pirates/EntityPirate.java` | 12-26 | idem |
| pirates | archer | raid | `raider/pirates/EntityArcherPirateRaider.java` | 11-23 | constructeur seul |
| pirates | archer | camp | `camp/pirates/EntityArcherPirate.java` | 12-24 | constructeur seul |

36 lignes. `tests::every_file_is_distinct_and_carries_a_line_span` refuse une
ligne manquante ou dupliquée ; `tests::every_file_names_the_class_the_table_declares`
refuse une ligne qui nomme une autre classe que celle de `KINDS`.

## 5. « Le camp auquel il appartient » : il n'existe pas

Trois mesures, indépendantes :

1. **Aucune classe de camp.** `find . -iname '*camp*' -name '*.java'` rend trois
   fichiers, aucun n'est un objet possédé par un raider : `ItemSupplyCampDeployer`
   (le camp **du joueur**), `CampWalkAI` (le but de marche),
   `IColonyCampFireRaidEvent` (l'événement du feu de camp).
2. **Aucun champ de camp.** Les trois champs qui attachent un mob à quelque chose
   sont sur `AbstractEntityMinecoloniesRaider` — `colony` (`:84`), `eventID`
   (`:104`), `spawnPos` (`:86`) — donc **raid seulement**. La classe de camp
   (`AbstractEntityMinecoloniesMonster`, 422 lignes) n'a **que** `spawnPos`.
3. **Aucun spawn par du code.** Les 18 types de camp sont absents de
   `ModEntities.getRaiders()` (`:125-148` : 18 entrées, toutes de raid). Aucun
   événement de raid ne les nomme. Aucun JSON de `data/minecolonies/` ne les
   nomme, alors que `data/minecolonies/structures/camps/` contient bien six
   structures (deux camps barbares, un camp désert, les pyramides amazones et
   égyptiennes).

**Le camp d'un mob de camp, c'est une boîte de 21 × 11 × 21 blocs** autour de son
point de spawn (`CampWalkAI.java:48-54`), parcourue toutes les 600 tiques à
0,6 de vitesse dans un rayon de 10. `camp::camp_marche` l'assemble (les deux types
`CampFacts` / `CampMemory` n'avaient aucun appelant hors des tests de l'autre
module) ; `camp::taille_de_la_boite` en donne les dimensions.

Et son unique porte d'entrée est un **œuf créatif** : `camp::OEUFS`, 18 lignes,
`ModItemsInitializer.java:386-460`. C'est la découverte de cette tranche.

## 6. Les trois vraies différences entre un camp et son raid jumeau

Sur 18 paires, **3** divergent, et ce sont **les trois classes d'un seul peuple** :
les nordiques. Les deux constantes qui font la différence sont déclarées **dans
la classe de raid du chef** (`raider/norsemen/EntityNorsemenChiefRaider.java:20-21`)
et importées par les deux autres classes de raid ; **aucune classe de camp ne les
importe**.

| Cellule | Raid | Camp | Source |
| --- | --- | --- | --- |
| chef nordique | armure `difficulty × 2 + 15`, vie **inchangée** | armure `difficulty × 2`, vie × 1,5 | `EntityNorsemenChiefRaider.java:38-41` contre `EntityNorsemenChief.java:32-35` |
| combattant nordique | vie ÷ 1,25, armure **15** | règle de base | `EntityShieldmaidenRaider.java:31-32` contre `EntityShieldmaiden.java` (aucun `initStatsFor`) |
| archer nordique | vie ÷ 1,25 | règle de base | `EntityNorsemenArcherRaider.java:30` contre `EntityNorsemenArcher.java` (aucun `initStatsFor`) |

Conséquences numériques à difficulté 2, tenues par
`tests::the_norsemen_camps_do_not_divide_their_health` et
`tests::the_norsemen_camp_chief_gets_the_plain_chief_rule` :

| Cellule | Camp (PV / armure) | Raid (PV / armure) |
| --- | --- | --- |
| chef nordique | **31,5 / 4,2** | 21 / 19,2 |
| combattant nordique | **21 / 2,1** | 16,8 / 15 |
| archer nordique | **21 / 2,1** | 16,8 / 2,1 |

Le chef est le piège : son camp ne perd pas seulement les 15 d'armure, il gagne
la multiplication de vie du chef ordinaire. Une lecture qui ne regarde que
`shieldmaiden` et `norsemenarcher` conclut « deux divergences » et se trompe
d'une classe.

Les 15 autres paires répondent la même variante des deux côtés. Un chef reste un
chef, une momie reste une momie.

## 7. Ce que la source fait et qu'on n'attendait pas

| Mesure | Où | Ce que ça change pour le port |
| --- | --- | --- |
| Les 18 camps reçoivent le constructeur d'attributs du **raider** | `MineColonies.java:241-258` | sans effet (`static`), mais ne pas « corriger » sans le dire : les deux rendent 70 et 0,25 |
| Les **36** `entity_type/*.json` disent `minecraft:zombie` | `data/minecolonies/horizon/entity_type/` | or `types::template_for` répond `skeleton` pour 16 lignes et `drowned` pour 6. Divergence **globale**, pas propre aux camps ; appartient à `entity_mobs/MANQUANT.md` §8 |
| Les 4 `package-info.java` de `camp/` déclarent le paquet **raider** | `camp/{barbarians,egyptians,norsemen,pirates}/package-info.java` | copie de dossier non corrigée dans Java ; aucun effet sur le port |
| `camp/amazons/` et `camp/drownedpirates/` n'ont **pas** de `package-info` | idem | 4 package-info de camp, pas 6 |
| Un camp **ne despawn jamais** | pas de `removeWhenFarAway` dans sa hiérarchie ; `setPersistenceRequired` (`Monster:97`) | là où un raid s'en va à 36 000 tiques (30 min) ou sans colonie (`Raider:201-205`, `:219-222`) |
| 15 types de dégâts pour 18 camps | `DefaultDamageTypeProvider.java:67-85` | les 3 pirates noyés de camp n'en ont pas — les 18 raids, si |
| 3 noms d'œufs sont irréguliers | `barbarcheregg`, `barbchiefegg`, `piratecaptainegg` | ne pas les « réparer » |
| La cadence doublée des archères amazones n'est **jamais lue** | `grep -rn getAttackDelayModifier` = 3 occurrences, 0 appel | déjà relevé par `entity_mobs_behaviour::fight` ; la colonne reste juste |

## 8. Vérification

```text
$ ssh deb '/home/zaccou/bin/module-check camps'
test result: ok. 70 passed; 0 failed; 0 ignored; 0 measured; 7718 filtered out
module-check: VERT (camps)
```

**VERT : 70 tests passent, 0 échec.** Le motif `camps` prend mes 66 tests plus
quatre tests d'autres modules dont le nom contient « camp » (dont ceux de
`entity_mobs::stats::camp_stats`, que ce module appelle) — ils sont verts aussi.

`module-check` compile le module **seul contre `src/lib.rs` à HEAD**, sous le
verrou partagé : c'est la vérification qui fait foi ici. Le `port-check` du crate
entier, lui, a été rouge treize fois de suite pendant que j'écrivais, toujours sur
des dossiers d'autres agents (`api_impl`, `building_events_api`, `util_api`,
`crafting_api`, `buildings_core`, `compat_mods`…) et **jamais** sur `src/camps`.

### La relecture hors arbre, et l'erreur qu'elle a trouvée

Le module a été relu hors de l'arbre de travail (`src/lib.rs` remis à HEAD +
`src/camps` seul, puis `cargo test --lib camps`) : **5 tests rouges, tous sur la
même question** — combien de peuples ont une cellule de raid qui diverge de sa
cellule de camp. J'avais écrit **deux**.

**La source tranche : trois.** `camp/norsemen/EntityNorsemenChief.java:32-35`
applique la règle de chef ordinaire (armure `difficulty * CHIEF_BONUS_ARMOR`,
vie × 1,5) alors que `raider/norsemen/EntityNorsemenChiefRaider.java:38-41` applique
la règle nordique (`+ BASE_NORSE_ARMOR`, vie inchangée). Le chef est le cas qu'on
rate en ne regardant que les deux classes de camp qui n'ont aucun `initStatsFor`.

C'était **mon test et ma prose qui étaient faux**, pas la table :
`entity_mobs::types::KINDS` portait déjà `Variant::NorsemenChief` pour le raid et
`Variant::Chief` pour le camp. J'ai corrigé aux endroits où l'erreur était écrite :

| Endroit | Correction |
| --- | --- |
| `tests::only_two_twins_differ…` | renommé `the_whole_norsemen_people_diverges_and_no_other_cell_does`, attend 3 noms triés |
| `tests::the_two_divergences…` | renommé `the_three_divergences_are_the_variant_column_only`, boucle sur 3 noms |
| `tests::the_sixteen_other_twins…` | renommé `the_fifteen_other_twins_are_identical`, attend 15 |
| `tests::camp_stats_norsemen_chief_adds_fifteen_armour…` | remplacé par `the_norsemen_camp_chief_gets_the_plain_chief_rule` : **31,5 PV / 4,2 d'armure / 5 dégâts**, et le raid nordique en regard (21 / 19,2) pour montrer l'écart |
| `tests::the_amazon_chief_armour…` | l'armure du chef nordique de camp vaut **4,2** comme celle du barbare, pas 19,2 |
| `tests::every_camp_variant…` | renommé `…except_the_three_norsemen`, et nomme les trois paires (`NorsemenChief`/`Chief`, `Shieldmaiden`/`None`, `NorsemenArcher`/`None`) |
| `mod.rs` §« trois différences », `peuples.rs` (`ecart`), `camp.rs`, `MANQUANT.md` §6, §6 ci-dessus | 2 → 3, 16 → 15, et le chef ajouté aux tableaux |

**Aucune attente n'a été réécrite pour faire passer un test** : les trois lectures
concordent maintenant avec `camp/norsemen/EntityNorsemenChief.java:32` et
`raider/norsemen/EntityNorsemenChiefRaider.java:38`, citées dans les tests.

### Ce que le crate entier disait, pour mémoire

Le seul blocage stable du crate était hors de mon dossier : `src/api_impl/api.rs:25`
et `src/api_impl/tests.rs:10` importent `mod_api::IdentifierError`, absent de la
racine de `mod_api` — `horizon-mod-vocab/src/exports/horizon_world.rs:4` réexporte
`Identifier` sans son erreur, alors que le type existe
(`horizon-core/src/identifier.rs:13`). Soit ce fichier d'exports ajoute la ligne
(côté SDK), soit `api_impl` cesse de nommer le type.

**`src/camps` n'importe pas `mod_api` du tout** : il ne fait que lire trois
modules existants et rendre des valeurs, et n'ajoute donc aucune surface d'API.

## 9. Ce que ce module ne fait pas

Il ne spawn rien (l'œuf est un item, pas un hook), ne tick rien, n'écrit aucun
`data/`. Les trous sont dans `MANQUANT.md` — et **aucun n'est un manque du SDK**.
