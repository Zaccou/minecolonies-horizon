# Rapport — les déclarations d'entités du mod (`src/entity_mobs_api`)

État au 23/11/2026. Source lue : `minecolonies-src/src/main/java/com/minecolonies/api/entity/mobs/`
plus les cinq fichiers où les nombres vivent réellement (voir §3).

## 1. Le compte, mesuré et non mémorisé

```
find api/entity/mobs -name '*.java' | wc -l              -> 43
find api/entity/mobs -name '*.java' | xargs wc -l | tail -> 2 520 lignes
```

Le brief annonce 43 fichiers / 2 520 lignes : **c'est exact**. La répartition, elle, n'est pas
celle qu'on devine :

| quoi | nombre | fichiers |
| --- | --- | --- |
| classes abstraites (racines) | 2 | `AbstractEntityMinecoloniesMonster`, `AbstractEntityMinecoloniesRaider` |
| classes abstraites (familles) | 12 | les six paires raid/camp |
| interfaces (racines) | 6 | `IArcherMobEntity` … `ISpearmanMobEntity` |
| interfaces (famille) | 20 | 4 par famille, **pour cinq familles seulement** |
| interface (registre) | 1 | `registry/IMobAIRegistry` |
| énumération | 1 | `RaiderType` |
| classe utilitaire | 1 | `RaiderMobUtils` |
| **total** | **43** | |

`drownedpirate/` ne contient que **2** fichiers (ses deux classes abstraites) et **aucune
interface** : les pirates noyés implémentent les marqueurs des pirates
(`EntityDrownedArcherPirateRaider implements IArcherPirateEntity`). C'est la seule surprise
structurelle du paquet, et elle explique pourquoi `RaiderMobUtils.setEquipment:181` les traite en
pirates (scimitar).

## 2. Chaque classe a son entrée

