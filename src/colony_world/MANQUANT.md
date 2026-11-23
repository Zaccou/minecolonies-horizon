# `colony_world` — ce qui manque, et ce que je voulais faire

Chaque entrée : ce que le module voudrait faire, la ligne du SDK qui l'en empêche, et le
coût pour le port. Aucune de ces fonctions n'est écrite en code fictif.

## 1. `place_template` n'est pas joignable depuis un mod

**Voulu** : poser un bâtiment d'un coup, comme `StructurePlacer` le fait côté jeu, avec
les données de block entity, les entités du template, les mises à jour de voisins et le
maintien des chunks chargés.

**Réalité** : `place_template` existe dans le moteur
(`crates/horizon-world/src/level/bonemeal.rs:162`,
`horizon-client/src/game/administration/structure_blocks.rs:384`) mais **aucune méthode
hôte ni hook ne l'expose**. La zone `world_edit` du SDK déclare exactement six appels :
`edit_blocks`, `upgrade_block_entity_nbt`, `upgrade_entity_nbt`, `surface_heights`,
`read_columns`, `structure_template`
(`crates/horizon-mod-vocab/src/host/world_edit.rs`).

**Conséquence** : un mod lit le template avec `structure_template` et écrit chaque bloc
avec `edit_blocks`. Ce que cette recomposition perd :

| Perdu | Source | Conséquence |
| --- | --- | --- |
| les données des block entities | `game.rs:28` — « NBT is not supported » | un coffre pasté est vide ; d'où `Change::Keep` (`intent.rs`) et `Refusal::WouldDropContents` |
| les entités du template | `world_edit.rs:79-80` — « the template's entities are left out » | pas de porte-armure, pas d'item frame, pas d'animal dans un bâtiment |
| les mises à jour de voisins | `world_edit.rs:11` — « no neighbour is told » | un mur pasté ne se connecte pas ; `UPDATE_FLAG` (`engine.rs`) est porté mais non utilisable |
| les tickets de chunk | `Colony.java:543`, `:596` — Java garde les chunks de la colonie chargés **si** `forceLoadColony` (`:533`) et qu'un bâtiment le demande (`:592`) | un `edit_blocks` dans un chunk déchargé est **silencieusement ignoré** (`world_edit.rs:12`) ; d'où `Refusal::Unloaded` |

## 2. `edit_blocks` ne prend aucun flag

**Voulu** : choisir `Level.setBlock`'s flags, comme Java le fait avec `UPDATE_FLAG`
(`api/util/constant/Constants.java:32`, `0x03`).

**Réalité** : la signature est `edit_blocks(&self, dimension: &str, edit: &BlockEdit)`
(`world_edit.rs:16-17`) — pas de paramètre `flags`.

**Conséquence** : `engine::UPDATE_FLAG` est porté comme valeur documentée, jamais passée.
Toute écriture du pont se comporte comme `fill … strict`. Un appelant qui a besoin des
voisins doit le demander hors du pont.

## 3. Aucune chute n'est produite

**Voulu** : casser un bloc comme `Level.destroyBlock`, qui émet les drops dans
l'inventaire de la colonie.

**Réalité** : il n'y a pas d'équivalent `destroyBlock` dans le SDK ; `edit_blocks` écrit
un état, donc écrire `minecraft:air` détruit le bloc sans rien produire — c'est la branche
« sans drops » de Java (`AbstractBuilding.java:893`, `destroyBlock(pos, false)` ;
`PathingStuckHandler.java:506`), pas celle de la pose d'une hutte
(`AbstractBlockHut.java:235`, `destroyBlock(pos, true)`).

**Conséquence** : `Change::Break` dit exactement ce qu'il fait (« the block is gone, and
its drops are not produced », `intent.rs`). Un chantier qui démonte un bâtiment ne
récupère rien. À traiter quand un `ai_build` voudra rendre les matériaux.

## 4. Le résultat d'un lot n'est pas attribuable

