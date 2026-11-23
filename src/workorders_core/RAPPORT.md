# `workorders_core` — rapport

Source portée : `core/colony/workorders/` — 6 fichiers, 2 129 lignes. **Trois
étaient déjà couverts** avant cette session, et par d'autres modules ; ce rapport
dit ce qui restait, ce qui a été fait, et où je me suis trompé ou arrêté.

| Fichier Java | Lignes | Où c'est porté |
| --- | ---: | --- |
| `AbstractWorkOrder` | 920 | modèle + transitions : `colony::ordre` ; gestionnaire : `manager_08::work` ; envoi client : `workorders_view`. **Ici** : la classe, `read` de la clé de claim, `stage`, `bb`, `isValid` de base, `canBeResolved`, `tooFarFromAnyBuilder` |
| `WorkManager` | 542 | `manager_08::work` en entier ; rien repris ici |
| `WorkOrderBuilding` | 284 | **ici** : `create` (niveaux + schéma), les trois noms, `getDisplayName`, `canBuild`, `isValid`, les clés propres |
| `WorkOrderMiner` | 150 | **ici** : construction, `minerBuilding`, `canBuild`, `isValid` |
| `WorkOrderDecoration` | 121 | **ici** : `create`, `canBuild`, `isValid` |
| `WorkOrderPlantationField` | 108 | **ici** : `create`, `canBuild`, `isValid` |

Six fichiers dans `src/workorders_core/` :

| Fichier | Lignes | Contenu |
| --- | ---: | --- |
| `class.rs` | 171 | `OrderClass`, les noms de registre, l'alias `removal` |
| `request.rs` | 341 | les trois tables de niveau, `schematic_path`, `mirror`, les clés de traduction |
| `order.rs` | 1 086 | `Order`, `Payload`, `Names`, l'aller-retour compound, `claim_of`, `view`, `name` |
| `rules.rs` | 435 | `can_build`, `is_valid`, `can_be_resolved`, `too_far_from_any_builder` |
| `tags.rs` | 142 | **privé** : les six lectures/écritures de tag que les deux `nbt` du port n'exportent pas (voir §10 de `MANQUANT.md`) |
| `mod.rs` | 269 | documentation, ré-exports, 3 tests d'intégration |

**Mesures.** 2 444 lignes de Rust au total, dont **60 tests** (`#[test]`) et
environ 1 150 lignes de tests. C'est **au-dessus des 700–1 000 visés** pour le
code : la documentation de module de ce dépôt est dense par convention (chaque
fait porte sa ligne Java), et j'ai préféré la garder plutôt que couper des
citations pour tenir un compte de lignes. `tags.rs` est du code copié faute
d'accès, pas du zèle — c'est expliqué au §10.

**Deux builds orchestrés, deux états.** Le premier a rendu rouge à la
compilation : un slice ne peut pas devenir un trait objet, corrigé plus bas
(« Le contrôle rouge »). Le second **compile** — les trois points qui restaient
à vérifier au build précédent (les `.into()` de clés, `tags.rs`, la `View` de
`workorders_view`) sont tombés — et laisse **trois tests rouges**. Les trois sont
des **attentes de test fausses**, pas du code faux : le port n'a pas bougé, les
fixtures et une assertion ont été corrigées contre le Java, section « Trois tests
rouges ».

---

## Le contrôle rouge : un slice ne peut pas devenir `&dyn WorkHuts`

**L'erreur, deux fois** — une par appel qui écrivait `&huts[..]` :

```
error[E0277]: the size for values of type `[(i32, [i32; 3])]`
              cannot be known at compilation time
error: could not compile `ported-minecolonies` (lib test) due to 2 previous errors
```

**Ce qui était faux.** J'avais écrit `impl WorkHuts for [(i32, [i32; 3])]` et
passé `&huts[..]` à `Order::from_compound(&saved, huts: &dyn WorkHuts)`. L'impl
sur `[T]` est légale en soi — c'est la **coercition** qui ne l'est pas : pour
fabriquer un `&dyn Trait`, le compilateur exige que le type concret soit `Sized`,
et un slice ne l'est pas. Autrement dit je m'étais donné un trait implémenté sur
un type que **personne ne peut plus emprunter en tant que trait objet** : deux
`E0277` aux deux seuls endroits qui s'en servaient (les deux `&huts[..]` de
`order.rs`, dans les tests de claim). Le symptôme s'affichait dans les tests, la
cause était dans l'impl.

**La correction.** L'impl porte sur le type qui **possède** les données,
`Vec<(i32, [i32; 3])>` (`order.rs:541`), et les deux appels passent `&huts`. Un
`&Vec<_>` est dimensionné : la coercition vers `&dyn WorkHuts` est celle de tous
les jours. Le commentaire de l'impl dit la même chose, à l'endroit où la
prochaine session la lira.

