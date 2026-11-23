# PREREQUIS — ce qui doit être vrai avant la première ligne

**Réponse courte.** Un `.hmod` de **contenu pur ne suffit pas** : il porte le bloc, pas la block entity,
et c'est la block entity qui garde les données et qui ouvre le menu. Il faut donc un mod **de code** —
mais **pas forcément natif** : un mod **wasm** déclare exactement les mêmes types et reçoit exactement
les mêmes hooks, sans SDK et sans launcher. La tranche se fait en wasm, et c'est aussi le choix qui la
rend exécutable sans reconstruire une instance.

---

## 1. Le bloc : contenu. La block entity : pas contenu. Les `fichier:ligne` qui tranchent

### 1.1 Ce que le contenu sait déclarer, et ce qu'il ne sait pas

| Fait | `fichier:ligne` |
|---|---|
| Un block entity type est « declared **in code** », avec ses blocs | `crates/horizon-mod-package/src/content.rs:758-763` |
| Le champ de `Content` est commenté sans ambiguïté : « Block entity types declared by **native code**, not content files. » | `crates/horizon-mod-package/src/content.rs:864-865` |
| La `struct Block` du contenu porte `template`, `properties`, `shapes`, `state_properties`, `item`, `block_item`, `components`, `connects_to`, `sign_text_color`… et **aucun** champ de block entity | `crates/horizon-mod-package/src/content.rs:438-497` |
| La liste des genres de contenu est **fermée** : `block/`, `item/`, `mob_effect/`, `creative_tab/`, `fluid/`, `entity_type/`, `menu/` — et le message d'erreur le dit mot pour mot | `crates/horizon-mod-package/src/content.rs:1178-1196` |
| Un type de block entity se déclare par le **`Registrar`**, à l'exécution : `block_entity_type(id).blocks(…).build()` puis `block_entity_part(&kind, part)` | `crates/horizon-mod-vocab/src/parts/block_entities.rs:141-157`, `crates/horizon-mod-vocab/src/block/block_entity_type.rs:124-156` |
| Le conteneur et son menu se déclarent aussi par le `Registrar` : `block_container(&block, ModContainer{…})` | `crates/horizon-mod-vocab/src/parts/default_capabilities.rs:32-47` |
| La doc de la carte : « Declare a block entity type and its valid blocks **during `Hooks::register`** » | `docs/modding/src/concepts/parts/block-entity-types.md:3-10` |

**Conséquence, sans détour.** Un `.hmod` de contenu peut poser un bloc qui ressemble à un hut, avec ses
quatre états `facing`, son butin, son son et son onglet créatif — c'est déjà fait dans ce dossier pour
`minecolonies:blockwaypoint` et `minecolonies:farmland`. Il **ne peut pas** :

- posséder le block entity (donc écrire et relire `style`, `mirror`, `blueprint`, `hired`) ;
- nommer un menu pour ce bloc ;
- recevoir `block_entity`, `block_entity_on_load`, `block_entity_tick`, `menu_button` — tous les hooks
  `scope = "block_entity"` sont servis par une **`BlockEntityPart`**, c'est-à-dire du code.

**Une seule échappatoire existe, et elle ne suffit pas.** Un bloc de contenu dont le **template** est un
bloc vanilla à block entity hérite du block entity de son template — c'est une promesse écrite et pinnée :

| Fait | `fichier:ligne` |
|---|---|
| « A mod block with no block entity type of its own (a type that declares the block wins) whose content `template` is a vanilla block with a block entity gets that block entity's class » | `crates/horizon-mod-vocab/behaviours/block_entity_templates.toml` |
| Le test qui le pinne | `crates/horizon-client/src/game/blocks/block_entity_ticks.rs::vanilla_template_membership_creates_ticks_and_saves` |

Donc un bloc de contenu sur template `minecraft:barrel` **a** une block entity qui ticke et qui sauve —
mais c'est la classe du baril, et rien ne peut y écrire vos clés ni y brancher votre menu. C'est du
décor, pas de la donnée.

