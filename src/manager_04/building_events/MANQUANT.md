# MANQUANT — les événements de bâtiment : ce que le Java fait et que le port ne peut pas

Chaque entrée dit **ce qui manque, d'où ça vient, ce que le port fait à la place, ce que ça coûte**.
Les quatre fichiers du module n'appellent pas l'hôte : ce sont des valeurs, des refus nommés et un ordre
d'écriture, testables sans monde. Tout ce qui suit est donc un fait qui doit venir du dehors.

---

## 1. `WorkOrder` ne dit pas s'il est un bâtiment ou une décoration

**Ce qui manque.** `if (wo instanceof WorkOrderBuilding workOrderBuilding)` (`:426`). Java n'entre dans
la recherche du bâtiment, l'écriture de niveau et le `post` du bus que pour un `WorkOrderBuilding` ;
pour un `WorkOrderDecoration` du même `BUILD`, l'événement de description est **quand même ajouté**
(`:404` s'exécute pour tous les types d'ordre) et rien d'autre ne l'est.

**D'où ça vient.** `crate::colony::WorkOrder` (`src/colony/ordre.rs:109-127`) porte `building: String`
et ne distingue pas les deux familles ; `WorkOrderDecoration` n'a jamais été porté.

**Ce que fait le port.** [`complete`] traite toujours l'ordre comme un ordre de bâtiment, parce que son
appelant lui passe le relevé du bâtiment (`site: &mut building::Building`) : un ordre de décoration ne
peut pas être complété par cette fonction. Le refus correspondant n'existe pas — un appelant qui lui
passe une décoration se fait refuser par [`Refusal::WrongSite`] ou [`Refusal::UnknownBuilding`], pas par
un refus nommé « ce n'est pas un bâtiment ».

**Ce que ça coûte.** Une décoration terminée ne produira jamais son `BuildingBuiltEvent` par ce module :
la colonie ne garde pas la trace « une décoration a été construite ici ». Java, si.

**La sortie.** Un champ de famille sur `WorkOrder` (`crate::colony`), ou `WorkOrderDecoration` porté.

---

## 2. `onUpgradeComplete` : six écritures sur sept demandent le monde

**Ce qui manque.** `AbstractBuilding.java:939-975`, dans l'ordre :

| Ligne | Ce que Java fait | Pourquoi le port ne peut pas |
| --- | --- | --- |
| `:945` | `ChunkDataHelper.claimBuildingChunks(...)` | pas de claim de chunk dans le SDK |
| `:949` | `ConstructionTapeHelper.removeConstructionTape(...)` | écriture de bloc hors hooks de pose |
| `:951` | `isBuilt = true` | **porté** |
| `:956-966` | annule les requêtes d'outil bloquées | `crate::requests` existe, mais le module ne l'appelle pas (dépendance valeur à valeur) |
| `:968` | `getModulesByType(IBuildingEventsModule.class).forEach(...)` | le port n'a pas de modules typés avec callbacks |
| `:969` | `colony.getResearchManager().checkAutoStartResearch()` | `crate::research` existe ; non appelé, même raison |
| `:970` | `serverBuildingManager.onBuildingUpgradeComplete(this, newLevel)` | non porté |

**Ce que fait le port.** [`Unlock`] rend les deux faits que le reste du port sait lire — le niveau et
`canAssignCitizens()` — plus le rayon de claim (`:945`) que Java recalcule, pour que l'appelant sache
quelle surface réclamer. Le rayon vient de `crate::colony_buildings::claim_radius`, qui porte déjà les
cinq exceptions par type.

**Ce que ça coûte.** Un chantier terminé ne réclame pas ses chunks, ne relance pas de recherche et ne
prévient aucun module : la hutte est construite, la colonie le sait, le monde ne change pas autour.

**La sortie.** Une primitive « réclame ce chunk » et une primitive « écris ce bloc » dans l'hôte, plus
un bus de modules côté port.

---

## 3. Aucun compteur de statistiques

**Ce qui manque.** Les quatre `StatsUtil.trackStat(...)` du switch (`:403`, `:408`, `:413`, `:418`) et
les quatre `colony.getStatisticsManager().increment(BUILD_BUILT, colony.getDay())` (`:405`, `:410`,
`:415`, `:420`), avec les quatre clés de `StatisticsConstants.java:22-28` (`build_built`,
`build_upgraded`, `build_repaired`, `build_removed`).

**D'où ça vient.** Le port n'a pas de `StatisticsManager` : `grep -rn "StatisticsManager\|build_built"`
sur `src/` ne rend rien.