**Pourquoi `Vec` et pas `&[T]`** — c'est la question que tranche le Java, et il
n'y a **pas de liste dans le Java** : `read` demande au citoyen sa hutte,
`data.getWorkBuilding().getPosition()` (`AbstractWorkOrder.java:665-671`), une
position, et n'emprunte aucune collection. La table citoyen → position est une
invention **de ce port**, précisément parce que cette donnée manque
(`MANQUANT.md` §7) ; ce qui la détient est donc la colonie, pas la commande.
Possédée : `Vec`. Un `&[T]` n'apporterait rien — il faudrait implémenter sur
`&[T]`, c'est-à-dire sur une référence, pour satisfaire le compilateur et non le
modèle de données.

**Le précédent, dans ce dépôt.** `manager_08::work` a le même trait sur une
collection et l'écrit sur `Vec` pour cette raison exacte : `impl Sink for
Vec<Write>`, « a `Vec<Write>` is one, so a test's journal is `&mut journal` »
(`manager_08/work.rs:240-251`). C'est le motif que ce module suit, au lieu d'en
inventer un troisième.

**Choix écarté, pour mémoire** : garder l'impl sur slice et en ajouter une sur
`Vec` déléguant à `self.as_slice()`. L'impl sur slice deviendrait alors
**inutilisable** — aucun appelant ne peut la nommer, la coercition échouant
toujours —, donc du code mort qui laisse croire la slice acceptée. Une seule
impl, sur le type qui a les données.

**Aucun test réécrit pour passer.** Dans les deux tests, le tableau/slice devient
un `vec![…]` et l'argument `&huts` : pas une seule valeur attendue ne bouge.
`a_claim_by_citizen_id_reads_as_the_hut_that_citizen_works_in` attend toujours
`OrderState::Claimed { by: [10, 64, 10] }` et `a_claim_at_the_origin_is_no_claim`
toujours `OrderState::Open`, ce qui se lit dans `AbstractWorkOrder.java:662-677`
et `:407-417`.

---

## Trois tests rouges : trois attentes fausses

Le deuxième build ne signalait plus de code refusé par `rustc` — seulement trois
tests rouges. Je les ai tranchés un par un contre le Java, et **dans les trois cas
c'est le test qui avait tort**, pas la règle portée :

```
claim : left: Open, right: Claimed { by: [10, 64, 10] }        order.rs:998
gate  : assertion failed: !ignores_distance(…, level: MAX - 1)  rules.rs:336
int   : left: Some(1), right: None                              tags.rs:122
```

### 1. La commande sauvée n'avait jamais été réclamée (`order.rs:994-996`)

**Ce que le test croyait** : sauver une commande, y ajouter la vieille clé
`claimedBy`, vérifier qu'elle revient `Open` (citoyen parti), puis retirer la
vieille clé et vérifier que la position sauvegardée reprend la main → `Claimed`.

**Pourquoi c'était faux** : la commande du fixture est `hut_order()`, une
commande **neuve**, donc `Open` (`order.rs:708`). Or `write` écrit la clé de
position **toujours**, comme Java (`AbstractWorkOrder.java:715`) — et quand
personne ne détient la commande, `claimedBy` vaut `BlockPos.ZERO`
(`:407-410`), l'origine, que `isClaimed` compte comme « personne »
(`:413-417`). Le compound sauvé ne contenait donc **aucun claim à retrouver** :
`Open` était la bonne réponse, et le test demandait à la lecture de ressusciter
une position qui n'existait pas.

**Correction** : la commande est réclamée **avant** d'être sauvée
(`order.rs:994-996`), ce qui est aussi le cas réel — une commande se sauve
réclamée. Les deux assertions n'ont pas bougé : elles testent maintenant ce
qu'elles annoncent (citoyen parti → `Open` ; vieille clé retirée → la position
reprend).

**Prémisse du brief, contredite par la mesure** : « le code le laisse `Claimed`,
la vérification d'appartenance manque ». Le code rendait `Open` — le contraire —
et `claim_of` suit Java à la ligne près (`:662-677`) : `claimedBy` n'est lu en
position que si la vieille clé est **absente**, et un citoyen inconnu laisse le
claim à zéro. Je n'ai rien ajouté à `claim_of` ; il n'y avait pas de champ
`alive`/d'index à consulter, seulement un fixture qui ne réclamait rien.

### 2. Le palier de niveau ne pouvait pas mordre avec une cible à 2 (`rules.rs:225-243`, `:354`)

**Ce que le test croyait** : une hutte au niveau maximum ignore la distance
« où que soit la commande », et une hutte **un cran en dessous** ne l'ignore pas.

**Pourquoi c'était faux** : la commande du fixture (`hut_order(false)`) demande
le **niveau 2**. La condition de Java (`WorkOrderBuilding.java:181`) est

```java
return (builderLevel >= this.getTargetLevel() || builderLevel == BuildingBuilder.MAX_BUILDING_LEVEL || (builderLocation.equals(getLocation())));
```

donc une hutte de niveau 4 (MAX − 1 = 4, MAX = 5) satisfait déjà
`builderLevel >= getTargetLevel` (4 ≥ 2) : elle ignore la distance, et c'est
**correct**. L'assertion `!ignores_distance(…, level: MAX_BUILDING_LEVEL - 1)`
demandait le contraire de Java. Le port est même doublement confirmé : la copie
de `manager_08::work::can_build_ignoring_distance` (`work.rs:315-317`) donne la
même réponse, et le test croisé de `rules.rs` qui compare les deux passe.

**Correction** : la commande du cas est une **montée au niveau maximal**
(`top_level_order()`, `rules.rs:223-243` : niveau courant 4 → cible 5). Les deux
assertions restent écrites avec `MAX_BUILDING_LEVEL` et
`MAX_BUILDING_LEVEL - 1`, et deviennent vraies : 5 ≥ 5 → oui ; 4 ≥ 5, 4 ≠ 5,
position différente → non. Un `assert_eq!` sur la cible (`:355`) empêche le
fixture de retomber sur une cible basse sans qu'on le voie.

**Prémisse du brief, contredite** : « `ignores_distance` rend l'inverse de ce
qu'elle doit rendre ». Elle est la traduction littérale de `:181`, dans le même
ordre de disjonctions ; c'est le cas de test qui n'exerçait pas la clause qu'il
citait.

### 3. Le tag « d'une autre sorte » était un entier (`tags.rs:112-131`)

**Ce que le test croyait** : `int(&data, "name")` doit rendre `None` pour une clé
« d'une autre sorte ».

**Pourquoi c'était faux** : le fixture donnait `("name", Tag::Int(1))` — un
`TAG_Int`. `Some(1)` est la seule réponse correcte : `number` ne refuse que ce
qui n'a aucune largeur entière (`tags.rs:87-94`), et la tolérance
`Byte`/`Short`/`Int` est déclarée et copiée de `colony/nbt.rs:86-96`. Le test se
contredisait d'ailleurs avec lui-même : à la ligne suivante il vérifiait
`text(&data, "name") == None`, ce qui n'est vrai que si `name` **n'est pas** une
chaîne.

**Correction** : `name` est une vraie `Tag::String` (`tags.rs:117-123`), donc
`int` rend bien `None` (refus), `text` rend la chaîne, et le refus de `text` est
vérifié sur la clé entière (`tags.rs:130`). Une propriété par clé, plus de
contradiction.

**Prémisse du brief, contredite** : « la lecture d'entier accepte une clé qui
n'est pas un entier ». Elle n'accepte que `Byte`/`Short`/`Int` ; le refus n'avait
pas à être « nommé » — il l'est déjà (`None`), et le fixture ne le sollicitait
pas.

### Ce que ces trois cas disent du module

Aucune règle portée n'a changé dans cette passe : `claim_of`, `ignores_distance`
et `tags::number` sont ceux du premier jet, et les deux premiers sont confirmés
par une seconde implémentation du dépôt. Ce qui a changé est la **qualité des
fixtures** : une commande non réclamée, une cible trop basse, une clé entière
étiquetée « autre sorte ». Trois façons de croire qu'on teste une règle quand on
teste son décor.

---

## Prémisse fausse : « il faut porter le registre de classes »

`AbstractWorkOrder` remplit un `HashBiMap` mutable et `addMapping` refuse trois
choses (nom en double, `:206-209` ; second nom pour une classe déjà nommée,
`:216` ; classe sans constructeur sans argument, `:213-221`), et `getMappingName`
jette pour une classe non enregistrée (`:781-784`).

**Je n'ai pas écrit ce registre.** [`OrderClass`] est un `enum` clos de quatre
variantes : une classe y est **toujours** nommée et un cinquième nom ne peut pas
exister, donc les trois refus seraient des branches mortes qu'aucun appel réel ne
peut atteindre. Le comportement observable de Java — un `type` inconnu fait
disparaître la commande — est conservé (`ReadRefusal::UnknownClass`). Ce qui n'a
pas de port est le refus **à l'enregistrement**, et c'est dit dans `MANQUANT.md` §6
plutôt que contourné.

Conséquence à assumer : le jour où une cinquième classe arrive, `OrderClass`,
`Payload`, `from_mapping_name` et `is_valid`/`can_build` grandissent **ensemble**.
C'est le prix de l'`enum`, et il est visible d'un coup d'œil au lieu d'être caché
dans une table.

---

## Désaccords assumés avec Java, chacun avec sa raison

1. **`stage` absent à la lecture, présent à l'écriture.** Java écrit
   `stage == null ? 0 : …` (`:729`) et ne lit que si la clé existe (`:692-695`).
   Résultat : une commande sans stage revient en `CLEAR`. Le port copie les deux
   moitiés **et le dit** ; un test échoue si quelqu'un « corrige » ça
   (`a_stage_less_order_comes_back_as_clear_because_the_writer_collapsed_it`).
2. **Une commande de mine sans `pos` est refusée à la lecture** au lieu de
   recevoir l'origine, que `isValid` jetterait au tick suivant
   (`WorkOrderMiner.java:126`, `:111-114`). Même décision, annoncée une fois plus
   tôt.
3. **La boîte (`bb`) est sauvegardée mais jamais calculée** : le calcul demande le
   blueprint et le monde (`MANQUANT.md` §1). Une commande neuve part donc sans
   `bb`, exactement comme en Java.
4. **`manager_08::work` écrit déjà `building`**, une clé que Java n'a pas (il
   trouve la hutte par position). Ce module **ajoute** `type`, la vraie clé de
   Java pour la classe. Les deux cohabitent : `building` sert à la colonie, `type`
   à la lecture. C'est une dette de compatibilité assumée, pas un doublon — et
   `MANQUANT.md` ne la cache pas.

---

## Ce que les tests prouvent, en une ligne chacun

Les 60 tests sont des règles, pas des couvertures :

- **les tables de niveau** : hutte `build→1, upgrade→+1, repair→courant, remove→0` ;
  décoration identique ; **champ `1` même en upgrade** (l'asymétrie de
  `WorkOrderPlantationField.java:46-50`, avec un `assert_ne!` contre la table de la
  hutte) ; mine toujours `0→1` ;
- **`schematic_path`** : dérive le niveau du nom de fichier, garde le niveau
  *actuel* pour un démontage, **et coupe un caractère sur un nom qui ne finit pas
  par un chiffre** (`well.blueprint` → `wel2.blueprint`) — le défaut de Java, copié
  pour ne pas ouvrir un fichier inventé ;
- **le miroir** : le block entity posé gagne sur le champ de la hutte (`:73`) ;
- **la clé de claim** : ancienne clé (id citoyen) → position de la hutte du
  citoyen ; citoyen parti → **claim perdu même si la clé moderne est là** ; origine
  = pas de claim ;
- **l'aller-retour compound** : hutte (avec noms, priorité, stage, boîte, miroir,
  claim), mine (avec `pos`), décoration (sans clé de payload), et un ordre fini qui
  **n'est pas** sauvegardé ;
- **les refus nommés** : classe inconnue, base incomplète (3 variantes), stage hors
  des dix (`10` et `-1`), boîte coupée (`maxy`), mine sans `pos` ;
- **l'acceptation** : décoration (bâtie, `BuildingBuilder` seulement, sans
  distance), champ (n'importe quel `BuildingBuilder`), mine (sa hutte et pas une
  autre), hutte (niveau + 100 blocs), plus un **test croisé** avec
  `manager_08::work::can_build_ignoring_distance` sur une grille de niveaux et de
  positions ;
- **la vue** : chaque champ de `View` vient du bon champ de `Order`, le nom de
  registre de la vue et celui du `type` sauvegardé coïncident, et le nom affiché
  est celui de `workorders_view::labels`.

---

## Ce qui reste ouvert, par ordre de coût

1. **Les blueprints** (`MANQUANT.md` §1) : sans eux, ni coins ni `bb`, ni la passe
   de `onCompleted` sur les block entities. C'est le blocage le plus lourd et il
   n'est pas dans ce module.
2. **Les quatre clés du builder** (§2) : `amountOfResources`, `iteratorType`,
   `cleared`, `requested`. Un compound écrit ici les perd. Il faut décider où
   elles vivent — c'est `ai::facts::WorkOrder` aujourd'hui.
3. **Citoyen → position de la hutte** (§7) : le trait `WorkHuts` est prêt, la
   donnée n'existe pas dans le port.
4. **Rubans, messages, advancements** (§4, §5) : tout ce qui demande un monde ou
   des joueurs. Le journal de `manager_08` dit déjà quelles notifications sont
   dues.
5. **`colony::nbt` et `building::nbt` sont privés** (§10) : six primitives
   recopiées dans `tags.rs`. Rendre l'un des deux public (ou extraire un
   `src/nbt.rs`) supprime la dette d'un coup — c'est une ligne dans un `mod.rs`
   que je n'ai pas le droit de toucher.
