# Ce qui manque au module `citizen_handlers`, et ce que je voulais faire

Chaque entrée dit **ce qui n'est pas possible**, **pourquoi**, et **quel code
aurait été écrit**. Rien de tout cela n'est du code fictif dans les `.rs`.

## 0. Trois prémisses de la commande sont fausses

**a. « Porte chaque handler comme un contrat » suppose dix surfaces neuves. Deux
sont déjà portées en entier.** `ICitizenDiseaseHandler` (81 lignes d'interface,
268 d'implémentation) est `src/citizens/happiness/disease.rs` — 1 140 lignes, le
jet, la porte à six conditions, la collision, les quatre remèdes, l'immunité et
le drapeau d'hôpital. `ICitizenHappinessHandler` (74 + 312) est
`src/citizens/happiness/` — 1 023 lignes pour `modifier.rs` seul. Les recopier
aurait donné la deuxième réponse, celle qui dérive. `disease.rs` et
`happiness.rs` portent donc la **surface** (les dix et huit méthodes avec le
symbole qui répond à chacune) et `Handler::delegated` le dit en code.

**b. « Sante » n'est pas un handler : c'est trois.** `ICitizenDiseaseHandler` est
la maladie, mais `isHurt` (blessure), `sleepsAtHospital` (lit d'hôpital) et
`Needs::hurt` sont trois portes différentes sur le même fait. Le port les laisse
là où elles sont (`citizens/happiness/disease.rs` pour les deux premières,
`citizens/needs.rs` pour la troisième) et `disease::hurt` n'ajoute que la
condition que Java lit sur l'entité et non sur `CitizenData` :
`getEntity().isPresent()` (`:177`).

**c. « 677 lignes » est le compte des interfaces seules.** Les implémentations en
font **2 178**, et elles ne sont pas dans `api/` mais dans
`core/entity/citizen/citizenhandlers/`. Toutes les règles citées dans ce module
viennent des secondes ; citer les premières seules aurait produit des contrats
sans comportement.

**d. `getLastEaten()` est annoté sans `@Nullable` et rend `null`.** Java :
`Item last = null; … return last;` (`CitizenFoodHandler.java:86-91`) sans
annotation, alors que `getDisease()` du handler voisin l'a. Le port rend
`Option<&ItemName>` ; c'est le type juste, pas une divergence de règle.

## 1. `ICitizenExperienceHandler.updateLevel` — `job.onLevelUp()`

**Ce que je voulais faire** : `updateLevel()` appelle `job.onLevelUp()`
(`CitizenExperienceHandler.java:63-70`), et `CitizenSkillHandler.levelUp`
(`:242-259`) fait de même après le son et les particules.

**Ce qui existe** : `crate::jobs` décrit les métiers (quarante-neuf lignes de
règles, deux compétences, l'outil) mais **n'a pas de `onLevelUp`** : c'est un
crochet par métier (forestier : vitesse, transporteur : vitesse, guérisseur :
vitesse, soldat : rien) qui vit dans les classes Java, pas dans la table.

**Ce que j'ai fait** : `skill::grant` rend `Progress { gained }`, donc l'appelant
sait qu'un niveau est passé et peut décider ; `experience::apply` propage le
`gained` de chaque part. Le crochet lui-même est à écrire dans `crate::jobs`, hors
de mon périmètre d'écriture.

## 2. Les écritures d'entité du handler de colonie

**Ce que je voulais faire** : `updateColonyClient` copie huit champs
(`setFemale`, `setIsChild`, `setModelId`, `setTextureId`, `setRenderMetadata`,
`setTexture`) et `registerWithColony` appelle `citizen.discard()` /
`citizen.remove(DISCARDED)`.

**Ce qui existe** : `Registration` modélise les cinq branches et rend
`Client::Applied { colony, citizen }` ou `Client::Discarded` ; les champs sont
dans `crate::entity::data::Citizen` (`female`, `child`, `texture`, `suffix`).

**Ce que j'ai fait** : rien de fictif — l'appelant applique le résultat aux
champs. `citizen.discard()` est une méthode de `MobRef` : `crate::citizen` la
possède, pas ce module.

## 3. `ICitizenJobHandler.onJobChanged` — trois effets de bord

**Ce que je voulais faire** : `onJobChanged` ne change pas que le modèle : il
construit l'IA de travail (`job.createAI()`, `:105`), initialise les valeurs de
l'entité (`job.initEntityValues`, `:119`) et, pour un garde, déclenche
l'advancement de population militaire (`:108-117`).

**Ce qui existe** : `job::model` porte la seule partie qui est une règle de
donnée (quatre branches, cinquante lignes de table).

**Ce que j'ai fait** : `setWorkAI`/`getWorkAI` ne sont pas portés du tout : leur
type est `ITickingStateAI`, l'IA à états par entité, et il n'existe pas de tick
par entité dans le SDK (`crates/horizon-mod-vocab/src/hooks/entity_tick_pre.rs:19`
est global). Un champ `workAI` sans consommateur aurait été du code mort.

## 4. Les deux codecs de la maladie et du bonheur

**Ce que je voulais faire** : `Sickness::to_compound` / `from_compound`
(`CitizenDiseaseHandler.java:187-235` : un compound `disease` avec `disease.id`
et `immunityTicks`) et `Happiness::to_compound` / `from_compound`
(`:160-198` : un enregistrement par modificateur).

**Ce qui existe** : `Sickness` et `Happiness` sont des types complets mais sans
sérialisation (`citizens/happiness/MANQUANT.md` §4).

**Conséquence mesurable, et elle est dans les tests** : un citoyen rechargé
repart guéri et avec ses dix modificateurs neufs. Le contrat de `happiness.rs`
nomme ces deux méthodes `gap:codec`, et `disease.rs` fait de même — aucun des
deux ne prétend que le codec existe.

## 5. L'inventaire : la surcharge `Block`

**Ce que je voulais faire** : `findFirstSlotInInventoryWith(Block)`,
`getItemCountInInventory(Block)`, `hasItemInInventory(Block)`
(`CitizenInventoryHandler.java:266-318`) — trois méthodes qui répondent la même
chose que leur jumelle `Item`, parce qu'un appelant peut tenir un `Block`.

**Ce qui existe** : `crate::inventory::ItemName` est un nom de registre ; Java
résout un `Block` en son `ItemStack` avant de chercher.

**Ce que j'ai fait** : quatre fonctions (`first_slot`, `count`, `has`, `is_full`)
au lieu de sept, et `java_slot` pour le `-1`. Un type `Block` n'existe pas dans le
SDK : en inventer un pour trois délégations aurait été une abstraction sans
appelant.

## 6. Le réveil : pose, position, objet tenu, manager

**Ce que je voulais faire** : `trySleep` met la pose à `SLEEPING`, arrête la
navigation, place le citoyen à `+0.6875` en Y, remet sa vitesse à zéro, **retire
l'objet tenu** (`CitizenItemUtils.removeHeldItem`, `:290`), déclenche la ligne de
chat et prévient le gestionnaire (`onCitizenSleep`, `:302`). `onWakeUp` fait
l'inverse, et `EntityUtils.getSpawnPoint` cherche une place libre autour du lit
(`:356-366`).

**Ce qui existe** : `sleep::offsets` (la règle des demi-blocs et de l'enfant),
`sleep::wake` (l'ordre des notifications), `sleep::spawn_point` (duquel des trois
points partir).

**Ce que j'ai fait** : le port dit **où chercher**, pas ce qu'il y a. `MobRef`
possède `setPos`/`setPose`/l'objet tenu ; `EntityUtils.getSpawnPoint` est une
recherche dans le monde, pas une règle.

## 7. L'expérience : particules, mending, portée, entités

**Ce que je voulais faire** : `dropExperience` pose `XP_PARTICLE_EXPLOSION_SIZE`
particules (`:148-160`) et ne lâche des orbes que si `getRecentlyHit() > 0`,
`checkCanDropLoot()` et la règle `doMobLoot` (`:132-134`). `gatherXp` appelle
`CitizenItemUtils.applyMending` sur chaque orbe (`:194`, `:202`) et lit
`orb.tickCount` / `orb.getValue()` sur de vraies entités.

**Ce qui existe** : `experience::orb_sizes` (l'échelle des onze tailles),
`experience::pickup` (les trois portes), `experience::reach` (la boîte 2 → 4).

**Ce que j'ai fait** : la porte `recentlyHit`/`doMobLoot` est laissée à
l'appelant, qui seul a l'entité et les gamerules ; le mending est un appel
d'inventaire, pas une règle d'XP.

## 8. Le repas : quatre lignes de chat et un `markDirty`

**Ce que je voulais faire** : `addLastEaten` déclenche quatre interactions quand
la file est pleine (`:74-80` : diversité et qualité, en `CHITCHAT` puis en
`IMPORTANT`) et marque le citoyen à sauver.

**Ce qui existe** : `History::add` et `History::full`.

**Ce que j'ai fait** : `History::full` rend le fait ; les quatre phrases sont des
clés de traduction et un canal de chat, qui n'ont pas d'appelant dans une session
sans joueur.

## 9. Les autres effets de bord, en vrac

| Surface | Ce qui manque | Où c'est |
| --- | --- | --- |
| `ICitizenSkillHandler.levelUp` | son `SUCCESS` + particules `HAPPY_VILLAGER` (`:245-253`) | `crate::network`, client |
| `ICitizenColonyHandler.onCitizenRemoved` | `unregisterCivilian` et `setLastPosition` (le fait est modélisé, l'appel ne l'est pas) | `crate::colony` |
| `ICitizenSleepHandler.trySleep` | `CitizenItemUtils.removeHeldItem`, le lit du manager | `crate::citizen` |
| `ICitizenFoodHandler.getLastEaten` | la résolution du nom en `Item` | hôte (`ItemName`) |
| `ICitizenSkillHandler.getSkills` | Java rend `Map<Skill, CitizenSkillHandler.SkillData>` : l'interface **d'API** expose la classe **core** | bug d'API de Java, non reproduit |
