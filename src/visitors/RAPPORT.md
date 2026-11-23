# Rapport — les visiteurs de la colonie (`src/visitors`)

Mission : dans `/home/zaccou/opencode-server/workspace/port-minecolonies`, porter les
**visiteurs** — les types, la durée de séjour et ce qui la prolonge, ce qu'ils
demandent, ce qu'ils offrent, et comment un visiteur devient citoyen.

- **Fichiers écrits** : `src/visitors/{mod,tavern,arrival,offer,enlist,stay}.rs` +
  `MANQUANT.md` + ce rapport. **2 211 lignes de Rust, 55 tests**, 0 ligne ailleurs
  (`git status` ne montre que `src/visitors/`).
- **Vérifié à la main sous le verrou partagé** : `cargo test -j 2 --lib visitors` →
  **`test result: ok. 82 passed; 0 failed`**. Les 82 ne sont pas tous à moi : le
  filtre `visitors` attrape aussi les 19 de `manager_07::visitors` et les 8 de
  `data_listeners::visitors` — **55 + 19 + 8 = 82**, et mes 55 sont les 55
  `#[test]` du dossier. Détail en §0.
- **Source lue** : 1 828 lignes de Java — les 701 de `entity/visitor/` **et** les
  1 127 des quatre classes qu'elles délèguent (`TavernBuildingModule` 442,
  `RecruitmentInteraction` 221, `CustomVisitorListener` 292,
  `RecruitmentItemsListener` 172).

## 0. Vérification : deux tours de correction, puis vert

Le premier `cargo test` a rendu **six erreurs**, toutes dans `src/visitors/`, et
toutes de la même famille : deux chemins privés et quatre variantes à champ prises
pour des valeurs.

| Erreur | Cause | Correction |
| --- | --- | --- |
| `E0603 module needs is private` (`stay.rs:56`, `mod.rs:192`) | `citizens/mod.rs:62` déclare `mod needs;` privé et **ré-exporte** la constante (`:67-71`) | `use crate::citizens::MAX_SATURATION;` — le ré-export public, sans toucher `src/citizens/` |
| `E0533 expected value, found struct variant NoTavern` ×4 (`mod.rs:136, 143, 168, 175`) | `NoTavern` est `NoTavern { level: i32 }`, pas une constante | on construit un exemple et on appelle `.name()` dessus : `tavern::Refusal::NoTavern { level: 0 }.name()`, comme `requests_factory/mod.rs:306-314` le fait pour `NoRoom { … }`, `NotAStore { … }` et `NoWorker { … }` |

Les deux assertions concernées testent le **nom** d'un refus (unicité et préfixe),
pas une valeur précise : l'exemple `level: 0` suffit et c'est aussi le cas réel
qu'elles décrivent (une hutte non construite).

Après correction, le run sous verrou a rendu :

```
test result: ok. 82 passed; 0 failed; 0 ignored; 0 measured; 7210 filtered out
```

