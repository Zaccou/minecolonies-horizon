# RAPPORT — T2 du poste 1 : les 36 types de raider et leur équipement

Livré dans `src/entity_mobs/` : `types.rs` (1 847 L), `equipment.rs` (743 L), `MANQUANT.md`.
**40 tests** (25 + 15), aucun n'a été exécuté — voir §7, la tranche interdisait toute compilation.

Ce que la tranche devait produire : les 36 identifiants, leur famille, leur rôle, leur équipement,
leur type de dégâts et leur `damage_type`. **Une table, pas 36 classes** : 14 colonnes × 36 lignes,
et quatre fonctions de lecture (`identifier`, `damage_type`, `ranged`, `equipment_of`).

---

## 1. Prémisses du brief : deux fausses, deux fausses attentes

### 1.1 Fausse — `ModEntities.java` n'est pas dans `api/entity/mobs/`

Le brief cite `api/entity/mobs/ModEntities.java:37-148`. Mesuré :

```sh
$ find minecolonies-src -name 'ModEntities.java'
src/main/java/com/minecolonies/api/entity/ModEntities.java     # un seul fichier
```

Il est un paquet **au-dessus** de `mobs/`. `GAP_RAIDS.md:311` donnait déjà le bon chemin ; seule la
ligne du brief était courte. Toutes les citations de `types.rs` portent `api/entity/ModEntities.java:NN`.
Même piège que T1 avec `RaiderConstants` : le lot a deux fichiers « à la mauvaise place », et les
deux sont hors de `api/entity/mobs/`.

### 1.2 Fausse — « un chef porte toujours 5 pièces » et « un pirate jamais d'arc »

Les deux attentes de test du brief (`GAP_RAIDS.md:563`) sont contredites par le fichier qu'elles
citent. `RaiderMobUtils.setEquipment` est une chaîne `if/else if` : **la première branche qui
répond gagne**, et trois classes répondent à deux branches.

| Attente du brief | Mesure | Types |
|---|---|---|
| « un chef porte toujours 5 pièces » | **6 des 12** chefs portent 5 ; les 6 autres en portent **1** | 5 → `chiefbarbarian`, `chiefpirate`, `drownedchiefpirate` + leurs 3 camps. 1 → `amazonchief`, `pharao`, `norsemenchief` + leurs 3 camps |
| « un pirate jamais d'arc » | **2 des 6** pirates portent un **arc** et pas de cimeterre | `archerpirate`, `drownedarcherpirate` (+ 2 camps) |
| « un archer toujours un arc » | **14 arcs et 2 sceptres** — et les deux sceptres *sont* des arcs | mais pour une raison que le brief ne dit pas : `amazonchief` et `pharao` sont des archers, et `ItemPharaoScepter extends BowItem` |

Pourquoi, en une ligne chacun :

- `amazonchief` : `IAmazonChief extends IChiefMobEntity, IArcherAmazon` (`amazons/IAmazonChief.java:8`)
  → la branche archer (`:165-168`) est **au-dessus** de la branche chef (`:173-180`) ;
- `pharao` : `IPharaoEntity extends IChiefMobEntity, IArcherMummyEntity` (`egyptians/IPharaoEntity.java:5`),
  mais la branche sceptre (`:161-164`) est **au-dessus** de la branche archer ;
- `norsemenchief` : `INorsemenChiefEntity` est **dans la première branche** (`:157`
  `IMeleeBarbarianEntity || IMeleeNorsemenEntity || INorsemenChiefEntity`) → hache de pierre, pas
  d'épée de chef ;
- `archerpirate` : `IArcherPirateEntity extends IPirateEntity, IArcherMobEntity`
  (`pirates/IArcherPirateEntity.java:5`), et `:165` passe avant `:181` ;
- `mummy` : **rien du tout**, et c'est le cas le plus contre-intuitif — aucune branche ne teste
  `IMeleeMobEntity` seul ; la première nomme deux familles (`IMeleeBarbarianEntity`,
  `IMeleeNorsemenEntity`) et la momie est `IMeleeMummyEntity extends IEgyptianEntity, IMeleeMobEntity`
  (`egyptians/IMeleeMummyEntity.java:8`). Une momie se bat à mains nues, et rien dans
  `equipment.rs` ne l'« améliore ».

