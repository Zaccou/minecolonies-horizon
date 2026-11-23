# Audit de fidélité — `src/citizens` contre le Java de MineColonies

Relecture de l'état du citoyen dans le port, comparé ligne à ligne au Java. Aucun module n'a été
ouvert pour y ajouter une fonctionnalité : chaque changement ci-dessous vient d'une ligne Java qui
contredit le Rust, ou d'une citation qui ne pointe pas sur ce qu'elle prétend.

Le périmètre est `src/citizens/` (dont `happiness/`). Rien n'a été écrit ailleurs.

---

## 1. Méthode

1. Pour chaque règle : ouvrir le commentaire `fichier.java:ligne` du Rust, puis le Java à cette ligne.
2. **Re-dériver la règle depuis le Java avant de relire le Rust** — borne, ordre de parcours, refus
   nommé, constante, cas vide, valeur de retour.
3. Comparer sur la grille de la mission : identité et génération de l'id, saturation et bonheur (qui
   écrit, qui lit, à quel rythme), santé et dégâts, ce qui sauvegarde et sous quel nom, inventaire du
   citoyen et ses tailles, ordre des vérifications à l'embauche et au renvoi, disparition de la
   colonie ou du bâtiment, affichage contre état serveur.
4. Corriger uniquement là où une ligne Java contredit le Rust.
5. Vérifier les citations **par script**, pas à l'œil (§7).

Un test vert ne tranche rien : les attentes de test ont été confrontées au Java, et deux d'entre elles
étaient fausses (D5, D3) — ce sont les tests qui ont été réécrits, avec la ligne Java citée.

---

## 2. Trois prémisses de la mission sont fausses, et il faut le dire

**Les chemins Java donnés dans le brief n'existent pas.** Le dépôt `minecolonies-src` ne range pas les
citoyens dans `core/colony/citizens/` :

| Chemin annoncé | Chemin réel |
| --- | --- |
| `core/colony/citizens/CitizenData.java` | `core/colony/CitizenData.java` |
| `core/colony/citizens/CitizenDataView.java` | `core/colony/CitizenDataView.java` |
| `core/colony/citizens/CitizenManager.java` | `core/colony/managers/CitizenManager.java` |
| `core/colony/citizens/CitizenColonyHandler.java` | `core/entity/citizen/citizenhandlers/CitizenColonyHandler.java` |
| `core/colony/citizens/CitizenItemHandler.java` | **n'existe pas** — c'est `core/util/citizenutils/CitizenItemUtils.java` |
| `core/colony/citizens/CitizenSleepHandler.java` | `core/entity/citizen/citizenhandlers/CitizenSleepHandler.java` |

Vérification : `find /workspace/minecolonies-src -path '*citizen*' -name '*.java'`. Conséquence : la
« ligne » censée porter l'inventaire du citoyen (`InventoryCitizen`) est dans `api/inventory/`, pas
dans un handler de citoyen.

**Une troisième prémisse est fausse, et c'est un vrai piège de fidélité.** Le brief suppose qu'un
citoyen sans métier porte un `JobPlaceholder`. Rien dans l'arbre n'instancie `JobPlaceholder` :
`grep -rn JobPlaceholder` ne rend que la classe elle-même et son enregistrement comme producteur
(`apiimp/initializer/ModJobsInitializer.java:29`). Un citoyen sans métier a `job == null`
(`AbstractJob.java:428` : `citizen.setJob(null)`). Voir D5.

---

## 3. Tableau de fidélité

Verdicts : **fidèle** / **divergent-corrigé** / **absent** / **partiel**.

