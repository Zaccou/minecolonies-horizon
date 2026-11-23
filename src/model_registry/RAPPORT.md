# Registre des modèles clients — première tranche

Mission : le **registre** et le **chargeur** — les classes qui enregistrent un modèle
par type, résolvent un nom de modèle vers un fichier, et choisissent le modèle d'une
entité selon son état. Le dossier source fait 95 fichiers et 9 168 lignes ; **je n'en
porte pas les modèles**. Ce rapport dit exactement ce qui est couvert, ce qui ne
l'est pas, et ce que j'ai mesuré moi-même.

Fichiers écrits (`src/model_registry/`, 4 `.rs` + 2 `.md`) :

| Fichier | Lignes | Ce qu'il répond |
| --- | --- | --- |
| `mod.rs` | 233 | la doc de la tranche, les prémisses vérifiées, les tests de jointure |
| `registry.rs` | 655 | ce que le chargeur met, ce qu'une recherche retire, et les refus nommés |
| `choice.rs` | 410 | lequel des deux modèles et quelle branche de texture, depuis l'état de l'entité |
| `texture.rs` | 813 | le dossier des icônes, le cache de reconstruction, les 4 suffixes, les 8 styles livrés |
| `MANQUANT.md` | — | 4 trous (dont 2 demandes d'API) et 1 renvoi, avec ce que j'aurais écrit |

Total : **2 111 lignes**, dont **1 132 avant les modules de test** (la fourchette
demandée) et 979 de tests ; **57 tests**, aucun ne demande un jeu, un wasm ou une
ressource préparée.

---

## 1. Ce que la tranche couvre

**Le registre** (`registry.rs`). `ModelTypeRegistry` (30 lignes) est un
`ConcurrentHashMap` avec deux méthodes ; `ModModelTypeInitializer` (148 lignes) est
**42** couples `new SimpleModelType` + `register`. Le port les réunit en un
`Registry` chargé depuis la table déjà présente dans `src/render/models.rs` — **pas
une deuxième table** : `MODEL_TYPES` est la seule source des 42 lignes, et un test
vérifie que le nombre de lignes chargées est celui de la table.

Trois choses que Java ne dit pas et que le port dit :

- `register` est un `put` **silencieux** (`:20-23`) : il écrase. Le port rend un
  `Registration::{Added, Replaced { previous }}` et un `Report` qui compte les
  remplacements. Sur les 42 lignes du mod, il y en a **0**.
- `getModelType` rend `null` (`:25-29`), et **deux appelants ne le testent pas** :
  `RenderBipedCitizen:83` et `WindowColonyMap:611` (le second avec un cast
  `(ISimpleModelType)` par-dessus, donc un `null` = `ClassCastException` dans la
  carte de colonie). Le port rend `Result<_, Refusal>`.
- Le registre **n'existe pas sur un serveur dédié** :
  `CommonMinecoloniesAPIImpl.getModelTypeRegistry()` rend `null` (`:165-168`), et
  c'est l'impl que `MineColonies.java:172` installe hors client. `for_side(Server)`
  rend `Refusal::ServerSide` au lieu de laisser un `null` voyager.

**Le choix** (`choice.rs`). `setupMainModelFrom` (`RenderBipedCitizen:80-98`) devient
`choose(&Registry, &Look)` : le modèle, la couche à cuire, la branche de texture et
les trois poses. `Look` est une **entrée** de dix valeurs, sans accès à l'entité
(voir `MANQUANT.md` §2).

**Les textures** (`texture.rs`). Le chemin du corps
(`textures/entity/citizen/<style>/<nom><sexe><n><suffixe>.png` + le repli
`default/`) est déjà construit par `render::models::ModelType::texture` : le port
**l'appelle**, il ne le réécrit pas. Ce qui est neuf ici : le **troisième** dossier,
celui des icônes (`textures/entity_icon/citizen/…`, `ISimpleModelType:96`) qui n'a
**aucun repli** ; le cache de `AbstractEntityCitizen:241-292` ; les 4 suffixes ;
l'inventaire des 8 styles.

---

## 2. Les mesures

Toutes faites sur l'arbre, pas reprises d'une consigne.

| Mesure | Valeur | Comment |
| --- | --- | --- |
| lignes `register` / `new SimpleModelType` | **42** / **42** | `grep -c` sur `ModModelTypeInitializer.java` |
| constantes d'id dans `ModModelTypes` | **43**, dont **42** distinctes | deux valent `knight` (`:20`, `:48`) |
| appels `bakeLayer` | **83** | `grep -o` : 41 lignes × 2 + 1 (le `custom` mâle, `ModelLayers.PLAYER`) |
| couches du mod | **94** dans `ClientRegistryHandler.java:56-155`, dont **82** citoyennes | extraction des 94 `new ModelLayerLocation` |
| moitiés `(location, couche)` identiques | **94 sur 94** | comparaison des deux chaînes |
| styles livrés | **8** | `ls textures/entity/citizen/` |
| PNG de corps | **3 446** | `find … -name '*.png'` |
| fichiers d'un style complet | **424** | calculé depuis la table (41 lignes × 2 sexes × 4 suffixes × numTextures) |
| manquants | **48** dans 4 styles | comparaison `ls` × règle, modèle par modèle |
| orphelins | **102** | fichiers qu'aucun type de modèle ne peut demander |
| icônes de citoyen (datagen) | **3 446**, mêmes comptes par style | `ls` par dossier |

Détail par style (constante `STYLES`, testée sur trois invariants) :

| style | fichiers | manquants | orphelins |
| --- | --- | --- | --- |
| `default`, `eastasian`, `modern` | 440 | 0 | 16 |
| `hellenic` | 432 | 8 | 16 |
| `medieval`, `nordic` | 424 | 8 | 8 |
| `nether` | 430 | 0 | 6 |
| `undead` | 416 | 24 | 16 |

---

## 3. Trois prémisses de la mission, vérifiées contre la source

1. **« les classes qui enregistrent un modèle par type » — vrai, mais le chargement
   n'est pas une étape.** `ModModelTypeInitializer.init` est appelé depuis le
   **constructeur du renderer** (`RenderBipedCitizen:43`), pas depuis un événement de
   setup client : le registre est rempli quand les renderers du client sont construits,
   et rien ne le vide ensuite. Personne ne le consulte plus tôt dans l'arbre (les deux
   seuls lecteurs sont le renderer et `setTexture`, qui sort immédiatement côté
   serveur), donc ce placement ne casse rien — il rend juste la dépendance invisible
   dans `init`.