Les tests de `equipment.rs` **tiennent la mesure, pas l'attente** : `the_five_piece_chiefs_are_the_barbarian_and_the_two_captains`,
`a_pirate_archer_holds_a_bow_and_never_a_scimitar`, `the_mummy_holds_nothing_on_either_side`.

### 1.3 Fausse — la divergence `scimitar` / `iron_scimitar` n'existe pas

`GAP_RAIDS.md:428-429` : « le port nomme l'épée `iron_scimitar` là où Java enregistre `scimitar` —
divergence de contenu à trancher ». Mesure :

```sh
$ grep -n 'scimitar' ModItemsInitializer.java
260:  registry.register(new ResourceLocation(Constants.MOD_ID, "iron_scimitar"), ModItems.scimitar);
```

Java enregistre **`iron_scimitar`**. Le port a `data/minecolonies/horizon/item/iron_scimitar.json`.
Il n'y a rien à trancher ; il n'y a pas de 3ᵉ ligne « à décider » pour l'orchestrateur.

### 1.4 Incomplète — « 33 `damage_type` » est vrai, mais ne dit pas lesquels manquent

18 de raid + 15 de camp = 33, mesuré. Mais il y a **36 types**, et les 3 qui n'ont pas de
`damage_type` sont **les camps noyés** : `campdrownedpirate`, `campdrownedarcherpirate`,
`campdrownedchiefpirate`.

Preuve : le bloc camp du provider fait 15 entrées (`sed -n '67,85p' | grep -c 'Map.entry'` = 15) et
`grep -rn 'CAMP_DROWNED'` ne rend jamais de constante `DamageSourceKeys`. En Java, leur coup de mêlée
demande `minecolonies:campdrownedpirate`, que `damageSources().source(key)` refuse par
`getHolderOrThrow` — le défaut est **dans Java**, et le port ne l'imite pas : `Kind::damage_type()`
répond `None` pour ces trois lignes plutôt que d'inventer un id. Décision demandée en
`MANQUANT.md` §2.2.

Conséquence pour T5, à ne pas découvrir en cours de route : `entity_hurt` répond `None` sur un
`damage_type` non enregistré (`host/entities.rs:609`), donc **sans les 33 fichiers `data/`, la mêlée
d'un raid ne blesse personne** — 20 des 36 types frappent au corps à corps, dont 18 avec un type
déclaré. Les archers ne sont pas bloqués : leur flèche porte
`minecraft:arrow`, un type vanilla (`RaiderRangedAI.java:106-123`) — et c'est aussi pourquoi un
`damage_type` par type de raider n'est *pas* l'arme des 16 archers, ce que le nom de la colonne
pourrait laisser croire.

### 1.5 Ce que le brief avait raison de dire

- **36 types, 18 + 18** : vérifié, `grep -c 'MobCategory.MONSTER' EntityInitializer.java` = **36**,
  et 18 + 18 fichiers concrets par `find`/`grep -c`.