**Deux runs ultérieurs ont échoué, et ce n'était pas moi** : `src/raider_models/`
(un autre agent, en cours d'écriture) casse la compilation de la crate entière —
`E0608` `src/raider_models/anim.rs:356-357`, `E0609` `src/raider_models/mesh.rs:574`
et `src/raider_models/mod.rs:216`. Le module `visitors` n'apparaît dans aucune de
ces quatre erreurs, et ces fichiers ont changé **entre** mon run vert et le suivant.
La preuve que mon dossier compile reste le run vert, pas ces deux runs-là.

## 1. La prémisse de la consigne est fausse, et c'est la première chose à dire

Les deux fichiers de `core/entity/visitor/` (701 lignes, exactement 636 + 65) **ne
contiennent aucun type de visiteur, aucune durée de séjour, aucune demande, aucune
offre, et aucun passage au statut de citoyen**. Ce sont la coquille de l'entité
(`PathfinderMob`, neuf goals, cinq handlers, `:123-148`), les cinq moments qu'elle
répond (`hurt`, interaction, `die`, les deux sauvegardes) et un `if (registered)
return;`.

Tout ce que la mission demande vit **une couche au-dessus** :

| Question de la mission | Vrai fichier Java |
| --- | --- |
| quand un visiteur arrive | `core/colony/buildings/modules/TavernBuildingModule.java:147-168` |
| ce qu'un arrivage décide | `:179-241` |
| ce qu'il demande / ce qu'on lui répond | `core/colony/interactionhandling/RecruitmentInteraction.java:62-212` |
| ses types (et ses prix) | `core/datalistener/RecruitmentItemsListener.java:93-108` + `CustomVisitorListener.java:280-291` |
| sa durée de séjour | `core/entity/ai/visitor/EntityAIVisitor.java:93-107` + `CitizenData.java:1158-1170` |

Ces fichiers sont lus et cités ligne par ligne. Je n'ai pas contourné la prémisse :
je l'ai suivie jusqu'aux vraies règles.

## 2. Ce qui est porté

| Fichier | Question | Java |
| --- | --- | --- |
| `mod.rs` | les deux saveurs d'un même record, et le contrat de nommage des refus | `TavernBuildingModule.java:182`, `CustomVisitorListener.java:280-291` |
| `tavern.rs` | quand un invité est dû, combien la taverne en tient, ce qu'une mort reporte | `TavernBuildingModule.java:147-168`, `:243-273`, `VisitorCitizen.java:575` |
| `arrival.rs` | le tirage de rareté, le prix, la botte, le point d'apparition, la prise en charge par un visiteur de datapack | `:193-241`, `RecruitmentItemsListener.java:96-108` |
| `offer.rs` | les trois réponses, qui vérifie quoi, et les deux mesures d'espace qui se contredisent | `RecruitmentInteraction.java:62-212` |
| `enlist.rs` | l'ordre exact du recrutement, le tirage qui fait fuir, ce que la copie garde et jette | `:152-204` |
| `stay.rs` | la durée réelle, les trois multiplicateurs, ce qu'un pain rend | `EntityAIVisitor.java:93-107`, `CitizenData.java:1158-1170`, `FoodUtils.java:92-116` |

**Le choix structurant : ce dossier ne redéfinit aucun nombre.** Quatre propriétaires
existent déjà et aucun n'est dupliqué :

- `crate::manager_07::visitors` — la ligne du gestionnaire (id négatif, identité,
  poignée d'entité) ;
- `crate::entity::visitor` — les champs du record et les cinq moments de l'entité ;
- `crate::entity_ai::visitor` — la machine à cinq états et `reduce_time` ;
- **`crate::visitors` (ce dossier)** — ce que la *taverne* décide : l'horloge
  d'arrivée, le prix, le dialogue, la conversion.

Réutilisés tels quels : `citizens::needs::MAX_SATURATION` (60),
`entity_ai::visitor::SATURATION_PER_CHECK` (0,02), `jobs::kinds::TICKS_SECOND` (20),
`manager_06::COLONY_TICK` (500), `colony_buildings::capacity_on` (3 invités/niveau,
4 lits), `data_listeners::recruitment` (`count`, `recruit_level`, `boots`, `band`,
`pick`) et `data_listeners::visitors` (`first_chance`), plus
`events::CitizenAddedSource::Hired` pour l'événement de `:204`.

## 3. Les chiffres, tous cités

| Règle | Valeur | Source |
| --- | --- | --- |
| compte à rebours initial de la taverne | **10 000 ticks** (8 min 20 s) | `TavernBuildingModule.java:95` |
| pas de décrément | **500** par tick de colonie (25 s) | `:159`, `Colony.java:485-486` |
| délai suivant, niveau 1, colonie pleine | **9 000–11 999 ticks** (7 min 30 – 10 min) | `:165-166` |
| délai suivant, niveau 1, colonie vide | **3 000–5 999** (2 min 30 – 5 min) | `:166` |
| pénalité après une mort | **30 000–34 999 ticks** (25 – 29 min 10 s) | `VisitorCitizen.java:575` |
| invités par niveau / lits | **3 × niveau** / **4** | `:162`, `:105` |
| rareté : bande | `1 ..= 3 × niveau` | `:96-105` |
| prix, quantité | **5 × (10 − rareté)** | `RecruitmentItemsListener.java:144` |
| niveau de métier du recruté | **15 + rareté²/2** | `:145` |
| saturation au départ | **60** ; **0,02** par check de 50 ticks → 3 000 checks, **7 500 s = 2 h 05** | `ICitizenData.java:30`, `EntityAIVisitor.java:95` |
| valeur d'un plat | `nutrition × 2 (plat MC) × (1 + recherche)` | `FoodUtils.java:101-102` |
| histoire générique | **20** clés `recruitstory1..20` | `Constants.java:184` |
| fuite | `nextInt(100) <= 2` → **3 %** | `RecruitmentInteraction.java:172` |

## 4. Six prémisses fausses ou plus étroites que leur énoncé, dites au lieu d'être contournées

1. **Le dossier source ne contient aucune règle de séjour** (§1).
2. **Il n'existe aucun champ « durée de séjour »** : un invité part quand sa
   saturation atteint zéro ; `stay` construit le budget et ne prétend pas à un
   minuteur.
3. **`BAD_VISITOR_CHANCE = 2` vaut 3 %** : `nextInt(100) <= 2` retient 0, 1 et 2.
   Un test compte les trois tirages sur cent.
4. **Le joueur paie avant que l'invité puisse fuir** : `:161-163` (paiement) précède
   `:172` (tirage) et `:166` a déjà désenregistré le visiteur. Les 3 % coûtent les
   objets **et** ne rendent aucun citoyen, sans remboursement.
5. **`TavernBuildingModule.removeCitizen` renvoie `false` inconditionnellement**
   (`:406`). `Tavern::forget` ne renvoie donc rien plutôt que de reproduire un
   booléen inutilisable.
6. **La pénalité de mort de `die` est inatteignable telle qu'écrite**
   (`getHomeBuilding() instanceof TavernBuildingModule`, `:572` — un bâtiment n'est
   jamais un module). Déjà nommé par `entity::visitor::lifecycle::died` ; `tavern`
   ne porte que l'arithmétique, valable quel que soit l'appelant.

**Quatre pièges Java trouvés en prime, tous testés :**

- **la formule de délai ne commute pas** : `(6000 / niveau) * citoyens / plafond`,
  divisions entières de gauche à droite. À niveau 7, 7 citoyens, plafond 3 :
  Java répond **1 999**, un port « propre » répondrait 2 000 ;
- **le compte à rebours descend sous zéro** : `if (n > 0) n -= 500` laisse 200 →
  **-300**, et c'est cette valeur qui est sauvegardée (`:255`) ;
- **au-delà du niveau 3, le clamp demande une rareté que la table n'a pas** : à
  niveau 4 la borne est 12 et la table s'arrête à 9 → `NullPointerException` chez
  Java, `arrival::Refusal::TierAbsent` ici ;
- **la copie du record n'emporte ni le prix, ni le siège, ni l'id** :
  `deserializeNBT` ne relit pas `TAG_ID`, donc le citoyen garde l'id positif du
  compteur citoyen — sinon deux records auraient répondu à une clé négative. Elle
  emporte en revanche `chatoptions`, donc le citoyen fraîchement recruté hérite de
  son propre dialogue de recrutement (inerte, mais documenté).

## 5. Refus nommés (11 dans cette tranche, tous testés)

`visitors.tavern.refusal.*` : `no_tavern(level)`, `no_citizen_cap(cap)`,
`draw_out_of_range(draw)`.
`visitors.arrival.refusal.*` : `no_tavern(level)`, `tier_absent(rarity)`,
`count_roll_out_of_range(roll)`, `no_stack_size`.
`visitors.offer.refusal.*` : `no_space(max)`, `items_untaken(needed.held)`.
`visitors.enlist.refusal.*` : `draw_out_of_range(draw)`,
`citizen_id_not_positive(id)`.

Deux tests vérifient qu'aucun nom n'est en double dans le dossier **et** qu'aucun ne
réutilise un des cinq `visitors.refusal.*` déjà dépensés par
`crate::manager_07::visitors`.

**Pas de refus pour la permission manquante ni pour la place** : `manager_07` les a
déjà (`NoTownHall`, `MoveInDisabled`, `NoArrivalSpace`). Ce dossier ne les redemande
pas.

## 6. Ce qui reste dans `MANQUANT.md` (13 entrées)

Les trois plus coûteuses :

1. **La fenêtre de recrutement** (§1-2) — `WindowInteraction` est une fenêtre blockui
   sans équivalent ; la *décision* de chaque réponse est portée, l'écran et l'icône
   d'item ne le sont pas.
2. **Rattacher le dialogue** (§3) — `triggerInteraction` n'a pas de propriétaire :
   `manager_03::interaction` sait sauver un `Kind::Recruitment`, rien ne le crée.
   Un visiteur du port a donc un prix calculé que personne ne lui demande.
3. **La sauvegarde du module taverne** (§5) — `visitors` + `novisit`
   (`:243-273`) ne sont lus ni écrits : `manager_07::nbt` a les cinq lectures et il
   est privé ; le recopier serait la **troisième** copie de ces cinq fonctions.

Le reste : la statistique par bâtiment, la nutrition d'un item (aucune API — `items.rs`
n'a que `max_stack_size`), la musique de la taverne, le plafond d'habitants (déjà
`manager_04` / `ui_window_16`), le dialogue recopié, et deux branches de Java
volontairement non reproduites.

## 7. Écart assumé sur le volume

La consigne visait 500 à 800 lignes ; le dossier en fait **2 211** (dont ~55 % de
documentation citant les lignes Java, et ~45 % de tests). Le dépassement vient de
deux règles du dépôt, tenues jusqu'au bout : chaque règle porte
`fichier.java:ligne`, et chaque refus comme chaque nombre a son test (55). Couper
pour atteindre un budget de lignes aurait voulu dire retirer des sources ou des
tests démontrant un piège — les deux choses que ce dépôt demande explicitement.
Si l'arbitrage penche dans l'autre sens, les blocs de documentation par fichier sont
isolés en tête de module et se retirent sans toucher au code.

## 8. Ce qui est prouvé, et ce qui reste à surveiller

Prouvé par le run vert (§0) : la crate compile avec ce dossier et **les 55 tests
passent**. La commande, sous le verrou partagé (une seule compilation à la fois) :

```sh
flock -w 3600 /home/zaccou/.port-build.lock bash -lc \
  "cd /home/zaccou/opencode-server/workspace/port-minecolonies && \
   PATH=/home/zaccou/.cargo/bin:\$PATH cargo test -j 2 --lib visitors"
```

Les points où une fragilité de ma part se cacherait, s'il en reste une — ils sont
tous couverts par un test, donc une régression les fera rougir :

- `capacity_on(building::Kind::Tavern, ModuleKey::TavernVisitor | TavernLiving)` :
  je lis les deux capacités de `colony_buildings` au lieu de recopier 3×niveau et 4
  (`three_guests_per_level_and_four_beds_whatever_the_level`) ;
- `crate::events::CitizenAddedSource::Hired` utilisé comme constante
  (`enlist::EVENT_SOURCE`) plutôt que recopié
  (`the_statistics_keys_are_the_two_the_colony_counts`) ;
- `&everyone` (`fn(i32) -> bool`) passé en `&dyn Fn(i32) -> bool` à `Tavern::tick`
  — une dizaine de tests l'exercent ;
- les comparaisons flottantes de `stay` : **une seule** est à epsilon
  (`drain(60.0, 1.0, true)`), toutes les autres portent sur des valeurs exactes en
  binaire — c'est délibéré. Si l'une casse, la corriger **contre le Java**
  (`CitizenData.java:1168`), pas en assouplissant le test ;
- le seul chemin privé que j'avais pris (`citizens::needs`) est corrigé ; les cinq
  autres lectures inter-modules (`entity_ai::visitor`, `jobs::kinds`,
  `manager_06`, `data_listeners`, `colony_buildings`) sont toutes des ré-exports
  publics, vérifiés au run.

Aucun autre fichier n'a été modifié par moi : `git status` ne montre que
`src/visitors/`, et `src/lib.rs` (partagé) n'a pas été touché — le `pub mod
visitors;` de la ligne 134 était déjà là à mon arrivée.