### 1.2 Pourquoi c'est **wasm** et pas natif

| Fait | `fichier:ligne` |
|---|---|
| « Builds one mod block entity type during registration **on native and wasm**. » | `crates/horizon-mod-vocab/src/block/block_entity_type.rs:124` |
| Déclarer une statistique passe par le même `Registrar` « for native and wasm mods » | `docs/modding/src/how-to/native-mods.md:36-43` |
| « A mod written against `mod_api` builds either way from the same source » ; seuls la build, les hooks, les Parts, les dépendances et le manifeste sont identiques — **seul le build diffère** | `docs/modding/src/how-to/wasm-mods.md:3-6` |
| Un `.hmod` est « one mod: content, native code, or both » ; un mod wasm a `mod.wasm` en haut et **aucune** table `[native]` | `docs/modding/src/reference/manifest.md:28-34`, `docs/modding/src/how-to/wasm-mods.md:68` |
| Le jeu charge les mods wasm au démarrage (`horizon-mod-wasm`) et les exécute **« with no rebuild »** | `crates/horizon-client/src/game/modding/mods/mod.rs:4`, `docs/modding/src/reference/manifest.md:31-32` |
| Un mod **natif**, lui, est compilé et lié à l'instance : « Installed native mods not compiled into this executable get an explanatory row » | `crates/horizon-client/src/game/modding/mods/mod.rs:1394-1395` |
| Le natif exige un SDK épinglé et une confiance explicite : la première installation montre un avis de confiance, et le launcher ne construit du natif que si `--trust-native-code` est autorisé | `docs/modding/src/how-to/native-mods.md:3-10` |
| Le `[native]` du manifeste exige `game = "26.3"`, le commit Horizon **exact** (40 hex) et le commit `horizon-mixins` | `docs/modding/src/reference/manifest.md:49-54` |
| Une dépendance registre d'un mod natif exige un `Cargo.lock` à elle, produit par `horizon-launcher native-lock` | `docs/modding/src/how-to/native-mods/01-the-mods-crate.md:7-19` |
| Un mod qui n'utilise que le SDK du launcher **n'a pas besoin** de pins registre | `docs/modding/src/how-to/native-mods/01-the-mods-crate.md:27-28` |
| `cargo horizon-mod run` **refuse** un mod de code : « a code mod goes through the launcher » | `crates/cargo-horizon-mod/src/main.rs:482-486` |

**Ce que ça décide.** Le natif n'est obligatoire que pour `[[inject]]`, `[[native.mixin]]` et les
internes du jeu (`docs/modding/src/reference/manifest.md:56-71`). La tranche n'en a besoin d'aucun : elle
ne consomme que des hooks et des méthodes d'hôte. Le wasm évite le SDK épinglé, le launcher, la notice de
confiance et le `Cargo.lock`. **La tranche est un mod wasm.**

### 1.3 Le prix du wasm, et comment la conception le paie

| Fait | `fichier:ligne` |
|---|---|
| Une déclaration d'état de Part **sans codec** est refusée pour un mod chargé en wasm, « whatever the module says of itself » | `docs/modding/src/concepts/parts/block-entity-types.md:95-97` |
| Un mod wasm ne déclare pas son propre `#[global_allocator]` | `docs/modding/src/how-to/wasm-mods.md:86-88` |
| `cargo horizon-mod build --wasm` installe la toolchain épinglée via rustup la première fois (avec `rust-src`), et écrit `mod.wasm` + la section `[wasm]` | `docs/modding/src/how-to/wasm-mods.md:50-58` |