- **26 interfaces marqueurs** : vérifié (`find api/entity/mobs -name 'I*.java'` = 27, dont
  `registry/IMobAIRegistry` qui n'est pas un marqueur). Détail utile : la 26ᵉ,
  `ICustomAttackSound`, n'est **pas** un marqueur de raider — elle est implémentée par
  `SpearEntity` (`core/entity/other/SpearEntity.java`), donc c'est T5 et pas T2.
- **`minecolonies:amazon` est l'archer** : le brief ne le dit pas, `EntityInitializer.java:171-175`
  le dit — `"amazon"` est construit avec `EntityArcherAmazonRaider::new`, et il n'existe **aucun**
  amazone de mêlée dans l'arbre. La ligne `amazon` de la table porte `Role::Archer` + un délai de
  tir ×2 (`EntityArcherAmazonRaider.java:25-27`) ; un port qui lit l'id et suppose une épée donne
  aux amazones l'équipement et l'IA d'un barbare.

---

## 2. Les 36 types — le tableau demandé

Colonnes : `id` = `minecolonies:<path>` ; `init.` = la ligne du `build(...)` dans
`apiimp/initializer/EntityInitializer.java` ; `decl.` = la déclaration du champ dans
`api/entity/ModEntities.java` ; `variant` = le `initStatsFor` de T1 (`stats::Variant`) ;
`dmg` = la ligne de `core/generation/defaults/DefaultDamageTypeProvider.java`, `—` quand Java n'en
déclare pas. `arc` = le marqueur `IArcherMobEntity`, qui n'est **pas** le rôle : quatre chefs le
portent aussi.

### 2.1 Les 18 types de raid, dans l'ordre de `ModEntities.getRaiders()` (`:125-148`)

| # | id | classe Java | init. | decl. | stock | rôle | arc | variant | équipement | dmg |
|--:|---|---|---|---|---|---|:--:|---|---|---|
| 1 | `barbarian` | `EntityBarbarianRaider` | :99-103 | :37 | Barbarian | Melee | – | `None` | hache de pierre | :51 |
| 2 | `archerbarbarian` | `EntityArcherBarbarianRaider` | :105-109 | :39 | Barbarian | Archer | ✔ | `None` | arc | :48 |
| 3 | `chiefbarbarian` | `EntityChiefBarbarianRaider` | :111-115 | :41 | Barbarian | Chief | – | `Chief` | épée de chef + 4 mailles | :52 |
| 4 | `amazon` | `EntityArcherAmazonRaider` | :171-175 | :63 | Amazon | **Archer** | ✔ | `None` | arc (délai ×2) | :45 |
| 5 | `amazonspearman` | `EntityAmazonSpearmanRaider` | :177-181 | :65 | Amazon | Spearman | – | `None` | lance | :47 |
| 6 | `amazonchief` | `EntityAmazonChiefRaider` | :183-187 | :67 | Amazon | Chief | **✔** | `AmazonChief` | **arc** | :46 |
| 7 | `mummy` | `EntityMummyRaider` | :153-157 | :51 | Egyptian | Melee | – | `None` | **rien** | :55 |
| 8 | `archermummy` | `EntityArcherMummyRaider` | :159-163 | :55 | Egyptian | Archer | ✔ | `None` | arc | :49 |
| 9 | `pharao` | `EntityPharaoRaider` | :165-169 | :53 | Egyptian | Chief | **✔** | `Pharao` | **sceptre** | :58 |
| 10 | `pirate` | `EntityPirateRaider` | :117-121 | :43 | Pirate | Melee | – | `None` | cimeterre | :59 |
| 11 | `archerpirate` | `EntityArcherPirateRaider` | :123-127 | :47 | Pirate | Archer | ✔ | `None` | **arc** | :50 |
| 12 | `chiefpirate` | `EntityCaptainPirateRaider` | :129-133 | :45 | Pirate | Chief | – | `PirateCaptain` | cimeterre + 4 pièces tirées | :53 |
| 13 | `shieldmaiden` | `EntityShieldmaidenRaider` | :210-214 | :59 | Norsemen | Melee | – | `Shieldmaiden` | hache de pierre | :60 |
| 14 | `norsemenarcher` | `EntityNorsemenArcherRaider` | :216-220 | :57 | Norsemen | Archer | ✔ | `NorsemenArcher` | arc | :56 |
| 15 | `norsemenchief` | `EntityNorsemenChiefRaider` | :222-226 | :61 | Norsemen | Chief | – | `NorsemenChief` | **hache de pierre** | :57 |
| 16 | `drownedpirate` | `EntityDrownedPirateRaider` | :235-239 | :81 | Drowned | Melee | – | `Drowned` | cimeterre | :63 |
| 17 | `drownedarcherpirate` | `EntityDrownedArcherPirateRaider` | :241-245 | :85 | Drowned | Archer | ✔ | `Drowned` | **arc** | :64 |
| 18 | `drownedchiefpirate` | `EntityDrownedCaptainPirateRaider` | :247-251 | :83 | Drowned | Chief | – | `DrownedCaptain` | cimeterre + 4 pièces tirées | :65 |

### 2.2 Les 18 types de camp, dans l'ordre d'enregistrement (`:255-361`)

Java n'a **pas** de liste de camps (`getRaiders()` n'en contient aucun) : l'ordre vérifiable est
celui de `EntityInitializer`, et un test refuse qu'il dérive.

