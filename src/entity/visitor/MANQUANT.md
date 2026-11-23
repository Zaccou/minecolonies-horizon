# Ce qui manque au module `entity::visitor`, et ce que je voulais faire

Chaque entrée dit **ce que je voulais faire** (avec la ligne Java), **ce que le SDK
offre réellement** (déclaration citée, `fichier:ligne`), **ce que j'ai fait à la
place**, et **ce que ça coûte**. Rien de tout cela n'est du code fictif dans les
`.rs` : ce fichier est la liste des trous.

Déclarations citées : `.horizon/sdk/api/crates/` (SDK épinglé `4dc6455d`).

---

## 1. Une entité de visiteur ne se relit pas sans un contournement

**Voulu.** `VisitorData.deserializeNBT` (`core/colony/VisitorData.java:64-71`) relit
le compound du citoyen puis ses trois propres clés. Le port a déjà ce lecteur :
`entity::data::Citizen::from_compound` (`src/entity/data.rs:411-463`).

**Ce que le port offre, et qui bloque.** `Citizen::from_compound` finit par
`citizen.check()?` (`src/entity/data.rs:461`), et `check` refuse **tout id
négatif** : `if self.id <= 0 { return Err(Refusal::NoId) }` (`src/entity/data.rs:358`).
Or **tout id de visiteur est négatif** : `nextVisitorID = -1` et
`createAndRegisterCivilianData` post-décrémente (`core/colony/managers/VisitorManager.java:65`,
`:298`) — c'est même la raison pour laquelle `src/manager_01/views.rs:40` route un id
non positif vers les visiteurs. Java, lui, ne contrôle rien à la relecture : le
`id <= 0` n'est testé qu'à l'enregistrement de l'entité
(`CitizenColonyHandler.java:98-102`).

**Fait à la place.** `Visitor::from_compound` lit l'id, refuse un id positif
(`Refusal::NotVisitor`), puis relit le compound citoyen avec **la valeur absolue de
l'id** et réécrit le vrai id derrière (`src/entity/visitor/mod.rs:293-309`). Le
lecteur de `data` est réutilisé tel quel, pas dupliqué.

**Coût.** Deux traversées de la carte NBT au lieu d'une, et un id `i32::MIN` qui doit
passer par un id factice de `1` le temps d'un appel. Le correctif propre est une
ligne hors de mon dossier : un `Citizen::from_compound` qui prend l'id tel quel, ou
un `check` qui accepte un id fourni par l'appelant. Tant que ce n'est pas fait,
**personne d'autre ne peut relire un visiteur** sans refaire ce contournement.

---

## 2. Le garde de `setCivilianData` n'est pas représentable

**Voulu.** `VisitorCitizen.setCivilianData` (`:213-221`) n'accepte que
`VisitorData` : `if (data != null && data instanceof IVisitorData)`, et **ignore
silencieusement** tout le reste, parce que `ICivilianData` est une seule interface
pour deux enregistrements.

**Ce que le port offre.** Le type. `entity::visitor::Visitor` **est**
l'enregistrement du visiteur (`src/entity/visitor/mod.rs:184-192`), et
`Visitor::of` (`:208-210`) est le seul chemin qui en construit un depuis un
`Citizen` relu : donner un citoyen ordinaire à un visiteur ne compile pas.

**Fait à la place.** Rien à l'exécution — c'est le compilateur qui refuse.

**Coût.** Aucun refus nommé à tester, donc pas de test « refus » pour cette règle.
`MANQUANT` le dit plutôt que d'inventer un refus que le type rend inatteignable.

**Et la deuxième instruction du même méthode est perdue.** Après le garde, `:219`
appelle `data.initEntityValues()` — qui pousse id, colonie, nom, santé, sexe,
texture, sommeil, métier et style dans les **données synchronisées de l'entité**
(`CitizenData.java:542-575`), et prévient dans le journal quand l'entité manque.
Rien de tout cela n'est porté : le port n'a pas d'entité dans ce module (voir §3).

---

## 3. Le rendu et le modèle : refusés, comme demandé