**Ce que fait le port.** Rien, et c'est écrit ici plutôt qu'inventé : [`Finished::kind`] dit lequel des
quatre compteurs aurait été incrémenté, donc l'appelant qui aura un gestionnaire saura lequel.

**Ce que ça coûte.** Un tableau de bord de colonie compterait zéro bâtiment construit. L'événement,
lui, est bon.

**La sortie.** `src/colony/statistics.rs` (le `StatisticsManager` de `Colony.java`), et l'appel.

---

## 4. Aucun destinataire : le message du constructeur s'arrête au texte

**Ce qui manque.** `MessageUtils.forCitizen(worker, message).sendTo(colony.getImportantMessageEntityPlayers())`
(`EntityAIStructureBuilder.java:332`) — les joueurs en ligne qui ont une permission globale — et
`MessageUtils` lui-même (`api/util/MessageUtils.java`), qui n'existe pas dans le port. Même manque que
`src/manager_04/MANQUANT.md` §6, dont ceci est le second client.

**Ce que fait le port.** [`Message`] : la clé, les deux arguments (le nom du bâtiment, une direction) et
les trois ornements (le survol `message.positiondist`, le vert, le suffixe manuel), plus le préfixe
« métier + nom » de `forCitizen` (`:96-107`). [`Message::literal`] rend la phrase non traduite, pour un
journal ou un test.

**Ce que ça coûte.** Le joueur ne lit rien. Un test qui compterait les messages reçus compterait zéro.
**Aucune traduction n'est inventée** : les clés sont celles de `TranslationConstants.java:35-41`,
rangées dans `assets/minecolonies/lang/` qui n'est pas à ce module.

**La sortie.** Un envoi de message par joueur (`crate::events` a le bus, pas le chat) ; côté serveur,
`colony.getImportantMessageEntityPlayers()` est une permission, pas un destinataire.

---

## 5. Aucun nom personnalisé dans un ordre de travail

**Ce qui manque.** `WorkOrderBuilding.getDisplayName()` (`:135-151`) : le nom donné par le joueur
(`customName`), celui du bâtiment parent (`customParentName`) et la clé du parent, rendus en
`"parent / building"` quand il y en a un. Et `AbstractWorkOrder.setCustomName` (`:34-40`, `:118-133`).

**Ce que fait le port.** La phrase nomme `WorkOrder::building` — la clé de traduction du type, ce que
Java écrit quand aucun nom n'a été donné (`:140`). Divergence 2 de la note de module.

**Ce que ça coûte.** Une hutte rebaptisée « Grange » s'annonce « fermier ». Le nom du parent disparaît
aussi : une tour de caserne ne dit plus à quelle caserne elle appartient.

**La sortie.** Deux champs sur `crate::colony::WorkOrder` (`custom_name`, `parent`), lus au même endroit.

---

## 6. Aucun `currentLevel` dans un ordre de travail

**Ce qui manque.** `AbstractWorkOrder.getCurrentLevel()` (`:484-487`), rempli à la création par
`WorkOrderBuilding.java:73-75` avec `building.getBuildingLevel()`.

**Ce que fait le port.** Pour `REPAIR` et `REMOVE`, la description prend le niveau **du relevé**
(`crate::building::Building::level()`), lu avant l'écriture de niveau — c'est le même nombre, parce que
l'ordre des écritures de Java le garantit (`:404` avant `:448`). Divergence 1 de la note de module.

**Ce que ça coûte.** Un relevé dont le niveau a bougé depuis la pose de l'ordre produirait une
description au niveau d'aujourd'hui, là où Java écrirait le niveau d'hier. Aucun chemin du port ne fait
bouger un niveau entre les deux, mais rien ne l'interdit non plus.

**La sortie.** `current_level` sur `WorkOrder`, écrit par `Colony::place_order`.

---

## 7. Le niveau d'un `BUILD` vient de l'ordre, la description de la constante

**Ce qui manque.** Rien — c'est une bizarrerie de Java qui mérite d'être notée. `:404` construit
`BuildingBuiltEvent(pos, name)`, dont le constructeur écrit `1` en dur
(`BuildingBuiltEvent.java:34-37`), alors que l'écriture de niveau, deux lignes plus bas, utilise
`wo.getTargetLevel()` (`:449`), qui vaut 1 par `WorkOrderBuilding.java:52-54`. **Deux sources pour un
même nombre.**

