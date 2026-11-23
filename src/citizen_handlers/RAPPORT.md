# Poste « handlers d'entité citoyenne » — `src/citizen_handlers/`

Portage des **dix interfaces** de `api/entity/citizen/citizenhandlers/` (10 fichiers, 677 lignes) et des
règles de leurs implémentations `core/entity/citizen/citizenhandlers/` (10 fichiers, 2 178 lignes), comme
**contrats** : ce que chaque handler expose, ce qu'il refuse, et ce qu'il garantit (ordre, durée de vie,
persistance).

---

## 1. Ce qui est mesuré

| Fichier | Lignes | dont doc (`///`) | Tests |
| --- | ---: | ---: | ---: |
| `mod.rs` | 303 | 15 | 5 |
| `colony.rs` | 402 | 41 | 8 |
| `disease.rs` | 106 | 11 | 3 |
| `experience.rs` | 327 | 33 | 6 |
| `food.rs` | 357 | 28 | 7 |
| `happiness.rs` | 163 | 7 | 5 |
| `inventory.rs` | 143 | 11 | 5 |
| `job.rs` | 205 | 16 | 6 |
| `mourn.rs` | 231 | 16 | 5 |
| `skill.rs` | 371 | 39 | 10 |
| `sleep.rs` | 496 | 55 | 8 |
| `MANQUANT.md` | 165 | — | — |
| **Total `.rs`** | **3 104** | **272** | **68** |

Chaque règle porte `fichier.java:ligne` au-dessus du code, et chaque constante un commentaire de source ;
les deux tables de contrat (`disease::CONTRACT`, `happiness::CONTRACT`) nomment les **10 + 8** méthodes Java
avec le symbole du port qui répond à chacune — un test refuse une ligne sans parenthèse ou sans réponse.

Aucune API inventée : les seuls types utilisés existent déjà (`entity::data::Skills`,
`jobs::experience`, `jobs::kinds::xp_grant`, `citizens::happiness`, `citizens::{NIGHT, World, Needs,
should_go_sleep}` — ré-exports de `citizens::needs`), `inventory::Inventory`, `items::food`,
`network::common`. Aucun `unwrap()` en code de production.

**Écart assumé sur la cible de 600-900 lignes** : la cible visait dix surfaces neuves, or deux étaient déjà
portées (voir §2) et il fallait tout de même leurs contrats complets. Si le budget de revue est un vrai
plafond, la coupe la moins coûteuse est la doc de `sleep.rs` (55 lignes) ; je ne l'ai pas faite parce que
chaque bloc y cite la ligne Java qui l'a dicté.

---

## 2. Deux prémisses fausses, dites avant les manques

**a. Deux handlers sur dix étaient déjà portés, en entier.** `ICitizenDiseaseHandler` (81 + 268 lignes) est
`citizens/happiness/disease.rs` (1 140 lignes) ; `ICitizenHappinessHandler` (74 + 312) est
`citizens/happiness/` (1 023 lignes pour `modifier.rs` seul). Ils ne sont **pas** recopiés : `disease.rs` et
`happiness.rs` portent la surface, avec `gap:codec` nommé là où le codec manque, et `Handler::delegated()`
le dit en code (`exactly_the_two_already_ported_handlers_delegate`).

**b. 677 lignes, c'est le compte des interfaces seules.** Les règles sont dans les 2 178 lignes de `core/` ;
toutes les citations de ce module viennent des secondes.

En prime : `ICitizenFoodHandler.getLastEaten()` n'est **pas** annoté `@Nullable` et rend `null`
(`CitizenFoodHandler.java:86-91`) → `Option<&ItemName>` ; et `ICitizenSkillHandler.getSkills()` expose
`CitizenSkillHandler.SkillData`, une classe **core**, depuis l'API — bug d'API de Java, non reproduit.

---

## 3. Ce que les 68 tests couvrent