2. **« résolvent un nom de modèle vers un fichier » — vers un PNG, pas vers un
   fichier de modèle.** Le mod livre `models/block/` (90) et `models/item/` (170) et
   **aucun `models/entity/`** : ses 94 modèles sont des classes Java construites
   depuis des `LayerDefinition`, que Horizon enregistre comme définitions de couche et
   cuit (`hooks/register_layer_definitions.rs:1-30`). Un nom résout donc vers une
   **texture** (avec un second candidat) **et** vers un **id de couche** à cuire.
3. **« choisissent le modèle selon son état (âge, profession, tenue) » — seul le
   troisième atteint le renderer, et ce n'est pas un modèle.** L'âge et la profession
   sont décidés un cran plus tôt, par `CitizenJobHandler.setModelDependingOnJob`
   (`:48-90`) — **déjà porté** dans `src/citizen_handlers/job.rs`, que je n'ai pas
   dupliqué : `choice` reçoit l'id que ce module écrit. Au moment du dessin il ne
   reste qu'un ternaire : **femme ou homme** (`:83`). Et la « tenue » est le **dossier
   de texture** : le style de colonie (`Colony.java:334`, défaut `default`), écrit
   dans `DATA_STYLE` (`CitizenData.java:571`). Un colon médiéval et un colon moderne
   diffèrent d'un segment de chemin, pas d'un maillage.

---

## 4. Les bugs et les surprises mesurés (le cœur de ce que le port apporte)