| # | id | classe Java | init. | decl. | stock | rôle | arc | variant | équipement | dmg |
|--:|---|---|---|---|---|---|:--:|---|---|---|
| 19 | `campbarbarian` | `EntityBarbarian` | :255-259 | :89 | Barbarian | Melee | – | `None` | hache de pierre | :71 |
| 20 | `camparcherbarbarian` | `EntityArcherBarbarian` | :261-265 | :91 | Barbarian | Archer | ✔ | `None` | arc | :73 |
| 21 | `campchiefbarbarian` | `EntityChiefBarbarian` | :267-271 | :93 | Barbarian | Chief | – | `Chief` | épée de chef + 4 mailles | :72 |
| 22 | `camppirate` | `EntityPirate` | :273-277 | :95 | Pirate | Melee | – | `None` | cimeterre | :79 |
| 23 | `camparcherpirate` | `EntityArcherPirate` | :279-283 | :99 | Pirate | Archer | ✔ | `None` | arc | :80 |
| 24 | `campchiefpirate` | `EntityCaptainPirate` | :285-289 | :97 | Pirate | Chief | – | `PirateCaptain` | cimeterre + 4 pièces tirées | :81 |
| 25 | `campamazon` | `EntityArcherAmazon` | :291-295 | :101 | Amazon | **Archer** | ✔ | `None` | arc (délai ×2) | :67 |
| 26 | `campamazonspearman` | `EntityAmazonSpearman` | :297-301 | :103 | Amazon | Spearman | – | `None` | lance | :69 |
| 27 | `campamazonchief` | `EntityAmazonChief` | :303-307 | :105 | Amazon | Chief | **✔** | `AmazonChief` | **arc** | :68 |
| 28 | `campmummy` | `EntityMummy` | :309-313 | :107 | Egyptian | Melee | – | `None` | **rien** | :75 |
| 29 | `camparchermummy` | `EntityArcherMummy` | :315-319 | :111 | Egyptian | Archer | ✔ | `None` | arc | :76 |
| 30 | `camppharao` | `EntityPharao` | :321-325 | :109 | Egyptian | Chief | **✔** | `Pharao` | **sceptre** | :77 |
| 31 | `campshieldmaiden` | `EntityShieldmaiden` | :327-331 | :115 | Norsemen | Melee | – | **`None`** | hache de pierre | :85 |
| 32 | `campnorsemenarcher` | `EntityNorsemenArcher` | :333-337 | :113 | Norsemen | Archer | ✔ | **`None`** | arc | :83 |
| 33 | `campnorsemenchief` | `EntityNorsemenChief` | :339-343 | :117 | Norsemen | Chief | – | **`Chief`** | hache de pierre | :84 |
| 34 | `campdrownedpirate` | `EntityDrownedPirate` | :345-349 | :119 | Drowned | Melee | – | `Drowned` | cimeterre | **—** |
| 35 | `campdrownedarcherpirate` | `EntityDrownedArcherPirate` | :351-355 | :123 | Drowned | Archer | ✔ | `Drowned` | **arc** | **—** |
| 36 | `campdrownedchiefpirate` | `EntityDrownedCaptainPirate` | :357-361 | :121 | Drowned | Chief | – | `DrownedCaptain` | cimeterre + 4 pièces tirées | **—** |

