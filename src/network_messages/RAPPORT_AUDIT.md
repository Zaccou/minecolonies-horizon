# Audit de fidélité — `src/network_messages`

Périmètre : la relecture des cinq fichiers de `src/network_messages` (`catalogue`, `effects`,
`bounds`, `fragments`, `census`, 3 278 lignes au départ) contre les 128 fichiers de
`core/network/messages/` et `core/network/NetworkChannel.java`. **Aucun message neuf n'a été
porté** : cette passe vérifie ce que le module *affirme*, corrige ce qu'une ligne Java
contredit, et nomme ce qu'elle n'a pas pu trancher. Rien n'a été écrit hors de
`src/network_messages/`.

**Aucune compilation n'a été lancée** (consigne de la mission, et l'hôte a déjà gelé deux fois
sur deux builds simultanés). Les corrections sont donc relues à la main et vérifiées par
script ; les tests ajoutés sont écrits pour tomber **sans** la correction (§8 dit lequel tombe
sur quelle ligne).

## 1. Une prémisse à corriger, et où est le décodeur

La mission demande de chercher « un champ oublié **au décodage**, une valeur relue sans avoir été
écrite ». **Le décodeur n'est pas dans ce module.** `src/network` (18 fichiers, 8 822 lignes)
porte les 134 codecs ; `src/network_messages` porte ce qu'un codec ne peut pas porter : le côté,
le verbe, la borne, le réassemblage, et **l'index** — le catalogue. Un champ oublié ici ne casse
donc pas un décodage : il fait qu'un lecteur qui consulte l'index croit qu'un message ne porte
rien.

J'ai vérifié les deux couches, séparément :

| Question | Où elle se pose | Réponse |
| --- | --- | --- |
| un champ écrit par Java, absent de l'index | `catalogue::Row::fields` | **5 lignes fausses**, corrigées (§2) |
| un champ écrit par Java, absent du codec | `src/network` | 0 (audit de `src/network`, relu ici par script) |
| une clé **lue** et jamais écrite | `src/network` | 0 (`readwrite.py` : 135 types, 0 clé orpheline) |
| une valeur écrite dans un autre ordre | `src/network` | 4 corrigés par l'audit de `src/network` ; rien de neuf |
| un identifiant de message faux | les deux | **aucun identifiant n'existait** ; la table est ajoutée (§3) |
| un côté faux | `catalogue::Row::side` | **2 lignes fausses** (§4) |
| une borne qui dit autre chose que Java | `bounds` | **2 règles fausses** (§5) |

Un point de méthode : le dossier `src/network` contient déjà un `RAPPORT_AUDIT.md` (394 lignes,
17/11), qui a audité les codecs, l'ordre des écritures et les enveloppes. Je ne l'ai pas refait —
j'ai vérifié ses deux affirmations qui touchent mon périmètre (l'ordre et la présence des champs)
par script, et je suis parti de là.

## 2. Cinq lignes du catalogue déclaraient un message vide qui ne l'est pas

Le module dit lui-même (`catalogue.rs:41-42`) qu'une ligne `-` est « un message porté par son
enveloppe seule ». Cinq lignes disaient `-` là où le `toBytes` écrit des champs :

| Classe | Avant | Après | Preuve Java |
| --- | --- | --- | --- |
| `CreateColony` | `-` | `townHall,claim,colonyName,packName,pathName` | `CreateColonyMessage.java:80-84` |
| `GetColonyInfo` | `-` | `pos` | `GetColonyInfoMessage.java:53` |
| `PickUpTownhall` | `-` | `pos` | `PickUpTownhallMessage.java:44` |
| `OpenDecoBuildWindow` | `-` | `pos,path,packName,rotation,mirror` | hérités de `OpenBuildWindowMessage.java:67-71` |
| `OpenPlantationFieldBuildWindow` | `-` | idem | idem |

Les deux fenêtres de construction sont le cas intéressant : elles **héritent** leur `toBytes` de
`OpenBuildWindowMessage` (`:64-72`) et ne déclarent aucun champ à elles — la ligne de la base les
liste, les deux sous-classes disaient `-`. C'est la même erreur que compter un message serveur
comme « les deux côtés » parce qu'il ne déclare pas `getExecutionSide` : une propriété héritée
lue comme une absence.