**Voulu.** `VisitorCitizen` se dessine comme un citoyen : `setModelId`,
`setTextureId`, `setRenderMetadata` (`CitizenColonyHandler.java:149-154`), et le
client rafraîchit sa vue toutes les vingt secondes (`VisitorCitizen.java:512-524`).

**Ce que le port offre.** Rien d'utile pour un visiteur : `src/render/models.rs`
tient une table de modèles par métier, et le citoyen du port est un
`minecraft:wandering_trader` déguisé (`src/citizen.rs`, `lib.rs:24-27`). Aucun
modèle, aucune texture, aucun rendu de visiteur n'existe.

**Fait à la place.** Aucun code. Le visiteur est décrit comme donnée (nom, genre,
texture dans `entity::data`), et rien ne le dessine.

**Coût.** Un visiteur du port est invisible en jeu. C'est le poste 10 de
`GAP_CODE.md` (« modèles de citoyens », 7 933 lignes de Java) qui le débloquera, pas
ce module.

**Ce qui est du même tonneau et n'est porté nulle part.** Les trois canaux par
lesquels Java synchronise un visiteur avec le client, et le nom affiché :
`defineSynchedData` (`:494-500`, les deux id synchronisés), `onSyncedDataUpdated`
(`:614-622`), `getCitizenDataView` (`:470-492`), la relecture périodique de
`aiStep` côté client (`:512-524`, toutes les vingt secondes plus le style de
texture) et `setCustomNameVisible(alwaysRenderNameTag)` (`:134`, réappliqué tous
les 500 ticks côté serveur, `:528-531`). Le port n'a ni vue cliente ni entité
visiteur : tout cela tombe avec le rendu, et rien n'en est simulé.

---

## 4. La chaise : la décision est portée, l'entité qui la porte ne l'est pas

**Voulu.** `SittingEntity.sitDown(pos, entity, maxLifeTime)`
(`core/entity/other/SittingEntity.java:211-260`) : si l'entité monte déjà quelque
chose, répondre `true` sans bouger (`:212-215`) ; si la place est occupée, répondre
`false` (`:216-219`) ; sinon créer une entité invisible posée sur la boîte de
collision la plus basse du bloc (`:221-246`), `startRiding` (`:257`), et
éventuellement tourner la tête du banc (`:248-255`).

**Ce que le SDK offre, et ce qui manque.**

- monter : **existe** —
  `fn entity_start_riding(&mut self, entity: EntityRef, vehicle: EntityRef, force: bool) -> bool;`
  (`horizon-mod-vocab/src/host/entities.rs:807`) ;
- poser l'entité : **existe** —
  `fn summon(&mut self, dimension: &str, kind: &str, pos: [f64; 3], nbt: Compound) -> Option<u32>;`
  (`host/entities.rs:55`) ;
- la boîte de collision : **existe** —
  `fn state_outline(&self, state: BlockState) -> Option<Vec<[f64; 6]>>;`
  (`host/tags.rs:29`) ;
- la pose : **lecture seule** —
  `fn entity_pose(&self, entity: EntityRef) -> Option<&'static str>;`
  (`host/entities.rs:518`) ; aucun poseur, mais `startRiding` fait poser vanilla ;
- **ce qui manque vraiment** : (a) le type d'entité `minecolonies:sitting` n'est pas
  déclaré dans ce paquet — il faudrait un fichier `data/…/entity_type/`, hors de mon
  dossier ; (b) le registre des places occupées est un `static Map<ResourceKey<Level>,
  Set<BlockPos>>` (`SittingEntity.java:36`, `:203-206`), c'est-à-dire un index par
  dimension que rien dans le SDK ne fournit : le port devrait balayer les entités de
  siège à proximité, et cette requête n'existe pas non plus (pas de « entités dans une
  boîte »).

**Fait à la place.** `seats::sit_down(at, seated, occupied)` et
`seats::pick_seat(seats, taken, roll)` décident **quelle** place et **si** on s'assoit
(`src/entity/visitor/seats.rs:83-142`) ; l'ensemble occupé est une valeur que
l'appelant fournit, et `Visitor::sit_at` écrit la place sans garde, comme
`VisitorData.setSittingPosition` (`VisitorData.java:114-117`).

