# Le tick branché sur le port : ce que le slot reçoit, ce que le port en fait

**En une phrase.** La chaîne était cassée **avant** le slot : aucun bloc du port ne déclarait que son
block entity ticke, donc le jeu n'en mettait aucun dans la liste que `block_entities.tick` parcourt —
le slot ne voyait que les block entities des autres mods. Deux déclarations manquaient ; l'une est
dans `src/hut.rs` et elle est faite, l'autre (le tonneau) est une ligne de `src/lib.rs` que je n'ai pas
le droit d'écrire et qui est donnée telle quelle au §7. Le slot, lui, ne compte plus : il remet à
chaque block entity du port son **type**, sa **position** et son **compound sauvé**, et réécrit ce
que la règle du port a changé.

Mesures faites avec `cargo check --all-targets` (zéro erreur, aucun avertissement dans mes fichiers),
`port-check` et deux contre-épreuves (§6).

---

## 1. Ce que le slot reçoit

| Question | Réponse | Preuve |
| --- | --- | --- |
| Champs du curseur | `game: &mut Game`, `pos: Pos`, `kind: TickedKind`, `mod_type: Option<u32>` (privé) | `crates/horizon-client/src/game/blocks/block_entity_ticks.rs:109-118` |
| La position | oui, `tick.pos` — un `(i32, i32, i32)` | `:113` |
| Le block entity lui-même | `tick.block_entity() -> Option<&mut BlockEntity>` | `:126-128` |
| Le genre | `TickedKind::Mod` pour **tout** block entity de mod | `:60-61`, `:85` |
| **Quel bloc c'est** | **non.** Le curseur ne donne jamais le `BlockState` ni l'identifiant du bloc. Un mod ne peut pas savoir sur quel bloc il se tient par la boucle |
| **Quel type c'est** | **oui**, sur l'entité : `ModBlockEntity::id()` rend `minecolonies:hut` | `.horizon/sdk/api/crates/horizon-mod-vocab/src/item/containers.rs:147-149` |
| Le compound | `entity.nbt` (`Compound = BTreeMap<JavaString, Tag>`), en lecture et en écriture | `containers.rs:29-33` (les champs), `:188-199` (`Deref`/`DerefMut`), et le type lui-même : `crates/horizon-core/src/nbt.rs:35` |
| `LoopFlow` | `Continue` / `Skip` / `Stop` | `block_entity_ticks.rs:214-234` (`BlockEntityTickSlot`), doc `docs/modding/src/concepts/native-route/3-loops.md:95-99` |
| `OwnBlockEntities` | existe pour trier les siens par type, mais rend un **booléen** ; `id()` rend le nom, donc je m'en sers et je ne l'utilise pas | `block_entity_ticks.rs:145-203` |

**Ce que le SDK ne contient pas.** `BlockEntityTick`, `LoopFlow` et `TickedKind` sont du **code de
jeu**, pas de l'API : `grep -rn "BlockEntityTick" .horizon/sdk/api/crates/` → **0 résultat**. Le
helper `src/loops/hut_tick.rs` est donc du texte compilé *dans le crate du jeu* par le build natif ;
`cargo test` (donc `port-check`) ne le compile pas. Conséquence assumée : la logique testable vit dans
le port (`src/tile_entities/tick.rs`), et le helper ne fait que trois choses —
`rule_for(id)`, `tick(...)`, `container_changed(pos)`.

---

## 2. Comment un mod déclare qu'un bloc a un block entity — et qu'il ticke

**Deux déclarations, pas une**, et c'est ce qui manquait.

1. **Le type** : `Hooks::register` → `registrar.block_entity_type(id).blocks(&[...]).build()` puis
   `registrar.block_entity_part(&kind, part)`
   (`docs/modding/src/concepts/parts/block-entity-types.md:1-10`). Le port en a **un** :
   `src/lib.rs:151-161`, `minecolonies:hut` sur `minecolonies:blockhutbuilder`.