**Voulu** : savoir quelles positions n'ont pas été écrites, pour ne pas marquer un
chantier comme fini.

**Réalité** : `edit_blocks` répond `Result<u64, String>` — **le nombre** de blocs changés,
pas lesquels (`world_edit.rs:17`). Le `Err(String)` est une raison globale, pas par run.

**Conséquence** : après un lot de `n` écritures, un `u64 < n` dit qu'il en manque mais pas
où. La reprise doit relire les colonnes (`read_columns`) pour retrouver les positions.

## 5. Lire une zone coûte cher et par colonnes

**Voulu** : lire le contenu d'un plot d'un coup, pour décider `Occupant` sur tout un
gabarit.

**Réalité** : `read_columns` limite à 1 048 576 blocs et tourne sur le tick du serveur
(`world_edit.rs:57-71`), et ne lit que des colonnes entières.

**Conséquence** : `guard::World` est une requête **par position** ; une lecture de plot
complète est à faire par l'appelant, en morceaux, pas par ce module.

## 6. Les claims d'un chunk ne sont pas sur le chunk

**Voulu** : lire et écrire les claims là où Java les met, la capability `LevelChunk`
(`chunk.getCapability(CLOSE_COLONY_CAP, …)`, `ChunkDataHelper.java:118`, `:190`, `:376`)
avec ses trois champs (`api/colony/IColonyTagCapability.java:112-125`) et ses trois
écritures (`:79-95` : `addBuildingClaim`, `removeBuildingClaim`, `setStaticColonyClaim`).

**Réalité** : le handle de chunk du SDK n'a nulle part où accrocher une donnée de mod —
`ChunkRef` ne porte que deux champs privés et deux getters, `pos()` et `level()`
(`crates/horizon-mod-vocab/src/world/types.rs:446-466`), et aucun NBT de chunk n'est exposé.

**Conséquence** : [`crate::manager::ClaimBook`] garde les mêmes trois champs et les
sauvegarde à côté des colonies (déjà traité et documenté par `manager` ; ce module ne fait
que passer par lui). Un monde ouvert par une version du port qui ne les sauvait pas
revient sans claims : un `Mark::ClaimGround` doit alors être rejoué.

## 7. Aucune permission n'est vérifiée ici

**Voulu** : que « poser un bloc » demande `Action.PLACE_HUTS` ou `Action.PLACE_BLOCKS`
comme Java le fait — `AbstractBlockHut.canPaste` refuse un poseur sans `PLACE_HUTS`
(`api/blocks/AbstractBlockHut.java:328-333`, `Action.java:12`), et le garde de colonie
choisit `PLACE_HUTS` pour une hutte et `PLACE_BLOCKS` pour le reste
(`core/colony/permissions/ColonyPermissionEventHandler.java:104`, `Action.java:20-21`).
Le constructeur de hutte, lui, demande `Action.MANAGE_HUTS`
(`core/placementhandlers/main/SurvivalHandler.java:105-109`, `Action.java:17`) — trois
actions différentes selon le chemin, et aucune n'est `ModifyBlocks`, qui n'existe pas dans
l'énumération.

**Réalité** : ce n'est pas une limite du SDK, c'est une décision de découpage : une
permission demande un joueur, et `Guard` n'en a pas.

**Conséquence** : c'est à l'appelant qui a un joueur de poser la question, par
`colony::Colony::may`. Ce module ne la duplique pas.

## 8. Un claim de bâtiment couvre une boîte de chunks ; le port en couvre un

**Voulu** : que `Mark::ClaimBuilding` fasse ce que `claimBuildingChunks` fait, c'est-à-dire
réclamer les `(2 * range + 1)²` chunks autour du bâtiment (`getClaimRadius(niveau)`,
`core/colony/buildings/AbstractBuilding.java:311`, `:429`, `:945`
→ `core/util/ChunkDataHelper.java:152-162` → la boucle `:241-262`) plus, quand le bâtiment
en donne, la boîte de ses coins (`:158-161`, `:279-310`).