**Coût.** Un visiteur « assis » l'est dans sa donnée, pas dans le monde : rien ne le
pose sur le banc, donc le joueur ne voit pas la différence entre s'asseoir et rester
debout, et `EntityAIVisitor` (`src/entity_ai/visitor.rs`) ne peut pas lire
`getVehicle() instanceof SittingEntity` (`EntityAIVisitor.java:206`).

---

## 5. Le dialogue de taverne et l'écran d'inventaire : refusés

**Voulu.** `checkAndHandleImportantInteractions` (`:428-442`) : sur le client, shift =
`OpenInventoryMessage` (`:432`), sinon `new WindowInteraction(citizenDataView).open()`
(`:439`). C'est **la** conversation de taverne (le récit de recrutement,
`TavernBuildingModule.java:184-186`).

**Ce que le port offre.** `fn open_menu(&mut self, uuid: u128, rows: u8, title: Text,
items: Vec<Option<ItemStack>>, replace: MenuReplace)` (`host/menus.rs:20`) ouvrirait
un conteneur, à condition qu'un type de menu « inventaire du citoyen » soit déclaré :
ce paquet n'en déclare qu'un, celui de la hutte (`lib.rs:164-165`). Pour la fenêtre
de dialogue, `WindowInteraction` est une fenêtre **blockui** (une bibliothèque de
l'écosystème Forge) : il n'en existe aucun équivalent dans le SDK.

**Fait à la place.** `damage::Screen::{Inventory, Dialogue}` nomme les deux branches
(`src/entity/visitor/damage.rs:169-175`) et `damage::interact` les renvoie sans rien
ouvrir ; `MANQUANT` les liste au lieu d'écrire une fenêtre fictive.

**Coût.** Le joueur ne peut pas parler à un visiteur, donc **pas de récit de
recrutement, pas d'achat de recette, pas de taverne jouable** — c'est le poste 2 de
`GAP_CODE.md` qui reste à moitié fait : l'entité et ses règles sont là, le contact
avec le joueur ne l'est pas.

---

## 6. La ligne de mort ne peut pas viser « les managers »

**Voulu.** `MessageUtils.format(MESSAGE_INFO_COLONY_VISITOR_DIED, nom, cause, pos)
.withPriority(MessagePriority.DANGER).sendTo(colony).forManagers()`
(`VisitorCitizen.java:578-583`).

**Ce que le SDK offre.** Deux écritures de chat, et aucune des deux ne convient :
`fn broadcast(&self, line: Text) -> Result<(), TextFormError>;`
(`host/services.rs:194`), qui parle **à tout le serveur** et au journal, et
`fn chat_line(&mut self, line: Text) -> Result<(), TextFormError>;`
(`host/network.rs:23`), qui écrit **sur le client courant** seulement. Il n'existe ni
priorité (`MessagePriority`), ni audience (`forManagers`), ni envoi à un joueur
désigné côté serveur.

**Fait à la place.** `lifecycle::Notice` porte les quatre arguments, plus
`priority: "DANGER"` et `managers_only: true` comme constantes
(`src/entity/visitor/lifecycle.rs:186-196`), et `lifecycle::died` la construit
seulement du côté serveur (`:227-253`).

**Coût.** Si le câblage envoie cette ligne, ce sera un `broadcast` : **tous** les
joueurs du serveur la verront, pas seulement les gestionnaires de la colonie. Mieux
vaut ne rien envoyer que prévenir le serveur entier d'une mort privée ; la décision
est donc juste, sa diffusion ne l'est pas encore.

---

## 7. `decreaseSaturationForAction` n'a pas de méthode publique dans le port

**Voulu.** `decreaseSaturation(SATURATION_DECREASE_FACTOR * 3)` (`:271`) et
`decreaseSaturation(SATURATION_DECREASE_FACTOR * 3 / 100.0)` (`:284`), c'est-à-dire
`CitizenData.decreaseSaturation` (`CitizenData.java:1164-1170`).

**Ce que le port offre.** La règle existe mais **à l'intérieur** de
`Needs::advance(ticks, &Advance)` : `self.saturation = (self.saturation - (decrease *
advance.food_modifier).abs()).max(0.0); self.just_ate = false;`
(`src/citizens/needs.rs:332-333`). Aucune méthode publique ne retire un montant
arbitraire ; `advance` calcule le sien à partir d'un nombre de ticks.

**Fait à la place.** `Visitor::decay(Decay::Action)` renvoie le montant (`0.06`) et le
délai de dirty (`400` ticks) ; `Decay::Continuous` renvoie `0.0006` et `2400`
(`src/entity/visitor/mod.rs:315-339`). La soustraction n'est pas refaite.

**Coût.** Le câblage ne peut pas appliquer ces deux montants sans soit passer par un
`Advance` factice, soit ajouter un `Needs::decrease(amount)`. Tant que ce n'est pas
fait, **un visiteur ne meurt pas de faim** : il reste indéfiniment dans la taverne
(le module `entity_ai::visitor::reduce_time` calcule bien la fin de visite, mais rien
ne la déclenche).

**Et la porte de la colonie inactive n'est nulle part.** `CitizenData.decreaseSaturation`
ne retire rien du tout quand la colonie n'est pas active : tout le corps est sous
`if (colony != null && colony.isActive())` (`:1166`). `citizens/needs.rs:332` fait la
soustraction sans ce test — dossier d'un autre agent, signalé dans
`RAPPORT_AUDIT.md` plutôt que corrigé ici.

---

## 8. Aucun tick par entité pour appeler ces règles

**Voulu.** `VisitorCitizen.aiStep` (`:502-533`) rappelle `registerWithColony` **à
chaque tick** côté serveur (`:527`), et `setRemoved` (`:624-629`) appelle
`onCitizenRemoved`.

**Ce que le SDK offre.** Un hook global :
`fn entity_tick_pre();` (`horizon-mod-vocab/src/hooks/entity_tick_pre.rs:22`) — il
reçoit *une* entité et s'exécute pour **toutes** les entités qui tickent, à chaque
tick. Il faut donc tester le type et rester très bon marché.

**Fait à la place.** `lifecycle::admit`, `lifecycle::release` et `lifecycle::died`
sont des fonctions pures ; `src/citizen.rs` ne les appelle pas (ce fichier ne m'
appartient pas).

**Coût.** Un visiteur n'est **pas** enregistré auprès de la colonie tant que
personne n'appelle `admit` : sa mort ne retire pas l'enregistrement, et son retrait
n'écrit pas sa dernière position. C'est la couture qui manque, pas la règle.

---

## 9. Le délai de `markDirty` n'existe pas

**Voulu.** `citizenData.markDirty(20 * 20)` (`:272`) et `markDirty(20 * 60 * 2)`
(`:285`) : la donnée est renvoyée au client après un délai, pas tout de suite
(`CitizenData.markDirty(int)`, `:430-437`).

**Ce que le SDK offre / ce que le port a.** Aucune notion de dirty timer dans le
port : `entity::data` ne porte pas de drapeau, `manager_07::visitors` a un drapeau par
enregistrement et par gestionnaire (`Visitors::mark_dirty`) mais pas de délai.

**Fait à la place.** `ACTION_DIRTY_TICKS = 400` et `CONTINUOUS_DIRTY_TICKS = 2400`
sont exportés avec les montants (`src/entity/visitor/mod.rs:111-113`), pour que le
câblage n'ait pas à réinventer les deux valeurs.

**Coût.** Si le câblage envoie sans délai, un visiteur coûte un paquet par action au
lieu d'un toutes les vingt secondes.

---

## 10. La position de requête (`ILocation`) n'est pas modélisée

**Voulu.** `VisitorCitizen.getLocation` (`:150-158`) construit un `ILocation` à partir
de l'entité (`StandardFactoryController.getNewInstance(TypeConstants.ILOCATION, this)`),
pour que le visiteur puisse être le demandeur d'une requête.

**Ce que le port offre.** `crate::requests::Requester` est un couple
`(building: String, at: [i32; 3])` (`src/requests/request.rs:108-118`) : il n'y a pas
de demandeur « entité ».

**Fait à la place.** Rien : un visiteur ne demande rien.

**Coût.** Une requête dont le visiteur serait le demandeur n'est pas exprimable ; en
pratique, les visiteurs ne demandent rien dans Java non plus (aucun appel à
`createRequest` dans `VisitorCitizen`), donc le coût est nul — noté quand même.

---

## 11. L'inventaire du visiteur et ce qu'il laisse tomber

**Voulu.** `dropEquipment` (`:588-600`) vide l'inventaire du citoyen au sol ;
`getInventoryCitizen` (`:228-233`) est `getCitizenData().getInventory()`, et
`createMenu` (`:395-400`) ouvre un `ContainerCitizenInventory`.

**Ce que le port offre.** `src/inventory/mod.rs` dit lui-même qu'il n'y a **pas**
d'inventaire de citoyen : « No citizen inventory (`InventoryCitizen` has 27 slots,
held-item indices and every armour rule, `api/inventory/InventoryCitizen.java:30-58`) ».