**Ce que fait le port.** Les deux, séparément : [`Kind::level`] pour la description,
`site.complete(order.target_level)` pour le niveau. Un ordre `BUILD` bricolé à `target_level: 0` produit
donc une description « niveau 1 » **et** un refus [`Refusal::Level`] — c'est Java qui a deux sources, le
port ne fait que rendre la seconde visible.

**Ce que ça coûte.** Un ordre incohérent laisse une description dont le niveau ne correspond à rien.

**La sortie.** Aucune : à garder tel quel tant que Java l'écrit comme ça.

---

## 8. Le bus ne dit pas si un abonné a échoué sur cet événement

**Ce qui manque.** Rien de Java : `post` y est `void` (`DefaultEventBus.java:40-44`). Le port rend
`Delivery { called, failed }`.

**Ce que fait le port.** [`Post::Delivered`] ne transporte que le nombre d'abonnés appelés ; les
échecs sont dans le `Delivery`, que l'appelant peut relire via `EventBus::trace()` s'il en a besoin. Le
choix est explicite : [`Finished`] reste `PartialEq` et sans dépendance à l'intérieur du bus.

**Ce que ça coûte.** Un appelant qui veut savoir « qui a raté » doit redemander la trace.

**La sortie.** Porter `failed` dans `Post::Delivered` le jour où un test en a besoin.

---

## 9. L'écriture de niveau est conditionnelle en Java : `getSchematicName().isEmpty()`

**Ce qui manque.** `AbstractEntityAIStructureWithWorkOrder.java:441-450` :

```java
case BUILD: case UPGRADE: case REPAIR:
    final BlockEntity te = worker.level.getBlockEntity(building.getID());
    if (te instanceof AbstractTileEntityColonyBuilding && ((IBlueprintDataProviderBE) te).getSchematicName().isEmpty())
    {
        building.onUpgradeComplete(wo.getBlueprint(), wo.getTargetLevel());
        building.setBuildingLevel(wo.getTargetLevel());
    }
```

Le commentaire de Java dit pourquoi : *« Normally levels are done through the schematic data, but in case it
is missing we do it manually here. »* Sur un chantier normal, le niveau a déjà été écrit par le placement du
blueprint, et ces deux appels ne tournent **pas**.

**D'où ça vient.** Le port n'a ni `BlockEntity`, ni `AbstractTileEntityColonyBuilding`, ni de nom de
schematic sur `crate::building::Building` (`src/building/instance.rs:132-154` : `kind`, `at`, `level`,
`built`, `deconstructed`, `parent`, `modules`, `worker`, `custom_name`, `prestige`). La condition n'a donc
aucune entrée.

**Ce que fait le port.** `site.complete(order.target_level)` **toujours** : le niveau et `isBuilt` sont
écrits, quelle que soit l'origine du niveau. C'est l'effet de la branche manuelle de Java, appliqué aussi
là où Java s'abstient.

**Ce que ça coûte.** Un blueprint qui porte un niveau différent de `wo.getTargetLevel()` verrait le sien
écrasé, là où Java le laisserait en place. Aucun chemin du port ne produit cet écart aujourd'hui (le
niveau vient du relevé, le relevé suit l'ordre), mais rien ne l'interdit.

**La sortie.** Un champ `schematic_name: String` sur `crate::building::Building` (ou un booléen
`level_from_blueprint`), et une garde sur les deux appels.

---

## 10. L'ordre sans blueprint : Java sort avant tout, le port n'a pas le champ

**Ce qui manque.** `:375-383`, **avant** le message et les descriptions :

```java
if (building.getWorkOrder().getBlueprint() == null && building.hasWorkOrder())
{
    building.complete(worker.getCitizenData());   // fix for bad structures
}
if (building.getWorkOrder().getBlueprint() == null) { return; }
```

Un ordre sans blueprint termine le bâtiment une fois puis **s'arrête** : pas de message, pas de
description, pas d'événement, pas de `post`.