### 3.1 Identité et génération de l'id

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 1 | `Posting { job, hut }` (employment.rs) | paire écrite ensemble par `assignTo` (:173-174), défaite seulement par `setJob(null)` (:428) | fidèle |
| 2 | — | **réutilisation du plus petit id libre** : `for (i = 1; i <= count + 1; i++) if (getCivilian(i) == null) topCitizenId = i` (`CitizenManager.java:329-340`) | **absent** de mon dossier : l'id est attribué par `wiring::next_citizen_id` (§9, hors périmètre) |
| 3 | — | `uuid` du citoyen, `textureId`, `female`, `voiceProfile`, nom tiré au sort (`CitizenData.java:516-536`) | **absent** (aucun de ces champs n'existe dans le port) |

### 3.2 Saturation, bonheur, santé

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 4 | `MAX_SATURATION = 60` | `ICitizenData.java:30` | fidèle |
| 5 | `consumption_factor` (0.6/0.725/1.0/1.2/1.5, défaut 0.3) | `FoodUtils.java:393-405` | fidèle |
| 6 | ordre du calcul : logement → métier → actions (min(base/2)) → enfant/2 | `EntityCitizen.java:1979-1996` | fidèle |
| 7 | `decrease()` applique la valeur absolue de `x·foodModifier`, plancher 0, `just_ate = false` | `CitizenData.java:1168-1169` | fidèle |
| 8 | **la décroissance ignore `colony.isActive()`** | `CitizenData.java:1166` : tout le corps est sous `if (colony != null && colony.isActive())` | **divergent-corrigé (D1)** |
| 9 | pas de décroissance la nuit / en dormant | `EntityCitizen.java:1977` | fidèle |
| 10 | `advance` : un contrôle saturation / 1200 t, un soin / 100 t | `EntityCitizen.java:279`, `:288` | fidèle |
| 11 | `heal_amount` : plafond `MAX/3` si malade, 2×(1+REG) / (sat/60)/2 / (1+REG) | `EntityCitizen.java:891-908` | fidèle |
| 12 | `heal_amount` utilise la constante `MAX_HEALTH` | Java lit `getMaxHealth()`, l'attribut de l'entité | **partiel, gardé** (§5) |
| 13 | pas de `getLastHurtByMob() == null` | `EntityCitizen.java:891` | **partiel, gardé** (§5, documenté dans le module) |
| 14 | `should_eat` : 6 portes dans l'ordre (`justAte`/plein → métier non interruptible → déjà en train de manger → tirage du cuisinier → malade endormi → seuils) | `CitizenAI.java:268-298` | fidèle |
| 15 | `hurt` : ni garde, `health < 6`, `saturation > 6` | `CitizenDiseaseHandler.java:175-179` | fidèle |
| 16 | `should_go_sleep` : pas de maison → non ; invisible → non ; `sqrt(dx²+dz²+(1.5dy)²)·6` | `CitizenSleepHandler.java:231-281` | fidèle |
| 17 | **le terme en y n'était pas tronqué** | `CitizenSleepHandler.java:259` : `(int)(Math.abs(dy) * 1.5)` | **divergent-corrigé (D2)** |
| 18 | détour du mineur (`additionalDist`) absent | `CitizenSleepHandler.java:248-254` | **absent**, documenté |
| 19 | bonheur : `total += factor*weight`, saut si `factor == 1.0`, `min(10·moyenne·(1+HAPPINESS), 10)`, `NaN` conservé | `CitizenHappinessHandler.java:141-154` | fidèle |
| 20 | 10 modificateurs à la naissance, 5 par événement, 15 ids, Σ poids = 20.5 | `CitizenHappinessHandler.java:53-80`, `HappinessConstants.java:47-77` | fidèle |
| 21 | rampes 7/14 j (logement, emploi), 7 j → ×0.5 puis ×0.1 (santé, inactivité), `SLEPTTONIGHT` (0→×2, 2→×1.6, 3→×1.0) | `HappinessConstants.java:15-36`, `CitizenHappinessHandler.java:60-80` | fidèle |
| 22 | `factor()` : rampe seulement si `base < 1`, dernière étape gagnante | `TimeBasedHappinessModifier.java:81-97` | fidèle |
| 23 | `day_end` : `days++` si prédicat, sinon `reset` ; expiration : `days--` | `TimeBasedHappinessModifier.java:112-122`, `ExpirationBasedHappinessModifier.java:65-71` | fidèle |
| 24 | `add` remplace par id | `CitizenHappinessHandler.java:92-96` | fidèle |
| 25 | factors : logement/3, chômage (0.5 / 2.0 au-delà du niveau 3), santé (0.5 si chargé et malade), inactivité 0.5, sommeil (garde 1.0 sinon 0.5), nourriture (deux plafonds à 5), sécurité, social, site mystique `max(1, niv/2)`, école (2.0 / 0.0 / 1.0) | `ModHappinessFactorTypeInitializer.java:39-51`, `CitizenHappinessHandler.java:214-311` | fidèle |
| 26 | `security` calculait `workers * (2.0/3.0)` | `CitizenHappinessHandler.java:269` est `workers * 2 / 3`, associatif à gauche | **divergent-corrigé (D4)** |
| 27 | `effects` : plafond d'intelligence `(int)h·9`, plafond de naissance `(int)overall·2` (mini 5), plafond d'enfant `(int)overall`, plainte si `< 5`, `"7/10"`, cœurs `(int)h·2` | `CitizenSkillHandler.java:158-164`, `:92`, `CitizenData.java:528-533`, `SoundUtils.java:135`, `WindowCitizenPage.java:143`, `CitizenWindowUtils.java:304` | fidèle |
| 28 | maladie : tirage `nextInt(config·33333) < mod·10`, porte `canBecomeSick`, contagion 1/100 + masques, immunité 90 min (×10 vaccins) / 45 min hors lit, auto-guérison 1/7200 | `CitizenDiseaseHandler.java:100-172`, `:222-255`, `EntityAISickTask.java:334` | fidèle |
| 29 | une maladie n'a pas de durée, elle ne s'arrête qu'à `cure()` | aucun champ de temps dans `Disease`, aucun décompte dans le handler | fidèle (le brief supposait une durée) |
| 30 | `overall` = moyenne, **5.5** si colonie vide | `Colony.java:1438-1451` | fidèle |
| 31 | bonheur avancé au **crépuscule**, et seulement s'il y a des abonnés proches | `Colony.java:635-643`, `CitizenManager.java:561-567` | fidèle |

### 3.3 Ce qui sauvegarde, et sous quel nom

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 32 | clés `id`, `name`, `citizenManager`, `citizens`, `saturation`, `asleep`, `justAte` | `NbtTagConstants.java:8-9`, `:19`, `:57`, `:495`, `:496`, `:84` | fidèle (dans `persistence/roster.rs`, hors de mon dossier) |
| 33 | saturation absente ⇒ **0.0** (affamé), pas 60 | `CitizenData.java:1460` : `getDouble(TAG_SATURATION)` | fidèle (piège conservé, et documenté) |
| 34 | — | 30 clés au total : métier, famille, inventaire, chat, compétences, bonheur, quêtes (`CitizenData.java:1316-1423`) | **absent** : le port n'écrit que 5 clés (§9) |
| 35 | — | bonheur sous la clé **`newhappinesshandler`** (`HappinessConstants.java:42`, écrite à `CitizenHappinessHandler.java:197`) | **absent** (le `MANQUANT.md` disait `happinessHandler`, qui est l'**ancienne** clé `:41` : corrigé) |

### 3.4 Inventaire du citoyen

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 36 | — | **27** emplacements principaux + **4** d'armure, agrandissable par la recherche `CITIZEN_INV_SLOTS`, taille arrondie au multiple de 9 à la lecture (`api/inventory/InventoryCitizen.java:40-52`, `:549-552`, `:596-600`) | **absent**, déclaré dans `src/inventory/mod.rs:20-23` |
| 37 | — | deux index d'objet (main, main secondaire) sauvegardés (`CitizenData.java:1350-1352`) | **absent** |

### 3.5 Ordre des vérifications à l'embauche et au renvoi

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 38 | déjà assigné → module → place | `WorkerBuildingModule.java:101` : `contains` puis `isFull`, puis `assignTo` (`:112`) | **partiel** (§5 : le module doit être nommé avant d'être plein) |
| 39 | une hutte qui n'emploie pas ce métier refuse | `AbstractJob.java:157-160` compare l'entrée de métier du module | fidèle |
| 40 | `isFull` = `assigned >= max`, jamais négatif | `AbstractAssignedCitizenModule.java:106-109` | fidèle |
| 41 | `check()` : `(None, None)` ok, `(None, Some)` refus, `(Some, None)` refus | `AbstractJob.java:173-174` + `:428` | fidèle |
| 42 | **`Job::Placeholder` sans bâtiment était accepté** | rien n'instancie `JobPlaceholder` ; le sans-métier est `null` | **divergent-corrigé (D5)** |
| 43 | renvoi (`removeCitizen`, `removeCivilian`) absent du module, déclaré comme appartenant à `crate::colony` | `AbstractJob.java:426-452`, `CitizenManager.java:378-407` | **absent**, déclaré |

### 3.6 Colonie ou bâtiment qui disparaît

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 44 | colonie inactive : ne brûle plus de saturation, garde `justAte` | `CitizenData.java:1166` | **divergent-corrigé (D1)** |
| 45 | colonie inactive : pas de maladie | `CitizenDiseaseHandler.java:142` (`Gate::colony_active`) | fidèle |
| 46 | — | maison détruite ⇒ `homeBuilding = null` (`CitizenData.java:873-879`, `onRemoveBuilding`) | **absent** (pas de lien bâtiment) |
| 47 | — | citoyen supprimé ⇒ balayage de **tous** les bâtiments + `clearWorkForCitizen` (`CitizenManager.java:378-407`) | **absent**, appartient à `crate::colony` |

### 3.7 Affichage contre état serveur

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 48 | `Decision` porte l'icône demandée | le serveur **envoie** le bonheur déjà calculé (`CitizenData.java:1064-1065`) ; le client ne le recalcule pas | fidèle (principe) |
| 49 | `status: Option<Status>`, sans distinguer « écraser » de « si vide » | `setVisibleStatus` (`:146`, `:156`, `:206`) vs `setVisibleStatusIfNone` (`:164`, `:173`, `:226`, `:234`, `:246`, `:255`, `:259`) | **partiel, gardé** (§5) |
| 50 | — | la fenêtre affiche la saturation sur **20** alors que le maximum est **60** (`WindowCitizenPage.java:144`) ; la santé, elle, se lit sur l'entité vivante (`CitizenDataView.java:307-318`) | **absent** (pas de client) — incohérence Java signalée, non recopiée |

### 3.8 États et priorité

| # | Rust | Java | Verdict |
| --- | --- | --- | --- |
| 51 | 9 états, 8 icônes, ordre et noms | `CitizenAIState.java:6-17`, `VisibleCitizenStatus.java:25-41` | fidèle |
| 52 | `WORKING` seulement depuis `WORK` ; `INACTIVE` par rien | `CitizenAI.java:81-90` | fidèle |
| 53 | `decideAiTask` : `next == lastState` ⇒ `null`, sauf depuis `IDLE` | `CitizenAI.java:112-127` | fidèle |
| 54 | 14 paliers dans l'ordre du Java | `CitizenAI.java:134-261` | fidèle |
| 55 | un garde mange / est malade / travaille, jamais ne dort, ne porte le deuil, ne flâne | `CitizenAI.java:136-151` | fidèle |
| 56 | `FLEE` poussé depuis n'importe quel état, **par n'importe qui** | `EntityCitizen.java:1440-1465` : sortie anticipée pour un dégât environnemental (`:1443-1447`), pour l'absence d'attaquant (`:1450`), et pour un garde (`:1455-1459`) | **divergent-corrigé (D3)** |

---

## 4. Divergences corrigées

### D1 — la décroissance de saturation ignore l'état de la colonie

**Java** : tout le corps de `decreaseSaturation` est sous une garde.

```java
// core/colony/CitizenData.java:1164-1171
public void decreaseSaturation(final double extraSaturation)
{
    if (colony != null && colony.isActive())
    {
        this.saturation = Math.max(MIN_SATURATION, this.saturation - Math.abs(...* foodModifier));
        this.justAte = false;
    }
}
```

`isActive()` est `colonyStateMachine.getState() != INACTIVE` (`Colony.java:1903-1906`) : une colonie
sans personne autour passe `INACTIVE`. Une colonie inactive **ne consomme pas** et **garde `justAte`**
(le drapeau est remis à zéro dans le même `if`).

**Avant** — `needs.rs::decrease` :

```rust
self.saturation = (self.saturation - (decrease * advance.food_modifier).abs()).max(0.0);
self.just_ate = false;
```

**Après** — un champ `colony_active` sur `Advance` (défaut `true`, la valeur d'une colonie vivante) et
la garde en tête :

```rust
if !advance.colony_active { return; }
```

Test ajouté : `an_inactive_colony_burns_nothing_and_keeps_just_ate`. Il vérifie aussi que la garde est
bien **celle de `decreaseSaturation`** et non la règle nuit/sommeil de `EntityCitizen.java:1977` : une
colonie inactive à midi ne brûle rien, comme une colonie active la nuit ne brûle rien, mais les deux
raisons sont distinctes et le test les sépare.

### D2 — le terme en y du trajet du retour n'était pas tronqué

**Java** :

```java
// core/entity/citizen/citizenhandlers/CitizenSleepHandler.java:259
final int yDiff = (int) (Math.abs(homePos.getY() - citizenPos.getY()) * Y_DIFF_WEIGHT);
```

Le `(int)` tombe **avant** l'élévation au carré. Trois blocs au-dessus du lit valent donc 4 blocs de
marche, pas 4.5 — 24 ticks au lieu de 27.

**Avant** : `let y = (home[1] - at[1]) as f64 * 1.5;`
**Après** :

```rust
let y = (((home[1] - at[1]).abs() as f64) * 1.5) as i64 as f64;
```

Test ajouté : `the_walk_home_truncates_the_y_term_before_squaring_it` (il reste au lit à 26 et 25 ticks
restants, part à 24).

### D3 — `FLEE` était poussé même pour un garde et même par un dégât environnemental

**Java** — `performMoveAway`, quatre sorties :

```java
// core/entity/citizen/EntityCitizen.java:1440-1465
if (!(attacker instanceof LivingEntity) && (!(job instanceof AbstractJobGuard) || job.canAIBeInterrupted()))
    { walkAwayFrom(this, blockPosition(), 5, ...); return; }   // :1443-1447 — pas d'état
if (attacker == null) { return; }                              // :1450-1453
if (job instanceof AbstractJobGuard) { callForHelp(attacker, 900); return; }  // :1455-1459
citizenAI.addTransition(new AIOneTimeEventTarget<>(CitizenAIState.FLEE));     // :1462
```

Un garde **ne fuit jamais** : il appelle à l'aide (`:1455-1459`) et rend la main. Un dégât sans
attaquant vivant (chute, feu, cactus) fait reculer de cinq blocs **sans changer d'état** (`:1443-1447`).

**Avant** :

```rust
pub fn flee(&mut self) -> Result<CitizenState, IllegalTransition> {
    self.state.may_become(CitizenState::Flee, Branch::Ordinary)?;
    self.state = CitizenState::Flee;
    Ok(self.state)
}
```

**Après** : `flee(branch: Branch, threat: Threat)`, avec

```rust
if threat == Threat::Environmental || branch == Branch::Guard {
    return Err(NoFlee { branch, threat });   // "citizens.refusal.no_flee"
}
```

`Threat` est le `instanceof LivingEntity` de `:1443` ; `NoFlee` nomme les deux raisons. La table
`CitizenState::may_become` reste inchangée pour `Flee` : elle répond d'un **état**, la garde répond d'un
**métier** et d'un **attaquant**, et le commentaire dit maintenant lequel des deux tranche.

Le test `staying_and_fleeing_are_legal_from_every_state_and_branch` garde son assertion sur
`may_become` (elle est juste) et un nouveau test couvre les trois combinaisons.

### D4 — le ratio de sécurité ne groupait pas comme le Java

**Java** : `return Math.min(guards / (workers * 2 / 3), 2);` (`CitizenHappinessHandler.java:269`).
`*` et `/` sont associatifs à gauche : c'est `(workers * 2) / 3`.

**Avant** : `(guards / (workers * SECURITY_PER_WORKER)).min(SECURITY_CAP)` avec
`SECURITY_PER_WORKER = 2.0 / 3.0` — soit `workers * (2/3)`, qui n'est pas le même `double` : sur les
59 premiers nombres d'ouvriers, les deux formes diffèrent **19 fois** (dernier bit). Exemple mesuré :
`1 / ((5*2)/3) = 0.3` exactement, `1 / (5*(2/3)) = 0.30000000000000004`.

Cela compte parce que l'agrégat **saute** un facteur qui vaut exactement `1.0` (`:146`) et le compte
sinon : une valeur à un ulp de 1.0 entre dans la moyenne. (Vérifié : sur `workers ∈ [2,200]`,
`guards ∈ [1,200]`, aucun cas où le basculement à `1.0` change de camp — l'écart est donc de valeur,
pas de décision ; il est corrigé quand même, c'est gratuit.)

**Après** : `let divisor = (workers * 2.0) / 3.0;` avec deux constantes nommées et citées.
Test ajouté : `the_security_ratio_multiplies_before_it_divides` (égalité exacte à `0.3`).

### D5 — `Job::Placeholder` s'exemptait d'un bâtiment, sur une prémisse fausse

**Prémisse du Rust** : « `Job::Placeholder` est ce que Java donne à un citoyen qui n'en a pas, et son
IA est `null` ». La seconde moitié est vraie (`JobPlaceholder.java:29-32` rend `null`), la première est
fausse.

Preuve par absence : `grep -rn "JobPlaceholder" /workspace/minecolonies-src/src/main/java/com/minecolonies`
ne rend que

- `apiimp/initializer/ModJobsInitializer.java:29` — l'enregistrement du producteur, `JobPlaceholder::new` ;
- `core/colony/jobs/JobPlaceholder.java` — la classe elle-même.

Aucun `new JobPlaceholder`, aucun `createJob` qui le produise. Et l'état « sans métier » est explicite :
`citizen.setJob(null)` (`AbstractJob.java:428`).

**Avant** :

```rust
(Some(job), None) => {
    if job == Job::Placeholder { Ok(()) } else { Err(Refusal::JobWithoutHut { job }) }
}
```

**Après** : une seule branche, `Err(Refusal::JobWithoutHut { job })`, pour tout métier.
Test réécrit (l'attente était fausse) : `a_job_without_a_building_is_refused_with_no_exception`.

---

## 5. Divergences gardées, et pourquoi

| Divergence | Java | Pourquoi elle reste |
| --- | --- | --- |
| `heal_amount` plafonne sur la constante `MAX_HEALTH` | `getMaxHealth()`, l'attribut de l'entité (`EntityCitizen.java:891`) | le port n'a pas de système d'attributs ; `MAX_HEALTH = 20.0F` (`CitizenData.java:83`) est la valeur par défaut, donc l'écart n'existe que si un modificateur d'attribut est posé. Inscrit dans le module, pas corrigé. |
| `checkHeal` ignore `getLastHurtByMob() == null` | `EntityCitizen.java:891` | c'est un champ de l'entité, pas du besoin ; nommé dans l'en-tête de `needs.rs` depuis l'origine. |
| l'ordre `contains → isFull → assignTo` n'est pas littéralement celui de `assign` | `WorkerBuildingModule.java:101`, `:112` | `isFull()` est une méthode **du module déjà choisi**. Le port reçoit la paire `(hut, job)` et doit résoudre le module avant de pouvoir demander s'il est plein. Quand le module existe, l'ordre est celui du Java ; quand il n'existe pas, le Java serait sorti par `assignTo` à `:112`. Dans les deux cas Java rend un `false` nu : seul le **nom** du refus diffère. Le tableau de doc de `assign` a été réécrit pour dire exactement cela. |
| `Decision` ne distingue pas `setVisibleStatus` de `setVisibleStatusIfNone` | `:146`/`:156`/`:206` contre `:164`/`:173`/`:226`/`:234`/`:246`/`:255`/`:259` | le port n'a pas de magasin d'icônes : il rend l'icône demandée et laisse l'appelant décider. Déjà écrit dans `state.rs`. |
| `MOURN` porte son icône même quand `lastState == MOURN` | `:219-226` ne pose l'icône que si `lastState != MOURN` | sans effet par le chemin normal : `Machine::decide` répond `Ok(None)` quand la décision répète `last` (`CitizenAI.java:115-122`), donc l'icône n'est pas appliquée. Un appelant qui lirait `Situation::decide` sans passer par la machine verrait la différence. |
| `Staffing::require_staffed` | aucune règle Java : `onColonyTick` réembauche (`:163-175`) | c'est un refus **du port**, explicitement étiqueté comme tel ; il ne prétend pas traduire une ligne. |

---

## 6. Ce que je n'ai pas pu vérifier

1. **`isFull()` avant `assignTo`** : impossible de trancher sans changer la signature de `assign`
   (voir §5). Non vérifié par un test, seulement par lecture.
2. **La sémantique exacte de `TickingTransition`** (tire-t-il au tick `rate`, ou `rate + 1` ?) : je n'ai
   pas ouvert `TickRateStateMachine`. Le port compte à rebours depuis `rate` et tire en atteignant 0 ;
   c'est cohérent avec `advance(2400)` = deux contrôles, mais je ne peux pas prouver l'alignement exact
   avec le premier tick de Java.
3. **`getBuildingLevelEquivalent`** hors `BuildingGateHouse` : `MANQUANT.md` §8 affirme que le
   gatehouse est le seul override du dépôt. Je ne l'ai pas vérifié exhaustivement (seulement
   `ICommonBuilding.java:42-45` et `BuildingGateHouse.java:98-101`).
4. **Les 34 sous-états des six IA minimales** (manger 9, malade 8, deuil 7, errance 4, enfant 4, fuite 2) :
   hors périmètre, aucun n'est audité.
5. **`CitizenDataView`** : lu seulement pour les trois lectures d'affichage (§3.7) et le paquet
   `:1064-1065`. Les 674 lignes n'ont pas été auditées.
6. **`CitizenColonyHandler`** (231 lignes) : pas audité ; il porte `updateColonyClient`, l'enregistrement
   et le rattachement colonie, qui sont des appels d'hôte.
7. **`nbt` du bonheur** : le codec n'existe pas dans le port ; je n'ai pas vérifié le format des
   sous-compounds (`AbstractHappinessModifier.java:62-85`) au-delà des bornes de ligne.
8. **L'ordre exact des 15 modificateurs dans un `HashMap`** : Java ne garantit rien ; le port garde
   l'ordre d'inscription, et seule une erreur d'arrondi flottant pourrait les distinguer. Non mesuré.

---

## 7. Mesure des citations (par script, pas à l'œil)

Deux scripts, dans `/tmp/audit/` :

- `check_cites.py` — extrait tout `Fichier.java:NN` ou `NN-MM` du dossier, résout le fichier Java par son
  nom, et vérifie que la ligne citée existe dans le fichier.
- `content_check2.py` — heuristique : pour chaque citation, cherche un identifiant entre accents graves
  de la ligne Rust dans les lignes Java citées ±3. Sert à trier, pas à conclure ; les 59 signalements
  restants ont été relus un par un et sont tous des faux positifs (le jeton trouvé est un morceau de
  chemin, `core`/`entity`/`util`, ou un mot de prose).

| Mesure | Avant | Après |
| --- | ---: | ---: |
| références `*.java:ligne` dans les `.rs` du dossier | **303** | **332** |
| dont la ligne existe vraiment | 296 | **332** |
| dont la ligne **n'existe pas** | **7** | **0** |
| références dans les `.md` du dossier | 20 | 132 |
| dont la ligne n'existe pas | 2 | **7 — toutes dans ce rapport, où elles citent la liste des corrections** |
| fichier Java introuvable | 0 | 0 |
| lignes citées **existantes mais fausses** (contenu), corrigées à la main | 30 (tableau ci-dessous) | 0 connues |

Le total « avant » est donc de **323** références dont **9** hors bornes ; le total « après » est de
464, dont 7 fausses **volontairement** (les citations d'origine recopiées pour dire ce qu'elles
étaient) et **0** dans le code.

Les 9 citations hors bornes de départ :

```
employment.rs:292          JobPlaceholder.java:31-34               (fichier de 33 lignes)
happiness/factors.rs:278   AbstractHappinessModifier.java:93      (92)
happiness/modifier.rs:5    AbstractHappinessModifier.java:60-140   (92)
happiness/modifier.rs:6    StaticHappinessModifier.java:149-177    (37)
happiness/modifier.rs:8    ExpirationBasedHappinessModifier...:174-256 (95)
happiness/modifier.rs:204  DynamicHappinessSupplier.java:177-239   (77)
happiness/modifier.rs:204  StaticHappinessSupplier.java:250-299    (60)
happiness/MANQUANT.md:56   AbstractHappinessModifier.java:110-133  (92)
happiness/MANQUANT.md:57   ExpirationBasedHappinessModifier...:240-255 (95)
```

Le motif de ces sept dernières est visible : les plages ressemblent à des numéros de ligne d'un fichier
où les trois classes auraient été concaténées. Les vraies plages sont `AbstractHappinessModifier.java:35-91`
et `ExpirationBasedHappinessModifier.java:13-95`.

Les 30 citations **existantes mais fausses** corrigées (fichier : ancienne → nouvelle) :

| Fichier Rust | Citation | Avant | Après |
| --- | --- | --- | ---: |
| needs.rs (×2) | `CitizenConstants.AVERAGE_SATURATION` | `:50` | `:43` |
| needs.rs (×2) | `CitizenConstants.LOW_SATURATION` | `:55` | `:48` |
| needs.rs | `FULL_SATURATION` | `:60` | `:53` |
| needs.rs (×2) | `CitizenDiseaseHandler.SEEK_DOCTOR_HEALTH` | `:41` | `:36` |
| needs.rs (×2) | `CitizenData.MAX_HEALTH` | `:82` | `:83` |
| needs.rs (×2) | `EntityAIEatTask.RESTAURANT_LIMIT` | `:74` | `:75` |
| needs.rs (×2) | `CitizenConstants.NIGHT` | `:203` | `:241` |
| needs.rs (×2) | `CitizenConstants.NOON` | `:198` | `:236` |
| needs.rs (×3) | `decreaseIdleSaturation` | `:1970-1996` | `:1975-1998` |
| needs.rs | `level.isNight()` | `:1976` | `:1977` |
| needs.rs | `isChild()` | `:1990-1993` | `:1993-1996` |
| needs.rs (×2) | `checkHeal` | `:887-910` | `:889-910` |
| needs.rs | paire `increase/decreaseSaturation` | `:1158-1204` | `:1157-1171` |
| needs.rs | `shouldGoSleep` | `:232-280` | `:231-281` (+ refs internes) |
| saturation.rs | `LOW_SATURATION` | `:55` | `:48` |
| saturation.rs | `AVERAGE_SATURATION` | `:50` | `:43` |
| saturation.rs | `decreaseIdleSaturation` | `:1970-1996` | `:1975-1998` |
| saturation.rs | `RESTAURANT_LIMIT` | `:74` | `:75` |
| factors.rs | `getFactor(null)` | `:93` | `:45` |
| modifier.rs | `getFactor` d'`AbstractHappinessModifier` | `:90-94` | `:42-46` |
| modifier.rs | `getFactor` d'`ExpirationBased` | `:209-217` | `:49-56` |
| modifier.rs | `getDays` | `:196-203` | `:25` |
| modifier.rs | champ `period` | `:184` | `:23` |
| modifier.rs | `reset` | `:99-103`, `:219-223` | `:100-103`, `:58-62` |
| modifier.rs | `dayEnd` | `:111-122` | `:112-122` |
| modifier.rs | codec NBT | `:111-133` | `:62-85`, `:125-160`, `:79-95` |
| state.rs (×2) | `lastState = IDLE` | `:57` | `:54` |
| employment.rs (×2) | auto-embauche `onColonyTick` | `:155-172` | `:163-175` |
| employment.rs | niveau 0 d'une hutte | `AbstractSchematicProvider.java:64` | `:52` + `:474-477` |
| happiness/mod.rs (×2) | `checkDayTime` | `Colony.java:643-651` | `:635-643` |
| happiness/mod.rs | `checkCitizensForHappiness` | `CitizenManager.java:551-567` | `:561-567` |
| disease.rs (×3) | auto-guérison au lit | `EntityAISickTask.java:333` | `:334` |
| disease.rs | `registerPatient` | `:296` | `EntityAISickTask.java:298` |

Trois **noms** faux ont aussi été corrigés, ce qui revient au même interdit que d'inventer une ligne :

- `removeFromWorkerBuilding` (`employment.rs`) : **aucune méthode de ce nom** dans l'arbre. Le vrai
  mécanisme est `AbstractJob.onRemoval` (`:426-452`) + `CitizenManager.removeCivilian` (`:378-407`).
- `CitizenData.read ... happinessHandler` (`MANQUANT.md`) : c'est `CitizenHappinessHandler.read`, et la
  clé est **`newhappinesshandler`** (`HappinessConstants.java:42`), pas `happinessHandler` (l'ancienne
  clé, `:41`).
- `JobPlaceholder` « donné à un citoyen qui n'a pas de métier » : voir D5.

---

## 8. Fichiers touchés

| Fichier | Nature |
| --- | --- |
| `src/citizens/needs.rs` | D1, D2, constantes et citations, 2 tests ajoutés |
| `src/citizens/state.rs` | D3 (`Threat`, `NoFlee`, `Machine::flee`), citations, 1 test ajouté |
| `src/citizens/employment.rs` | D5, ordre d'embauche documenté, citations, 1 test réécrit |
| `src/citizens/mod.rs` | exports (`Threat`, `NoFlee`), refus dans le test d'espace de noms, doc |
| `src/citizens/happiness/factors.rs` | D4, citation `getFactor(null)`, 1 test ajouté |
| `src/citizens/happiness/modifier.rs` | citations (7 hors bornes, 6 fausses) |
| `src/citizens/happiness/saturation.rs` | citations (4) |
| `src/citizens/happiness/disease.rs` | citations (4) |
| `src/citizens/happiness/mod.rs` | citations (3) |
| `src/citizens/happiness/MANQUANT.md` | citations (2) + clé NBT |
| `src/citizens/MANQUANT.md` | créé : ce qu'un appelant doit fournir et qui n'a pas de producteur |

Aucun fichier hors de `src/citizens` n'a été modifié. Aucune compilation lancée.

---

## 9. Hors de mon dossier (constaté, non corrigé)

Ces points sont dans le périmètre de la mission mais hors de mon droit d'écriture.

1. **`src/wiring.rs:131-139`, `next_citizen_id` : `max + 1`.**
   Java **réutilise le plus petit id libre** :
   ```java
   // core/colony/managers/CitizenManager.java:331-340
   //This ensures that citizen IDs are getting reused.
   for (int i = 1; i <= this.getCurrentCitizenCount() + 1; i++)
       if (this.getCivilian(i) == null) { topCitizenId = i; break; }
   ```
   Après la mort du citoyen 2 sur 3, Java donne **2** au suivant ; le port donne **4**. Même règle dans
   `resurrectCivilianData` (`:349-366`). C'est la divergence la plus visible de la mission sur
   « identité et génération de l'id ».
2. **`src/persistence/roster.rs`** : écrit 5 clés sur les 30 de `CitizenData.serializeNBT`
   (`CitizenData.java:1316-1423`). Déclaré honnêtement dans son en-tête ; le piège du `getDouble`
   (`:1460`) est correctement conservé.
3. **`src/inventory/`** : aucun `InventoryCitizen` (27 + 4 emplacements, agrandissement par recherche).
   Déclaré dans `src/inventory/mod.rs:20-23`.
4. **`src/jobs/job.rs:35`** cite `JobPlaceholder.java:8` pour la classe, qui est à `:9` (`:8` est la fin
   du commentaire `*/`). `src/jobs/kinds/mod.rs:33` cite `:29-32`, qui est juste — les deux fichiers se
   contredisent.
5. **`src/jobs`** : je n'ai pas audité le dossier (un autre agent y travaille). Les deux points ci-dessus
   sont des constats de passage, pas un audit.
