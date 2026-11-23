# `workorders_core` — ce que ce module ne fait pas

Chaque entrée dit **ce que Java fait**, **avec quelle ligne**, **ce que je voulais
faire** et **pourquoi le port ne peut pas**. Rien ici n'est un raccourci
silencieux : le code ne contient aucune de ces règles sous une forme dégradée.

---

## 1. Les blueprints : charger, garder, mesurer

**Java** — `AbstractWorkOrder.loadBlueprint` (`:432-451`) demande le blueprint à
`ColonyUtils.queueBlueprintLoad` et le garde dans `blueprint` ;
`setBlueprint` (`:571-586`) en calcule les **coins** avec
`ColonyUtils.calculateCorners(location, world, blueprint, rotation, mirrored)` et
en fait la `box` ; `clearBlueprint` (`:595-599`) l'oublie ; `getBoundingBox`
(`:601-610`) **recharge le blueprint en tâche de fond** quand la box est vide, et
la boîte revient au prochain appel.

**Ce que je voulais faire** — `Order::bounds` est le champ ; je voulais le remplir
depuis le blueprint et l'exposer par un `Order::bounding_box(world)`.

**Pourquoi non** — les deux appels sont hors du modèle : `queueBlueprintLoad`
exige un `Level` et un chargeur asynchrone que l'API de mod n'expose pas
(`.horizon/sdk/api/crates/`, aucune fonction de blueprint dans `structure`), et
`calculateCorners` a besoin de la taille du blueprint **et** de son
`primaryBlockOffset`. Le port garde donc `bounds` tel qu'il est **sauvegardé**
(les six entiers de `bb`, `:697-701`, `:731-741`) et rien de plus :
`to_compound`/`from_compound` en font un aller-retour exact, ce qui suffit à ne
pas perdre une boîte déjà calculée.

**Conséquence** — une commande créée par ce module part avec `bounds: None` et
`write` saute la clé (`:731`), exactement comme une commande fraîche en Java. Ce
qui manque est le calcul, pas la donnée.

---

## 2. Les quatre clés de travail du builder

**Java** — `write` écrit `amountOfResources`, `iteratorType`, `cleared` et
`requested` (`:725-728`), `read` les relit (`:687-690`), et les accesseurs sont sur
`IBuilderWorkOrder` (`api/colony/workorders/IBuilderWorkOrder.java:13-120`).

**Ce que je voulais faire** — les ajouter à `Order`.

**Pourquoi non** — ce ne sont pas des champs de la commande, ce sont la **mémoire
de chantier du builder** : `ai::facts::WorkOrder` les porte déjà
(`requested` y est lu à chaque tick, `ai/facts.rs:654-664`) et le module `ai`
décide à partir d'eux. Les copier ici donnerait deux écrivains pour un fait et
aucun moyen de dire lequel a raison.

**Conséquence** — un compound écrit par ce module **perd** ces quatre clés. Une
commande rechargée repart avec un compteur de ressources à zéro et
`cleared/requested` à faux. Le jour où le builder branché sur `Order` voudra les
sauver, il faudra décider où elles vivent — et ce ne sera pas ici sans changer
`ai::facts::WorkOrder` en même temps.

---

## 3. `onCompleted` : la passe sur les block entities

**Java** — `AbstractWorkOrder.onCompleted` (`:814-858`) parcourt les trois tailles
du blueprint, et pour chaque `IBlueprintDataProviderBE` rencontré réécrit ses
données de schematic (`TAG_PACK`, `TAG_PATH`, `readSchematicDataFromNBT`), puis
marque le chunk modifié et **retire la commande** (`:857`).

**Ce que je voulais faire** — un `Order::complete(colony)` qui fasse la passe.

**Pourquoi non** — la passe lit `blueprint.getTileEntities()` et écrit dans des
block entities du monde : ni le blueprint (cf. §1) ni un `setChanged` de chunk ne
sont disponibles dans l'API du port. La partie qui **concerne la commande** — le
retrait — est déjà ailleurs et ne doit pas être refaite :
`Colony::finish_order` (`colony/colonie.rs:334-347`) et
`manager_08::work::remove` (les six callbacks, `WorkManager.java:95-118`).

**Conséquence** — un démontage construit par ce port laisse les block entities de
décoration avec leurs anciennes données tant que §1 n'est pas résolu. À dire dans
le rapport de contenu, pas à masquer.