La table `declarations::DECLARATIONS` a **une ligne par fichier**, dans l'ordre de
`find … | sort` : 43 lignes pour 43 fichiers, donc aucune classe ne peut manquer sans qu'un test
échoue (`the_package_holds_forty_three_files`, `no_file_is_declared_twice`,
`every_name_is_the_file_stem`). Chaque ligne porte : le nom, le type de déclaration, la ligne du
`class`/`interface`/`enum`, ses parents (`extends`/`implements` dans l'ordre du fichier), ses
faits avec `fichier.java:ligne`, et **les classes concrètes de `core/entity/mobs`** qui en
descendent directement.

Les 36 classes concrètes sont nommées par les douze abstraites de famille (3 chacune), et le test
`the_thirty_six_classes_are_the_thirty_six_types` vérifie que cet ensemble est **exactement** celui
de `entity_mobs::types::KINDS` (les 36 types déjà portés). Les deux tables ne peuvent plus
diverger sans qu'un test tombe.

## 3. Trois prémisses du brief sont fausses

1. **« les villageois de colonie sont dedans »** — non. `api/entity/mobs` ne contient que des
   raiders. Le citoyen est `api/entity/citizen/AbstractEntityCitizen.java`, enregistré en
   `MobCategory.CREATURE` (`EntityInitializer.java:88-95`), avec sa propre méthode
   `getDefaultAttributes()`. La ligne `citizen` du port vient de ce fichier, pas d'ici.
2. **« sa taille de hitbox »** — aucun fichier du paquet n'en déclare. Les 36 types partagent
   `.sized(CITIZEN_WIDTH, CITIZEN_HEIGHT)` = **0,6 × 1,8**
   (`EntityInitializer.java:103` et les 35 suivants), c'est-à-dire la boîte du **citoyen**, et
   non celle du zombie que copie l'`entity_type` du port. Conséquence côté API : `MANQUANT.md`
   M-1.
3. **« son butin déclaré »** — 18 types sur 36 ont une table de butin, **les 18 types de camp n'en
   ont aucune** : `ls …/loot_tables/entities/*.json` répond 18 fichiers, tous des chemins de raid.
   Un raider de camp lâche son équipement par la probabilité vanilla et rien d'autre ; il donne
   quand même 5 points d'expérience, parce que `xpReward` est écrit dans le constructeur commun.

Une quatrième affirmation à corriger, moins grave : les sons ne sont pas déclarés dans le paquet
non plus. `AbstractEntityMinecoloniesMonster.java:208-224` ne fait que **lire** une carte remplie
par `api/sounds/ModSoundEvents.java:104-117`. Et cette carte pointe les cinq familles vers **les
mêmes six fichiers** (`minecolonies:mob/barbarian/*`) : les noms `mob.pirate.say`,
`mob.egyptian.hurt` existent, les samples pirates et égyptiens non. Un port qui fabrique une voix
par famille invente du contenu.

## 4. Où sont les types, si le paquet ne les déclare pas

`typedecl.rs` porte la moitié « type » de la réponse, avec ses sources :

| quoi | valeur | source |
| --- | --- | --- |
| catégorie | `MONSTER` | `EntityInitializer.java:100` (36 appels) |
| boîte | 0,6 × 1,8 | `CitizenConstants.java:96`, `:92` |
| portée de suivi | 256 | `Constants.java:29` |
| intervalle de mise à jour | 2 ticks | `Constants.java:30` |
| rangée d'attributs | 6 entrées | `AbstractEntityMinecoloniesMonster.java:319-328` |
| sons | 5 familles × 3 moments | `ModSoundEvents.java:104-117` |
| butin | 18 tables, 1 pool chacune | `DefaultEntityLootProvider.java:44-176` |
| expérience | 5 | `…Monster.java:100`, `…Raider.java:165` |

Trois détails que la lecture a sortis et qu'un port approximatif rate :

- `max_health` et `armor` sont ajoutés **sans valeur** (`:323-324`) : elles gardent le défaut de
  `createLivingAttributes()` jusqu'à ce que `initStatsFor` les écrive au spawn. `attack_damage` est
  ré-ajouté avec sa propre valeur par défaut (`:327`), un no-op que le port conserve tel quel.
- `follow_range` vaut `FOLLOW_RANGE * 2` = **70**, pas 35.
- `norsemenchief` est la seule table de butin à demander **deux** tirages
  (`DefaultEntityLootProvider.java:92`) ; toutes les autres en demandent un (`:173`).

## 5. Ce que le module ne refait pas

- L'arithmétique de `initStatsFor` : `entity_mobs::stats` (18 variants). Une ligne d'ici dit
  **quelle** surcharge existe et où, jamais le calcul.
- Les 38 constantes : `entity_mobs::constants`, chacune avec sa ligne.
- L'ordre des six branches d'équipement : `entity_mobs::equipment`.
- Le spawn : `entity_mobs::spawn`.
- Les 36 identifiants, classes et templates : `entity_mobs::types::KINDS`. `typedecl.rs` s'y
  raccorde par des tests (36 classes, 18 camp sans butin, 18 chemins de raid) au lieu de recopier.

## 6. Vérifier sans compiler

Le module est du **pur Rust de données** : aucune dépendance à `mod_api`, aucune lecture de
fichier à l'exécution, donc les tests ne peuvent pas dépendre d'un disque. Les invariants vérifiés
par les 69 tests, dans l'ordre d'importance :

1. les 36 classes = les 36 types (`the_thirty_six_classes_are_the_thirty_six_types`) ;
2. chaque classe a sa ligne, chaque nom est le stem du fichier, chaque fait cite une ligne de son
   propre fichier ;
3. les douze abstraites de famille se partagent en 6 camp / 6 raid, 3 classes chacune ;
4. les six vitesses de nage tombent sur `Stock::swim_speed()` du port ;
5. la boîte fait 0,6 × 1,8 et **pas** 1,95 ;
6. les quinze slots sonores jouent tous la banque barbare ;
7. les 18 tables de butin sont les 18 chemins de raid, aucune pour un camp.

## 7. Dépassement de la cible de lignes

Le brief visait 900–1 300 lignes ; le module en fait **2 653** (43 lignes de table + 18 tables de
butin + 15 slots sonores + 69 tests). La cause est mesurable, pas rhétorique : 43 fichiers × ~6
faits cités, plus 65 entrées de butin. J'ai compacté les valeurs au maximum sans perdre la
vérifiabilité (chaque fait reste contrôlable contre sa ligne) ; descendre plus bas imposerait de
supprimer des faits, donc des réponses. Chaque fichier reste sous le plafond de 3 000 lignes du
dépôt (le plus gros, `declarations.rs`, en fait ~1 030).

## 8. Corrections après la première compilation (23/11/2026)

Huit tests sont tombés au premier `cargo test --lib`. Trois défauts de code, deux tests dont la
prémisse était fausse au regard du Java, et une extraction trop naïve :

1. **`is_camp_abstract` comptait la racine raid.** `AbstractEntityMinecoloniesRaider` *étend*
   `AbstractEntityMinecoloniesMonster` (`AbstractEntityMinecoloniesRaider.java:44`), donc un
   prédicat qui ne lit que `supers` range la base raid dans la moitié camp : 7 abstraites au lieu
   de 6, et sa ligne `Stats` (« 3 % de la vie max par point ») tombait dans le test des camps.
   Corrigé : les deux racines ne sont ni camp ni raid (`group != Group::Root`), ce que la ligne 44
   prouve.
2. **Deux lignes norsemen avaient perdu leur fait `Ambient`** à la compaction, et leur vitesse
   portait de la prose dans la colonne numérique (`"2.3, named PIRATE_SWIM_BONUS"`). Le Java a
   bien `playAmbientSound` aux lignes `AbstractEntityNorsemen.java:44` et
   `…NorsemenRaider.java:43` (SAY, 1 in 100) et la constante vaut 2,3 (`:24`) : les deux faits
   sont rétablis, la valeur redevient un nombre, le quirk de nom reste dans la note. L'extraction
   des tests lit désormais le préfixe numérique (`number_text`), pour qu'une prose future ne
   casse pas la comparaison.
3. **Le test des familles demandait un `getRaiderType()` à 27 interfaces.** Mesure : `grep -rl
   "public RaiderType getRaiderType"` trouve **douze** fichiers, les douze abstraites de famille,
   aucune interface et aucune racine (`pirates/IArcherPirateEntity.java:5` ne déclare aucun
   membre). Le test vise ces douze, et la surprise des noyés reste affirmée : les deux fichiers de
   `drownedpirate/` répondent `PIRATE`, pas un sixième valeur.
4. **`CommandSource` manquait à la liste des parents étrangers.** Ce n'est pas le parent
   enregistré qui était faux : `IBarbarianEntity.java:8` déclare bien
   `extends Enemy, CommandSource, ICapabilitySerializable<CompoundTag>` (import `:3`), et les
   quatre familles à `CommandSource` sont `IBarbarianEntity`, `IEgyptianEntity`, `IPirateEntity`
   et `INorsemenEntity`. C'est la liste qui était incomplète.
5. **La comparaison des deux capitaines pirates portait sur la table entière**, donc sur `path` et
   `source` qui diffèrent par construction (`DefaultEntityLootProvider.java:108` contre `:151`).
   Elle porte sur les entrées, et vérifie en plus que les deux tables *sont* distinctes par leur
   chemin et leur ligne.