2. **Le fait qu'il ticke** : `EntityBlock.getTicker` est exposé comme
   `BlockEntityPart::block_entity_ticks(&self, &dyn Host, &mut BlockEntityTicksEvent)`, avec
   `event.block` et `event.ticks` (`.horizon/sdk/api/crates/horizon-mod-vocab/src/hooks/block_entity_ticks.rs:4-17`,
   l'événement à `.horizon/sdk/api/crates/horizon-mod-vocab/generated/mod_api_generated.rs:9640-9644`,
   l'exemple d'une Part qui ticke à
   `.horizon/sdk/api/crates/horizon-mod-api/src/parts/block_entities.rs:192-207`). Le jeu pose la
   question **par nom de bloc** : `ticking_states` (`block_entity_ticks.rs:563-607`) appelle
   `native_ticks(name)` (`crates/horizon-client/src/game/native_hooks/shared.rs:2909-2913`), et un
   bloc qui ne répond pas `true` est `Ticking::No` → jamais visité.

**Mesure avant ce chantier : le port n'implémentait pas `block_entity_ticks` du tout.** La hutte
avait un type et un compound, mais le jeu ne la tickait pas : voilà pourquoi le slot ne recevait rien
du port et se contentait de compter les block entities des autres mods. C'est corrigé dans
`src/hut.rs` (§4).

**Le contenu ne peut pas le déclarer.** Le schéma d'un bloc de contenu n'a aucun champ de block
entity (`crates/horizon-mod-package/src/content.rs:437-497`), et **0 des 86 fichiers**
`data/minecolonies/horizon/block/*.json` ne porte une telle clé. Les clés de type de
`crates/horizon-mod-vocab/src/content/registry_keys.rs:477-506` ne font que **résoudre** un type
demandé, jamais le déclarer. La déclaration est donc **de code**, et rien d'autre.

---

## 3. Lire et réécrire le compound, et ce que le jeu attend en retour

- Lire/écrire : `tick.block_entity()` → `Some(BlockEntity::Mod(entity))` → `entity.id()` (type) et
  `&mut entity.nbt` (le compound). Toute écriture passe par `DerefMut`, qui avance la `revision`
  (`containers.rs:194-199`) : l'écriture est donc une opération *datée*, ce que le client utilise
  pour savoir si ce qu'il garde est encore juste.
- **Ce que le jeu attend en retour : rien, sinon un `LoopFlow`.** Après un `Continue`, la boucle
  revérifie que l'entité visitée est toujours vivante et du même genre/type
  (`block_entity_ticks.rs:421-433`) — je ne remplace ni ne supprime rien, donc elle continue — puis
  elle ticke le block entity de mod par son propre chemin (`:459` → `tick_mod_block_entity`,
  `crates/horizon-client/src/game/native_hooks/block_entity_on_load.rs:20-29` →
  `native_hooks/block_entity_tick.rs:16-45`), qui appelle le hook `block_entity_tick` et réécrit ce
  qu'il rend. **La règle du port ne passe pas par ce hook** : elle écrit en place dans `nbt`, que le
  jeu sauvegarde avec le chunk (`crates/horizon-client/src/save/block_entity_encode.rs:10`).
- Marquer le bloc modifié : `tick.game.container_changed(pos)`, le `BlockEntity.setChanged` du jeu
  (`crates/horizon-client/src/game/blocks/machines/mod.rs:874` : chunk resauvegardé, comparateurs
  relus). Appelé **seulement** quand le port a écrit.

---

## 4. Ce qui est câblé

