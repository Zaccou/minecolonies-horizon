# MANQUANT — `src/jobs` : ce que la relecture a voulu et n'a pas pu

Écrit pendant l'audit de fidélité (`RAPPORT_AUDIT.md`). Aucune ligne de ce dossier n'appelle
l'hôte : ce qui manque n'est pas une méthode du SDK mais un **type du port**, et chaque manque
ci-dessous est remplacé par une valeur nommée ou une phrase, jamais par du code fictif.

## 1. Le codec d'un jeton de requête

**Ce que je voulais faire** : écrire et relire `asyncRequests` exactement comme Java, c'est-à-dire
une liste de jetons `IToken<?>` sérialisés par `StandardFactoryController`
(`core/colony/jobs/AbstractJob.java:193-197` et `:212-218`).

**Ce qui existe** : `horizon_mod_api::{Compound, Tag}` — un arbre NBT complet et suffisant
(`horizon-core/src/nbt.rs:35` : `pub type Compound = BTreeMap<JavaString, Tag>`), donc la
**liste** se lit et s'écrit. Ce qui n'existe pas, c'est la fabrique de jetons du système de
requêtes : elle vit dans `src/requests` du port, pas dans le SDK.

**Ce que j'ai fait** : `src/jobs/nbt.rs` porte le jeton comme un `Compound` **opaque** — il
l'écrit et le relit sans le décoder, donc rien n'est perdu. Le filtre de Java (« on n'écrit que
les jetons que le gestionnaire de requêtes connaît encore », `:195`) reste au **appelant**, et
c'est dit dans le doc du champ. Brancher `crate::requests` sur ce champ ne demandera pas de
changer la forme.

## 2. L'agrégat « toute la hutte » de `isFull`

**Ce que je voulais faire** : porter le compte de têtes comme Java le calcule, c'est-à-dire pas
module par module.

**Ce qui existe** : rien dans `src/jobs`. Java ne compare pas la liste du module mais celle du
bâtiment : `building.getAllAssignedCitizen().size() >= getModuleMax()`
(`core/colony/buildings/modules/GuardBuildingModule.java:77-80`, idem
`MinerBuildingModule.java:28-32`). Une caserne de niveau 5 tient donc **cinq** gardes au total,
pas cinq par type, et une tour en tient **une** pour ses quatre modules.

**Ce que j'ai fait** : `Employment::capacity_at` répond la **taille du module** — ce que la
lambda de `BuildingModules.java` déclare, et ce que la table peut porter — et le partage est
modélisé ailleurs, dans `crate::colony_buildings::rules::StaffPool::Building` (dossier d'un autre
agent). Ce dossier ne peut pas additionner : il ne possède pas le bâtiment. Le rapport nomme la
couture.

## 3. Le citoyen, pour `AbstractJob.assignTo` et `onRemoval`

**Ce que je voulais faire** : porter les deux règles d'embauche et de renvoi.

**Ce qui existe** : `crate::citizens` (autre dossier) possède le citoyen, son inventaire et son
entité ; `crate::citizens::employment::assign` porte déjà les trois refus d'assignation
(`AlreadyAssigned`, `HutFull`, `NotEmployed`).

**Ce que j'ai fait** : rien ici, et c'est volontaire. `assignTo` a besoin du citoyen pour être
déplacé d'un module à l'autre (`AbstractJob.java:162-178`) et `onRemoval` a besoin de son
inventaire et de ses six emplacements d'équipement (`:426-467`) : les deux vivent dans le
dossier du citoyen, pas dans celui des métiers. Le rapport le range en « hors de mon dossier »
au lieu d'en écrire une moitié qui ne compilerait pas.

## 4. Le seuil de vidage quand il dépend de l'état

**Ce que je voulais faire** : un nombre exact pour les deux métiers dont Java répond selon
l'état courant.

**Ce qui existe** : `DumpScale::HutOwned`, qui répond `None` — donc « le bâtiment ou l'état
répond », jamais un faux nombre.

**Ce que j'ai fait** : `None` pour le planteur (`EntityAIWorkPlanter.java:445-457` : la limite du
module de plantation, ou `super` = 32 hors de l'état de champ) et pour le bétonnier
(`EntityAIConcreteMixer.java:183-186` : `getMaxConcretePlaced()` en récolte, `super` sinon). Le
commentaire de chaque ligne donne les deux branches ; un `i32` unique aurait inventé une
troisième valeur que Java n'a pas.

## 5. Le consommateur des stations externes

Le consommateur de `getWorkStations` (`core/colony/buildings/modules/BuildingResourcesModule.java:149`) n'est pas porté : `external_work_stations` offre la station sans être encore lue par personne — c'est écrit, pas maquillé en câblage.