---

## 4. Le ruban de chantier et les messages aux joueurs

**Java** — `WorkOrderBuilding.onAdded` (`:261-272`) pose un ruban de chantier
autour des coins de la hutte, `onRemoved` (`:274-283`) l'enlève et marque la hutte
dirty. `WorkOrderDecoration` et `WorkOrderPlantationField` font de même
(`WorkOrderDecoration.java:105-120`, `WorkOrderPlantationField.java:92-107`) et
préviennent les managers (`MESSAGE_NEW_DECORATION_REQUEST`). `WorkManager.addWorkOrder`
prévient tout le monde hors colonie (`:303`).

**Ce que je voulais faire** — `on_added` / `on_removed` sur `Order`.

**Pourquoi non** — poser un ruban est une écriture de blocs
(`ConstructionTapeHelper`) et prévenir les managers est un envoi de message à des
joueurs. Le port a les deux moitiés : la notification existe déjà comme entrée de
journal (`manager_08::work::Write::{BuilderTold, OrderNotified, Removed}`) et le
placement de blocs est `crate::structures`. Ce module-ci est du **modèle pur** :
aucun hôte, aucun monde, aucun joueur.

**Conséquence** — un ordre créé ici ne peint pas de ruban. Le journal de
`manager_08` dit qu'une notification est due ; c'est à l'appelant qui a un monde de
la faire.

---

## 5. Les advancements

**Java** — `WorkManager.addWorkOrder` déclenche `CREATE_BUILD_REQUEST` sur une
commande de hutte (`:315-325`) et sur une décoration (`:326-331`),
`WorkOrderBuilding.onCompleted` déclenche `COMPLETE_BUILD_REQUEST` (`:245-259`).

**Ce que je voulais faire** — l'événement dans `Order::hut` et dans un
`Order::complete`.

**Pourquoi non** — un advancement se déclenche **par joueur** et pour une colonie
entière (`AdvancementUtils.TriggerAdvancementPlayersForColony`) : il faut la liste
des joueurs connectés, que ce module n'a pas et ne doit pas avoir.

**Conséquence** — aucun advancement n'est déclenché par la création d'une
commande ici. Même remarque que `manager_08`, qui a laissé la même dette.

---

## 6. Le registre de classes est un `BiMap` mutable, et le port en a fait un `enum`