1. **Le test de `null` de `RenderBipedCitizen:84-88` ne fait rien** : il réaffecte la
   même expression. Le `null` qu'il visait — le modèle féminin de `custom`
   (`ModModelTypeInitializer.java:26`) — lève donc à `:95`, **sauf** quand `:92` l'a
   déjà remplacé par la peau perso. Conséquence exacte, portée telle quelle : une
   femme dont l'id de modèle est `custom` **sans** peau perso casse ; **avec** une
   peau, elle est dessinée avec la couche joueur. Deux tests la fixent.
2. **`CitizenDataView.getCustomTexture()` rend `null`, toujours** (`:604`). Les deux
   branches « peau perso » du renderer (`:90`, `:139`) sont donc **inatteignables
   pour un citoyen** : la peau perso d'un citoyen est un **crâne joueur** dessiné par
   `CitizenArmorLayer:88-124` sur une tête que le modèle cache (`CitizenModel:45-49`),
   le corps gardant sa texture ordinaire. Elles ne sont atteignables que par un
   **visiteur** (`VisitorDataView:57-81`). C'est pour ça que `Look` porte un `Viewer`.
3. **Le cache de texture se reconstruit à chaque frame en Halloween.** La garde
   teste `!path.contains(DATA_STYLE)` (`:277`), mais sous Halloween le style est forcé
   à `nether` (`:66-70`) alors que `DATA_STYLE` dit `default` : le chemin ne contient
   jamais `default`, donc la garde est vraie à **chaque** appel, pour le reste de la
   session. Reproduit, et nommé.
4. **`medieval` et `nordic` livrent le courrier sous `deliveryman*`**, le nom de
   **couche**, alors que le résolveur demande `courier*`, le nom de **modèle**. Les
   huit fichiers existent et ne servent à rien ; le rendu retombe silencieusement sur
   `default/`. C'est le seul trou qu'un joueur voit comme un décalage de style.
5. **`nether` écrit `chickenherder1_b.png`** — le nom du **métier**, cette fois, et
   non du modèle (`chickenfarmer`) — et **`beekeepermale2_a.png`** pour un modèle qui
   n'a **qu'une** texture. Trois noms différents pour une seule famille de fichiers
   (modèle, couche, métier), et trois familles mortes dans le dossier Halloween.
6. **`archeologist` et `netherexplorer` n'existent pas comme types de modèle** : 8
   PNG chacun dans **5** des 8 styles (80 fichiers), 0 ligne dans
   `ModModelTypeInitializer`. Un `minecolonies:archeologist` est le refus `Unknown`
   que le test prend en exemple.
7. **`ModModelTypes.KNIGHT` (`:92`) n'est jamais assigné** : l'initialiseur écrit
   `KNIGHT_GUARD` (`:62`) avec `KNIGHT_ID`. Le champ reste `null` pour toujours —
   personne ne le lit, donc c'est mort, pas cassé.
8. **`hellenic`, `undead`** : le `netherworker` manque dans les deux (8 fichiers), et
   `undead` est le plus incomplet (24 : aristocrat femme 1_a/1_b/2_d/2_w/3_* et homme
   2_*/3_*, plus le netherworker).

---

## 5. Ce que le code fait à la place de Java

| Java | Le port | Pourquoi |
| --- | --- | --- |
| `put` silencieux | `Registration::Replaced { previous }` + `Report` | un écrasement d'id est exactement ce qu'une carte silencieuse cache |
| `getModelType` → `null` | `Result<_, Refusal>` à 7 variants, dont une enveloppe de `render::models::Refusal` | `null` casse deux appelants sur trois |
| `new ResourceLocation(text)` sur de la donnée synchronisée | `Identifier::parse` + refus `Malformed` / `MissingPath` / `ForeignNamespace` | un id nu est `minecraft:settler`, pas `minecolonies:settler` : le refus dit lequel des deux on a écrit |
| le cast `(ISimpleModelType)` de la carte de colonie | `icon()` rend un `String` ou un refus | ce cast sur un `null` est une `ClassCastException` dans une GUI |
| `ModelLayerLocation` (paire) | `layer_id()` = `location#couche` | c'est la chaîne que `ClientHost::bake_layer` prend |
| deviner si un style existe en interrogeant le gestionnaire de ressources | `STYLES`, 8 lignes mesurées, + faux si inconnu | un mod wasm n'a pas le gestionnaire ; **et `style_shipped` ne promet rien sur un fichier donné** (4 styles sur 8 sont incomplets) |

