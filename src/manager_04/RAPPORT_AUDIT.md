# Audit de fidélité — `src/manager_04` contre le Java

Relecture de `events.rs`, `subscribers.rs`, `connections.rs`, `citizens.rs`, `nbt.rs` et
`building_events/` contre les sources Java de
`~/opencode-server/workspace/minecolonies-src/src/main/java/com/minecolonies/`.

**Aucune compilation n'a été lancée** (consigne de la mission : l'orchestrateur compile). Aucun test
n'a été réécrit pour faire passer une implémentation : chaque attente de test qui a changé est corrigée
**contre** une ligne Java, citée à chaque fois.

---

## 1. Méthode

Pour chaque règle, dans cet ordre :

1. ouvrir le commentaire `fichier.java:ligne` du Rust et le Java à cette ligne ;
2. **re-dériver la règle depuis le Java seul** avant de relire le Rust — borne, ordre des écritures,
   constante, cas vide, refus ;
3. comparer, et ne corriger que là où une ligne Java contredit le Rust.

Les vérifications qui ne sont pas de la lecture de code ont été faites dans les sources :

| Ce qui a été mesuré | Comment |
| --- | --- |
| les 9 clés de type (`citizen_born`, …) | les 9 `*_EVENT_ID = new ResourceLocation(MOD_ID, "…")` ouverts un par un |
| les 15 clés NBT de connexion | `NbtTagConstants.java` ligne par ligne (`pos` 51, `prevpos` 52, `nextpos` 53, `colony` 61, `targetcolony` 62, `status` 72, `connections` 99, `gatehouses` 101, `connectionevents` 102, `pending` 103, `connectiontype` 104, `diplomacy` 112, `colonies` 41, `id` 8, `name` 9) |
| les 2 clés du citoyen | `citizens` (`NbtTagConstants.java:19`) dans `citizenManager` (`:57`, lu `Colony.java:770`, écrit `:936`) — porté par `crate::persistence::format` |
| les constantes | `MAX_COLONY_EVENTS = 100` (`ColonyConstants.java:69`), `UPDATE_STATE_INTERVAL = 100` (`:56`), `TICKS_HOUR = 72_000` (`Constants.java:33`), `CITIZEN_LIMIT_DEFAULT = 25` (`CitizenConstants.java:13`), `HALF_BLOCK`/`SLIGHTLY_UP` (`Constants.java:48-49`) |
| les ordinaux énum | `DiplomacyStatus` (ALLIES 0, NEUTRAL 1, HOSTILE 2), `ConnectionEventType` (5 valeurs), `PendingConnectionType` (3 valeurs) |

---

## 2. Deux prémisses de la mission qui ne tiennent pas (dites, pas contournées)

**2.1 `EventManager.java` et `EventStructureManager.java` ne sont pas des sources de `manager_04`.**
La mission les liste ; le module ne les porte pas et ne doit pas les porter. Ils sont déjà ailleurs, et
`manager_05/mod.rs` le dit explicitement :

* `EventManager.java` (271 l.) → `crate::manager_05::events` (`EventBook` : le compound
  `event_manager`, le compteur `event_currentID`, la liste `events_list`) **et** `crate::events::raid`
  (`Lifecycle`, le tick, les quatre sorties) ;
* `EventStructureManager.java` (212 l.) → `crate::manager_05::structure` (l'ancre de sauvegarde,
  `eventstructure_manager`, la restitution à `onFinish`).

Le `manager_04/mod.rs` ne les mentionne pas, et c'est cohérent : les quatre gestionnaires de ce module
sont `CitizenManager`, `ColonyConnectionManager`, `ColonyPackageManager` et
`EventDescriptionManager`. Les deux clés de sauvegarde ne se croisent pas (`event_descs_list` ici,
`events_list` là-bas). **Rien à porter, rien à corriger** — mais la mission aurait envoyé un agent
écrire un second `EventManager` si je l'avais suivie.

**2.2 « Chaque règle porte sa source » : quatre citations étaient fausses, corrigées.**

