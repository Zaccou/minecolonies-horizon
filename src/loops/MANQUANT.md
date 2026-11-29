# Ce qui manque à la boucle `block_entities.tick`, et ce que le slot fait à la place

Le slot est `hut_tick.rs`. Il remet à chaque block entity du port son type, sa position et son
compound sauvé, et appelle `ported_minecolonies::tile_entities::tick` (`src/tile_entities/tick.rs`).
Ces trois lignes sont **mesurées** sur la copie du jeu de ce conteneur
(`/workspace/horizon`, HEAD `3540b64b6e` ; le build épinglé du manifeste, `db7638b30c`, n'est pas
dans ce clone, donc un numéro de ligne peut glisser de quelques unités).

Aucune de ces lignes n'est un « pas eu le temps » : chacune est une surface absente, avec la
signature qui la fermerait.

---

## 1. Le hasard du niveau n'atteint pas le slot

**Manque :** Java tire le pas de son tick de travail dans le hasard du niveau —
`world.getGameTime() % (world.random.nextInt(AVERAGE_TICKS * 2) + 1) == 0`
(`TileEntityBarrel.java:69`). Le curseur du slot ne donne pas ce hasard.

**Où je l'ai rencontré :** `src/tile_entities/tick.rs`, `barrel_tick` : le pas est un paramètre
`draw`, et le slot n'a rien à mettre dedans.

**Mesure :** `BlockEntityTick` n'a que `game`, `pos`, `kind`, `block_entity()`
(`crates/horizon-client/src/game/blocks/block_entity_ticks.rs:109-129`). Le hasard existe bien dans
le jeu (`Game::world.random: LevelRandom`, `crates/horizon-client-render/src/world.rs:88`) mais ses
tirages sont des **méthodes de trait** (`RandomSource::next_int_bound`,
`crates/horizon-core/src/random/owner.rs:50-74`) ; un helper de slot n'a pas de ligne `use`, donc il
ne peut pas les mettre en portée. `LevelRandom` ne déréférence que vers `LegacyRandom`, sans méthode
inhérente de tirage.

**Ce que le code fait à la place :** `DEFAULT_DRAW = AVERAGE_TICKS` (20). Java tire un pas entre 1
et 40, de moyenne 20 : la **durée** est la même — `TIMER_END / AVERAGE_TICKS` = 1 200 passages, soit
deux jours de jeu (`:50`, `:101`) — mais la cadence est régulière au lieu d'irrégulière. Ce n'est pas
la règle de Java, c'est sa moyenne, et c'est écrit là où le nombre est défini.

**Signature proposée :** sur le curseur, à côté de `game` :

```rust
impl BlockEntityTick<'_, '_> {
    /// Le hasard du niveau (`Level.random`), pour qu'un slot tire dans l'ordre de vanilla.
    pub(crate) fn random(&mut self) -> &mut horizon_core::random::LevelRandom;
}
```

Variante qui ne touche pas le curseur : un second paramètre au trait, `fn before(&mut self, tick:
&mut BlockEntityTick<'_, '_>, random: &mut dyn horizon_core::random::RandomSource) -> LoopFlow`.

---

## 2. La carte des claims n'est qu'un compound relu, et le slot n'a pas la dimension

**Manque :** `IColonyManager.getColonyByPosFromWorld(level, pos)`, que
`TileEntityColonyBuilding.tick` appelle quand le bloc ne connaît aucune colonie
(`TileEntityColonyBuilding.java:460-466`).

**Ce que le slot fait depuis T-0021 :** le magasin du port est le compound `colonyStore` que
`wire_founding` écrit sur la mairie (`src/wire_founding/mod.rs:103`) ; il porte les claims de
`manager::persist` (`src/manager/persist.rs:75-90`). `src/loops/hut_tick.rs` le lit, appelle
`wire_tick::hut::adopt_from_store`, et fusionne `colony` + `main` dans le compound de la hutte.
C'est la même question que Java, servie par l'index que le port possède déjà.

**Ce qui reste faux, et qu'il faut savoir :**