---

## 6. Ce que je n'ai pas pu vérifier

1. **Aucune compilation de ma part.** La consigne de la mission est explicite (« tu ne
   lances AUCUNE compilation, l'orchestrateur compile ») ; `AGENTS.md` du dépôt dit
   l'inverse (`port-check`). J'ai suivi la consigne la plus récente et la plus
   spécifique, comme le rapport précédent l'a fait. Le conteneur n'a de toute façon ni
   `cargo` ni `rustc`. **Le vert reste donc à obtenir par l'orchestrateur.**
2. **Rien n'est visible en jeu**, et ce n'est pas un défaut de ce module : la couture
   est côté `lib.rs` (`register_layer_definitions`, `register_entity_renderers`) et
   côté données (`MANQUANT.md` §2 : une frame n'a pas accès à la donnée synchronisée).
3. **Les comptes de fichiers** sont ceux du 23/11/2026, sur
   `src/main/resources/assets/minecolonies/textures/entity/citizen/` et
   `src/datagen/generated/minecolonies/assets/minecolonies/textures/entity_icon/citizen/`.
   La table `STYLES` est une constante : si un style est ajouté ou complété, c'est à
   la main, et un test tombe si l'arithmétique ne boucle plus
   (`files + missing - orphan == 424`).

---

## 7. Ce que je n'ai pas touché

`lib.rs`, `Cargo.toml`, `data/`, `assets/`, `src/render/*`, `src/client_model/*`,
`src/citizen_handlers/*`, `src/entity/*` — aucun autre dossier. Le diff se limite à
`src/model_registry/`.

**Deux défauts chez le voisin, écrits ici et pas corrigés là-bas** :

- `src/render/models.rs:73-89` garde la moitié « location » d'un `ModelLayerLocation`
  et affirme que la moitié « couche » est la même chaîne ; c'est vrai, mais la chaîne
  à cuire est la **concaténation**, et elle n'est pas dans la table. `registry::layer_id`
  la recompose (exact pour les 94 déclarations mesurées) ; la vraie correction est
  dans `models.rs`.
- `src/render/models.rs` dit « 42 registrations » et « 46 jobs qui nomment un
  modèle » : c'est exact — `ModModelTypes` déclare 43 constantes d'id pour **42
  valeurs distinctes**, et les 42 servent. Rien à corriger, je le note pour que
  personne ne « corrige » 42 en 43.

---

## 8. Manques du SDK

Quatre entrées dans `MANQUANT.md`, dont **deux vraies demandes d'API** :

1. une peau personnalisée exige le service de session (`VisitorDataView:65-78`) :
   aucun `Host` ne prend un UUID et rend une texture ;
2. **une frame n'a pas accès à la donnée synchronisée** (`entity_renderers.rs:77`) :
   `EntityRenderState` n'a aucun champ libre, donc les neuf accesseurs de
   `AbstractEntityCitizen` doivent être portés par le mod lui-même jusqu'au dessin ;
3. `ModelType` ne porte pas la seconde moitié de `ModelLayerLocation` (défaut du
   voisin, pas du SDK) ;
4. les 82 `createBodyLayer()` sont la tranche suivante, pas un trou.

---

## 9. Comptes

| | |
| --- | --- |
| lignes écrites | 2 111 (1 132 hors tests) |
| tests | **57** — `registry` 15, `choice` 13, `texture` 23, `mod` 6 |
| refus nommés | 6 propres au registre + 1 enveloppe de `render::models::Refusal` |
| tables | 42 lignes de modèle (réutilisées), 8 styles, 5 trous mesurés, 4 suffixes |
| hooks ajoutés | aucun (`lib.rs` n'est pas à moi) |