| Fichier | Avant | Après | Preuve |
| --- | --- | --- | --- |
| `nbt.rs` (`position`) | `BlockPosUtil.java:219-226` | `:88-96` (+ note `:219-226` = `writeToListNBT`) | `write` est à 88-96, `writeToListNBT` à 219-226 |
| `nbt.rs` (`boolean`) | « Java's `CompoundTag.getBoolean`: anything but a zero byte is true » | idem **+ la réserve** : `getByte` ne lit qu'un `Byte` | `CompoundTag` n'est pas dans ce dépôt → `a verifier` |
| `building_events/mod.rs`, `tests.rs` | `BuildingUpgradedEvent.java:48` | `:49` | `grep -n 'return "Building Upgraded"'` → 49 |
| `complete.rs` (`Refusal::Level`) | « Java clamps instead » | « Java **ignore** le niveau » | `:482-485` = `if (level > getMaxBuildingLevel()) return;` |

Et deux liens de documentation ne pointaient sur rien : `[`super::MANQUANT`]` depuis
`building_events/*` désigne un item qui n'existe pas (`MANQUANT.md` est un fichier, pas un `mod`). Remplacés
par `MANQUANT.md` (lien relatif) et `../MANQUANT`.

---

## 3. Divergences corrigées (5), avec avant / après

### 3.1 `connections.rs` — la branche « gate house » de `resolve` lisait le mauvais `next`

**Java** (`ColonyConnectionManager.java:255-275`) :

```java
if (gateHouses.contains(pendingConnection.getKey())) {
    final ColonyConnectionNode nextNode = colonyConnections.get(pendingConnection.getValue().getNextNode());
    if (nextNode != null) {
        nextNode.alterPreviousNode(pendingConnection.getKey());
        …
```

Le `next` vient de **l'entrée pendante** (`pendingConnection.getValue()`), pas d'un nœud à la position de
la porte. Or une gate house **n'est pas** dans `colonyConnections` (seul un `DEFAULT` y est écrit,
`:227-238`) : lire `self.node(at)` ne trouve rien.

Avant :

```rust
let next = self.node(at).map(|node| node.next).unwrap_or(ZERO);
if next != ZERO {
    if let Some(node) = self.nodes.get_mut(&next) { node.previous = at; }
    if target != NO_TARGET { … reciprocal … }
}
```

Après :

```rust
let next = pending.node.next;
if let Some(node) = self.nodes.get_mut(&next) {
    node.previous = at;
    if target != NO_TARGET { … reciprocal … }
}
```

**Ce que ça changeait.** `addNewGateHouse` (`:522-545`) crée un `FIX_PATH` **à la position de la porte**
dont le `next` est l'orphelin à raccrocher. Avec l'ancien code, ce chemin arrivait, annonçait
`SIGN_CONNECTED`, et laissait l'orphelin avec `previous == 0` : la chaîne ne rejoignait jamais sa propre
porte, et aucun `Reciprocal` n'était produit (donc la colonie d'en face n'apprenait jamais le lien).
**Aucun test ne couvrait cette branche** — d'où le bug invisible. Nouveau test :
`a_gate_house_that_arrives_mends_the_orphan_it_was_placed_for`.

### 3.2 `connections.rs` — `notice` refusait avant d'enregistrer, Java enregistre d'abord

**Java** (`:722-784`), dans cet ordre :

1. `:726-730` — `getColonyByDimension(originId)` rend `null` → `return`, **rien** n'est écrit ;
2. `:732` — `connectionEvents.put(id, event)` ;
3. `:735-748` — l'origine est-elle dans `directlyConnectedColonies` puis dans
   `indirectlyConnectedColoniesCache` ? Sinon `return` : **l'événement reste** ;
4. `:750-758` — statut + mise à jour de mon lien ;
5. `:763-776` — l'origine me connaît-elle ? Sinon `return` : l'événement et mon lien restent, la
   diplomatie non ;
6. `:778-783` — les deux `diplomacyStatus` et l'enregistrement chez l'origine.

Le port faisait `:735-748` **avant** `:732`, et confondait donc le cas 1 et le cas 3.

Avant (extrait) :

```rust
let held = self.direct.get(&notice.id).or_else(|| self.indirect.get(&notice.id)).cloned();
let Some(held) = held else { return Err(Refusal::UnknownOrigin { id: notice.id }) };  // rien d'écrit
…
self.notices.insert(notice.id, notice.clone());
let Some(other) = other else { return Err(Refusal::OriginUnreachable { … }) };
```

