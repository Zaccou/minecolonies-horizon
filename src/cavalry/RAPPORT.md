# RAPPORT — le cheval de cavalerie, porté comme un état et des transitions

Source mesurée : `core/entity/other/cavalry/CavalryHorseEntity.java` — **1 182
lignes, une classe**, `extends Horse implements IManagedAnimal<CavalryHorseEntity>,
ICitizenJobMount` (`:83`). Sept fichiers la lisent : `EntityAICavalry` (419),
`ReturnToStableGoal` (378), `CavalryStrollGoal` (130), `EntityAIWorkStablemaster`
(1 030), `CavalryOverlayLayer` (59), `EntityInitializer` (`:147-151`), `ModEntities`
(`:71`).

Livré : `spec.rs` + `state.rs` + `transitions.rs` + `persistence.rs`,
**2 200 lignes de code et de tests, 67 tests**, plus `MANQUANT.md` (7 entrées).

---

## 1. Ce que la classe est vraiment

Trois choses, et il faut les trois pour la lire :

1. **Un cheval vanilla augmenté.** Elle n'écrit pas de selle, pas d'armure, pas
   d'inventaire. Elle change quatre nombres (santé, vitesse, saut, marche), une
   assise, et pose deux compteurs maison.
2. **Un animal géré.** `IManagedAnimal` : une colonie, un identifiant, des
   `AnimalData` qui vivent dans le **registre de la colonie** et pas sur l'entité.
   C'est la moitié du fichier, et c'est pour ça que `addAdditionalSaveData` n'écrit
   **que deux** tags (`:901-911`).
3. **Une monture de métier.** `ICitizenJobMount` : deux méthodes par défaut
   (`configureMountedPathing`, `hadHorizontalCollision`). C'est le contrat que
   `EntityAICavalry` et `MinecoloniesAdvancedPathNavigate` lisent pour savoir qu'une
   entité est montable **par un citoyen** et non par un joueur.

**Ce qu'elle ne porte pas, et qui surprend** : aucune IA de fuite, aucun retour à
l'état sauvage, aucun drapeau « monté », aucune selle. Le détail est en §2.

---

## 2. Les quatre prémisses du briefing que le Java refuse

### 2.1 « ses attributs, son équipement, sa selle »

Les **attributs** sont là, et c'est la moitié du travail de conversion
(`createFromVanilla`, `:677-720`) :

| attribut | valeur écrite | ligne |
| --- | --- | --- |
| santé maximale | `base × 1,25`, ou **30,0** si l'attribut manque | `:681-683`, `:706` |
| vitesse | `base × 1,25`, ou **0,25** | `:685`, `:712` |
| force de saut | **0,7 toujours** — voir 2.5 | `:686`, `:718` |
| hauteur de marche | **1,1** (`setMaxUpStep`) | `:161`, `:720` |

L'**équipement et la selle ne sont pas dans cette classe**. Mesuré :
`grep -rn "SADDLE\|isSaddled\|setSaddle\|SADDLE_SLOT"` sur `com/minecolonies` ne rend
que deux générateurs de données (`DefaultItemTagsProvider.java:197`,
`DefaultResearchProvider.java:902`) — aucun code de jeu. La selle d'une bête montée
est celle d'`AbstractHorse`, que MineColonies ne pose nulle part : si elle est absente,
`getControllingPassenger()` répond `null` et **le `tick` de la bête ne fait rien**
(`:535`). C'est une dépendance vanilla que le fichier suppose sans l'écrire.

Ce que la classe ajoute à l'apparence n'est pas un équipement mais une **jauge** :
`CavalryOverlayLayer.java:48-53` calcule
`readiness = clamp(1 - cooldown / max(0.001, maxHealth × .66), 0, 1)`, en fait
`floor(readiness × 5 + 0.0001)` segments `0..5`, et choisit
`textures/entity/horse/cavalry_overlay_layer<N>.png`. C'est la seule « pièce
d'équipement » du lot, et le port la **calcule** (`spec::readiness_segments`) sans la
dessiner.

### 2.2 « un drapeau de monte »

Il n'y a pas de booléen. Trois lectures différentes, et elles ne disent pas la même
chose :

| lecture | qui la fait | ce qu'elle répond |
| --- | --- | --- |
| `!getPassengers().isEmpty()` | `EntityAICavalry.java:337`, `:244` | quelqu'un est dessus |
| `getFirstPassenger() instanceof EntityCitizen && … instanceof JobCavalry` | `hasCavalryRider`, `:339-354` | le **premier** passager est un cavalier |
| `getControllingPassenger()` | `tick` `:535`, `ReturnToStableGoal.java:258`, `CavalryStrollGoal.java:66` | qui **conduit** — vanilla, et `null` sans selle |