Les trois autres ne sont pas héritées : `CreateColony` porte les cinq champs du pacte de
fondation, `GetColonyInfo` et `PickUpTownhall` la position de l'hôtel de ville. Le catalogue les
disait vides **alors que le codec les porte** (`src/network/founding.rs:44-72`).

Correction : les cinq lignes, et le test `the_empty_payloads_are_the_thirteen_that_say_so`
(liste passée de 18 à 13) plus `the_five_rows_that_carry_more_than_their_envelope`, qui cite les
cinq `fichier.java:ligne`.

Ce que j'ai vérifié pour ne pas corriger à tort : sur les 134 lignes, **aucune** ne liste un
champ d'enveloppe (`colonyId`, `dimension`, `buildingId`) pour un message dont la base écrit ces
champs. Le script a rendu 0 sur 134. La règle « `fields` = la charge utile, pas l'enveloppe » est
donc tenue partout ailleurs, y compris par les neuf classes de `PermissionsMessage`, qui écrivent
elles-mêmes `colonyID` et `dimension` (`:172-176`) parce qu'elles n'étendent pas la base.

## 3. Aucun identifiant de message n'existait — la table est ajoutée

`MANQUANT.md` §9.1 le disait : « le port a 134 types et **aucun numéro** ». C'est le manque le
plus coûteux du module, parce que trois choses en dépendent : router un paquet, décoder un
fragment (`SplitPacketMessage.java:110` cherche son créateur par `innerMessageId`), et vérifier
qu'un client Java et un serveur porté parlent du même message.

Le canal Java enregistre **139 identifiants** : `0` pour `SplitPacketMessage`
(`NetworkChannel.java:284`, dans `setupInternalMessages`) et `1..=138` pour les autres, dans
l'ordre des `++idx` (`:111-279`). Six de ces 139 sont des classes qui vivent **hors** de
`core/network/messages/` et n'ont pas de ligne ici (`GlobalResearchTree`,
`CustomRecipeManager`, `QueryCitizenAIHistory`, `DebugEnablePathfinding`, `DebugOutput`,
`DebugEnable`). La base abstraite `OpenBuildWindowMessage` n'est enregistrée nulle part.