Après :

```rust
let Some(other) = other else {
    return Err(Refusal::NoSuchColony { colony: notice.id });   // :726-730, rien d'écrit
};
self.notices.insert(notice.id, notice.clone());                 // :732
let Some(held) = held else { return Err(Refusal::UnknownOrigin { id: notice.id }) };  // :735-748
…
let Some(theirs) = theirs else { return Err(Refusal::OriginUnreachable { id: notice.id }) };  // :763-776
```

**Ce que ça changeait.** Une colonie qui **existe** mais que je ne connais pas encore perdait son
événement (`ALLY_REQUEST` d'une colonie nouvellement découverte) ; Java le garde et l'affiche dans la
page d'alliance. Et l'absence complète de la colonie d'origine, qui n'écrit rien chez Java, était
indistinguable du cas précédent.

**Le test était faux au regard du Java** et a été corrigé, pas l'inverse : il affirmait
« an unknown origin writes nothing at all, not even the notice (`:727-730`) » pour un cas qui est en
réalité `:735-748`. Il couvre maintenant les deux : `None` → `NoSuchColony`, rien d'écrit ; `Some` mais
absent de mes deux cartes → `UnknownOrigin`, **notice enregistrée** (`:732`).

### 3.3 `citizens.rs` — `recalculate` marquait `isCitizensDirty`, Java marque la colonie

`calculateMaxCitizens` (`:423-459`) finit par `colony.markDirty();` (`:457`). `markDirty()` du
gestionnaire, lui, est la **paire** `colony.markDirty() + isCitizensDirty = true` (`:476-481`). Un
recomptage seul n'envoie donc aucun paquet citoyen en Java.

Avant : `if changed { …; self.mark_dirty(); }` — où `Manager::dirty` **est** `isCitizensDirty` (c'est
`Flags::citizens`, `src/manager_04/subscribers.rs`).
Après : le `mark_dirty` est retiré de `recalculate` ; `remove` le garde (`:405` est bien la paire).

**Coût réel** : `Plan::citizens` était demandé après un simple recomptage là où Java n'envoyait rien
(le `sendPackets` de Java ne produit alors aucun message, donc l'écart était invisible côté fil — mais
le drapeau, lui, était faux). Deux assertions ajoutées : un recomptage ne salit pas, un retrait salit.

### 3.4 `citizens.rs` — `unregister` ne testait pas l'identité de l'entité

**Java** (`:162-170`) :

```java
final ICitizenData data = citizens.get(entity.getCivilianID());
if (data != null && data.getEntity().isPresent() && data.getEntity().get() == entity) {
    citizens.get(entity.getCivilianID()).setEntity(null);
}
```

Avant : `unregister(id)` détachait dès que l'id existait — une entité périmée d'un ancien spawn
détachait donc l'entité vivante.
Après : `unregister(id, uuid)`, et `head.uuid == uuid` **est** le test d'identité, parce que `register`
n'attache jamais qu'une entité dont l'uuid égale celui de la fiche (`:137`).

Test étendu : `unregister(4, 99)` laisse attaché, `unregister(4, 4)` détache.

### 3.5 `citizens.rs` — `mourn` excluait le défunt de son propre registre, Java ne l'exclut pas

**Java** (`:640-657`) :

```java
if (!(citizen.getJob() instanceof AbstractJobGuard) && !(citizen.getJob() instanceof JobUndertaker)
    && (citizen.isRelatedTo(data) || citizen.doesLiveWith(data)))
{
    citizen.getCitizenMournHandler().addDeceasedCitizen(data.getName());
}
```

et `CitizenData.doesLiveWith` (`CitizenData.java:798-801`) :

```java
return data.getHomeBuilding() != null && getHomeBuilding() != null
    && data.getHomeBuilding().getPosition().equals(getHomeBuilding().getPosition());
```

`doesLiveWith(self)` est donc **vrai pour tout citoyen logé**, et `EntityCitizen.die()`
(`EntityCitizen.java:1566`) appelle `updateCitizenMourn(citizenData, true)` **avant** que le
`CitizenData` quitte la colonie : la boucle contient le défunt, et Java inscrit son propre nom dans son
propre registre de deuil. L'ancienne justification du port (« Java leans on `isRelatedTo(self)`
answering false ») ne lisait que la moitié du `||`.

