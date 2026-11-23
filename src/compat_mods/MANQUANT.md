# MANQUANT — les couches de compatibilité (`src/compat_mods`)

Ce que le SDK d'Horizon ne donne pas, question par question, avec le coût de chaque trou. Les
renvois `§n` sont ceux des doc-commentaires du module.

Aucune de ces entrées n'est un « à faire » : ce sont les **raisons** pour lesquelles 17 des 24
questions de `ROWS` (`src/compat_mods/mod.rs`) répondent `Err(..)` au lieu d'une valeur. Java n'a
pas ce problème parce que Java charge le mod et appelle ses classes ; un mod Horizon non.

---

## §1 — La liste des mods n'est lisible qu'au chargement de données

**Ce que je voulais faire.** `ModList.get().isLoaded("tconstruct")`, trois fois, au même endroit
que Java (`CompatibilityManager.java:819-834`).

**Ce qui existe.** `DataLoadContext::mods() -> LoadedMods`
(`crates/horizon-mod-vocab/src/world/phase.rs:734-740`), avec `LoadedMods::ids()` / `::get(id)`
(`:511-546`). Le hook `add_server_reload_listeners` y donne accès et documente qu'il ne donne que
ça : « only registry facts, settings and mod-list reads are available through this Host »
(`crates/horizon-mod-vocab/src/hooks/add_server_reload_listeners.rs:3-17`).

**Ce qui manque.** Aucun hook d'exécution ne lit la liste des mods : `Host` n'a pas de méthode
`mod_list` / `is_mod_loaded`. La liste est donc une information **de phase**, pas une information
d'exécution.

**Coût.** `Installation` (`mod.rs`) est une valeur `Copy` qu'il faut capturer au chargement et
transporter jusqu'aux hooks qui posent les questions — exactement comme
`Compatibility.java:166-170` transporte sa réponse dans des champs statiques. Un port qui
oublierait de la capturer compilerait quand même, avec `Installation::NONE` par défaut : c'est
pourquoi la valeur par défaut est celle d'une installation nue et non un `Option` muet.

---

## §2 — Aucun identifiant d'enregistrement pour une classe Java

**Ce que je voulais faire.** Détecter `BranchBlock`, `DynamicLeavesBlock`, `TrunkShellBlock`,
`Seed`, `SlimeDirtBlock`, `SlimeLeavesBlock`, `ModifiableItem` et le bloc/la tile-entity de
Chisels & Bits — les huit `instanceof` des quatre couches.

**Ce qui existe.** Un identifiant par **clé de registre** : `KeysHost::block_key_id(BlockKey) ->
String` (`host/keys.rs:104-107`), `item_key_id` (`:108-111`), `block_entity_type_key_id`
(`:126-128`), plus `block_in_tag` (`host/tags.rs:17-21`) et `Tags::is_in_tag`
(`world/tags.rs:34-42`).

**Ce qui manque.** Le **nom du registre** de chacune de ces classes. `instanceof BranchBlock` ne
dit pas `dynamictrees:oak_branch` : Dynamic Trees enregistre une branche **par famille**, et une
famille de data pack ou d'add-on vit dans son propre namespace. Idem `SlimeDirtBlock` (une classe,
plusieurs blocs), `Seed` (une classe, un item par espèce) et la tile-entity chiselled (aucun
identifiant conservé dans la source portée : `ChiselAndBitsCheck.java` n'importe même pas de classe
de ce mod).