Le port les garde séparées : `passengers: Vec<Rider>` (la liste), `has_cavalry_rider()`
(le premier), et `controlling: Option<Rider>` — **un fait que l'appelant pose**, pas
une déduction, parce que la règle qui le remplit est vanilla et qu'aucune ligne de ce
lot ne l'écrit.

### 2.3 « la fuite »

**Aucune IA de fuite.** Mesuré : `grep -ni "flee\|panic\|runaway"` sur
`core/entity/` rend `AbstractEntityAIGuard.flee` (`:392`, le **citoyen**) et
`EntityAICitizenAvoidEntity` (le citoyen encore). Les buts de la bête sont huit, tous
dans `registerGoals` (`:186-200`) : flotter, suivre son parent, s'accoupler, rentrer à
l'écurie, flâner, regarder le joueur, regarder autour, se cabrer.

Ce qui **ressemble** à une fuite est son inverse : `tick` (`:530-533`) désarçonne
**tous** les passagers tant que `!isReadyForCombat()`. Une bête fraîchement convertie a
son compte à rebours à `maxHealth` (`:752`), donc elle fait tomber son cavalier — et
elle **reste là**. C'est `TickOutcome::ejected_for_readiness`.

### 2.4 « le retour à l'état sauvage après un délai »

**Il n'existe pas.** `shouldBeSaved()` rend **toujours** vrai (`:836-840`) et rien
n'écrit `setTamed(false)` dans l'arbre (mesuré : `grep -rn "setTamed(false)"` →
aucun résultat). Une bête de cavalerie ne redevient jamais sauvage.

Le délai qui existe est `ReturnToStableGoal.LINGER_AFTER_DISMOUNT = 6000`
(`ReturnToStableGoal.java:47`) — 5 minutes — et il mène à l'**écurie** :

1. `canUse` exige `!canStillRun()` faux, c'est-à-dire **personne qui conduit, pas de
   réservation, des données d'animal** (`:255-261`) ;
2. puis `lastDismountTime > 0 && now - lastDismountTime < 6000` → **pas encore**
   (`:134-139`) ;
3. puis une écurie construite (`:143-147`) et plus de 20 blocs (`:149-154`) ;
4. puis `INIT → WALK_TO_STABLE → FIND_STALL → WALK_TO_STALL → DONE` (chemin recalculé
   tous les 10 ticks, écurie et box cherchés tous les 20, `:27`, `:32`).

Le port porte les quatre **décisions** (`wants_to_return_home`, cinq refus nommés) et
pas le planificateur : voir `MANQUANT.md` §« Ce que le port n'a pas fait ».

---

## 3. L'état, les transitions, et ce que chacune porte

### 3.1 L'état (`state.rs`)

Deux moitiés, et la division est celle du Java : ce que **le monde** possède (santé,
passagers, `controlling`, laisse, écurie, distance, bonus de recherche, `uuid`) est
public et pris en donnée ; ce que **la classe** possède (colonie, identifiant,
réservation, compte à rebours, `lastDismountTime`, `lastHorizontalCollision`,
`logCooldown`, `registered`, modificateurs) est privé et ne bouge que par une fonction
qui cite sa ligne.

`Phase` est une **dérivation**, pas un champ du Java : les cinq gardes que les deux
buts posent, dans leur ordre (`Unmanaged → Ridden → Reserved → Lingering → Resting →
Loose`), et le test `the_phase_ladder_follows_the_order_of_the_guards` fait tomber
chaque cran.

### 3.2 Les transitions (`transitions.rs`)