Avant : `if mourns(...) && head.id != deceased { … }` — une réparation silencieuse.
Après : `if mourns(head.job, related.contains(&head.id)) { … }`, sans le paramètre `deceased` (la règle
ne le lit pas ; il ne servait qu'à l'exclusion). La charge revient à l'appelant : `related` doit être
évalué **pour le défunt aussi**.

**Test corrigé** (`:646` + `CitizenData.java:798-801`) : `recorded` passe de `[1]` à `[1, 5]` quand le
défunt est logé et dans `related`.

---

## 4. Tableau de fidélité

Verdicts : **fidèle** — la règle Java est reproduite ; **divergent-corrigé** — corrigé dans cette
passe ; **divergent** — écart assumé et justifié (§5) ; **partiel** — une moitié de la règle manque,
nommée ; **absent** — pas porté, nommé dans un `MANQUANT`.

### `events.rs` — `EventDescriptionManager.java`

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 1 | `MAX_COLONY_EVENTS = 100` | `ColonyConstants.java:69` | fidèle |
| 2 | `KEY_EVENTS = "event_descs_list"` | `:35` | fidèle |
| 3 | 9 `Kind` + chemins + ordre du registre | `ModColonyEventDescriptionTypeInitializer.java:27-35`, 9 `*_EVENT_ID` | fidèle |
| 4 | `Kind::from_path` → `None` | `:89-96` | fidèle |
| 5 | `push` : `poll` si plein, **puis** `add` | `:55-58` | fidèle |
| 6 | `push` estampille `colony.getDay()` | `:59` | fidèle |
| 7 | `push` ne marque rien de sale | `:61-68` | absent (`MANQUANT` §5) |
| 8 | `summary` : `includeInSummary && day == colonie` | `:125` | fidèle |
| 9 | clé de résumé pour 3 types / 9 | `CitizenBornEvent.java:79`, `Died:134`, `GrownUp:79` | fidèle |
| 10 | ordre du résumé = première rencontre | `:132` (`Object2IntOpenHashMap`) | divergent |
| 11 | événement résumé sans clé : écarté | `IColonyEventDescription.java:88-92` (`""`) | divergent |
| 12 | `news()` → `None` si vide | `:131`, `:144` | fidèle |
| 13 | préfixe / `", "` / `"!"` **hors** traduction | `:136`, `:140`, `:146` | fidèle |
| 14 | une liste, `name` **dans** chaque record | `:104-117`, `:111` | fidèle |
| 15 | `read` n'applique pas le plafond | `:99` | fidèle |
| 16 | type inconnu → sauté | `:91-96` | fidèle |
| 17 | `name` absent → sauté | `:89` | fidèle (réserve §6) |
| 18 | item non-compound → sauté **et nommé** | `:85` `getList(key, TAG_COMPOUND)` | divergent-corrigé (commentaire) |
| 19 | `nbt::boolean` accepte un `Int` | `CompoundTag.getBoolean` (hors dépôt) | divergent (§5) |
| 20 | `nbt::int` accepte `Byte`/`Short` | `CompoundTag.getInt` (hors dépôt) | divergent (§5) |

### `subscribers.rs` — `ColonyPackageManager.java`

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 21 | faux joueur refusé par son nom | `:268-272`, `:295-299` | fidèle |
| 22 | `add_close` d'un proche existant : rien | `:274-279` | fidèle |
| 23 | `add_close` déclenche une passe | `:278` `updateColonyViews()` | partiel (§5) |
| 24 | `add_important` **sans** `contains` | `:301-302` | fidèle |
| 25 | `remove_close` : `new` **puis** `close` | `:285-286` | fidèle |
| 26 | `remove_important` : important + new, pas close | `:311-312` | fidèle |
| 27 | 5 motifs d'élagage, dans l'ordre, court-circuit | `:118-134` | fidèle |
| 28 | seul `close` perd un joueur | `:114-135` vs `:199` | fidèle |
| 29 | porte `!close.is_empty() \|\| !new.is_empty()` | `:167` | fidèle |
| 30 | vue `isDirty \|\| !new.is_empty()` | `:205` | fidèle |
| 31 | permissions : destinataires par **`isDirty`**, pas `permissions.isDirty()` | `:228-235` | fidèle |
| 32 | work orders : les deux ensembles, toujours | `:248-249` | fidèle |
| 33 | citoyens : le gestionnaire décide | `:182` → `CitizenManager.java:211-218` | fidèle |
| 34 | 6 drapeaux effacés à l'aveugle | `:193-198` | fidèle |
| 35 | work orders effacé **dans** l'envoi | `:255` | fidèle |
| 36 | `isDirty` effacé seulement si `new` vide | `:189-192` | fidèle |
| 37 | bit par joueur `isNewSubscription` | `:218` | partiel (§5) |
| 38 | minuteur d'absence | `:141-160` | ailleurs (`manager::lifecycle`) |

