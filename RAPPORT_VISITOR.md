# Rapport — couche entité du citoyen visiteur (`src/entity/visitor/`)

Poste 2 de `GAP_CODE.md` : `core/entity/visitor` (701 lignes de Java, `VisitorCitizen.java`
636 · `VisitorColonyHandler.java` 65). Livré : la couche **entité**, c'est-à-dire la
donnée du visiteur et les règles que son entité applique — pas une entité vivante
simulée.

- **Fichiers écrits** : `src/entity/visitor/{mod,lifecycle,seats,damage}.rs` +
  `MANQUANT.md` — **1 630 lignes de Rust**.
- **Hors de mon dossier** : **une seule ligne**, `pub mod visitor;` dans
  `src/entity/mod.rs` (elle était déjà posée à mon arrivée ; je n'y ai pas touché).
- **Tests ajoutés : 42** (11 dans `mod`, 13 dans `lifecycle`, 7 dans `seats`, 11 dans
  `damage`), un par règle acceptée et un par refus nommé.
- **Aucune compilation lancée par moi**, conformément à la consigne. Deux tours de
  correction depuis le premier jet : `Vec::<[i32; 3]>::new()` (`seats.rs`, inférence
  sur un `assert_eq!`) et `Some(...)` autour du `set_recruit_cost` (`mod.rs`), puis la
  résolution du coût de recrutement dans la table d'items. Seul contrôle que j'exécute :
  `rustfmt --check` sur les quatre fichiers pour vérifier qu'ils **parsent** (0 erreur
  de syntaxe) — pas de build, pas de `cargo`.

## 1. Ce qui est porté

| Fichier | Question | Java |
| --- | --- | --- |
| `mod.rs` | ce qu'est l'enregistrement, ce qu'il sauve, ce qu'il répond | `VisitorData.java:23-153`, `VisitorCitizen.java:200-400`, `:631-635` |
| `lifecycle.rs` | l'entrée en colonie, la sortie, ce qu'une mort écrit | `VisitorColonyHandler.java:26-64`, `VisitorCitizen.java:535-600` |
| `seats.rs` | quelle place est libre, quand s'asseoir est refusé | `TavernBuildingModule.java:280-304`, `SittingEntity.java:203-260`, `VisitorData.java:34/60/68/114` |
| `damage.rs` | qui peut le blesser, ce qu'un coup réveille, la main tendue | `VisitorCitizen.java:161-198`, `:408-468` |

**La décision structurante : `Visitor` *a* un `Citizen`.** En Java,
`VisitorData extends CitizenData` et n'ajoute que trois clés — `rcost`, `rcostqty`,
`sit` (`VisitorData.java:53-62`). Le port fait donc de la **composition** : le
citoyen (nom, besoins, saturation, position, compound) reste dans
`crate::entity::data`, et `Visitor` n'ajoute que la place et le coût de recrutement.
Aucun des trente champs du citoyen n'est recopié, et ni l'id ni l'UUID dérivé ne sont
refaits : l'id vient de `crate::manager_07::visitors` (négatif par construction,
`VisitorManager.java:65`, `:298`) et l'identité reste la sienne.