| Fichier | Ce qu'il fait |
| --- | --- |
| `src/hut.rs` | **La déclaration qui manquait** : `fn block_entity_ticks` sur la Part de la hutte (`event.block == BLOCK_ID` → `event.ticks = true`, jamais effacé). Sans elle le port n'est jamais visité. |
| `src/tile_entities/tick.rs` (nouveau) | `rule_for(type_id) -> Option<Rule>` (deux types : `minecolonies:hut`, `minecolonies:barrel`), `tick(rule, at, saved, game_time, draw) -> Outcome`, et la règle du tonneau : lire `items`/`timer`/`done`, avancer le compteur sur un tick de travail, **réécrire les trois clés** — `write_back` ne réinsère que ce qui change, donc les autres clés du document survivent. |
| `src/loops/hut_tick.rs` (réécrit) | Le dispatch : genre `Mod` → `rule_for(entity.id())` → `tick(...)` avec `pos`, `game_time` du niveau et le compound de l'entité → `container_changed(pos)` si et seulement si le port a écrit. Le compteur de chaîne `hut::note_mod_tick` ne compte plus les block entities des autres mods : il compte les ticks que le port a **reçus pour ses types**. |
| `src/tile_entities/mod.rs` | `pub mod tick;` et le paragraphe de doc qui disait « le slot ne transmet qu'un compteur » — faux maintenant. |
| `src/tile_entities/MANQUANT.md` | §1 et §2 (routage du tick, hook `block_entity_tick` non souscrit) étaient périmés : remplacés par les surfaces qui manquent encore. |
| `src/loops/MANQUANT.md` (nouveau) | Les trois surfaces mesurées qui manquent à la boucle, avec signatures proposées. |

**Règles de tick, et d'où elles viennent.** Tonneau : `TileEntityBarrel.java:65-108`
(`tick` → `updateTick` → `doBarrelCompostTick`) — c'est le tour complet, compound en entrée et en
sortie. Hutte : `TileEntityColonyBuilding.java:449-525` — le port **décide** ses travaux avec
`BuildingEntity::steps` (`src/tile_entities/building.rs:231-247`), qui existait déjà, et rend
`Outcome::NeedsWorld { kind, step }` : aucun des quatre travaux n'est faisable dans le slot
aujourd'hui (carte des claims, panneaux, schéma asynchrone). Aucune valeur n'est inventée dans le
compound pour faire bonne mesure.

---

## 5. Le test, et sa contre-épreuve

**Cinq tests** dans `src/tile_entities/tick.rs`, **un** dans `src/hut.rs` :

| Test | Ce qu'il prouve |
| --- | --- |
| `le_tick_du_tonneau_lit_et_reecrit_le_compound` | tick 19 → `Idle` ; tick 20 → `Wrote` ; le **compound** porte `timer = 1`, et la clé étrangère `style` survit |
| `le_tick_du_tonneau_mene_la_fermentation_au_bout` | 1 200 passages → `items = 0`, `timer = 0`, `done = true` **dans le compound**, et `resync_at == Some(pos)` au dernier passage seulement (la position fait l'aller-retour) |
| `un_tonneau_pas_plein_ne_reecrit_rien_au_tick` | un tonneau à 63 ne touche pas son compound : pas d'écriture identique |
| `la_table_des_regles_du_tick_est_celle_des_types_enregistres` | `hut`/`barrel` reconnus ; les treize autres identifiants de `Kind` n'ont pas de règle (sauf `minecolonies:barrel`, qui **est** l'identifiant Java du tonneau) |
| `le_tick_de_la_hutte_decide_et_refuse_nommement` | hutte posée → `NeedsWorld { Kind::Building, Step::AdoptColony }` ; hutte liée à 20 → `RefreshSigns`, à 19 → `Idle` ; le compound ne bouge pas |
| `the_hut_declares_its_block_entity_as_ticking` (`src/hut.rs`) | la déclaration : `blockhutbuilder` → `true`, un autre identifiant → inchangé, un `true` déjà posé n'est jamais effacé |

**Résultats (exécutés)**

```
port-check hut                 → VERT, 302 passed; 0 failed
port-check loops               → VERT, 1 passed (le filtre « loops » ne nomme aucun test de ce
                                 chantier : le helper n'est pas compilé par cargo test)
cargo test tile_entities::tick → ok. 5 passed; 0 failed
cargo check --all-targets      → Finished, zéro erreur, aucun avertissement dans mes fichiers
cargo test (suite entière)     → 5692 passed, 3 failed, 1 ignored — les trois rouges sont dans
                                 `src/wire_founding/` (module d'un autre agent, en cours d'écriture) :
                                 aucun ne cite `hut`, `tile_entities/tick` ni `loops`.
```