D'où la colonne `id` de `catalogue::Row` : **133 identifiants sur une ligne, `0` à `138`, six
trous nommés, `-1` pour la base**, et `catalogue::of_id`, qui rend la ligne d'un numéro — ce
qu'un fragment transporte (`innerMessageId`) et ce qu'un routeur lit. Les valeurs ont été
extraites de `NetworkChannel.java` par script (l'ordre des `registerMessage(++idx, …)`), pas
recopiées à la main ; le test `the_ids_are_the_ones_network_channel_registers` vérifie
l'unicité, les six trous, quatre ancres qu'un lecteur peut ouvrir (`SplitPacket` 0,
`ColonyView` 1, `PermissionsView` 7, `ItemSetting` 138), et que `of_id` retrouve chaque ligne
par son numéro.

Ce que cela ne fait pas : la **suite**. `fragments::Whole` rend toujours un `i32` et des octets ;
il manque la fonction `i32 → décodeur`. `MANQUANT.md` §9.1 est corrigé dans ce sens.

## 4. Deux messages étaient du mauvais côté, et cinq `side_at` visaient la mauvaise ligne

**Les deux côtés.** `OpenDecoBuildWindow` et `OpenPlantationFieldBuildWindow` étaient classés
`Side::Both` — « ne déclare rien, tourne là où il atterrit ». C'est faux : les deux étendent
`OpenBuildWindowMessage`, dont `getExecutionSide` est **`final`** et rend `CLIENT`
(`OpenBuildWindowMessage.java:84-88`, retour en `:87`). C'est exactement le miroir des 62
messages serveur qui héritent `SERVER` de `AbstractColonyServerMessage.java:112`.

Conséquence : **38 client, 84 serveur, 12 « les deux »** au lieu de 36/84/14. Le test
`the_sides_are_thirty_eight_eighty_four_and_twelve` nomme les deux lignes héritées et vérifie
leur `side_at`, et le commentaire du module dit où le `return` se trouve (dans l'autre fichier,
ce que la colonne `file` ne peut pas montrer).

**Les cinq `side_at`.** La colonne est définie comme « la ligne du `return LogicalSide.…` ». Cinq
lignes pointaient la ligne de la **déclaration** de la méthode, deux lignes plus haut :

| Classe | Avant | Après | Ligne visée |
| --- | --- | --- | --- |
| `PermissionsView` | 85 | 87 | `return LogicalSide.CLIENT;` |
| `Permission` | 151 | 153 | `return LogicalSide.SERVER;` |
| `AddPlayer` | 248 | 250 | `return LogicalSide.SERVER;` |
| `AddPlayerOrFakePlayer` | 393 | 395 | `return LogicalSide.SERVER;` |
| `RemovePlayer` | 545 | 547 | `return LogicalSide.SERVER;` |

Les 129 autres `side_at` ont été vérifiés par script (la ligne citée contient bien
`return LogicalSide.` et le bon côté) : aucun autre écart. Les 134 lignes de déclaration de
classe ont été vérifiées de même (`class <Nom>` sur la ligne citée).

## 5. Deux règles de `bounds` disaient le contraire de Java

### 5.1 `GuardSetMinePos` : « garde son ancienne mine » — non, Java l'efface

`bounds::guard_mine_pos` rendait l'ancienne position quand le message n'en nomme aucune, et son
commentaire l'assumait : « a guard told to guard a house keeps guarding its old mine ». Le Java
dit l'inverse en trois lectures :

- `GuardSetMinePosMessage.java:81-85` : `minePos == null` → on **inspecte**
  `building.getMinePos()` (l'ancienne mine) ;
- `:89` : `building.setMinePos(this.minePos)` — donc on écrit **la position du message**, qui
  est `null` ;
- `AbstractBuildingGuards.java:511-518` : `setMinePos(null)` met `minePos = null`.

Un message `hasMinePos == false` qui passe le contrôle « c'est bien une mine » **désassigne donc
la mine**. La fonction rend maintenant `Result<Option<[i32; 3]>, Gate>` : `Ok(None)` = « le garde
ne garde plus de mine », `Ok(Some(p))` = la mine nommée, `Err(NoSuchMiner)` = rien n'a été écrit
(Java ne passe pas le `if (miner instanceof BuildingMiner)`).

Le test `a_guard_that_names_no_mine_loses_it` tombe sur l'ancienne version : elle rendait
`Ok([10, 20, 30])`, il exige `Ok(None)`.

### 5.2 `BlockParticleEffect` : les faces `0` et `1` sont des faces

`bounds::crack_target` refusait `side == 0` et `side == 1`. Or Java appelle
`particleEngine.crack(pos, Direction.from3DDataValue(side))`
(`BlockParticleEffectMessage.java:82`), et les six directions de vanilla sont `0` bas, `1` haut,
`2` nord, `3` sud, `4` ouest, `5` est. Un client qui fissure le **dessous** d'un bloc envoie
`0`, et le port le refusait. Son commentaire justifiait cela par un « repli sur la face
horizontale de même axe » que le code ne faisait pas : il n'y avait pas de repli, il y avait un
refus.

Correction : deux variantes, `Crack::Down` et `Crack::Up` (`Face` ne peut pas les nommer, c'est
l'enum à quatre valeurs de `get2DDataValue`, `src/network/building_modules.rs:70-78`). Le test
`the_two_vertical_faces_are_faces` tombe sur l'ancienne version, et l'ancien test
`a_side_outside_the_six_faces_is_refused_rather_than_thrown`, qui exigeait le refus de `0` et
`1`, est **corrigé contre le Java** : il demandait l'inverse de ce que le Java fait.

Ce que je n'ai pas tranché : ce que fait `Direction.from3DDataValue` **hors** de `0..=5`. La
version 1.20.1 que je crois lire enveloppe avec `MathUtils.positiveModulo` au lieu de lever, au
quel cas `6` vaudrait `DOWN` et le refus du port serait un écart de plus. `Direction` est une
classe vanilla, **absente de l'arbre** `minecolonies-src` : je ne peux pas le prouver ici. Le
port refuse, et le commentaire le dit (§7).

### 5.3 Trois citations qui dépassaient la fin du fichier

`effects.rs:4` citait `IMessage.java:19-49` (le fichier fait 45 lignes), `catalogue.rs:42`
`StopMusicMessage.java:13-46` (45 lignes) et `MarkBuildingDirtyMessage.java:15-48` (47 lignes).
Corrigées en `:19-45`, `:13-45`, `:15-47`. Sur les 166 citations `fichier.java:ligne` du module
après corrections, le script n'en a trouvé **aucune** hors bornes ni vers un fichier inexistant
— et aucune à une ligne qui ne contient pas le code annoncé pour celles que j'ai ajoutées.

## 6. Ce que l'audit a mesuré sans le corriger

1. **Le réassemblage refuse ce que Java accepte au-dessus de 1 Mio.**
   `Gap::MessageTooLarge` refuse un message recollé de plus de `MAX_PAYLOAD`
   (1 048 576), et le commentaire de `MAX_FRAGMENTS` justifiait cela par « il ne pourrait pas
   tenir dans une charge utile de toute façon » — ce qui est faux : le message recollé est
   **décodé**, il n'est pas renvoyé. Java concatène sans borne
   (`SplitPacketMessage.java:103-107`), donc un message de 1 048 577 à 1 887 436 octets (deux
   fragments pleins, `MAX_FRAGMENT = 943 718`) est accepté là-bas et refusé ici. **Je ne l'ai pas
   relâché** : c'est la seule borne sur ce qu'un expéditeur peut faire allouer au récepteur, et
   l'enlever est un chemin d'acceptation neuf. Le commentaire dit maintenant la vérité au lieu de
   l'inverse, et ce paragraphe est la décision.
2. **`Gap::InnerUnknown` n'est jamais produit.** Le variant existe, `name()` le nomme, un test le
   couvre — mais `Reassembler` n'a pas de table et ne peut pas le rendre ; c'est au lecteur de
   `Whole.inner_message_id` de le faire. C'est dit dans la doc du module, pas corrigé : le
   supprimer retirerait l'avertissement, le produire demanderait la table (§3).
3. **`HireFire` cite la mauvaise ligne pour `ModuleFull`.** `bounds::hire_fire` refuse un
   embauche dans un module plein, et la ligne citée (`HireFireMessage.java:83-97`) ne contient
   pas `isFull()` : c'est `AbstractAssignedCitizenModule.java:57` qui refuse
   (`if (assignedCitizen.contains(citizen) || isFull() || citizen == null) return false;`).
   Comportement juste, citation incomplète. Je l'ai laissée à `Gate::ModuleFull`, dont la doc
   cite `AssignUnassignMessage.java:119` — qui est la bonne ligne pour *ce* message-là.
4. **`ColonyViewAnimalViewData` / `ColonyVisitorViewData` : `animals`/`visitors` contre `count`.**
   Le catalogue nomme le champ Java (une `List`), le codec écrit un `count` puis le buffer. Ce
   n'est pas un champ perdu, c'est une liste aplatie ; le codec est fidèle au fil
   (`ColonyViewAnimalViewDataMessage.java:91-98` écrit `animals.size()` puis le buffer) et le
   catalogue nomme la donnée. Rien à changer,
   mais un lecteur qui compare les deux noms doit le savoir.
5. **`AddRemoveRecipe` déclare `remove,storage,id` dans l'ordre du constructeur, Java les écrit
   `storage,remove,id`** (`:134-139`), et `OpenBuildWindow` déclare `rotation,mirror` là où Java
   écrit `mirror` puis `rotation` (`:70-71`). La colonne `fields` n'est pas ordonnée — la doc de
   `Row::fields` le dit maintenant — et l'ordre du fil est celui du codec, audité dans
   `src/network`. Ce sont deux ordres différents lus par deux lecteurs différents ; pas un écart
   de fidélité, mais un piège pour qui compare les deux listes, donc c'est écrit ici.

## 7. Ce que je n'ai pas pu trancher

1. **`Direction.from3DDataValue` hors `0..=5`** (§5.2) : vanilla absent de l'arbre.
2. **`TileEntityScarecrow.setFieldSize` ne borne rien** (`FarmFieldPlotResizeMessage.java:74-83`
   borne avant, `FarmField.java:211` borne après) : Java stocke donc la taille **brute** dans
   l'épouvantail et la taille **bornée** dans l'extension, deux valeurs qui peuvent diverger.
   `bounds::field_plot_radius` rend la valeur bornée — celle que `setRadius` garde — mais son
   commentaire dit « la valeur retournée est la valeur stockée », ce qui n'est vrai que d'un des
   deux stockages. Je n'ai pas changé la fonction : rendre la valeur brute serait fidèle à
   l'épouvantail et infidèle à l'extension. **À trancher par qui portera `TileEntityScarecrow`.**
3. **Les six classes enregistrées hors du dossier** (ids 128, 129, 134-137) n'ont toujours pas de
   type ni de ligne ; leur absence est nommée dans `MANQUANT.md` §7 et par les six trous du test
   d'identifiants, mais je n'ai pas vérifié leurs champs (rien à comparer ici).
4. **Les `onExecute`** : le module ne les exécute pas, donc je ne peux pas dire qu'un message
   *fait* ce que Java fait — seulement qu'il *porte* la même chose et qu'il est *borné* comme
   Java le borne. Les deux corrections de `bounds` (§5) sont des lectures de corps complets
   (`GuardSetMinePos` 91 lignes, `BlockParticleEffect` 90), pas des extrapolations.
5. **Les 134 verbes de `effects`** : j'ai relu les cas douteux (`GetColonyInfo` → `OpenScreen`,
   `PickUpTownhall` → `BlockWrite`, `HireMercenary` → `SpawnEntity`, les trois `Recall*` →
   `Teleport`, `ClickGuiButtonTrigger` → `Advancement`) et je n'ai trouvé aucun verbe faux. Je
   n'ai pas relu les 134 corps ligne à ligne pour les autres ; les sept défauts Java du
   `RAPPORT.md` §3 tiennent, et `census` les tient par ancre.

## 8. Mesures après corrections

| Mesure | Avant | Après | Test qui le tient |
| --- | ---: | ---: | --- |
| lignes Rust | 3 278 | 3 459 | `wc -l` |
| tests | 105 | 108 | `grep -c '#[test]'` |
| côtés | 36 / 84 / 14 | **38 / 84 / 12** | `the_sides_are_thirty_eight_eighty_four_and_twelve` |
| lignes `-` (sans charge utile) | 18 | **13** | `the_empty_payloads_are_the_thirteen_that_say_so` |
| identifiants sur une ligne | 0 | **133** (`0..=138`, 6 trous, `-1` pour la base) | `the_ids_are_the_ones_network_channel_registers` |
| citations Java (`.rs`) | 142 | **166**, 0 hors bornes | `cites.py` |

Les tests qui tombent sur la logique d'avant, chacun sur une ligne Java citée :
`the_five_rows_that_carry_more_than_their_envelope` (cinq assertions),
`a_guard_that_names_no_mine_loses_it` (`Ok(None)` contre `Ok([10, 20, 30])`),
`the_two_vertical_faces_are_faces` (`Ok(Crack::Down)` contre `Err`), et
`the_sides_are_thirty_eight_eighty_four_and_twelve` (38/84/12 contre 36/84/14).
`the_ids_are_the_ones_network_channel_registers` ne « tombe » pas : il ne **compile** pas avant
la colonne, ce qui est la forme la plus forte de la même exigence.

Les cinq fichiers ont été **parsés** par `rustfmt --emit stdout` (version 1.11 de l'hôte), qui
rend 0 sur les cinq : la syntaxe est valide. Ce que cela ne prouve pas : les types et les
assertions — c'est `cargo test` que l'orchestrateur lancera, et je n'ai lancé aucun build.