**Conséquence de conception, déjà intégrée :** la tranche **n'utilise aucune `BlockEntityPartState`** et
donc aucun codec. L'état du hut vit dans le **compound sauvegardé** du block entity, écrit par
`block_entity_merge_data` (`crates/horizon-mod-vocab/src/host/block_entities.rs:107-120`) et lu par
`block_entity_data` (`:54-58`). Ce n'est pas un pis-aller : le compound est ce qui part avec le chunk, il
n'a pas de plafond de 32 niveaux Wire, et il est déjà la voie documentée pour un état qui survit
(`docs/modding/src/concepts/parts/block-entity-types.md:101-106`).

`src/` ne tire donc **aucune** dépendance registre : le `Cargo.toml` du mod ne dépend que de
`horizon-mod-api`, comme la fixture du dépôt (`tools/fixtures/paper-trace-mod/Cargo.toml`).

### 1.4 Une conséquence sur le paquet existant, qu'il ne faut pas découvrir en route

Deux mods ne peuvent pas posséder le même namespace (`docs/modding/src/how-to/content-mods.md:826-828`).
Le dossier `port-minecolonies` est aujourd'hui le paquet `ported_minecolonies` de namespace `minecolonies`,
et c'est ce namespace qui garde les ids `minecolonies:*` et fait résoudre les 326 blueprints que le mod
embarque (`README.md` de ce dossier). Un **second** paquet de code prendrait un autre namespace et
casserait cela.

**Donc la tranche fait grossir le paquet existant** : `horizon-mod.toml` garde `id = "ported_minecolonies"`
et `namespaces = ["minecolonies"]`, et gagne une section `[wasm]` (écrite par le build). Le prix, assumé :
le paquet cesse d'être installable sur une installation qui refuse le code. C'est le seul moyen de garder
`minecolonies:` — et le brief demande un bloc de **hut**, dont l'id utile est `minecolonies:blockhut*`
(`TRI.md`, lignes 72-82).

---

## 2. Comment on teste la tranche sans lancer le jeu

### 2.1 Les tests unitaires du mod, sur la cible hôte

C'est le seul harnais qui existe aujourd'hui pour un mod, et il marche **pour un mod wasm aussi** : le
même source compile sur l'hôte, donc `cargo test` teste la logique sans wasm et sans jeu
(`docs/modding/src/how-to/wasm-mods.md:3-6`).

| Outil | Ce qu'il donne | `fichier:ligne` |
|---|---|---|
| `mod_api::testing::with_mods(mods, f)` | installe une liste de mods sur le thread pour la durée d'une fermeture ; les tables précédentes sont restaurées même sur panique | `crates/horizon-mod-api/src/testing.rs:6-12`, `crates/horizon-mod-vocab/src/testing.rs:65-69` |
| `testing::FakeHost` | un hôte serveur **et** client bâti sur des faux par service : `registries`, `players`, `level` (blocs, block entities avec leurs slots d'items, réservoirs, énergie, entités), `commands`, `messages`, et `journal` | `docs/modding/src/concepts/testing.md:3-13` |
| `dispatch_<hook>(&mut host, args…)` | construit l'événement exactement comme le jeu, pour n'importe lequel des hooks — les fonctions sont **générées** (`dispatch_block_entity`, `dispatch_right_click_block`, `dispatch_run_mod_command`, `dispatch_entity_join_level`) | `crates/horizon-mod-api-gen/src/dispatch.rs:113-133` ; usage réel : `crates/horizon-mod-api/src/parts/registration_value_tests.rs:904-928` |
| une méthode d'hôte non modélisée **panique avec son nom** | un appel inattendu échoue fort au lieu de mentir | `docs/modding/src/concepts/testing.md:57` |
| `testing::FakeJournal` | le même journal de transaction sur votre propre état | `docs/modding/src/concepts/testing.md:59` |

**Ce que ces tests couvrent, précisément :**

1. `dispatch_block_entity` → le compound initial porte les cinq clés attendues.
2. `dispatch_right_click_block` côté serveur, main vide, sur le bloc du hut → `was_canceled == true`,
   `cancellation_result == Success`, et `player_open_menu` a été appelé. Côté **client**, le même
   dispatch ne doit **rien** ouvrir : c'est ce qui prouve qu'on ne double pas l'ouverture.
3. `dispatch_run_mod_command` avec `pos` sur un hut → le spawn a eu lieu (`host.level.entity(…)`
   contient un citoyen) et le compound du hut porte `hired`.
4. `dispatch_entity_join_level` sur un mob du **mauvais** genre → **aucun** appel d'hôte (le filtre par
   `kind` est la première chose à tester : `entity_join_level` tire pour **toutes** les entités qui
   rejoignent un niveau — items, orbes, mobs, bateaux, minecarts, projectiles, cadres —
   `crates/horizon-mod-vocab/src/hooks/entity_join_level.rs:27-30`, et un `!kind.starts_with("minecolonies:")`
   mal placé coûterait un `host.entity()` sur chaque item lâché).
