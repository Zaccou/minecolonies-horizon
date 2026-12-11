# `buildings_core` — ce qui n'est pas porté, et ce que ça coûte

Périmètre : `AbstractBuildingContainer.java` (229 l.), `AbstractBuildingGuards.java` (815 l.),
`AbstractBuildingStructureBuilder.java` (572 l.). Les cinq autres fichiers du dossier
(`AbstractBuilding`, `AbstractSchematicProvider`, `BuildingMysticalSite`, `DefaultBuildingInstance`,
`package-info`) sont déjà portés par `src/building/` — voir `RAPPORT.md` §1.

Chaque entrée dit **ce que le port fait à la place** quand il y a une place, jamais un faux type.

## 1. `getLocationsFromTag` : la carte du tile entity

`AbstractBuildingContainer.getLocationsFromTag` (`:195-203`) et
`getFirstLocationFromTag` (`:188-193`) lisent
`getTileEntity().getCachedWorldTagNamePosMap()` — une carte « nom de tag → positions » remplie par
`AbstractTileEntityColonyBuilding` pendant qu'il lit le schéma.

**Pourquoi ce n'est pas là.** Le tile entity est un objet du monde : il n'existe pas dans un mod wasm,
et `mod_api` n'expose aucun magasin de ce genre. La carte est donc **le cache du schéma**, pas une
donnée du bâtiment.

**Ce que fait le port.** Rien : aucun accesseur. Un appelant qui a la carte la garde, et c'est lui qui
répond. **Coût** : une requête « où est le lit de cette hutte » (le module `living`, le sommeil du
citoyen) ne peut pas passer par le bâtiment ; elle passe par la scène de `crate::ai`. C'est déjà le
cas : `crate::ai::facts` porte les positions de meubles comme des faits de scène.

## 2. Gardes : les trois branches qui écrivent ailleurs qu'ici