### `connections.rs` — `ColonyConnectionManager.java`

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 39 | `MAX_SIGN_RANGE = 5` | `:33` | fidèle |
| 40 | 50 blocs, comparés au carré | `:102`, `:127`, `:292`, `:533` | fidèle |
| 41 | aucun panneau tant qu'un chemin est pendant | `:119-123` | fidèle |
| 42 | porte à portée → `DEFAULT` sur la première trouvée | `:125-135` | fidèle |
| 43 | nœud ouvert le plus proche | `:92-114` | fidèle |
| 44 | remontée de chaîne **un pas trop tôt** (bug Java gardé) | `:142-148` | fidèle |
| 45 | `removeConnectionNode` : nœud, puis prev, puis next | `:167-187` | fidèle (§5 pour la garde `ZERO`) |
| 46 | `attemptEstablishConnection` **sans** garde de pendance | `:189-204` | fidèle |
| 47 | `resolve` retire l'entrée d'abord | `:222-225` | fidèle |
| 48 | nœud écrit **après** le contrôle de chaîne, `DEFAULT` seul | `:227-238` | fidèle |
| 49 | gate house : `next` de l'entrée pendante | `:255-275` | **divergent-corrigé** (§3.1) |
| 50 | `FIX_PATH`/`CONNECT_COLONY` jamais écrits dans le réseau (bug Java gardé) | `:227-238` | fidèle |
| 51 | échec non-`DEFAULT` → réessai perpétuel (bug Java gardé) | `:317-326` | fidèle |
| 52 | quatre contrôles avant la première écriture | `:341-430` | fidèle |
| 53 | deux chaînes marquent leur `target` | `:409-424` | fidèle |
| 54 | garde de cycle sur les deux remontées | `:409-424` (aucune) | divergent |
| 55 | `updateConnectedColonies` : oubli / renommage / indirect | `:472-502` | fidèle |
| 56 | `notice` : 3 refus, dans l'ordre `:726 → :732 → :735 → :763` | `:722-784` | **divergent-corrigé** (§3.2) |
| 57 | 6 listes, ordre de `serializeNBT` | `:671-720` | fidèle |
| 58 | `read` construit un gestionnaire neuf | `:621-669` (fusionne) | divergent |
| 59 | `target` absent relu `0`, frais `-1` (bug Java gardé) | `ColonyConnectionNode.java:33`, `:124-130` | fidèle |
| 60 | 3 ordinaux de `PendingConnectionType` | `PendingConnectionNode.java:20-24`, `:68`, `:80` | fidèle |
| 61 | `DiplomacyStatus` / `EventKind` + `switch` du statut | `DiplomacyStatus.java:6-7`, `ConnectionEventType.java:6-12`, `:750-756` | fidèle |
| 62 | 15 clés de sauvegarde | `NbtTagConstants.java` (tableau §1) | fidèle |
| 63 | `addNewGateHouse` : clé = position de la porte, le dernier survit | `:535-540` | fidèle |
| 64 | `removeGateHouse` : `previous` remis à zéro + `ZERO` chez les alliés | `:547-571` | fidèle |

