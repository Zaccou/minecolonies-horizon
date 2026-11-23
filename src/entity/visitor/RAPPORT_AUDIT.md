# RAPPORT_AUDIT — relecture de fidélité de `src/entity/visitor`

Périmètre : `core/entity/visitor/VisitorCitizen.java` (636 lignes),
`core/entity/visitor/VisitorColonyHandler.java` (65), `core/colony/VisitorData.java`
(153) et `api/colony/IVisitorData.java` (38), plus les lignes des voisins que ces
quatre appellent (`CitizenColonyHandler`, `VisitorManager`, `TavernBuildingModule`,
`SittingEntity`, `EntityAIVisitor`, `CitizenData`).

Méthode : pour chaque règle, ouverture de la ligne Java citée, **re-dérivation de la
règle depuis le Java**, puis lecture du Rust et comparaison — durée de séjour et son
décompte, recrutement possible ou non, état sauvegardé et relu, refus nommés, ordre
des vérifications, disparition de la colonie ou du bâtiment d'accueil.

**35 règles** auditées, sur les 4 fichiers du dossier et les 14 fichiers Java voisins
qu'ils appellent (`CitizenData`, `VisitorManager`, `CitizenColonyHandler`,
`TavernBuildingModule`, `SittingEntity`, `EntityAIVisitor`, les quatre classes de
constantes, `ColonyManager`, `ColonyViewMessage`, `BlockPosUtil`).

Trois verdicts :

- **fidèle** — mêmes bornes, même ordre, même refus, même formule ;
- **divergent** — la règle existe des deux côtés mais ne dit pas la même chose ;
- **absent** — la règle Java n'a pas d'équivalent (primitive manquante, ou fait hors
  du module) ; le renvoi vers `MANQUANT.md` dit le coût.

**Six corrections** ont été faites, chacune portant sa ligne Java. Aucune
compilation lancée, aucun `git`, aucun fichier touché hors de `src/entity/visitor`.

---