**Réalité** : `crate::manager::Manager::claim_building` prend **une** position et réclame le
chunk qu'elle occupe. `Marks::plan` ne peut donc pas dépasser ce que le manager sait
écrire, et la boîte du rayon de claim manque.

**Conséquence** : la terre d'un bâtiment de rayon > 0 n'est pas toute à la colonie. Le
plafond `maxColonySize`, lui, est bien vérifié (`Proximity::may_claim`,
`ChunkDataHelper.java:248-255`) — sur le seul chunk réclamé. Étendre le claim demande
d'abord une méthode du manager qui prenne un rayon ; c'est un chantier de `manager`, pas
d'ici.

**Deuxième écart du même endroit** : Java **saute** le chunk trop loin et continue la
boucle (`:250-254`, un log en debug puis `continue`), donc le reste de la boîte est
réclamé ; le port refuse tout le lot avant la première écriture. C'est le prix de « aucune
écriture avant un refus », et `Marks::plan` le documente.

## 9. Waypoint, construction tape et `Keep` : le port est plus strict que Java

**Voulu** : ne refuser que ce que Java refuse. Sa règle est `DONT_TOUCH_PREDICATE`
(`core/entity/ai/workers/AbstractEntityAIStructure.java:118-129`) : `IBuilderUndestroyable`
— dont toute hutte, par `api/blocks/AbstractColonyBlock.java:54` —, `Blocks.BEDROCK`, et la
hutte du blueprint sur celle du monde. `skipClearing` (`:643-647`) et `skipRemoval`
(`:670-671`) en reprennent les deux premières branches.

**Réalité** : `crate::colony_world::guard::Protection` refuse en plus le **waypoint**
(`core/blocks/schematic/BlockWaypoint.java:11`) et la **construction tape**
(`core/blocks/decorative/BlockConstructionTape.java:38`) : deux blocs qui étendent le
`AbstractBlockMinecolonies` ordinaire et ne portent **pas** `IBuilderUndestroyable`. Java
laisse donc un bâtisseur écrire dessus ; leur seule mention est le balayage
`Colony.updateWayPoints` (`core/colony/Colony.java:1231-1259`), qui **oublie** un
enregistrement dont le bloc a disparu (`:1243-1251`) et n'empêche aucune écriture. Le
troisième morceau de la règle Java — « la hutte du blueprint sur celle du monde »
(`:127-128`) — n'est pas distinguable ici non plus, faute de blueprint : toute hutte est
refusée, y compris celle qu'un blueprint remplacerait légitimement.

**Conséquence** : une cellule occupée par un waypoint ou de la tape est refusée, là où Java
la remplacerait puis oublierait le waypoint. Deuxième effet du même endroit : le garde
tourne pour les quatre opérations, donc un `Change::Keep` sur une hutte, une bedrock ou un
waypoint est **refusé** — alors que « sauter la cellule » est exactement ce que Java fait
(`skipClearing`, `:643-647`). Un collage qui veut conserver les bâtiments en place doit
donc retirer ces cellules de son lot avant de le planifier.

## 10. Les tickets de chunk restent hors du module

**Voulu** : que `Colony.java:543` / `:596` aient un équivalent, pour garder allumés les
chunks d'une colonie.

**Réalité** : ce sont des `addRegionTicket` / `removeRegionTicket` sur le `ServerChunkCache`
(`:543`, `:596`), et le SDK n'expose aucun ticket de chunk — `world_edit` ne déclare que les
six méthodes listées en §1 (`crates/horizon-mod-vocab/src/host/world_edit.rs`).

**Conséquence** : rien pour ce module tant qu'aucun appelant n'écrit hors d'un chunk chargé —
le garde oppose `Refusal::Unloaded` avant la première écriture. Le manque réel est le
chargement, déjà noté en §1 à la ligne des tickets de chunk.