**Coût.** Dix questions sur 24 restent des refus nommés, dont les deux seules qui bloquent une
livraison : `dynamictrees::is_dynamic_block` (8 sites d'appel) et `chisel::is_chiselled_block`.
Le jour où quelqu'un relève les identifiants dans les jars des quatre mods, ces fonctions
deviennent des tests d'appartenance — sans toucher au reste du module, parce que le refus est déjà
à la bonne place.

---

## §3 — L'objet du mod, que seul le mod sait construire

**Ce que je voulais faire.** `ToolStack.from(stack).getStats().get(ToolStats.ATTACK_DAMAGE)`
(`TinkersToolHelper.java:52`), `ToolStats.HARVEST_TIER.getLevel()` (`:68`),
`ToolDamageUtil.isBroken(stack)` (`:102`), `stack.canPerformAction(ToolActions.PICKAXE_DIG)`
(`:131`), `leaves.getFamily(...).getCommonSpecies()` (`DynamicTreeCompat.java:105`),
`seed.getSpecies().plantSapling(...)` (`:185`), `fam1 == fam2` (`:217`).

**Ce qui existe.** Pour les dégâts : `ItemResourcesHost::item_resource_attack_damage_bonus(stack,
attacker: LivingRef, target: EntityRef, base_damage: f32) -> Option<f32>`
(`host/items.rs:210-218`). Pour « bon outil pour les drops » :
`block_state_correct_tool_for_drops(state, stack)` (`host/block_states.rs:230-236`) et
`player_has_correct_tool_for_drops` (`host/players.rs:584`).

**Ce qui manque.** `canPerformAction(ToolActions.*)` n'a **aucun** équivalent
(`grep -rn "can_perform_action\|perform_action"` sur `.horizon/sdk/api/crates/` : rien), et
`item_resource_attack_damage_bonus` n'est pas `ToolStats.ATTACK_DAMAGE` : il demande un attaquant
et une cible, et il replie attributs, enchantements et effets du porteur. C'est la valeur
**résolue** d'un coup, pas la statistique de l'outil — donc pas la même question, et pas
reproductible dans une fonction pure.

**Coût.** `tinkers::{is_tool, attack_damage, tool_level, broken}` et
`dynamictrees::{leaf_drops, plant_sapling, same_family}` restent des refus. C'est mesuré : la
valeur neutre de `attack_damage` est `0.0` (`TinkersToolProxy.java:43`), donc un garde qui frappe
avec un outil Tinkers ne gagne **aucun** bonus dans le port — c'est déjà ce que fait Java 1.20.1
depuis que ses corps sont commentés.

---

## §4 — Pas d'acteur : le `FakePlayer` du bûcheron

**Ce que je voulais faire.** `new FakePlayer(level, new GameProfile(UUID.randomUUID(),
"minecolonies_LumberjackFake"))` puis
`block.onDestroyedByPlayer(state, world, pos, fake, true, fluidState)`
(`DynamicTreeCompat.java:153-168`).

**Ce qui existe.** `LevelsServerHost::level_destroy_block(level, pos, drop: bool, tool:
Option<&ItemStack>, collect: bool)` (`host/levels.rs:995-1002`) : la position, le drapeau de drop
et l'outil y sont.

**Ce qui manque.** L'acteur. `level_destroy_block` ne prend aucun joueur : pas de statistique de
joueur, pas de `PlayerEvent.BreakSpeed`/`HarvestCheck`, pas de règle propre à un bloc qui lit
`getPlayer()`.

**Coût.** `dynamictrees::break_action` refuse et rend à la place `BreakRequest` (position, position
de l'ouvrier, outil, `drop = true`) : le câblage peut détruire la branche avec
`level_destroy_block` et perdre ce que seul un joueur apporte. Java le perd aussi quand
`world.getServer()` est nul — il journalise une erreur et abandonne (`:142-146`), ce que le port
reproduit en refus plutôt qu'en `log`.

---

## §5 — Aucun « mod créateur » pour un bloc, et le namespace n'est pas une détection

**Ce que je voulais faire.** Répondre `false` sans risque à « ce bloc est-il une branche ? » en
lisant le namespace de l'identifiant : `minecraft:oak_log` n'est pas une branche, point.

**Ce qui existe.** Le namespace est lisible pour un **item** via
`item_resource_creator_mod_id(stack) -> Option<String>` (`host/items.rs:183-185`), et l'identifiant
complet d'un bloc via `block_key_id`.

**Ce qui manque.** Un `block_creator_mod` (le mod qui a enregistré le bloc), et surtout une raison
de croire qu'un namespace suffit : les trois couches à blocs enregistrent leur contenu **par
famille**, donc une branche de data pack porte le namespace du pack. Un filtre `dynamictrees:` dans
l'identifiant manquerait tous les add-ons et répondrait `false` là où Java répond `true` par
`instanceof`.

**Coût.** C'est pourquoi `dynamictrees::{is_dynamic_block, is_dynamic_leaf, is_trunk_shell}`
refusent au lieu de filtrer : un filtre non sûr est pire qu'un refus nommé, parce qu'il se lit
comme une réponse.

---

## §6 — Pas de test pur du type de dégât

**Ce que je voulais faire.** `damageSource.typeHolder().is(Compatibility.getDynamicTreeDamage())`
(`EntityCitizen.java:1294`) : une égalité de `ResourceKey<DamageType>`, rien d'autre.

**Ce qui existe.** `entity_invulnerable_to_damage(entity, damage_type: &str) -> Option<bool>`
(`host/entities.rs:214-221`) — et la source du dégât y est bien une chaîne d'identifiant.

**Ce qui manque.** La pureté du test : cette méthode replie la décision propre de l'entité
(immunité au feu, drapeau `Invulnerable`, entité morte), donc elle répond `true` pour une entité
invulnérable **quel que soit** le type de dégât. Dans l'expression Java, `this.isInvulnerable()` est
déjà un terme séparé (`:1294`) : s'en servir comme test de type changerait le résultat pour une
entité immunisée au feu.

**Coût.** `dynamictrees::damage_type` rend l'identifiant (`dynamictrees:tree`) et laisse la
comparaison au câblage, qui devra la faire sur une vraie égalité de type quand le hook de dégâts
portera la source complète.

---

## §7 — La ruche de Resourceful Bees : la structure de NBT n'est nulle part

**Ce que je voulais faire.** `while (hive.hasCombs()) list.add(hive.getResourceHoneycomb())` sur
une `TieredBeehiveTileEntity` (`ResourcefulBeesCompat.java:19-25`).

**Ce qui existe.** De quoi identifier et lire la tile-entity : `block_entity_type_key_id`
(`host/keys.rs:126-128`) et `block_entity_data(entity) -> Compound`
(`host/block_entities.rs:56-60`).

**Ce qui manque.** Le nom du type de tile-entity de la ruche **et** la disposition de ses rayons
dans le compound. La source portée ne donne que des noms de classes Java (`TieredBeehiveTileEntity`)
et le corps qui lisait le NBT est commenté (`:16-29`).

**Coût.** `bees::hive_combs` refuse quand le mod est présent ; le repli est
`bees::vanilla_combs`, c'est-à-dire exactement ce que Java rend avec le mod installé. Aucun joueur
ne perd rien par rapport à 1.20.1 ; un joueur y perdrait si quelqu'un écrivait un port qui lit un
NBT inventé, et c'est précisément ce que cette entrée empêche.