| Ce que Java fait | Où | Ce que le port en fait |
| --- | --- | --- |
| cherche `ItemBannerRallyGuards` dans l'inventaire du joueur et demande à l'objet s'il est actif pour cette tour | `:600-617` | rien : `Rally::player` dit qu'un joueur possède le point, pas qu'il tient la bannière. Le test d'objet est un fait d'inventaire (`crate::inventory`), pas une règle du bâtiment |
| `setPlayerToFollow` enregistre un `AIOneTimeEventTarget(PREPARING)` sur chaque garde | `:653-666` | rien : c'est une écriture dans l'état du job (`crate::entity_ai`). `Guard::set_followed_player` ne fait que retenir l'UUID |
| arrêter un ralliement abaisse la saturation des citoyens sous `LOW_SATURATION` | `:642-650` | `Guard::set_rally` **rend le drapeau** `reduce_saturation` ; l'abaissement est à l'appelant, qui seul a les citoyens |
| `onUpgradeComplete` ajoute un modificateur de vie à chaque garde | `:197-213` | `health_modifiers(level, guard_health_mult)` rend les deux nombres d'`AbstractJobGuard.initEntityValues` (`:69-83`) — bonus de caserne en ADDITION et `guardHealthMult - 1.0` en MULTIPLY_TOTAL ; la pose sur le citoyen reste à l'appelant, aucun site d'appel n'existe (l'embauche ne passe pas par `initEntityValues`) |
| `calculateMobs` (liste des hostiles) | `:714-718` | vide dans Java aussi : rien à porter |
| `serializeToView` (patrouilles, gardes, mine) | `:273-299` | rien : c'est un paquet, `crate::network` |

## 3. Gardes : la vue client

`AbstractBuildingGuards.View` (`:723-814`) est la moitié client : `getGuards()`, `getPatrolTargets()`,
`getMinePos()`, `getRange()`. Le port a une seule moitié et `view_range(claim_radius)` porte la seule
ligne qui soit un calcul (`:810-813`). Le reste est de la désérialisation de paquet.

`NBT_JOB = "guardType"` (`:83`) est **déclaré et jamais écrit** : aucun `put` dans le fichier, et
`getTask()` lit le réglage du module (`:301-305`). Le port garde la constante pour que l'absence soit
écrite quelque part, et ne l'écrit pas.

## 4. Constructeur : les deux règles de rétention d'objets

`AbstractBuildingStructureBuilder.buildingRequiresCertainAmountOfItem` (`:100-158`) et
`checkIfShouldKeepEquipment` (`:168-182`) décident, objet par objet, combien le constructeur garde en
inventaire : le montant du bucket de ressources en cours, puis une pioche / pelle / hache / houe du
meilleur niveau d'équipement de la hutte.

**Pourquoi ce n'est pas là.** La première moitié lit `getRequiredResources()` — le `BuilderBucket` du
module `BUILDING_RESOURCES`, qui vit dans `crate::ai_build`. La seconde lit
`ItemStackUtils.hasEquipmentLevel` et `EquipmentTypeEntry.getMiningLevel`, qui sont des comparaisons
d'objets du moteur.

**Ce que fait le port.** `container::Kept` porte la **forme** de la carte `keepX`
(`AbstractBuildingContainer.java:51`) — un nom de règle, un compte, un drapeau « dans l'inventaire
aussi » — et dit explicitement qu'un `Predicate<ItemStack>` n'a pas d'équivalent dans `mod_api`. Les
valeurs du garde (arc, arme, quatre pièces d'armure, 128 flèches sous `ARCHER_USE_ARROWS`,
`:164-187`) sont dans la doc de `Kept` et ne sont pas remplies ici : elles dépendent d'un objet que ce
module ne connaît pas.

**Coût** : le calcul « combien en garder » n'est pas dans le port ; il est dans l'IA qui remplit
l'inventaire, avec le bucket sous la main.

## 5. Constructeur : les six méthodes qui délèguent au module de ressources

`getNeededResources` (`:290-293`), `getRequiredResources` (`:300-304`), `hasResourceInBucket`
(`:312-317`), `addNeededResource` (`:325-334`), `reduceNeededResource` (`:342-346`),
`resetNeededResources` (`:351-355`), `requiresResourceForBuilding` (`:363-366`),
`checkOrRequestBucket` (`:429-432`), `nextStage` (`:437-440`), `setTotalStages` (`:446-449`),
`getNextBucket` (`:457-460`) : **toutes** délèguent au module `BUILDING_RESOURCES`.

Elles sont donc portées là où le module l'est : `crate::ai_build::materials` (montants, ajout,
réduction) et `crate::ai::facts` (`needed_resources_empty`, les dix étapes). Ce module ne les
redouble pas — `Builder::on_cancellation` nomme l'étape `ReleaseWorkOrder` en disant qu'elle **inclut**
`resetNeededResources` (`:543-547`), et c'est l'appelant qui l'exécute.

Il en va de même pour `getResourceBatchMultiplier` (`:407-410`), qui vaut 1 et n'est surchargé que par
la mine.

## 6. `forceTransferStack` et `markDirty`

`forceTransferStack` (`:198-208`) transfère un objet dans le tile entity puis `markDirty()`.
`setProgressPos`, `addNeededResource`, `addPatrolTarget` appellent tous `markDirty()`.

Le port **rend le drapeau** : `Progress::set` rend `true` quand Java aurait marqué la hutte sale
(`:377-385`), `Builder::set_progress` le transmet. Écrire la sauvegarde est le travail de l'hôte, et
c'est aussi ce qui permet de tester la règle des cinquante appels sans horloge.

## 7. Les capacités Forge

`getCapability` (`:215-229`) rend un `IItemHandler` sur le tile entity. Ce n'est pas une règle du
bâtiment : c'est le pont d'inventaire du moteur. `crate::inventory` est le côté port.

## 8. Ce que le port **choisit** de ne pas copier

Rien dans ce module. Les trois écarts assumés sont des refus nommés là où Java se taît ou lève :

- une mine refusée sur une hutte qui n'est pas celle d'un mineur → `NotAMine` (Java : ne fait rien) ;
- une patrouille demandée sans garde → `NoGuardAssigned` (Java : `NoSuchElementException`) ;
- un ordinal d'étape inconnu → `UnknownProgressStage` (Java : `ArrayIndexOutOfBoundsException`, qui
  fait perdre la colonie entière à `Colony.loadColony`).

Chacun est marqué sur sa variante dans `mod.rs`.