### `citizens.rs` — `CitizenManager.java`

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 65 | id = plus petit trou dans `1..=count+1` | `:331-340` | fidèle |
| 66 | `register` : 0/absent, uuid, déjà attaché | `:123-160` | fidèle |
| 67 | `unregister` : l'entité doit être **la bonne** | `:166` | **divergent-corrigé** (§3.4) |
| 68 | `remove` : refus avant toute écriture, puis 5 effets | `:377-407` | fidèle |
| 69 | `remove` : paquet `ColonyViewRemoveCitizen` aux proches | `:399-402` | absent (`MANQUANT` §11) |
| 70 | `calculateMaxCitizens` : setters **dans** le `if` | `:453-458` | fidèle |
| 71 | `recalculate` salit les citoyens | `:457` (`colony.markDirty()`) | **divergent-corrigé** (§3.3) |
| 72 | `getMaxCitizens` : 3 bornes, plancher 1 | `:502-506` | fidèle |
| 73 | `getPotentialMaxCitizens` : même clamp | `:508-512` | fidèle |
| 74 | `maxCitizensFromResearch` | `:514-526` | fidèle |
| 75 | minuteur d'entité, court-circuité sans tribunal | `:587-591` | fidèle |
| 76 | `500 + 60 × niveau`, remis à 1200 | `:594-600` | fidèle |
| 77 | premier citoyen : sexe **tiré** (`None`) | `:617` | fidèle |
| 78 | sinon le sexe minoritaire, division `double` | `:621-628` | fidèle |
| 79 | `mourn` : ni garde ni croque-mort, famille **ou** colocation | `:646` | **divergent-corrigé** (§3.5) |
| 80 | `onCitizenSleep` : tout le monde, une fois | `:671-688` | fidèle |
| 81 | `getJoblessCitizen` : premier adulte sans hutte | `:409-421` | fidèle (§5, ordre) |
| 82 | marche des lits (`census`) : 2 branches + `else` | `:429-452` | partiel (`MANQUANT` §14) |
| 83 | sauvegarde `citizenManager.citizens` | `:173-204`, `NbtTagConstants.java:19`, `:57` | fidèle (`persistence::format`) |

### `building_events/` — `AbstractEntityAIStructureWithWorkOrder.java:373-463`

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 84 | 4 types, chemins, noms | 4 `*_EVENT_ID`, `getName()` `:48`/`:49`/`:50`/`:50` | fidèle |
| 85 | `super(false, …)` : aucun n'est résumé | 4 constructeurs | fidèle |
| 86 | type d'ordre → description, 1 pour 1 | `:400-422` + `WorkOrderType.java:10-13` | fidèle |
| 87 | niveaux : `BUILD`=1, `UPGRADE`=cible, `REPAIR`/`REMOVE`=courant | `:404`, `:409`, `:414`, `:419`, `BuildingBuiltEvent.java:36` | fidèle |
| 88 | ordre des six écritures (message, description, ordre, bâtiment, niveau, bus) | `:398-456` | fidèle |
| 89 | bâtiment absent : refus **après** la description | `:428-436` | fidèle |
| 90 | niveau écrit **sous condition** `getSchematicName().isEmpty()` | `:446`, la branche `:441-450` | partiel (`building_events/MANQUANT` §9) |
| 91 | sortie anticipée si l'ordre n'a pas de blueprint | `:375-383` | absent (`building_events/MANQUANT` §10) |
| 92 | `resetNeededResources()` | `:460` | absent (`building_events/MANQUANT` §11) |
| 93 | statistiques `StatsUtil` + `StatisticsManager` | `:403-420` | absent (`building_events/MANQUANT` §3) |
| 94 | phrase : clé, nom, direction, survol, vert, suffixe | `EntityAIStructureBuilder.java:296-333` | fidèle (§5, nom) |
| 95 | préfixe `job + " " + nom + ": "` | `MessageUtils.java:87-113` | fidèle |
| 96 | onze directions, bornes inégales | `BlockPosUtil.java:872-937` | fidèle |
| 97 | distance tronquée `(int)` | `:552-569` | fidèle |

---

### 4.5 L'ordre de chargement

La mission demande l'ordre, et il se vérifie dans `persistence::read` (`src/persistence/mod.rs:357-372`),
hors de ce dossier mais pour ces gestionnaires :