**Fait à la place.** Rien. `Visitor` n'a pas d'inventaire, donc `dropEquipment` n'a
rien à vider.

**Coût.** Un visiteur ne peut rien porter, et un visiteur qui meurt ne laisse rien
tomber. En Java il porte au moins le casque de son coût de recrutement
(`TavernBuildingModule.java:234`).

---

## 12. La liste des places vient des tags du blueprint, et ce lecteur n'existe pas

**Voulu.** `TavernBuildingModule.initTagPositions` (`:364-396`) lit
`te.getWorldTagPosMap()` et retient les positions dont les tags contiennent `sit`,
`sit_in` ou `sit_out` (`SchematicTagConstants.java:11-15`).

**Ce que le SDK offre.** Rien pour un **block entity** : `host/block_entities.rs` ne
déclare aucune lecture de carte de tags (aucune occurrence de `tag` dans le fichier).
`src/blueprint` lit les `Tile` tags d'une **structure** sauvegardée
(`src/blueprint/structure_nbt.rs:1083`), pas ceux d'un bâtiment déjà posé.

**Fait à la place.** `seats::free_seats` et `seats::pick_seat` prennent la liste des
places **en paramètre** ; le module ne l'invente pas.

**Coût.** Sans cette liste, une taverne du port n'a **aucune** place assise : les
deux fonctions refusent avec `entity.refusal.no_free_seat` sur une liste vide, ce qui
est le bon refus mais pas un service.