**Trois propriétaires, pas deux.** `manager_07::visitors` = la ligne du gestionnaire
(id, identité, poignée d'entité) ; `entity::data` = les champs du citoyen ;
`entity::visitor` = les champs du visiteur et les règles de son entité. C'est ce qui
permet à un tavernier de recevoir sans que cette couche possède un gestionnaire.

**Règles portées, et leur source.**
- ids sauvegardés : `colony` puis `citizen`, le second seulement s'il existe et lu
  seulement si le premier est là (`:536-560`) ;
- admission : *déjà enregistré* gagne sur tout, puis id nul → écarté, puis colonie
  inconnue → écarté (`VisitorColonyHandler.java:26-54`) ;
- retrait : désenregistre et **écrit la dernière position** (`:56-64`) ;
- mort : rien côté client, `removeCivilian`, délai de taverne, ligne aux gestionnaires
  (`:562-586`) ;
- saturation : `0,06` + dirty 400 ticks, `0,0006` + dirty 2400 (`:266-287`) ;
- dégâts : un coloniste ne peut pas le toucher, un joueur sans `HURT_VISITOR` frappe
  quand même mais lit `false`, un coup > 1,01 réveille les autres invités
  (`:161-198`) ;
- interaction : `ACCESS_HUTS` d'abord, l'étiquette de nom avant la nourriture, la
  nourriture consommée et annoncée côté serveur seulement (`:408-468`) ;
- équipe = colonie, `isDead` = `!isAlive`, jamais de despawn par distance
  (`:365-369`, `:631-635`, `:133` — la règle du despawn est déjà
  `entity::death::removal_allowed`).

## 2. Refus nommés (9 dans cette tranche, tous testés)

`entity::visitor::Refusal` : `entity.refusal.field`,
`entity.refusal.not_a_visitor`, `entity.refusal.never_registered`,
`entity.refusal.seat_taken`, `entity.refusal.no_free_seat`, plus deux délégations qui
gardent leur nom d'origine (`record` → `entity.refusal.*` de `data`,
`colony` → `entity.refusal.no_colony` de `death`).

`entity::visitor::damage::Refusal` : `entity.refusal.by_citizen`,
`entity.refusal.not_hurt`.

Un test vérifie qu'aucun de ces noms n'est partagé dans le dossier et qu'ils sont tous
namespacés `entity.refusal.*` — un nom en double est une ligne de journal qu'on ne
peut plus attribuer.

**Pas de refus pour la permission manquante, exprès.** Java applique les dégâts
(`super.hurt`, `:163`) **avant** de demander la permission (`:186`) : un `Err` dirait
qu'on a annulé un coup qui a bien eu lieu. `Hit::answered` porte cette réponse, et
`Interaction::NoAccess` garde le refus de permission entier là où rien n'a été fait.

## 3. Quatre prémisses fausses, dites au lieu d'être contournées

1. **La place n'est pas sur l'entité.** `sittingPosition` est un champ de
   `VisitorData` (`:34`), sauvé avec l'enregistrement (`:60`), et l'IA le lit via
   `getCitizenData()` (`EntityAIVisitor.java:177`). Il appartient donc au record, pas à
   un champ de `VisitorCitizen`.
2. **Le délai de taverne de `die` est du code mort.** `:572` teste
   `getHomeBuilding() instanceof TavernBuildingModule` : `getHomeBuilding()` rend un
   `IBuilding` (`CitizenData.java:882`) et `TavernBuildingModule` est un *module* —
   aucune hutte n'en est un, donc `setNoVisitorTime` ne s'exécute **jamais**. Le même
   fichier le fait correctement 400 lignes plus haut (`home.hasModule(TAVERN_VISITOR)`,
   `:168`) ; j'implémente **cette** règle, et `lifecycle::died` la nomme. Reproduire
   une branche inatteignable aurait rendu le délai intestable et la divergence
   invisible.
3. **Une mort hors colonie n'écrit rien du tout.** Tout le bloc est sous
   `colony != null && getCitizenData() != null` (`:569-584`) : pas de
   `removeCivilian`, donc l'enregistrement survit à une entité morte et le tick de la
   colonie le respawnera (`manager_07::visitors::tick_plan`). Le port refuse
   (`entity.refusal.no_colony`).
4. **Le garde de `setCivilianData` n'existe pas en Rust.** `:216-220` n'accepte que
   `IVisitorData` parce que `ICivilianData` est une interface pour deux records ; ici
   `Visitor` **est** le record du visiteur, donc la mauvaise donnée ne compile pas. Pas
   de refus inventé pour un cas que le type interdit (`MANQUANT.md` §2).