| Règle | Java | Port | Verdict |
| --- | --- | --- | --- |
| les citoyens avant les bâtiments | `CitizenManager.java:177` (« Citizens before Buildings, because Buildings track the Citizens »), `Colony.java:770` puis `:773` | `roster::read` puis `workshop::read`, et `workshop::read` reçoit `&citizens` | fidèle |
| le recalcul du plafond **après** les bâtiments | `Colony.java:776` → `CitizenManager.afterBuildingLoad` (`:711-720`) | `recalculate` est cette moitié ; `data.onBuildingLoad()` est `crate::citizens` | partiel |
| les descriptions d'événements après les événements de raid | `Colony.java:780` (`eventManager`) puis `:784` (`eventDescManager`) | deux compounds indépendants (`manager_05::events`, `manager_04::events`) : aucun ordre requis | fidèle (sans objet) |
| le gestionnaire d'ordres **après** recherche | `Colony.java:788-793` puis `:797` | `read_orders` puis `read_research` (ordre inverse) | divergent (hors dossier ; aucune dépendance lue par l'un ou l'autre) |

---

### 4.6 Dédoublonnage, durée de vie, et les trois refus demandés

**Aucune description n'est dédoublonnée, et c'est la règle.** `addEventDescription` (`:52-69`) ajoute
toujours : deux appels avec la même position, le même nom et le même niveau font deux entrées. Le
dédoublonnage des fins de chantier est **l'ordre de travail qui quitte le gestionnaire**
(`AbstractEntityAIStructureWithWorkOrder.java:424` → `AbstractWorkOrder.java:857` →
`WorkManager.java:94-118`), donc `building_events::complete` répond `Refusal::UnknownOrder` au deuxième
appel et n'écrit rien — ce que le test `a_replayed_completion_writes_nothing_more` pinne. Port : fidèle.

**Durée de vie : le plafond est la seule mort.** `+100` puis on jette le plus ancien (`:55-58`), et
`deserializeNBT` n'applique pas le plafond (`:99`) : une liste plus longue revenue d'une sauvegarde
**reste** plus longue, et chaque ajout en coûte un (`poll` + `add`). Port : fidèle, test
`the_cap_is_not_applied_on_load_and_the_ring_never_shrinks_back`.

**Les trois refus de la mission, à leur ligne :**

| Refus | Java | Port | Verdict |
| --- | --- | --- | --- |
| événement inconnu | `:91-96` (`getValue` → `null` → `warn` + `continue`) | `Skipped::UnknownType` | fidèle |
| abonné mort | `:118-122` (`!player.isAlive()` → `iterator.remove()`) | `Culled::Dead` | fidèle |
| colonie absente | `:343-348` (`connectToColony`), `:726-730` (`triggerConnectionEvent`), `:477-482` (`updateConnectedColonies`) | `Refusal::NoSuchColony`, `Refusal::NoSuchColony`, `Change::Forgotten` | fidèle |

---

## 5. Divergences gardées, et pourquoi

| # | Écart | Raison de le garder |
| --- | --- | --- |
| 10 | ordre du résumé = première rencontre, pas l'ordre de hachage (`:132`) | l'ordre d'un `Object2IntOpenHashMap` n'est pas reproductible ; celui-là est l'ordre du temps, et c'est celui qu'un joueur lit |
| 11 | un événement résumé sans clé n'est pas compté | Java le compte sous `""` et le client affiche une traduction vide ; aucun des neuf types n'y arrive, seule une sauvegarde bricolée |
| 19, 20 | `boolean` accepte un `Int`, `int` un `Byte`/`Short` | **`CompoundTag` n'est pas dans ce dépôt** : je ne peux pas prouver `getByte`/`getInt`, donc je ne change pas une lecture sur une prémisse non vérifiable. Aucun écrivain des deux côtés ne produit ces largeurs sous ces clés |
| 23 | `add_close` ne déclenche pas la passe lui-même | c'est un paquet ; `Admission::Joined` est le signal, le prochain `plan`/`settle` envoie. Coût : un tick de retard pour un appelant qui ignore la réponse |
| 37 | `Recipients::complete` porte le bit du **corps**, pas celui du joueur | `Subscribers::fresh()` le porte encore jusqu'au `settle` ; rien n'est perdu (`MANQUANT` §12) |
| 45 | `remove_node` ne touche pas un voisin quand `previous`/`next` vaut `ZERO` ; `resolve` ajoute `previous != ZERO` avant de chercher le nœud | Java ferait `colonyConnections.get(ZERO)` sans garde ; cela ne diffère que si un panneau existe exactement en `(0,0,0)` |
| 54 | garde de cycle dans les deux remontées de `connect` | Java boucle pour toujours sur une sauvegarde bricolée ; le port s'arrête. Même choix que la note de module |
| 58 | `read` repart d'un gestionnaire neuf | Java **fusionne** (`:640`, `:647` ne vident que deux listes) : relire deux fois doublerait les nœuds. Un état non représentable dans le port |
| 56 | `notice` garde le nom **du lien** au lieu de `originColony.getName()` (`:758`) | le port n'a pas de registre ; `updateConnectedColonies` rafraîchit le nom à chaque tick (`:484-488`) |
| 81 | `jobless` répond le plus petit id | Java parcourt un `HashMap` : l'ordre est indéfini. Le plus petit id est le seul ordre testable |
| 94 | le message nomme la clé du type, pas le nom du joueur | `WorkOrder` n'a pas de `customName` (`building_events/MANQUANT` §5) |