**Les deux asymétries de §2.5, tenues et testées** : `campshieldmaiden` et `campnorsemenarcher` sont
`Variant::None` là où `shieldmaiden` est `Shieldmaiden` et `norsemenarcher` `NorsemenArcher` — et
`campnorsemenchief` est **`Chief`**, pas `NorsemenChief` (`camp/norsemen/EntityNorsemenChief.java:32-35`
n'ajoute pas `BASE_NORSE_ARMOR = 15`). C'est T1 qui porte les nombres ; T2 porte **le choix de la
ligne**.

### 2.3 Ce que la table ne stocke pas, et pourquoi

- **Les 36 lignes d'attributs** viennent de `AbstractEntityMinecoloniesRaider.getDefaultAttributes()`
  pour les 36 (`core/MineColonies.java:222-258`, 36 `event.put` mesurés) : aucune n'est recopiée.
- **Les textures** ne sont pas une liste de fichiers : le mob ne garde qu'un index
  (`AbstractEntityMinecoloniesMonster.java:61`), donc `Stock::texture_roll` ne porte que le **tirage**
  — 3 (norsemen), 4 (pirates, noyés), aucun (amazone, barbare, égyptien) — avec la nuance que le
  pirate de raid tire lui-même (`AbstractEntityPirateRaider.java:47`) là où les autres passent le
  compte au constructeur (`Monster:114-116`).
- **Les sons** ne sont pas dans la table : présentation, refusée (poste 11).

---

## 3. L'équipement par type — la branche, et l'ordre

`equipment_for(family, role) -> Vec<Equipped>`, chaque pièce portant son `fichier.java:ligne`. Le
cinquième et dernier paramètre de la décision est l'ordre :

| Branche | Condition Java | Équipement | Ligne | Qui, dans la table |
|---|---|---|---|---|
| 1 | `IMeleeBarbarianEntity \|\| IMeleeNorsemenEntity \|\| INorsemenChiefEntity` | `minecraft:stone_axe` (main) | :157-160 | `barbarian`, `shieldmaiden`, `norsemenchief` + 3 camps |
| 2 | `IPharaoEntity` | `minecolonies:pharaoscepter` (main) | :161-164 | `pharao`, `camppharao` |
| 3 | `IArcherMobEntity` | `minecraft:bow` (main) | :165-168 | **14 types** : les 12 archers + `amazonchief`, `campamazonchief` ; les 2 pharaons sont déjà pris par la branche 2 |
| 4 | `ISpearmanMobEntity` | `minecolonies:spear` (main) | :169-172 | `amazonspearman`, `campamazonspearman` |
| 5 | `IChiefBarbarianEntity` | `minecolonies:chiefsword` + 4 `minecraft:chainmail_*` | :173-180 | `chiefbarbarian`, `campchiefbarbarian` |
| 6 | `IPirateEntity` | `minecolonies:iron_scimitar` ; + 4 pièces de pirate si `ICaptainPirateEntity` | :181-201 | `pirate`, `drownedpirate`, `chiefpirate`, `drownedchiefpirate` + 4 camps |
| — | aucune | rien | — | `mummy`, `campmummy` |

Détail des deux tirages et des deux ensembles (le seul aléa de la tranche) :

- `new Random().nextBoolean()` (`:186`) choisit entre le set 1 — `pirate_hat`, `pirate_top`,
  `pirate_leggins`, `pirate_boots` (`:188-191`, enregistrés `:282-285`) — et le set 2 — `pirate_cap`,
  `pirate_chest`, `pirate_legs`, `pirate_shoes` (`:195-198`, enregistrés `:287-290`). Les deux noms
  qui ne se ressemblent pas (`leggins` contre `legs`) sont **dans Java**, ce n'est pas une faute de
  frappe du port ;
- le tirage est **passé en argument** (`pirate_armour(first: bool)`, `equipment_with_roll`,
  `equipment_of`) : rien dans le module ne tire un dé ; un test, un replay ou une graine peut
  produire les deux sets.

**Pourquoi `(family, role)` suffit**, alors que Java teste des interfaces : sur les 36 lignes, la
paire détermine la branche, parce que le seul marqueur qui coupe les rôles est `IArcherMobEntity` et
que les deux chefs qui le portent appartiennent à des familles dont la branche chef est *plus bas*
que la branche archer (amazone) ou dont la branche sceptre est *plus haut* (égyptien). Les 5 cases
`(family, role)` qu'aucun type n'occupe — `(Amazon, Melee)` et les quatre `(famille, Spearman)` non
amazones — répondent ce que la chaîne d'interfaces répondrait : rien, et une lance. Un test
(`the_five_empty_cells_answer_what_the_interface_chain_would`) tient les 20 cases, main droite
unique garantie.

**Deux pièces manquent au contenu, pas au code** : `minecolonies:chiefsword` et
`minecolonies:pharaoscepter` n'ont pas de fichier `data/` (112 items mesurés, aucun des deux). Les
dix autres ids `minecolonies:` de l'équipement existent, et un test les `include_str!` — si le
dossier renomme un fichier, la compilation casse au lieu de faire apparaître un mob les mains vides.
`MANQUANT.md` §3 donne les deux fichiers à écrire, avec leurs statistiques Java exactes (l'épée de
chef **est** une épée en diamant ; le sceptre **est un arc** de 384 points de durée, malgré son nom).

---

## 4. Ce qui n'est pas exprimable sans une primitive du SDK

**Rien, pour T2.** Mesuré, primitive par primitive :

| Ce que T2 devait faire | Primitive | Verdict |
|---|---|---|
| identifier un type | `Identifier::from_parts` (`horizon-core/src/identifier.rs:33-46`) | présent |
| nommer un emplacement | `EquipmentSlot` (`horizon-core/src/equipment_slot.rs:3-12`) | présent |
| fabriquer une pièce | `ItemStack::of(ItemKey)` + `Host::item_key(&Identifier)` (`host/items.rs:22`) | présent — et **non appelé** ici : T2 rend des données |
| écrire les pièces sur un mob | `UnspawnedMobEdits::set_equipment` (`unspawned_mob.rs:56-61`) | présent, pour T3 |
| blesser avec un `damage_type` | `entity_hurt(.., damage_type: &str, ..)` (`host/entities.rs:609-619`) | présent, pour T5 |

T2 n'importe ni `Host`, ni `LevelRef`, ni un hook ; il n'ajoute rien à l'API et n'en demande rien.
Les deux manques sont **du contenu** (`data/`), et un troisième point est une **question de
sémantique** posée à l'orchestrateur :

1. `MANQUANT.md` §2 — 33 fichiers `data/minecolonies/damage_type/<path>.json` (`message_id`,
   `scaling: never`, `exhaustion: 0.1`, exactement ce que `new DamageType(msgId, NEVER, 0.1F)` écrit)
   + une décision pour les 3 camps noyés ;
2. `MANQUANT.md` §3 — `chiefsword.json`, `pharaoscepter.json` ;
3. `MANQUANT.md` §5 — **`a verifier`** : un `entity_type` qui copie un mob vanilla copie-t-il sa
   *classe* (donc un `minecraft:zombie` brûle au soleil, ce que Java ne fait pas) ? La page qui
   trancherait (`docs/modding/src/how-to/content-mods.md:552-553`) **n'est pas dans ce conteneur** :
   `docs/modding/` n'y existe pas, et je ne l'ai donc pas lue. Si la réponse est « oui », les
   substituts sont `minecraft:vindicator` et `minecraft:pillager` — un mot par ligne, aucun code.

---

## 5. Les deux modules, en une phrase chacun

- **`types.rs`** — `Kind` (14 colonnes) × 36 lignes, plus ce que Java en déduit : l'id
  (`identifier`), la clé de traduction (`name_key`), le `damage_type` (`damage_type`, `None` pour 3),
  les quatre questions d'IA que T7 lira (`selects_melee_ai`, `selects_ranged_ai`, `uses_float_goal`,
  `walks_toward_colony`) et la décision de template (`template`). Aucune arithmétique : les nombres
  sont dans T1, la table pointe dessus par `Variant`.