---

## 13. `ItemStack.of` interroge le registre du **jeu**, le port n'a que ses propres items

**Voulu.** Relire le coût de recrutement comme Java : `ItemStack.of(getCompound(rcost))`
puis `setCount(getInt(rcostqty))` (`VisitorData.java:74-79`). `ItemStack.of` résout
l'id contre le registre d'items du jeu — vanilla **et** tous les mods chargés — et rend
`ItemStack.EMPTY` quand rien ne le nomme, si bien qu'un id inconnu **efface** le coût
au lieu de le refuser.

**Ce que le port offre.** Sa propre table, et rien d'autre depuis un module pur :
`pub fn get(path: &str) -> Option<&'static ItemEntry>` (`src/items/mod.rs:717`), qui
tient les **156** items du mod et **aucun** item vanilla (`minecraft:` y rend `None`
par construction, `:721-726`). L'équivalent exact de `ItemStack.of` existe dans le SDK
— `fn item_key(&self, id: &Identifier) -> Option<ItemKey>;`
(`horizon-mod-vocab/src/host/items.rs:22`) — mais c'est un **appel d'hôte**, et ce
module n'en fait aucun (c'est ce qui rend ses règles testables sans jeu).

**Fait à la place.** `recruit_of` résout le nom normalisé dans `crate::items`
(`src/entity/visitor/mod.rs:413-415`) et rend `None` s'il n'y est pas : c'est le
`ItemStack.EMPTY` du Java, contre la seule table que la crate possède.

**Coût.** Un coût de recrutement en **item vanilla** — du pain, un lingot de fer —
est relu comme **absent**, alors que Java le garde. Ce n'est pas une règle fausse,
c'est un registre incomplet : le correctif propre est soit des lignes vanilla dans
`src/items`, soit un `Host::item_key` appelé par le câblage au chargement (et non par
ce module). Un id réellement inconnu, lui, se comporte exactement comme Java.