5. Le refus : `dispatch_entity_join_level` sur notre citoyen quand le bloc n'existe pas → pas de panique.

**Ce que ces tests ne peuvent pas couvrir**, et qu'il faut écrire dans le test plutôt que d'espérer :
`FakeHost` ne modélise pas forcément `block_entity_merge_data`. Si la méthode manque, le test **panique
avec son nom** (`docs/modding/src/concepts/testing.md:57`) : c'est la réponse, et elle est immédiate. **À vérifier** au
premier test : `crates/horizon-mod-vocab/src/testing/level.rs` (395 lignes) expose `FakeBlockEntity` avec
ses `items` ; l'écriture du compound passe-t-elle par `merge_data` ?

### 2.2 Le paquet et la surface d'API

| Commande | Ce qu'elle vérifie | `fichier:ligne` |
|---|---|---|
| `cargo horizon-mod build` | produit `target/horizon-mod/ported_minecolonies.hmod` ; avec `--wasm`, écrit `mod.wasm` et la section `[wasm]` | `crates/cargo-horizon-mod/src/main.rs:95-102`, `docs/modding/src/how-to/wasm-mods.md:50-58` |
| `cargo horizon-mod check` (**sans argument**) | vérifie le **dossier** du mod contre la surface du build épinglé : c'est la porte qui prouve qu'on n'a utilisé que de l'API existante | `crates/cargo-horizon-mod/src/main.rs:104-106`, `crates/cargo-horizon-mod/src/sdk_cmds.rs:1-4` |
| `cargo horizon-mod check <fichier>.hmod` | relit un paquet déjà construit | `crates/cargo-horizon-mod/src/main.rs:108` |
| `cargo horizon-mod sdk diff <a> <b>` | la liste des changements de surface ; **doit être vide** pour cette tranche | `docs/modding/src/reference/sdk/02-surface.md:60-62` |

**Le prérequis réel de `check`** : il lit `surface.json` du build épinglé dans `.horizon/sdk/`, ou le
télécharge (`crates/cargo-horizon-mod/src/sdk_fetch.rs`, `crates/cargo-horizon-mod/src/sdk_cmds.rs:1-4`). Sur cette machine **sans
réseau**, seul un `.horizon/sdk/` déjà en cache le fera marcher. À faire une fois, ailleurs.

### 2.3 Ce qui ne se teste qu'en jeu