---

## 6. Ce que je n'ai pas pu vérifier

1. **`net/minecraft/nbt/CompoundTag.java` n'est pas dans ce dépôt.** Trois comportements en dépendent :
   `getInt`/`getByte`/`getBoolean` lisent-ils **uniquement** le type exact de la clé (ce que je crois, et
   qui rend `nbt::int`/`nbt::boolean` plus tolérants que Java), et `getList(key, TAG_COMPOUND)` rend-il
   bien une liste **vide** pour une liste d'un autre type (ce que j'ai écrit en §3 de la note de module
   de `events.rs`) ? Les deux affirmations sont marquées `a verifier` dans le code.
2. **`new ResourceLocation(ns, "")`** (`EventDescriptionManager.java:89`) : si le motif de `path` de
   `ResourceLocation` refuse la chaîne vide, Java **lève** au lieu de journaliser et de continuer, et un
   événement sans `name` coûterait le chargement de la colonie. Le port a `Skipped::NoName` (qui suppose
   que Java continue). Non tranchable sans les sources de MC.
3. **`PathJobSignConnection`** (`:439-447`) : je n'ai pas lu ce que `isPathReachingDestination()` répond
   pour un panneau empilé, donc la valeur du bit `reached` que le port prend en entrée reste à la charge
   de l'appelant, sans contrepartie Java mesurée.
4. **`LevelChunk.isEmpty()`** (`ColonyPackageManager.java:125`) : le port le reçoit comme un booléen
   (`Sighting::chunk_empty`) ; je n'ai pas vérifié ce qu'un chunk de colonie répond quand il ne contient
   que des blocs techniques.
5. **`WorkOrderBuilding.getDisplayName()`** (`:135-151`) et `MutableComponent` : la phrase du port est
   reconstruite en clés, pas en composants ; je n'ai pas simulé le rendu final côté client.
6. **Le comportement réel de `Building::complete` au-delà du maximum** : Java **ignore** silencieusement
   (`AbstractSchematicProvider.java:482-485`), le port refuse par un `Refusal` ; je n'ai pas vérifié
   qu'aucun appelant du port ne dépend du refus.

---

## 7. Fichiers touchés

| Fichier | Nature |
| --- | --- |
| `connections.rs` | 2 corrections de règle (§3.1, §3.2), 1 test nouveau, 1 test corrigé, doc |
| `citizens.rs` | 3 corrections de règle (§3.3–§3.5), 3 tests corrigés/étendus, doc |
| `events.rs` | justification du 3ᵉ motif de saut corrigée (Java ne lève pas) |
| `nbt.rs` | 2 citations corrigées, 2 réserves `a verifier` |
| `subscribers.rs` | doc : la passe déclenchée par `:278`, le bit par joueur `:218` |
| `building_events/complete.rs` | la condition `getSchematicName().isEmpty()` nommée, « clamp » → « ignore », liens |
| `building_events/mod.rs`, `tests.rs`, `message.rs`, `direction.rs` | citation `:49`, liens `MANQUANT` |
| `building_events/MANQUANT.md` | §9 (niveau conditionnel), §10 (blueprint absent), §11 (`resetNeededResources`) |
| `MANQUANT.md` | §11 (paquet de retrait), §12 (bit par joueur), §14 (les deux écarts de `census`) |
| `RAPPORT_AUDIT.md` | ce fichier |

Aucun fichier hors de `src/manager_04/` n'a été modifié. Aucun commit.