**Contre-épreuve A — le dispatch retiré.** Remplacé `Rule::Barrel => barrel_tick(...)` par
`=> { Outcome::Idle }` dans `src/tile_entities/tick.rs`, relancé :

```
test ...le_tick_du_tonneau_lit_et_reecrit_le_compound ... FAILED
  left: Idle            right: Wrote { resync_at: None }
test ...le_tick_du_tonneau_mene_la_fermentation_au_bout ... FAILED
  left: 0               right: 1200
test result: FAILED. 3 passed; 2 failed
```

| `src/tile_entities/tick.rs` | sha256 |
| --- | --- |
| avant | `2f1e0e325cb5f109a4717579d7b165eb36741e5aecbe979f3b67ed635d35f784` |
| dispatch retiré | `6dc85b569eb3c778aefe710863d2ea8650e722869334522cad46befde9a502c7` |
| après restauration | `2f1e0e325cb5f109a4717579d7b165eb36741e5aecbe979f3b67ed635d35f784` (identique) |

**Contre-épreuve B — la déclaration retirée** (`event.ticks = true` → rien, dans `src/hut.rs`) :
`the_hut_declares_its_block_entity_as_ticking` **FAILED** (`panicked at src/hut.rs:351`), puis
restauré.

| `src/hut.rs` | sha256 |
| --- | --- |
| avant | `459f1fa681f3f8b3bab56b35e1eba7aaa13492c2f0c8fe8ece1c2a5d74dd6c88` |
| déclaration retirée | `307bae35aa1bce80ccc992cf88c480db24d1b6231d626ae339600fb21c17d287` |
| après restauration | `459f1fa681f3f8b3bab56b35e1eba7aaa13492c2f0c8fe8ece1c2a5d74dd6c88` (identique) |

---

## 6. Ce qui reste impossible avec l'API d'aujourd'hui

1. **Le tonneau n'a pas de type enregistré**, donc aucun de ses blocs ne porte de block entity : la
   règle est testée mais jamais visitée. Ce n'est pas une surface d'API manquante, c'est une
   déclaration de code hors de mon périmètre — la ligne exacte est au §7.
2. **Le hasard du niveau n'atteint pas le slot.** Java tire le pas de son tick de travail dans
   `world.random` (`TileEntityBarrel.java:69`) ; le curseur ne le donne pas, et un helper sans lignes
   `use` ne peut pas mettre le trait `RandomSource` en portée (`crates/horizon-core/src/random/owner.rs:50-74`).
   Le port prend la moyenne (`DEFAULT_DRAW = 20`) : même durée — deux jours de jeu — cadence régulière
   au lieu d'irrégulière. Signature proposée dans `src/loops/MANQUANT.md` §1.
3. **Le slot ne dit pas quel état écrire sur le bloc.** `updateBlock` (`TileEntityBarrel.java:106`,
   `:288-291`) demande de passer `variant` de `working` à `done` ; le port rend la **position**
   (`Wrote::resync_at`), pas la propriété. Le pouvoir d'écrire existe pourtant dans le slot
   (`Game::level_set`, appelé depuis le même module à `block_entity_ticks.rs:729-737`). Proposition
   dans `src/loops/MANQUANT.md` §3.
4. **La hutte ne peut rien écrire.** Ses quatre travaux demandent des faits que la boucle ne donne
   pas : la carte des claims (`getColonyByPosFromWorld`, `TileEntityColonyBuilding.java:462`), les
   panneaux, un schéma chargé. Le port les **nomme** au lieu de les simuler. C'est aussi ce que
   `src/tile_entities/MANQUANT.md` §2 dit, avec la signature d'hôte proposée.
5. **`src/loops/hut_tick.rs` n'est pas compilé par `port-check`.** `cargo test` ne voit pas ce
   fichier : le build natif du lanceur le compile avec le crate du jeu. Ce qu'il emploie, pour que
   l'échec soit auditable s'il y en a un : `tick.kind`/`tick.pos`/`tick.game` (`:115`, `:113`, `:111`),
   `tick.block_entity()` (`:126`), `BlockEntity::Mod(entity)` + `entity.id()` + `&mut entity.nbt`,
   `tick.game.world.game_time` (`crates/horizon-client-render/src/world.rs:139`, `i64`),
   `tick.game.container_changed(pos)` (`game/blocks/machines/mod.rs:874`, `pub(super)` de
   `game::blocks`), et les quatre symboles publics du port (`rule_for`, `tick`, `DEFAULT_DRAW`,
   `Outcome`).