- **`equipment.rs`** — les 10 ids d'items avec leur ligne d'enregistrement, `equipment_for` (chaîne de
  branches dans l'ordre de Java), `pirate_armour` (le tirage, explicite), `equipment_of` (la porte
  d'entrée de T3), et `MISSING_ITEMS` pour les deux pièces que le contenu n'a pas.

Les quatre questions d'IA méritent d'être signalées, parce qu'elles ne se lisent pas sur le rôle :

| Méthode | Java | Conséquence |
|---|---|---|
| `selects_melee_ai` | `!(mob instanceof IArcherMobEntity)` (`MobAIRegistry:54`) | **20** types ; un spearman l'a **aussi** |
| `selects_ranged_ai` | `mob instanceof IRangedMobEntity` (`:55`) | **18** types = 16 archers + 2 spearmen |
| `uses_float_goal` | `!(mob instanceof AbstractDrownedEntityPirateRaider)` (`:49`) | les **3 noyés de raid seulement** ; les 3 camps noyés flottent |
| `walks_toward_colony` | `instanceof AbstractEntityMinecoloniesRaider` (`:56`) | les 18 raids, et **le même prédicat** décide la couleur du point sur la carte (`JourneymapPlugin.java:147`) |

---

## 6. Les 40 tests

25 dans `types.rs`, 15 dans `equipment.rs`. Ce qu'ils tiennent, par groupe :

**La table (9)** — 36 lignes, 18 + 18 ; paths uniques et namespacés ; les 18 de raid dans l'ordre de
`getRaiders()` ; les 18 de camp dans l'ordre d'enregistrement (lignes strictement croissantes, et
toutes avant le premier camp) ; chaque ligne cite `EntityInitializer` et `ModEntities` ; chaque
classe est un nom de classe ; le tag `data/minecolonies/tags/entity_types/raiders.json` (lu à la
compilation) contient exactement les 18 ids de raid et aucun camp ; les 5 familles se répartissent
6/6/6/6/12 ; les 4 rôles 10/12/2/12.

**Les marqueurs et l'IA (6)** — `archer` vrai 16 fois et les 4 chefs qui le portent sont nommés ;
melee/ranged/float/walk dérivés de `MobAIRegistry` ; le délai de tir doublé pour **exactement**
`amazon` et `campamazon` ; six `MovementHandler` nommés ; le drapeau `drowned` ne change le
`FloatGoal` que côté raid.

**Les statistiques (5)** — les 6 vitesses de nage (1.9 / 2.0 / 1.7 / 2.3 / 2.3 / 3.0) avec leurs
deux fichiers ; les tirages de texture (3/4/aucun) ; les deux asymétries norsemen ; `campnorsemenchief`
= `Chief` contre `NorsemenChief` ; **aucune ligne de camp n'égale son jumeau de raid** (comparaison
de la ligne entière, pas d'un champ).

**Le `damage_type` (2)** — 33 `Some` et les 3 `None` nommés ; chaque `Some` égale son propre path
(la dérivation de `RaiderMeleeAI:45`) et sa ligne de provider.

**L'équipement (11)** — la branche 1 (3 marqueurs) ; le sceptre au-dessus de l'archer (et les 16
marqueurs d'archer qui donnent 14 arcs + 2 sceptres) ; les 2 archers pirates sans cimeterre ; les
6 chefs à 5 pièces et les 6 à 1 ; les 4 mailles du chef
barbare et de lui seul ; les 2 sets de pirate, disjoints, et le tirage réservé aux capitaines ; la
momie sans rien des deux côtés ; les 2 lances ; les 20 cases `(famille, rôle)` décidées, main droite
unique et pas de main gauche ; les 10 ids `minecolonies:` dont le fichier `data/` est lu à la
compilation ; et `SCIMITAR == "minecolonies:iron_scimitar"`, qui est le reçu de la mesure de §1.3.

---

## 7. Vérification : **aucune compilation**, et ce qui a été fait à la place

La tranche interdisait explicitement de compiler (« Tu ne lances AUCUNE compilation »). Les 40 tests
sont donc **écrits et non exécutés** ; c'est l'orchestrateur qui les fera tourner. `port-check n'a
pas été appelé`, et rien n'a été lancé sur l'hôte — la consigne de famine E/S prime sur la boucle
habituelle du dépôt.

À la place, quatre vérifications mécaniques ont été lancées, et elles ne compilent rien :

1. **Chaque ligne de la table contre le Java.** Un script lit les 36 `Kind` de `types.rs` et vérifie,
   pour chacune, que la ligne citée de `EntityInitializer.java` contient bien `"<path>"`, que la
   ligne suivante construit bien `<classe>::new`, que la ligne citée de `ModEntities.java` contient
   bien le champ, et que la ligne citée du provider nomme bien ce champ. **36 lignes, 0 écart.**
2. **Rôles et équipement recalculés depuis le graphe d'interfaces Java**, sans lire la table : les
   26 interfaces de `api/entity/mobs/**` sont parsées (`extends`), fermées transitivement, et chaque
   classe concrète est passée dans la chaîne `if/else` de `RaiderMobUtils`. Les 36 lignes rendues
   **égalent** la table : rôle, marqueur `archer`, et l'équipement de chaque type. **0 écart**, y
   compris `amazon` → arc, `amazonchief` → arc, `pharao` → sceptre, `mummy` → rien.
3. **La colonne `variant` recalculée depuis les 36 corps Java.** Un classificateur lit chaque classe
   concrète : pas d'`initStatsFor` → `None`, `CHIEF_BONUS_ARMOR * 2` → `AmazonChief`, `4.5` →
   `Pharao`, `+ BASE_NORSE_ARMOR` → `NorsemenChief`, `baseDamage + 2.0` → `PirateCaptain`,
   `setBaseValue(-1)` sans bonus de dégâts → `DrownedCaptain`, `0.25` → `Drowned`, `/ 1.25` avec
   `15` → `Shieldmaiden`, `/ 1.25` seul → `NorsemenArcher`, chef simple → `Chief`. **36 lignes,
   0 écart** — y compris `campshieldmaiden` et `campnorsemenarcher` à `None` et `campnorsemenchief`
   à `Chief`.
4. **Compteurs** — `MobCategory.MONSTER` = 36, fichiers concrets 18 + 18, `Map.entry` du provider
   = 47, bloc camp = 15, interfaces marqueurs = 26, items `data/` = 112, et les 10 fichiers d'items
   cités existent et contiennent `"template"`.

Les erreurs de compilation restantes sont donc des erreurs de **forme Rust**, pas de mesure : c'est
exactement ce que l'orchestrateur doit me renvoyer, et je corrigerai sur l'erreur exacte.

**Le build de l'orchestrateur a trouvé un test faux, et c'était le mien.**
`equipment::tests::a_camp_and_its_raid_twin_wear_the_same_thing` comparait une ligne de raid avec
elle-même : la variable `twin` valait `one.path` dans les deux branches, donc `from_path("barbarian")`
rendait la ligne de raid, et l'assertion suivante lui demandait d'être un camp. **La table n'était pas
en cause** — `barbarian` est `camp: false` et `from_path` rend la première ligne de ce path, qui est
unique (testé). Ce qui décide du camp n'est pas le préfixe du nom mais la **classe** enregistrée :
`AbstractEntityBarbarian extends AbstractEntityMinecoloniesMonster`
(`api/entity/mobs/barbarians/AbstractEntityBarbarian.java:15`) contre
`AbstractEntityBarbarianRaider extends AbstractEntityMinecoloniesRaider` (`…Raider.java:15`), les deux
blocs étant séparés par `// Camp Raiders` dans `api/entity/ModEntities.java:87` et dans
`apiimp/initializer/EntityInitializer.java:253`, avec `MobAIRegistry.java:56-57` pour conséquence. Le
test est corrigé (le jumeau est maintenant construit dans le bon sens), la citation est passée dans la
doc de `Kind::camp`, et `types.rs` n'a pas bougé d'une ligne de données.

**Une entorse documentaire, signalée et non corrigée** : l'en-tête de `src/entity_mobs/mod.rs` dit
encore que « les tranches T2-T9 viendront dans les modules voisins, pas ici ». T2 est désormais ici,
donc la phrase est périmée — mais la tranche n'avait le droit d'ajouter **que deux lignes** à ce
fichier, et je n'en ai pas ajouté une troisième. À reprendre par l'orchestrateur, avec T3.

---

## 8. Ce que T2 laisse aux autres tranches

| Tranche | Ce qu'elle prend ici |
|---|---|
| **T3** (apparaître) | `equipment_of(&Kind, pirate_first)` au `finalize_spawn`, et `Kind::identifier()` pour le type à spawner |
| **T4** (vivre) | `Kind::damage_type()` : un `None` doit y produire un refus nommé, pas un `entity_hurt` refusé par le moteur sans explication |
| **T5** (frapper) | `damage_type()` + `delay.value()`, et `weapon_is_read_by_a_goal()` — `RaiderRangedAI:169` ne lève le bras que si la main droite n'est pas vide |
| **T7** (portes, table d'IA) | `selects_melee_ai` / `selects_ranged_ai` / `uses_float_goal` / `walks_toward_colony` : les quatre prédicats de `MobAIRegistry:49-57`, déjà tranchés |
| **T8** (camps) | `camps()`, `Kind::camp`, et les deux asymétries déjà testées ; le camp n'est pas une copie du raid, et `campshieldmaiden` le prouve par `Variant::None` |
| contenu (orchestrateur) | `MANQUANT.md` : 33 `damage_type`, 2 items, 36 `entity_type`, 3 décisions |

**Un chiffre à corriger dans `GAP_RAIDS.md`.** §3 estime T2 à **700 L** pour deux fichiers ; mesuré,
1 847 + 743 = **2 590 L**, dont 1 100 de documentation. L'écart n'est pas du remplissage : 36 lignes
× 14 colonnes font ~680 L à elles seules, et le dépôt demande un `fichier.java:ligne` par valeur.
L'estimation était juste pour la seule table si les lignes étaient compactées à une ligne de code
chacune ; elle ne l'est pas à la densité de commentaires du dépôt. Les tranches suivantes (T4, T5)
auront le même écart si elles gardent ce niveau de preuve.

*Mesures du 2026-11-17, dans `/workspace/minecolonies-src` et `/workspace/port-minecolonies`.
Aucune compilation lancée. Fichiers écrits : `src/entity_mobs/{types.rs,equipment.rs,MANQUANT.md,`
`RAPPORT_T2.md}`, et **deux lignes** dans `src/entity_mobs/mod.rs`.*