| transition | ligne | refus nommés |
| --- | --- | --- |
| apparaître (`from_vanilla`) | `:660-756` | 4 (`client`, mort, monté, conversion ratée) |
| s'enregistrer (`enter_world`) | `:227-246` | 3 verdicts (adopté, rien, pas de colonie) |
| s'enregistrer (`register_with_colony`) | `AnimalColonyHandler.java:54-84` + `AnimalManager.java:76-130` | **5** (colonie 0, animal 0, colonie inconnue, enregistrement inconnu, UUID différent) |
| réserver (`reserve`, `clear_for`) | `:1021-1070` | 1 (pas de données d'animal) |
| monter (`may_be_mounted_by`, `try_mount`, `board`) | `EntityAICavalry.java:308-343`, `:168-263` | **7** (autre niveau, morte, occupée, bébé, réservée par un autre, pas prête, spectateur) |
| descendre (`dismount`) | `:406-411` | aucun : `false` si personne |
| mort du cavalier (`rider_died`) | `:406-411` + `:517-528` | aucun — deux délais rendus |
| tick (`tick`) | `:511-576` | 4 effets (réservation expirée, désarçonnement, échelle, alignement) |
| encaisser (`blown`) | `:850-894` | 1 (client) |
| coup du cavalier (`rider_blown`) | `EntityCitizen.java:1356-1377` | aucun — le partage est `0,2 / 0,8` |
| se préparer (`prepare_for_combat`) | `:957-962` | 1 (`None` sans données) |
| recherche de santé (`needs_/apply_health_training`) | `:763-830` | 1 (pas de colonie) |
| rentrer (`wants_to_return_home`) | `ReturnToStableGoal.java:126-159` | **5** |
| accouplement (`can_mate`) | `:491-505` | 4 (soi, bébé, mule, autre espèce) |

### 3.3 La mort du cavalier, en une phrase

Le Java **n'a pas de crochet**. `stopRiding` passe par `removePassenger`
(`:406-411`), donc la bête note l'instant ; la réservation n'est pas effacée, donc
elle expire par le tick 202 ticks plus tard (`:517-528`) ; 6 000 ticks après la
descente, la bête rentre. `rider_died` ne fait rien de plus et le dit.

---

## 4. La persistance, et la preuve qu'un rechargement ne perd pas l'état

**Deux tags sur la bête** (`:901-911`) : la colonie et l'identifiant d'animal.
**Six faits dans le registre de la colonie** (`AnimalData.java:146-163` : position,
écurie, santé maximale, compte à rebours, UUID, réservant) — **déjà porté** par
`crate::manager_03::animal`, que ce module **réutilise** (`Entry`, `Uuid`, les six
`KEY_*`) au lieu de recopier.

Cinq faits ne sont sauvegardés par personne, et deux changent le comportement :

| perdu | conséquence | test |
| --- | --- | --- |
| `lastDismountTime` (`:143`) | `> 0` faux à `-1` (`ReturnToStableGoal.java:136`) → la bête **rentre tout de suite**, sans les 5 minutes | `the_linger_is_lost_by_a_reload_so_the_horse_leaves_at_once` |
| `reservationExpiration` (`:133`) | la réservation survit (le réservant est dans le registre) et repart pour 202 ticks | `the_reservation_survives_a_reload_but_its_counter_does_not` |
| `lastHorizontalCollision` (`:138`) | une collision oubliée : pas de re-chemin de porte pendant 10 ticks | — |
| `logCooldown` (`:105`) | le journal parle plus tôt | — |
| `registered` (`AnimalColonyHandler.java:21`) | l'enregistrement tourne de nouveau | `the_registration_runs_again_after_a_reload` |

Et **trois identités** qui se répondent, dont une qui tue :

- `TAG_COLONY_ID` absent → **rien n'est lu** (`:930`), la bête adopte la colonie la
  plus proche au tick suivant ;
- `TAG_MANAGED_ANIMALID` absent → des `AnimalData` **neuves** (`:939-947`), donc
  `owner = null` et `combatCooldown = 0` (`AnimalData.java:50`, `:55`) : la bête revient
  **prête** ;
- l'UUID de la bête différent de celui de l'enregistrement
  (`AnimalManager.java:89-91`) → la bête est **retirée du monde**. C'est le seul refus
  qui dépend de l'identité, et c'est pourquoi `CavalryHorse::uuid` est un champ.

---

## 5. Le contenu que l'orchestrateur doit écrire (hors de mon périmètre)

Le type est enregistré en une ligne (`EntityInitializer.java:147-151`) :

```java
ModEntities.CAVALRY_HORSE = build(registry, "cavalry_horse",
    EntityType.Builder.of(CavalryHorseEntity::new, MobCategory.CREATURE)
        .setTrackingRange(ENTITY_TRACKING_RANGE)      // `api/util/constant/Constants.java`
        .setUpdateInterval(ENTITY_UPDATE_FREQUENCY)   // idem
        .sized(CavalryHorseEntity.SLIM_W, CavalryHorseEntity.BASE_H));  // 0.70 × 1.6
```

Les quatre valeurs : `minecolonies:cavalry_horse`, `CREATURE`, **0,70 × 1,6**. Le
type est une copie de `minecraft:horse` (le template), pas du citoyen — c'est ce qui
lui donne huit buts vanilla sans les réécrire. `MANQUANT.md` du lot raids (M-1)
rappelle que le SDK ne déclare pas `width`/`height` sur un `entity_type` de contenu :
la boîte viendra du template `minecraft:horse` (1,4 × 1,6) et **sera donc deux fois
trop large**, exactement le défaut que M-1 décrit pour les raiders.

Deux assets, si le rendu est un jour porté : les six
`textures/entity/horse/cavalry_overlay_layer{0..5}.png` (`CavalryOverlayLayer.java:52`)
et le `sounds.json` du cheval vanilla, que le mod ne redéfinit pas.

---

## 6. Les bizarreries du Java, gardées telles quelles

1. **`jumpAttr != null ? 0.7D : 0.7D`** (`:686`) : deux branches identiques. La force
   de saut d'une bête convertie est **toujours** 0,7 et l'attribut lu est jeté. Un port
   qui appliquerait 1,25 comme ses deux voisins changerait le saut de toutes les
   montures. `spec::CONVERTED_JUMP_STRENGTH`, testé.
2. **`hasTrainer()` n'a aucun appelant** (`:362-372`). Son commentaire annonce qu'elle
   choisit entre la boîte étroite et la boîte large, et `EntityInitializer.java:151`
   passe `SLIM_W × BASE_H` sans condition. `logActiveGoals()` (`:624-651`) non plus.
   Les deux sont portées comme des lectures mortes, pas comme des règles.
3. **La réservation s'écrase** (`:1021-1033`) : `reserve` ne vérifie pas qu'un autre
   l'a déjà ; c'est `EntityAICavalry.isAvailableFor` (`:340`) qui évite le conflit.
4. **`isAvailable` annonce « tamed » et ne le teste pas** (`:319-322` contre
   `:336-343`). Une bête non dressée est une monture valable.
   `an_untamed_horse_is_still_a_valid_mount`.
5. **L'éjection tourne en boucle** (`:530-533`) : une bête non prête désarçonne à
   chaque tick, et chaque `stopRiding` passe par `removePassenger` (`:410`) — donc la
   fenêtre d'attente de 6 000 ticks repart à chaque fois. Une bête blessée peut rester
   éternellement sur place.
6. **Les deux profils de chemin se contredisent** : `createNavigation` refuse les
   portes (`:474`, `:475`), `configureMountedPathing` les accepte (`:168`) — mais sur
   une **copie** des options, que le métier du cavalier fabrique
   (`MinecoloniesAdvancedPathNavigate.java:362-382`). Ce n'est pas un bug : le cheval
   seul ne passe pas, le cavalier monté passe. `PathingProfile` porte les deux.
7. **L'alignement sort de `[0, 360)`** : `approachYaw` ajoute ±12 au cap sans
   normaliser (`:581-585`), donc `170°` vers `-170°` donne `182°`. Le port garde la
   valeur, pas une normalisation que Java ne fait pas.

---

## 7. Ce qui manque, et ce que le SDK fournit déjà

`MANQUANT.md` porte le détail. Les deux qui coûtent :

- **M-2** (`Entity.convertTo` absent) : `createFromVanilla` calcule tout mais ne
  remplace aucune entité. Le flux du palefrenier ne peut pas être terminé.
- **M-3** (`AttributeModifier` sans `name`) : la comparaison de
  `needsHealthTraining` survit dans `util::attributes::Modifier`, mais l'écriture du
  modificateur perdrait le nom — donc un rechargement ré-appliquerait le bonus.

Et **la prémisse du briefing qui est fausse dans l'autre sens** : le SDK **sait**
héberger les deux buts maison (`EntityPart::register_goals`, `Goal`, `GoalContext`,
`mob_add_goal`). Ce n'est pas une primitive manquante, c'est une tranche qui n'est pas
faite.

---

## 8. Ce que je n'ai pas pu vérifier

**Ce module n'a pas été compilé ici** : le conteneur n'a ni `rustc` ni `cargo`, et le
brief interdit de lancer `port-check` depuis cette session. Le premier verdict de
compilation est donc celui de l'orchestrateur, et deux familles d'erreurs sont les plus
probables : une signature du SDK (`AttachmentType`, `Compound`, `Tag`) et un chemin de
réexport (`crate::manager_03::animal`, `crate::util::attributes`,
`crate::ai_work_10::stablemaster`). Les trois ont été relus ligne par ligne contre
`.horizon/sdk/api/crates/` et `src/`, mais relus n'est pas compilés.

Les nombres du Java, eux, sont exacts : chaque constante de `spec.rs` porte sa ligne,
et les trois valeurs réutilisées (`.66`, `0.20`, `4.0/20`) sont lues dans les modules
qui les portaient déjà, avec un test qui vérifie l'identité des deux chemins.