6. **Trouvé en chemin, pas à moi** : `cargo horizon-mod check` refuse le paquet sur
   `assets/minecolonies/models/item/decorationcontroller.json: unsupported executable file in a
   content mod`. **6 fichiers** de `assets/` et `data/` portent le bit exécutable (les deux blocs
   `decorationcontroller*` et `blockhutbarrackstower*`, datés d'aujourd'hui) : `chmod 644` sur ces
   six fichiers lève le refus. Rien à voir avec ce chantier, mais ça bloque la vérification du
   manifeste.

**Voisinage.** Un autre agent a écrit `src/wire_tick/` (l'aiguillage du tick par le hook
`block_entity_tick`, avec `wire_tick::hut::route`). Aucun double tick aujourd'hui : rien ne souscrit
`block_entity_tick` (le seul point de souscription serait la Part de `src/hut.rs`, et je ne l'ai pas
posé — le chemin demandé est la boucle). Les deux modules lisent la **même** table
`BuildingEntity::steps` ; le jour où le hook est souscrit, il faudra choisir un seul chemin.

---

## 7. Pour l'orchestrateur : la ligne de `src/lib.rs` (je ne peux pas l'écrire)

Dans `Hooks::register`, à la suite de la hutte (`src/lib.rs:151-161`) :

```rust
// Le tonneau : son type, sur son bloc. Sans cette déclaration aucun block entity
// `minecolonies:barrel` n'existe, et la règle de src/tile_entities/tick.rs n'est jamais visitée.
let compost = registrar
    .block_entity_type(crate::tile_entities::barrel::TYPE_ID)
    .blocks(&["minecolonies:barrel_block"])
    .build();
let _ = compost;
```

- `minecolonies:barrel_block` est l'identifiant du fichier `data/minecolonies/horizon/block/barrel_block.json` :
  le nom de fichier fait l'identifiant, ce que la hutte prouve déjà (`blockhutbuilder.json` →
  `minecolonies:blockhutbuilder`, `src/hut.rs:26`). À revérifier au moment de l'appliquer.
- **Aucune Part n'est nécessaire** pour que la boucle voie l'entité : un type sans Part crée bien un
  `BlockEntity::Mod` au posé (`crates/horizon-client/src/game/blocks/block_entity_ticks.rs:1101-1108`,
  cas `own` du test `add_blocks_tests`). Mais **sans `block_entity_ticks`, le bloc ne tickera pas** :
  la déclaration de tick devra être portée par une Part du tonneau (`src/tile_entities/barrel.rs`,
  `event.block == "minecolonies:barrel_block"` → `event.ticks = true`), à écrire en même temps que
  la ligne ci-dessus.
- **Aucune entrée de manifeste** n'est nécessaire : la boucle `hut-tick` (`horizon-mod.toml:22-27`)
  existe déjà et son helper est celui que j'ai réécrit.

---

## 8. Fichiers touchés

```
src/hut.rs                      (la déclaration de tick + son test)
src/tile_entities/tick.rs       (nouveau : table des règles, tick, write_back, 5 tests)
src/tile_entities/mod.rs        (pub mod tick + doc corrigée)
src/tile_entities/barrel.rs     (inchangé : ajout puis retrait de BLOCK_ID, sha d'origine)
src/loops/hut_tick.rs           (le dispatch réel)
src/loops/MANQUANT.md           (nouveau)
src/tile_entities/MANQUANT.md   (§1 et §2 périmés remplacés)
HUT_TICK.md                     (ce rapport)
```

Rien dans `lib.rs`, `Cargo.toml`, `horizon-mod.toml`, `data/` ni `assets/`. Aucun `git add`, aucun
commit.