| À vérifier en jeu | Pourquoi ça ne se teste pas autrement |
|---|---|
| **Le déguisement tient** : le citoyen ne se met ni à trader, ni à se promener, ni à fuir, et il **obéit à `mob_move_to`**. | C'est le pari central (`/workspace/inventaire/TRANCHE_VERTICALE.md`, §2 « Étape 0 »). Aucun faux ne modélise un `GoalSelector` réel plus un `PathNavigation`. Les deux interrupteurs d'IA ne sont **pas** des substituts : `NoAI` fige le mob (`crates/horizon-mod-vocab/src/host/mobs.rs:402-407`) et la pause d'`aiStep` saute « its navigation » avec le reste (`:408-412`). Il ne reste que le retrait des goals, un par un (`:278-287`). |
| **Le clic droit atteint notre hook** sur le client du joueur *et* sur le serveur. | `right_click_block` tire « on the clicking client and on the server » (`crates/horizon-mod-vocab/src/hooks/right_click_block.rs:7-8`), mais le chemin du clic local ne se rejoue pas en test unitaire. |
| **L'écran du menu s'affiche** et ses 9 slots se cliquent. | La disposition d'un menu de mod n'est déclarable nulle part (`TRANCHE.md` §3 **M2**) : on voit ce que le moteur a décidé, ou rien. |
| **Le compound survit** à `/save-all`, fermeture, réouverture : `/data get block` montre les mêmes clés. | Le compound part avec le chunk ; un faux niveau ne fait pas d'aller-retour disque. |
| **Le citoyen est suivi en LAN** à distance et après un changement de dimension. | Le tracking suit le template (`crates/horizon-client/src/mobs/species.rs:6-18`), mais seul un vrai client le montre. |
| **Le coût par tick est nul.** | Il l'est *par construction* (aucun hook de tick), mais c'est une mesure à prendre quand le citoyen existera : `/workspace/RAPPORT_3271.md` donne la méthode (compteur + temps de tick serveur). |

### 2.4 Les harnais en jeu qui existent déjà, pour ce jour-là

| Harnais | Ce qu'il fait | Où |
|---|---|---|
| `horizon-ctl` | lance le jeu, exécute une commande, lit `state`, prend une `screenshot`, quitte | `docs/horizon-ctl-commands.md` (table des commandes, ex. `time TICKS` en `:125`) |
| `python3 tools/lan_e2e.py --check chest` | **deux vrais jeux sur LAN** : le chemin exact du menu d'un bloc côté hôte + invité | `/workspace/horizon-f/AGENTS.md`, §« Build and test fast » |
| `python3 tools/agent_control_e2e.py` | `horizon-ctl` / MCP de bout en bout | idem |
| `--game-tests` | active le contenu de test du jeu (`crates/horizon-client/src/game/runtime/launch_options.rs:248`) | idem |

`cargo horizon-mod run`, lui, **ne servira pas** : il refuse les mods de code (`crates/cargo-horizon-mod/src/main.rs:482-486`). Pour un
paquet wasm, le jeu le charge au démarrage (`crates/horizon-client/src/game/modding/mods/mod.rs:4`) et `--dev-mod PATH` est le
drapeau de développement — **à vérifier** qu'il accepte un paquet **de code** et pas seulement du contenu
(le champ est documenté « content mods always on », `crates/horizon-client/src/game/modding/mods/mod.rs:90`).

---

## 3. La liste de contrôle, avant d'écrire `src/lib.rs`

1. `horizon-f` donne toujours `block_entity_type(...).blocks(...).build()` à un `Registrar` en wasm —
   `crates/horizon-mod-vocab/src/block/block_entity_type.rs:124`. *(vérifié le 15/11/2026)*
2. `mod_api::testing::with_mods` + `dispatch_*` compilent sur l'hôte pour un mod visant wasm —
   `docs/modding/src/how-to/wasm-mods.md:3-6`. *(à confirmer par un premier `cargo test`, qui demande
   rustup + accès aux crates : **pas de réseau ici**)*
3. Une toolchain wasm est disponible (`cargo horizon-mod build --wasm`,
   `docs/modding/src/how-to/wasm-mods.md:50-58`) : **pas sur cette machine aujourd'hui** (ni rustup, ni
   cible wasm, ni réseau). Le premier build réel se fait donc ailleurs ; d'ici là, seuls les tests de
   l'étape 2 tournent sur place.
4. `git config user.email` = `102015756+Zaccou@users.noreply.github.com` — un email local ne crédite rien
   (mémoire serveur, entrée du 13/11/2026).
5. Le paquet reste `ported_minecolonies` / `minecolonies` (voir §1.4) : si quelqu'un propose un second
   paquet, il perd 326 blueprints.