| Domaine | Tests | Ce qui est vérifié |
| --- | ---: | --- |
| Structure | 5 | 10 handlers, dix fichiers Java distincts, 2 délégations exactement, refus tous préfixés `citizen_handlers.refusal.` avec un seul nom partagé (`field`), les deux tables de contrat complètes |
| `colony` | 8 | les 5 branches de `registerWithColony` et leur ordre (ids écrits **avant** le test de zéro), `Waiting` ≠ jeté, `AlreadyRegistered` ne touche rien, les 9 accesseurs de sync (et un 10ᵉ, « santé », qui ne lève pas le drapeau), `-1`/`None` sur les getters hutte/maison |
| `food` | 7 | éviction au 11ᵉ repas, indice de l'occurrence la plus récente, diversité plancher 1, qualité = tier, `0.5 · min(2.5, 5/d)`, codec (aller-retour, clé absente, liste cassée, nom illisible refusé) |
| `skill` | 10 | courbe sous/au-dessus d'un palier, plafond par logement (sans-abri → 10), perte qui s'arrête au niveau 1, `increment` borné 1..=99, Intelligence (jet à chance 0, plafond `cap·9`), naissance (tirage, part des deux parents, troncature, modèle absent) |
| `sleep` | 8 | accord avec `citizens::should_go_sleep` sur 6 cas, détour du mineur (part **plus tôt**), plainte à >160 blocs, demi-bloc adulte/enfant, deux refus distincts (chunk non chargé / pas un lit), ordre des notifications de réveil, tête→pied |
| `experience` | 6 | partage identique à `xp_grant`, refus qui garde le nom de `jobs::kinds`, NaN/∞ refusés, échelle des 11 tailles d'orbes (somme exacte), 3 portes du ramassage, rayon 2→4 |
| `inventory` | 5 | premier slot, somme multi-slots, `-1` ↔ `None`, « plein » = aucun slot vide (et non capacité), 27 emplacements |
| `mourn` | 5 | ensemble (doublon = un), `clear` n'arrête **pas** le deuil, codec, clés absentes, doublon relu |
| `job` | 6 | 50 métiers → modèle namespacé, les modèles partagés qui ressemblent à un copier-coller (`cook`, `smelter`, `miner`, `crafter`), enfant avant métier, maison 3/4/5, métier qui écrase la maison, 6 gardes sur 50 refusent l'esquive |
| `disease` / `happiness` | 8 | contrat 10 méthodes + `gap:codec` ×2, `isHurt` (entité + corps + nourri), contrat 8 méthodes, nom → `Source` (15 ids, refus nommé), les 10 modificateurs de naissance dans l'ordre, un modificateur d'événement qui s'ajoute et un `reset` qui ne retire rien |

---

## 4. Ce qui n'est **pas** couvert dans la tranche

- **les codecs** de `Sickness` et `Happiness` (`MANQUANT.md` §4) : un citoyen rechargé repart guéri et
  avec ses dix modificateurs neufs. Les deux contrats le disent (`gap:codec`), les tests ne prétendent pas
  le contraire.
- **le tick par entité** : rien ici ne s'appelle tout seul. Java appelle ces handlers depuis le tick d'un
  citoyen, et le SDK n'a qu'un `entity_tick_pre` **global** ; chaque règle est donc pilotée par un appelant
  qui a le tick.
- **les IA** : `setWorkAI`/`getWorkAI` ne sont pas portés (pas de type `ITickingStateAI`, pas de tick par
  entité), et `onJobChanged` ne fait ici que le modèle — ni `createAI()`, ni `initEntityValues`, ni
  l'advancement de population militaire.
- **l'entité** : aucun `MobRef` n'est nommé dans ce module. Pose, `setPos`, objet tenu, particules, mending,
  Gamerules `doMobLoot`/`recentlyHit` : laissés à l'appelant, le port dit **où** et **quand**, pas **quoi**.
- **le monde** : `EntityUtils.getSpawnPoint`, la recherche d'une place libre autour du lit, la résolution d'un
  nom d'item en `Item` et le type `Block` (donc les trois surcharges `Block` de l'inventaire).
- **le chat** : les quatre interactions de `addLastEaten` et la ligne `hometoofar` sont des clés de
  traduction sans appelant dans une session sans joueur.

---

## 5. Manques d'API rencontrés — détail dans `MANQUANT.md`

1. `job.onLevelUp()` n'existe pas côté port (les crochets par métier sont dans les classes Java).
2. Les écritures d'entité de `updateColonyClient` (`setFemale`, `setModelId`, `setTexture`, `discard`,
   `remove`) : le port rend la décision (`Client::Applied` / `Discarded`), l'entité applique.
3. `ITickingStateAI` (work AI) absent du SDK → `setWorkAI` non porté.
4. Les deux codecs (`Sickness`, `Happiness`) : `citizens::happiness::MANQUANT.md` §4.
5. Pas de type `Block` dans le SDK → trois surcharges de l'inventaire réduites à quatre fonctions.
6. `ModelPart`/rendu, `CitizenItemUtils.removeHeldItem`, `EntityUtils.getSpawnPoint`, `applyMending` :
   couche monde/entité, hors de ces contrats.

---

## 6. Vérification

Copie isolée du dépôt (`cargo test -j 2 --lib citizen_handlers`) : **68 tests verts, 0 rouge**.

Sur le vrai arbre, `cargo test` reste bloqué par deux fichiers d'autres agents, hors de ce dossier :
`src/raider_models/mesh.rs:574` (`p.name` inexistant sur `mod_api::ModelPart`) et une erreur de syntaxe dans
un `ui_window_*`. Aucune erreur de compilation n'est rapportée dans `src/citizen_handlers`.

Périmètre d'écriture : `pub mod citizen_handlers;` était déjà déclaré (`src/lib.rs:136`) ; aucun autre
fichier touché (`lib.rs`, `Cargo.toml`, `data/`, `assets/`, ni le dossier d'un autre agent).