- le slot ne donne **pas la dimension** (`BlockEntityTick` n'a que `game`, `pos`, `kind`,
  `block_entity()`, `crates/horizon-client/src/game/blocks/block_entity_ticks.rs:109-129`) ;
  l'adoption cherche donc la position dans **tous** les claims du magasin. Deux dimensions qui
  claimeraient le même chunk donneraient la première en ordre de clé, pas celle de la hutte. La
  signature qui fermerait ça est `BlockEntityTick::level(&self) -> LevelRef` (ou un
  `dimension_id()`), sur le modèle de `host.levels()` ;
- un magasin n'est lu que s'il est **chargé** : une mairie hors des chunks chargés n'est pas vue,
  comme dans Java où le manager est en mémoire mais où le bloc, lui, n'est tické que chargé.

---

## 3. Le slot ne dit pas quel état écrire sur le bloc

**Manque :** `updateBlock` (`TileEntityBarrel.java:106`, `:288-291`) : la fin de fermentation remet
le bloc du tonneau sur un autre état (`variant: working` → `done`, propriété de contenu dans
`data/minecolonies/horizon/block/barrel_block.json`).

**Où je l'ai rencontré :** `Outcome::Wrote { resync_at }` : le port sait **où** (`[i32; 3]`), pas
**quoi**.

**Mesure :** le slot, lui, peut écrire un bloc : `Game::level_set` est appelé depuis le même module
(`crates/horizon-client/src/game/blocks/block_entity_ticks.rs:729-737`, dans `tick_furnace`), et
résoudre un état par propriété se fait avec le registre du pack
(`self.pack.assets.registry.resolve(&state)`, même fichier, `:730-736`). Ce qui manque n'est donc pas
le pouvoir d'écrire, c'est **la valeur** : le port ne la nomme pas.

**Signature proposée :** que l'issue porte la propriété à poser, et que le slot la résolve :

```rust
/// L'état que le bloc doit reprendre : une propriété et sa valeur, résolues par l'appelant
/// contre le registre (Java `updateBlock`).
pub enum Outcome {
    Wrote { resync: Option<Resync> },
    // …
}

pub struct Resync {
    pub at: [i32; 3],
    pub property: &'static str,   // "variant"
    pub value: &'static str,      // "done"
}
```

Tant que ce n'est pas fait, un tonneau qui finit sa fermentation garde son état `working` et
ressynchronise son compound seulement : la récolte est juste, l'apparence du bloc a un tick de
retard — et `resync_at` dit déjà où.

---

## 4. Ce que `cargo test` voit du slot, et ce qu'il ne voit pas

`hut_tick.rs` n'est pas un module du crate : `cargo test` ne compile pas son
`before`. Ce qui est sous test, c'est la **dérivation des faits** que le slot
appelle (`loops::facts_of`, `src/loops/tests.rs`) et l'ordre que
`wire_tick::hut::route` en tire : une hutte non résolue demande sa résolution,
une hutte à jour ne demande que l'invalidation de l'inventaire combiné. Le
reste — la copie du compound, la lecture du magasin et du record, la
réécriture et `container_changed` — n'a pas de test dans ce crate : il faut le
build natif et un monde chargé.

## Ce qui n'est pas ici, et pourquoi

- **Le type `minecolonies:barrel` n'est pas enregistré.** Ce n'est pas une surface d'API : c'est une
  déclaration de code, une ligne dans `Hooks::register` (`src/lib.rs:151-161` n'y met que la hutte).
  La ligne exacte est dans `HUT_TICK.md`, à la racine : elle est hors de ce que cet agent peut
  écrire. Sans elle, la règle du tonneau est testée mais aucun de ses blocs n'est visité.
- **Un helper de slot ne peut pas ouvrir de transaction** (`Host` est donné aux hooks, pas aux
  boucles) : le compound est écrit **en place**, ce qui est exactement ce que le jeu sauvegarde
  (`ModBlockEntity::nbt`), et `container_changed` marque le chunk.