**D'où ça vient.** `crate::colony::WorkOrder` (`src/colony/ordre.rs:109-127`) n'a pas de champ blueprint :
le port ne porte pas les blueprints (c'est `crate::blueprint` / les fichiers `.blueprint`, côté contenu).

**Ce que fait le port.** Rien de cette branche : `complete` commence à l'ordre et au relevé. Un appelant
qui voudrait reproduire le « fix for bad structures » le fait lui-même avant d'appeler.

**Ce que ça coûte.** Un ordre sans blueprint, dans le port, produit une description de plus que Java. Le
chemin n'existe pas encore (aucun ordre du port ne peut perdre son blueprint), donc le coût est nul tant
que le blueprint n'est pas porté.

**La sortie.** Un `has_blueprint: bool` sur `WorkOrder`, et le retour anticipé au bon endroit.

---

## 11. `resetNeededResources` n'est pas appelé

**Ce qui manque.** La dernière ligne de `executeSpecificCompleteActions` (`:460`) :
`building.resetNeededResources()`, qui vide la carte des ressources manquantes du bâtiment
(`AbstractBuildingStructureBuilder`).

**D'où ça vient.** La liste des ressources nécessaires est `crate::requests` (les requêtes de matériaux),
et ce module ne l'appelle pas : dépendance valeur à valeur entre deux dossiers, comme §2.

**Ce que fait le port.** Rien. `Finished` ne le nomme pas non plus, parce qu'il n'y a pas de fait à
transmettre : la liste est celle de l'appelant.

**Ce que ça coûte.** Une hutte terminée garde sa liste de matériaux jusqu'à ce que l'appelant la vide : un
tableau de bord afficherait des ressources réclamées pour un chantier fini.

**La sortie.** `Building::clear_needed_resources()` dans `crate::requests`, appelé par l'appelant sur
`Finished`.

---

## 12. `building_events_api` n'a aucun site d'appel réel dans l'arbre (T-0154)

**Ce qui manque.** Un site Rust de jeu (tick, paquet, commande, registre) qui emploie
`crate::building_events_api` (`Classe`, `Flow`, `level_source`, `cancellable`…). Mesuré le 10/12/2026 :
`grep building_events_api` hors `src/building_events_api/` ne rend que `src/lib.rs:161`
(`pub mod building_events_api;`), donc `nomme_dehors = 0` — le module est un contrat (table), pas
un écrivain : il ne poste, n'écrit et ne mute rien (`src/building_events_api/mod.rs:40-44`).

**D'où ça vient.** Les trois sites Java qui écrivent les sept classes n'ont pas encore d'équivalent
Rust branché au jeu :

- la complétion (`AbstractEntityAIStructureWithWorkOrder.java:404`, `:409`, `:414`, `:419`, post
  `:456`) est portée par `complete` (`src/manager_04/building_events/complete.rs:252`, post à
  `:361`), mais `complete` n'a aucun appelant de production : tous ses appels sont dans ses tests
  (`complete.rs:400`, `mod tests`), et le tick du maçon qui finit un chantier,
  `complete_build` (`src/ai/builder.rs:599-603`), fait l'xp et oublie la structure sans appeler
  `complete` ;
- l'ajout et le retrait (`RegisteredStructureManager.java:615` et `:680`) sont portés sans bus par
  `Registry::add` / `Registry::remove` (`src/manager_05/registry.rs:310`, `:345`) : aucun
  `EventBus`, `ColonieEvent` ni `post` dans ce fichier, donc aucun `BuildingAddedModEvent` /
  `BuildingRemovedModEvent` n'est posté en production (`ColonieEvent::BuildingAdded` /
  `BuildingRemoved` n'apparaissent hors tests que dans `src/events/payload.rs:388-390`, le mapping
  vers `Topic`).

**Ce que fait le port.** Rien de fictif : les tables de `building_events_api` sont comparées à
celles de `manager_04::building_events::Kind` et `events::topic::Topic` par ses tests
(`src/building_events_api/mod.rs:56-58`), et l'écriture/livraison restent `complete` et
`events::bus`. Câbler le contrat dans `complete` ou dans `payload` ne ferait qu'un `assert` creux
ou effondrerait deux tables que les tests comparent volontairement ; `src/_audit/CABLAGE2.md:52`
classe d'ailleurs ce module `api-manquante` #8, pas `cablable`. Le périmètre T-0154
(`.bureau/base.json`, `owns`) ne couvre en outre que `src/building_events_api/*.rs` : tout site
d'appel réel est hors périmètre et serait refusé par la porte.

**Ce que ça coûte.** Tant que le tick du maçon n'appelle pas `complete`, une hutte finie en jeu ne
produit ni la description de l'anneau ni le post `BuildingConstruction` — le contrat est juste, le
chemin ne court pas. C'est le même trou que §2/§11, vu du côté de l'événement.

**La sortie.** D'abord brancher `complete` depuis le chemin de fin de chantier
(`src/ai/builder.rs:599`), puis élargir un ticket aux fichiers appelants
(`complete.rs:361`, `src/events/payload.rs:388-390`, `src/manager_05/registry.rs:310`/`:345` avec
un bus) pour y consommer `Classe`/`Flow`/`level_source` au lieu de re-taper les tables.