**Deux pièges Java trouvés en prime, tous deux testés.**
- `rcostqty` **écrase** `Count` : `Count` est décoratif, et un `rcostqty` à 0 efface un
  objet parfaitement valide (`:69-71`).
- L'alerte des invités est à `1,01` et le droit de frapper à `1,0` : deux seuils
  différents, donc un coup entre les deux exige `HURT_VISITOR` **et ne réveille
  personne** (`:165`, `:186`).

**Un troisième, trouvé par le test rouge.** `ItemStack.of` **résout l'id dans le
registre** (`VisitorData.java:74-79`) : un id que rien ne nomme est `ItemStack.EMPTY`,
donc le coût est **absent** — pas « gardé ». Ma première version ne vérifiait que la
syntaxe de l'id, et le test `an_absent_quantity_empties_the_cost_and_an_unknown_item_vanishes`
l'a attrapé. `recruit_of` interroge maintenant `crate::items::get`
(`src/items/mod.rs:717`), la seule table que la crate possède, ce qui est exactement le
`EMPTY` du Java pour un id inconnu. Limite qui en découle, écrite dans `MANQUANT` §13 :
la table ne contient que les 156 items du mod, donc un coût en **item vanilla** (pain,
fer) est relu comme absent alors que Java le garde. L'équivalent exact existe dans le
SDK — `host/items.rs:22 item_key(&Identifier) -> Option<ItemKey>` — mais c'est un appel
d'hôte, que ce module pur ne fait pas.

## 4. Ce qui reste dans `MANQUANT.md` (13 entrées)

Les trois plus coûteuses, dans l'ordre :

1. **Le dialogue de taverne et l'écran d'inventaire** (§5) — le poste 2 reste à moitié
   fait : l'entité et ses règles sont là, le contact avec le joueur ne l'est pas.
   `WindowInteraction` est une fenêtre blockui, sans équivalent ; `open_menu` existe
   mais aucun type de menu « inventaire du citoyen » n'est déclaré dans ce paquet.
2. **La chaise** (§4) — `entity_start_riding`, `summon` et `state_outline` existent,
   mais il manque le type d'entité `minecolonies:sitting` (un fichier `data/`, hors de
   mon dossier) et l'index des places occupées, qui est un `static Map` par dimension
   chez Java. Un visiteur « assis » l'est donc dans sa donnée, pas dans le monde.
3. **Aucun tick par entité** (§8) — `entity_tick_pre` est global ; rien n'appelle
   `admit`/`release`/`died` aujourd'hui, et `Needs` n'a pas de décrément public (§7),
   donc un visiteur ne meurt pas encore de faim.

Le reste : le rendu et le modèle (§3, refusés comme demandé), l'audience « managers »
d'une ligne de chat (§6 : le SDK n'a que `broadcast`), le délai de `markDirty` (§9),
`ILocation` (§10), l'inventaire du citoyen (§11), la liste des places lue dans les tags
du blueprint (§12), et le registre d'items incomplet pour le coût de recrutement (§13).

## 5. Ce que l'orchestrateur doit vérifier

```sh
ssh deb '/home/zaccou/bin/port-check entity'
```

Points où une erreur de ma part est la plus probable, s'il y en a une :

- les lecteurs empruntés à `crate::network::common` (`int_of`, `opt_pos_of`) et le
  mapping de leur refus vers `entity.refusal.field` ;
- `crate::colony::Members::may` pour `ACCESS_HUTS` (le test attend `Owner` autorisé,
  `Neutral` refusé) ;
- le mélange composition/enregistrement : `Visitor::from_compound` passe par
  `Citizen::from_compound` avec l'id rendu positif, puis remet le signe.

Aucun autre fichier n'a été modifié : `git status` ne doit montrer que
`port-minecolonies/src/entity/visitor/` en plus des fichiers déjà modifiés par les
autres agents.