## 1. Le tableau des 35 règles

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 1 | `KEY_ID`, `KEY_RECRUIT_COST`, `KEY_RECRUIT_COUNT`, `KEY_ITEM`, `KEY_ITEM_COUNT` (`mod.rs:92-101`) | `NbtTagConstants.java:8`, `VisitorData.java:28-29`, `ItemStack.save` | fidèle (les deux clés vanilla : §4) |
| 2 | `SATURATION_DECREASE_FACTOR`, `ACTION_MULTIPLIER`, `CONTINUOUS_DIVISOR`, `ACTION_DIRTY_TICKS`, `CONTINUOUS_DIRTY_TICKS` (`mod.rs:104-113`) | `CitizenConstants.java:141`, `VisitorCitizen.java:271-272`, `:284-285` | fidèle |
| 3 | `Visitor` (`mod.rs:184-192`) | `VisitorData.java:23-39` | fidèle |
| 4 | `Visitor::new` (`mod.rs:198-204`) | `VisitorManager.java:295-302`, `CitizenData.initForNewCivilian` | fidèle (nom et compétences fournis par l'appelant) |
| 5 | `Visitor::of` (`mod.rs:208-210`) | `VisitorCitizen.java:213-221` | fidèle pour le garde ; `initEntityValues` (`:219`) absent → MANQUANT §2 |
| 6 | `Visitor::team` (`mod.rs:234-236`) | `:631-635` | fidèle |
| 7 | `Visitor::is_dead` (`mod.rs:239-241`) | `:365-369` | fidèle |
| 8 | `Visitor::decay` + `Decay` (`mod.rs:254-256`, `:315-339`) | `:271`, `:272`, `:284`, `:285` | fidèle sur les montants et les délais ; la garde `colony.isActive()` (`CitizenData.java:1166`) manque, hors dossier (§5) |
| 9 | `Visitor::to_compound` (`mod.rs:270-281`) | `VisitorData.java:53-62` | fidèle — octet `Count` corrigé (**D3**) |
| 10 | `Visitor::from_compound` (`mod.rs:293-309`) | `VisitorData.java:64-71`, `:92-97` | fidèle à deux écarts assumés (garde d'id propre au port, valeur absolue : MANQUANT §1) |
| 11 | `count_byte` (`mod.rs:355-363`) | `VisitorData.java:59` + `ItemStack.save` | **divergent → corrigé (D3)** |
| 12 | `recruit_of` (`mod.rs:380-417`) | `VisitorData.java:69-71`, `:74-79` | **divergent → corrigé (D2)** pour `Count` ; registre incomplet assumé (MANQUANT §13) |
| 13 | `Refusal` + `name` (`mod.rs:122-178`) | aucun équivalent (jeu de refus propre au port) | fidèle, noms uniques testés |
| 14 | `KEY_COLONY`, `KEY_VISITOR` (`lifecycle.rs:54-56`) | `NbtTagConstants.java:61`, `:69` | fidèle |
| 15 | `ids_to_compound` (`lifecycle.rs:85-91`) | `VisitorCitizen.java:536-545` | fidèle |
| 16 | `ids_from_compound` (`lifecycle.rs:101-113`) | `:547-560` | fidèle (l'id visiteur n'est lu que si la clé colonie est là) |
| 17 | `admit` (`lifecycle.rs:136-147`) | `VisitorColonyHandler.java:26-54` | fidèle — les deux protections du citoyen (`CitizenColonyHandler.java:88-93`, `:113-117`) sont bien absentes |
| 18 | `release` (`lifecycle.rs:161-179`) | `VisitorColonyHandler.java:56-64` | fidèle pour `:62` ; `:61` (`unregisterCivilian`) appartient au roster (`manager_07`), nommé dans la doc |
| 19 | `died` (`lifecycle.rs:227-253`) | `VisitorCitizen.java:562-586` | fidèle sauf `removeCivilian` (`:571`, roster) et l'`instanceof` mort (§3) |
| 20 | `no_visit_delay` (`lifecycle.rs:258-260`) | `:575` | fidèle (`nextInt(5000) + 30000`) |
| 21 | `respawn_positions` (`lifecycle.rs:289-298`) | `VisitorData.java:133-143` | **absent → ajouté (D4)** |
| 22 | `KEY_SITTING`, `NO_POSITION` (`seats.rs:41-43`) | `SchematicTagConstants.java:11`, `VisitorData.java:34` | fidèle |
| 23 | `seat`, `seat_field`, `sit_at`, `stand_up` (`seats.rs:48-70`) | `VisitorData.java:34`, `:108-117`, `TavernBuildingModule.java:122` | fidèle (l'origine n'est pas une place, l'écriture n'a pas de garde) |
| 24 | `free_seats` (`seats.rs:83-91`) | `TavernBuildingModule.java:282-296` | **divergent → corrigé (D1)** |
| 25 | `pick_seat` (`seats.rs:100-114`) | `:298-303` | fidèle (borne = taille de la liste **libre**, deux `null` distingués) |
| 26 | `sit_down` (`seats.rs:133-142`) | `SittingEntity.java:211-219` | fidèle (véhicule testé **avant** l'occupation) |
| 27 | `HURT_THRESHOLD`, `FREE_DAMAGE`, `FOOD_KEY` (`damage.rs:48-52`) | `:165`, `:186`, `TranslationConstants.java:654` | fidèle (deux seuils différents, comparaisons strictes) |
| 28 | `Culprit` (`damage.rs:57-68`) | `:163`, `:165`, `:182`, `:190` | fidèle (un **colon** n'est pas un visiteur) |
| 29 | `hurt` (`damage.rs:133-153`) | `:161-198` | **divergent → corrigé (D5)** — ordre colon / `landed` inversé |
| 30 | `Guest`, `guests_to_alert` (`damage.rs:90-115`) | `:171-179` | **absent → ajouté (D6)** |
| 31 | `interact` (`damage.rs:212-234`) | `:408-468` | fidèle ; la garde `ACCESS_HUTS` est une **vue** cliente, doc corrigée |
| 32 | overrides vides : `setIsChild`, `playMoveAwaySound`, `callForHelp`, `setCitizenSleepHandler`, les deux `queueSound` | `:254-264`, `:371-375`, `:389-393`, `:602-612` | fidèle **par le vide** — Java n'y fait rien non plus |
| 33 | — (`dropEquipment`, `createMenu`, `getInventoryCitizen`) | `:588-600`, `:395-400`, `:228-240` | absent → MANQUANT §11 |
| 34 | — (`getLocation`) | `:150-158` | absent → MANQUANT §10 |
| 35 | — (`aiStep` serveur : `registerWithColony` à chaque tick, nom tous les 500 ticks, `markDirty(0)` après un coup) | `:502-533` | absent → MANQUANT §8-9 |

---

## 2. Ce qui a été corrigé

### D1 — `free_seats` retirait **toutes** les places prises, Java n'en retire qu'une par visiteur

Java `TavernBuildingModule.java:282-296` :

```java
final List<BlockPos> positions = new ArrayList<>(getSitPositions());   // :282
for (final Integer id : externalCitizens) {                            // :289
    final IVisitorData data = building.getColony().getVisitorManager().getVisitor(id);
    if (data != null) { positions.remove(data.getSittingPosition()); }  // :294
}
```

`positions.remove(Object)` est `List.remove(Object)` : il retire **la première
occurrence égale**, une seule fois par visiteur assis. Un `filter` retire *toutes* les
occurrences de la valeur d'un coup — ce qui n'est pas la même règle dès qu'un
blueprint liste deux fois la même place (comportement que Java autorise, et que la
documentation du module décrivait déjà comme fidèle).

Avant (version précédente de `seats.rs`, même signature) :

```rust
pub fn free_seats(seats: &[[i32; 3]], taken: &[[i32; 3]]) -> Vec<[i32; 3]> {
    seats.iter().copied().filter(|seat| !taken.contains(seat)).collect()
}
```

Après (`seats.rs:83-91`) :

```rust
pub fn free_seats(seats: &[[i32; 3]], taken: &[[i32; 3]]) -> Vec<[i32; 3]> {
    let mut free = seats.to_vec();
    for held in taken {
        if let Some(index) = free.iter().position(|seat| seat == held) {
            free.remove(index);
        }
    }
    free
}
```

Test ajouté : `one_guest_on_a_seat_listed_twice_leaves_the_other_copy_free`
(`seats.rs`), qui pin `[LOUNGE, LOUNGE]` moins un assis = `[LOUNGE]`.

### D2 — `recruit_of` refusait un `Count` non-byte, alors que Java le réécrit toujours

Java `VisitorData.java:69-71` :

```java
recruitCost = ItemStack.of(nbtTagCompound.getCompound(TAG_RECRUIT_COST));  // :69
recruitCost.setCount(nbtTagCompound.getInt(TAG_RECRUIT_COST_QTY));         // :70
```

`:70` est inconditionnel : quelle que soit la valeur **et le type** de `Count` lue par
`ItemStack.of`, le compte est écrasé par `rcostqty` avant que qui que ce soit lise le
tas. Le port refusait pourtant l'enregistrement entier quand `Count` n'était pas un
byte, avec le commentaire « `getByte` répondrait 0 et perdrait le coût » — faux, `:70`
le restaure.

Avant (version précédente de `mod.rs`) :

```rust
// `Count` is read only to be validated: it never decides the count.
if let Some(tag) = item.get(&KEY_ITEM_COUNT.into()) {
    if !matches!(tag, Tag::Byte(_)) {
        return Err(Refusal::Field { key: KEY_ITEM_COUNT });
    }
}
```

Après : le bloc disparaît, remplacé par le commentaire de `recruit_of` qui dit
pourquoi `Count` n'est pas lu du tout (`mod.rs:373-379`). Le test
`a_count_of_the_wrong_kind_costs_nothing_because_line_70_rewrites_it` remplace
l'assertion inverse et pin le prix à `5` avec un `Count` en `Int(2)`.

### D3 — l'octet `Count` écrit était écrêté à 127, Java le tronque

`recruitCost.save(item)` (`VisitorData.java:57`) écrit `Count` via
`putByte("Count", (byte) count)` — un **cast rétrécissant**, donc 200 devient `-56`.
Le port écrivait `127` (écrêtage), ce qui donne un fichier différent de celui de Java.
La valeur n'est jamais relue (`:70`), donc reproduire le rebouclage est sans risque.

Avant (version précédente) : `i8::try_from(count).unwrap_or(i8::MAX)`.
Après (`mod.rs:355-363`) : `count as u8 as i8`, avec le pourquoi et le contraste
assumé avec `colony_buildings::expedition_log` (qui, lui, refuse au-dessus de 127
parce que son compte est **réellement** relu).

### D4 — la règle de réapparition du visiteur n'était nulle part

`VisitorData` **surcharge** `updateEntityIfNecessary` (`VisitorData.java:119-146`) et
c'est bien la surcharge qui tourne : le tick de colonie boucle sur la map des
visiteurs et appelle `data.updateEntityIfNecessary()`
(`VisitorManager.java:327-336`). La version visiteur n'a ni porte de voyage ni
bâtiment de travail, et construit la liste de réapparition ainsi (`:133-143`) :

```java
if (getLastPosition() != BlockPos.ZERO && (getLastPosition().getX() != 0 && getLastPosition().getZ() != 0))
{ spawnPositions.add(getLastPosition()); }
if (getHomeBuilding() != null) { spawnPositions.add(getHomeBuilding().getPosition()); }
```

Deux détails qu'un port naïf rate : `!=` sur `BlockPos` est une comparaison de
**référence** (et `lastPosition` est `new BlockPos(0,0,0)`, `CitizenData.java:206`, donc
cette moitié est toujours vraie — code mort), et la moitié qui décide ne teste que
`x` et `z`, jamais `y`.

Absent → ajouté (`lifecycle.rs:289-298`) :

```rust
pub fn respawn_positions(last: [i32; 3], home: Option<[i32; 3]>) -> Vec<[i32; 3]> {
    let mut positions = Vec::with_capacity(2);
    if last[0] != 0 && last[2] != 0 { positions.push(last); }
    if let Some(home) = home { positions.push(home); }
    positions
}
```

Test `a_visitor_respawns_where_it_stood_then_at_its_tavern` : l'ordre, `y = 0`
conservé, `x = 0` ou `z = 0` écarté, et la liste vide (l'hôtel de ville est alors
l'ajout de `manager_07::visitors::spawn`, `VisitorManager.java:245-248`). C'est la
réponse complète à « ce qui arrive quand le bâtiment d'accueil disparaît » : sans
taverne, il ne reste que la dernière position, puis l'hôtel de ville.

### D5 — `hurt` testait `landed` avant le colon, alors que Java court-circuite

Java `VisitorCitizen.java:163` :

```java
if (!(damageSource.getEntity() instanceof EntityCitizen) && super.hurt(damageSource, damage))
```

Le test de type est l'opérande **gauche** de `&&` : pour un colon, `super.hurt` n'est
jamais appelé et aucun dégât n'est appliqué. Le port testait `landed` d'abord, ce qui
répondait `NotHurt` (« le coup n'a pas porté ») pour un coup que l'entité n'a jamais
reçu — une autre question que celle de Java.

Avant (version précédente de `damage.rs`) :

```rust
if !landed {
    return Err(Refusal::NotHurt);
}
// `damageSource.getEntity() instanceof LivingEntity && damage > 1.01f` (`:165`).
let alerts = culprit != Culprit::Nobody && damage > HURT_THRESHOLD;
let answered = match culprit {
    // `:163` refuses a colonist before anything else happens.
    Culprit::Citizen => return Err(Refusal::ByCitizen),
```

Après (`damage.rs:133-153`) : le colon est refusé en premier, puis `landed`, puis
l'alerte, puis la permission — l'ordre de `:163` → `:165` → `:181-193` → `:195`. Le
seul test qui encodait l'ordre inversé
(`hurt(Citizen, 20.0, false) == Err(NotHurt)`) est remplacé par
`a_colonist_is_refused_before_vanilla_is_asked_so_it_never_lands`, qui pin
`Err(ByCitizen)` en citant la ligne. La doc de `hurt` dit désormais que l'appelant doit
poser la question **avant** d'infliger les dégâts vanilla.

### D6 — l'alerte des autres invités n'avait pas sa condition

Java `:171-179` ne prévient pas « les invités », il prévient ceux dont
`lastHurtByMob` est encore `null` :

```java
if (data != null && data.getEntity().isPresent() && data.getEntity().get().getLastHurtByMob() == null)  // :174
{                                                                                                       // :175
    data.getEntity().get().setLastHurtByMob((LivingEntity) damageSource.getEntity());                    // :176
}
```

La victime elle-même échoue ce test (vanilla a déjà posé son agresseur pendant
`super.hurt`), et un invité déjà frappé garde son premier agresseur — un `alerts:
bool` seul ne le disait pas.

Ajouté (`damage.rs:83-115`) : `Guest { known, embodied, unhurt }` (les trois
conditions, une par champ) et `guests_to_alert(&[Guest]) -> Vec<usize>` (les indices à
réécrire). Test `only_a_guest_nobody_has_hit_yet_learns_who_did_it`. `Hit::alerts`
reste « la branche d'alerte a tourné » (`:165`) et renvoie vers la nouvelle fonction
pour le « qui ».

### Corrections de documentation, sans changement de comportement

- `interact` : la garde `ACCESS_HUTS` est une garde de **vue** cliente
  (`ColonyManager.java:729-736`, alimentée seulement par `ColonyViewMessage.java:99`),
  donc nulle sur un serveur dédié. Passer les permissions réelles côté serveur
  refuserait un joueur que Java laisse nourrir le visiteur : la doc l'interdit
  maintenant explicitement.
- `release` / `died` : les deux fonctions disaient « l'enregistrement est
  désenregistré / retiré » alors que `removeCivilian` (`:571`) et
  `unregisterCivilian` (`VisitorColonyHandler.java:61`) sont des méthodes du roster.
  La doc nomme désormais `manager_07::visitors` et dit ce que l'appelant doit faire.
- `decay` : la doc attribuait toute la soustraction à `citizens/needs.rs`, qui n'a pas
  la garde `colony.isActive()` (`CitizenData.java:1166`). C'est maintenant écrit, avec
  le renvoi §5 de ce rapport.
- `MANQUANT.md` §2 : `initEntityValues` (`VisitorCitizen.java:219`) est perdu avec
  `setCivilianData`, et §3 : les canaux de synchronisation client
  (`defineSynchedData` `:494-500`, `onSyncedDataUpdated` `:614-622`,
  `getCitizenDataView` `:470-492`, la relecture de `aiStep` `:512-524`, le nom affiché
  `:134`/`:528-531`) n'ont aucun équivalent.

---

## 3. Une prémisse du port était fausse et reste signalée

`die` teste `getCitizenData().getHomeBuilding() instanceof TavernBuildingModule`
(`:572`). `getHomeBuilding()` rend un `IBuilding` (`CitizenData.java:883`,
`ICitizenData.java:45`) et `TavernBuildingModule` est un module
(`TavernBuildingModule.java:54` : `extends AbstractBuildingModule`) : **aucun**
bâtiment n'en est un, donc `setNoVisitorTime` ne tourne jamais par ce chemin. Le port
implémente la règle que la ligne voulait dire, avec le test que le même fichier
emploie correctement six cents lignes plus haut (`home.hasModule(...TAVERN_VISITOR)`,
`:168`). Reproduire le code mort aurait caché une règle ; c'est écrit dans la doc du
module et dans `lifecycle.rs`.

Vérifié au passage : `TavernBuildingModule.onDestroyed` (`:307-314`) retire tous ses
visiteurs par `removeCivilian`, et `CitizenData.onRemoveBuilding` (`:874-880`) met
`homeBuilding` à `null`. Les deux sont hors de ce dossier (module de bâtiment et
roster), mais c'est ce qui rend D4 utile : sans taverne, il ne reste que la dernière
position puis l'hôtel de ville.

---

## 4. Ce que je n'ai pas pu vérifier

1. **`item/ItemStack.java` n'est pas dans ce dépôt.** Les citations `:397`, `:415`
   (clés `id`/`Count`), `putByte("Count", (byte) count)` et le comportement exact de
   `ItemStack.of` reposent sur la documentation vanilla, pas sur une ligne lue ici.
   D2 ne dépend pas de ce détail (il tient sur `VisitorData.java:70` seul) ; D3 en
   dépend pour la largeur de l'octet, comme `colony_buildings::expedition_log` le
   signale déjà.
2. **`BlockPos` (`net/minecraft/core/BlockPos.java`) n'est pas dans le dépôt non
   plus.** Que `!=` soit une comparaison de référence est une évidence Java, mais que
   `lastPosition` ne soit jamais l'instance `BlockPos.ZERO` se lit dans
   `CitizenData.java:206` ; je n'ai pas pu vérifier qu'aucun autre chemin ne lui
   assigne l'instance constante.
3. **La vue de colonie côté serveur dédié** est déduite : `handleColonyViewMessage`
   n'a qu'un appelant, `ColonyViewMessage.java:99` (paquet client), et
   `getColonyView` lit la map qu'il remplit. En solo (serveur intégré, même
   singleton) la vue existe et la garde mord, ce qui rend le cas « dédié » différent
   de fait — non testé en jeu.
4. **Un blueprint qui liste la même place deux fois** : D1 est la lecture de
   `List.remove(Object)` ; je n'ai pas de taverne réelle à mesurer pour dire si ce cas
   arrive, seulement la preuve que Java le traite autrement qu'un `filter`.
5. **`ItemStack.of` sur un `rcost` vide** (`{}`) : le port rend `None`, Java rend
   `EMPTY` puis lui écrit un compte (`:70`) — la mutation du singleton `EMPTY` n'est
   pas vérifiable sans la source vanilla ; l'effet observable (aucun coût) est le même
   dans les deux cas.
6. **Les coûts de recrutement vanilla** (`minecraft:bread` & co, réellement produits
   par `data_listeners/visitors.rs`) restent relus comme absents : c'est la limite de
   `crate::items`, pas une règle (MANQUANT §13), non corrigeable depuis ce dossier.

---

## 5. Divergences constatées **hors** de mon dossier (non corrigées)

1. **`citizens/needs.rs:332`** fait la soustraction de saturation sans la garde de
   `CitizenData.decreaseSaturation :1166` — `if (colony != null && colony.isActive())`.
   Un citoyen d'une colonie inactive perd donc de la saturation dans le port, pas dans
   Java. Le montant que ce dossier fournit (`decay`) est juste ; c'est la porte qui
   manque, dans un fichier qui appartient à un autre agent.
2. **`entity/data.rs:114-115`** cite `CitizenColonyHandler.java:94-97` pour le rejet
   d'un id nul. Ces lignes sont une ligne vide et les deux affectations
   `colonyId`/`setCitizenId` ; le rejet est à `:98-102`. Citation à corriger par le
   propriétaire de `data.rs` — elle ne change aucune règle, seulement la traçabilité
   d'un refus (`Refusal::NoId`).

---

## 6. Tests touchés

| Test | Fichier | Pourquoi |
| --- | --- | --- |
| `one_guest_on_a_seat_listed_twice_leaves_the_other_copy_free` | `seats.rs` | **nouveau** — pin D1 |
| `a_count_of_the_wrong_kind_costs_nothing_because_line_70_rewrites_it` | `mod.rs` | **nouveau**, remplace l'assertion inverse (D2) |
| `the_decorative_count_is_written_with_java_s_narrowing_cast` | `mod.rs` | **nouveau** — pin D3 |
| `a_visitor_respawns_where_it_stood_then_at_its_tavern` | `lifecycle.rs` | **nouveau** — pin D4 |
| `a_colonist_is_refused_before_vanilla_is_asked_so_it_never_lands` | `damage.rs` | **nouveau**, remplace `hurt(Citizen, …, false) == NotHurt` (D5) |
| `only_a_guest_nobody_has_hit_yet_learns_who_did_it` | `damage.rs` | **nouveau** — pin D6 |
| `a_hit_that_did_not_land_stops_before_the_alert_and_the_permission` | `damage.rs` | renommé, l'assertion colon retirée (elle contredisait `:163`) |
| `a_wrong_kind_on_a_visitor_key_is_named_and_not_read_as_an_empty_cost` | `mod.rs` | l'assertion `Count` retirée (D2) |

Aucun test n'a été réécrit pour faire passer du code : les deux assertions retirées
sont précisément celles que le Java contredit, avec la ligne citée dans le test qui
les remplace.