**Java** — `nameToClassBiMap` est un `HashBiMap` rempli par `addMapping`
(`AbstractWorkOrder.java:73-83`, `:201-223`) qui **refuse trois choses** : un nom
en double (`:206-209`, `IllegalArgumentException`), un second nom pour une classe
déjà nommée (`:216`, l'`IllegalArgumentException` de l'inverse d'un `BiMap`), et
une classe sans constructeur sans argument (`:213-221`). `getMappingName`
(`:774-787`) jette quand une classe n'est pas dans la table.

**Ce que je voulais faire** — un `Registry` avec ces trois refus.

**Pourquoi non** — [`OrderClass`] est un `enum` de quatre variantes closes : une
classe ne peut pas être sans nom, et un cinquième nom ne peut pas exister. Un
registre mutable autour d'un `enum` clos serait du décorum : les trois refus
seraient des branches mortes que seul un test pourrait atteindre. **La prémisse
« il faut porter le registre » est donc fausse pour ce port** — ce qui n'est pas
vrai, c'est de croire qu'on peut un jour enregistrer une cinquième classe sans
toucher à l'`enum` : ce jour-là, `OrderClass`, [`Payload`] et
`from_mapping_name` grandissent ensemble, et c'est là que le refus devra revenir.

**Conséquence** — un `type` inconnu est refusé à la lecture
(`ReadRefusal::UnknownClass`), ce qui est le comportement observable de Java. Ce
qui n'existe pas est le refus **à l'enregistrement**, et il n'a pas d'objet.

---

## 7. « Dans quelle hutte travaille ce citoyen »

**Java** — la lecture de l'ancienne clé `claimedBy` (un id de citoyen) résout la
position par `getCivilian(id).getWorkBuilding().getPosition()`
(`AbstractWorkOrder.java:665-671`).

**Ce que je voulais faire** — appeler la colonie.

**Pourquoi non** — ce fait n'existe pas dans le port : `colony::Citizen` ne porte
que `{id, name}` (`colony/colonie.rs:114-117`) et `citizens::employment::Posting`
porte une **espèce** de hutte (`hut: Option<Kind>`), pas une position
(`citizens/employment.rs:127-132`). La règle est donc portée et sa source est
déclarée : le trait [`WorkHuts`] reçoit la table citoyen → position de l'appelant,
et `NoHuts` est l'implémentation de celui qui n'en a pas (elle **jette** tout
ancien claim, ce qui est le comportement de Java pour un citoyen disparu). La
table est **possédée** (`impl WorkHuts for Vec<(i32, [i32; 3])>`) : un slice ne
peut pas devenir un trait objet en Rust, et c'est la colonie qui détient la
donnée, pas la commande — voir `RAPPORT.md`, « Le contrôle rouge ».

**Conséquence** — un serveur qui recharge une sauvegarde antérieure à la clé
positionnelle et qui passe `NoHuts` perd les claims de ces commandes. Ce n'est pas
une invention : c'est exactement ce que Java fait quand le citoyen n'est plus là.
La différence est qu'ici on peut choisir, et que le choix est visible dans le
type.

---

## 8. `level` dans `tooFarFromAnyBuilder`

**Java** — `tooFarFromAnyBuilder(IColony colony, int level)` reçoit un niveau et
ne le lit **ni** dans la version de base (`:900-903`) **ni** dans celle de la
hutte (`WorkOrderBuilding.java:185-193`).

**Ce que je voulais faire** — supprimer le paramètre.

**Pourquoi non** — un appelant écrit contre Java le passe ; le retirer
déplacerait la surprise de la signature vers l'appel. Le port le garde, nommé
`_level`, et un test le dit (`too_far_from_any_builder_is_only_a_hut_orders_question`).

---

## 9. `getDisplayName` renvoie un `Component`, pas une clé
**Java** — `WorkOrderBuilding.getDisplayName` (`:136-151`) compose
`Component.translatable("%s / %s", parent, hut)` et choisit `literal` quand un nom
personnalisé existe.

**Ce que je voulais faire** — le porter ici.

**Pourquoi non, et pourquoi ce n'est pas une perte** — la composition existe déjà
dans `workorders_view::labels::display_name` (le `%s / %s`, les `literal`, le
repli sur la clé), et une commande et une ligne de fenêtre lisent **la même
phrase**. `Order::name()` construit la vue et l'interroge : une seule
implémentation, donc pas de dérive possible entre le message serveur et la fenêtre
du joueur. Le rendu final (`Component` → texte traduit) reste au client, comme
partout dans ce port.

---

## 10. Les deux modules `nbt` du port sont privés

**Java** — un `CompoundTag` se lit et s'écrit avec `getInt`, `getString`,
`getBoolean`, `BlockPosUtil.read` / `write`
(`api/util/BlockPosUtil.java:88-97`, `:190-197`), partout dans les six fichiers.

**Ce que je voulais faire** — importer `colony::nbt` (`position`, `int`, `text`,
`position_in`) et `building::nbt` (`boolean`, `boolean_tag`) comme le font
`colony/ordre.rs:23` et `building/instance.rs:40`.

**Pourquoi non** — les deux modules sont **privés** : `colony/mod.rs:33` écrit
`mod nbt;` et `building/mod.rs:45` aussi, et aucun des deux ne réexporte une seule
de leurs fonctions (`colony/mod.rs:38-41`, `building/mod.rs:48-51` ne listent que
des types de modèle). Un module frère ne peut donc pas les atteindre : ce n'est pas
un choix de ma part, c'est une limite de l'arbre.

**Ce que j'ai fait à la place** — `src/workorders_core/tags.rs`, **privé**, avec
les six primitives nécessaires, **corps identiques** à ceux des voisins (tolérance
`Byte`/`Short` comprise) : un compound écrit ici est relu là-bas, et deux
implémentations qui divergeraient corrompraient une sauvegarde sans rien casser
visiblement. Le fichier s'ouvre sur cette explication.

**Ce qu'il faut faire quand ce sera possible** — rendre `colony::nbt` public (ou
extraire un `src/nbt.rs` commun), puis **supprimer** `tags.rs` et pointer les
imports dessus. Tant que ce n'est pas fait, garder les deux copies synchronisées
est une dette mesurable : trois fonctions en double, 60 lignes.
