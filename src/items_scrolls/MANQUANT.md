# `src/items_scrolls` — ce qui manque

Chaque entrée dit **ce que je voulais faire**, **ce que le SDK ou l'arbre donne**, et **ce
que le port paie** à la place. Rien de ce qui suit n'est contourné en silence : chaque
absence a un refus nommé ou une valeur nommée, et l'appelant sait ce qu'il doit fournir.

## 1. Le ticket de chunk de la téléportation

**Voulu** : garder chargé le chunk d'arrivée d'un parchemin de zone, comme Java le fait
juste avant de déplacer le joueur :

```java
ChunkPos chunkpos = new ChunkPos(position);
world.getChunkSource().addRegionTicket(TicketType.POST_TELEPORT, chunkpos, 1, player.getId());
```

`TeleportHelper.java:167-169`.

**Donné** : rien. Le SDK n'a aucun appel de ticket. Ce n'est pas une impression de
lecture : `crate::colony_world::engine` a déjà mesuré la même absence pour les chunks
d'une colonie (« the mod API has no ticket call »), et les seules méthodes qui parlent de
tickets les **lisent** (`host/levels.rs:25-29`, `:210`, `:219`, `:398-415`).

**Payé** : [`super::area_tp::Refusal::Unloaded`]. La zone d'arrivée doit être chargée, ou
la téléportation est refusée avec un nom. Conséquence concrète : un parchemin qui vise une
colonie dont les chunks sont déchargés **refuse** là où Java les charge. Le refus est
préférable au contraire — Java, lui, ne dit rien quand `findAround` échoue et consomme
quand même le parchemin (`:76-80`) — mais ce n'est pas la même chose.

## 2. Les identifiants de registre des sons vanilla

**Voulu** : jouer `SoundEvents.EVOKER_PREPARE_SUMMON` tel que Java l'écrit.

**Donné** : `crate::network::sounds::PlayAudio` transporte `sound_event: String`, un nom
de registre (`PlayAudioMessage.java:71`), et l'arbre ne contient aucune des chaînes de
`SoundEvents` : `minecraft:…` pour un son vanilla n'est écrit nulle part dans ce dépôt,
et l'inventer serait une valeur sans ligne au-dessus d'elle.

**Payé** : [`super::Sound`] nomme la **constante Java** (`Sound::TotemUse.java()` →
`"SoundEvents.TOTEM_USE"`) et transporte volume et pitch ; la résolution
constante → nom de registre est à l'appelant, en un seul endroit. Cinq sons sont
concernés : `EVOKER_PREPARE_SUMMON`, `UI_TOAST_CHALLENGE_COMPLETE`, `ENDER_CHEST_OPEN`,
`PLAYER_LEVELUP`, `TOTEM_USE`.

## 3. Les identifiants de registre des particules vanilla

**Voulu** : `ParticleTypes.INSTANT_EFFECT` et `ParticleTypes.HEART`.

**Donné** : `VanillaParticle::kind` est un nom de registre
(`crate::network::particles`, `VanillaParticleMessage.java:63`), et l'arbre ne porte pas
les deux chaînes. Le cas de `HEART` est le seul vérifiable sur place : le mod enregistre
`minecolonies:sleeping` à côté (`ModParticleTypesInitializer`), ce qui montre la forme
sans donner le nom vanilla.

**Payé** : [`super::Particle`] nomme la constante Java ; l'appelant résout.

## 4. Les identifiants de registre des effets vanilla

**Voulu** : poser `MobEffects.GLOWING`, `MOVEMENT_SPEED`, `REGENERATION`, `BLINDNESS`.

**Donné** : **le SDK sait le faire**, et c'est la bonne nouvelle de cette section.
`Host::living_add_effect(living, &ActiveEffect)` existe
(`host/living.rs:357`) sur un `ActiveEffect { id, duration, amplifier, ambient, visible,
show_icon }` (`entity/types.rs:277-286`), et l'id se résout **par nom** :
`Host::effect_key(&str) -> Option<EffectKey>` (`host/keys.rs:28`). Il manque seulement la
chaîne : l'arbre ne porte aucune des quatre.

**Payé** : [`super::Effect`] nomme la constante Java, [`super::Granted`] porte l'effet et
sa durée, et l'appelant fait `effect_key(...)` puis `living_add_effect(...)`. Aucun
amplificateur : les quatre appels Java construisent `new MobEffectInstance(effect,
duration)` sans niveau, donc il vaut `0` partout et le port ne porte pas un champ qui est
toujours zéro.

## 5. `crate::colony::nbt` est privé

**Voulu** : réutiliser les lectures de tag que la colonie a déjà écrites — position en
trois entiers, entier tolérant sur les trois largeurs NBT, texte qui ne lit pas un entier.

**Donné** : `colony/mod.rs:33` déclare `mod nbt;` **sans** `pub`, donc
`crate::colony::nbt` est hors de portée d'un autre module. `crate::network::common` en a
déjà sa propre copie pour la même raison.

**Payé** : [`super::tag`] en porte une troisième (quatre fonctions, une quarantaine de
lignes). Ce n'est pas une invention — les règles sont recopiées à l'identique, y compris
la tolérance `Byte`/`Short` et le refus d'une position à qui manque une coordonnée — mais
c'est une duplication que trois modules paient maintenant. La correction propre serait un
`pub mod nbt` dans `crate::colony`, ou un `crate::nbt` partagé ; elle touche un fichier
que cette mission n'a pas le droit d'ouvrir.

## 6. La chute du reste de la pile

**Voulu** : reproduire `player.drop(itemStack.copy(), true, false)`
(`ItemScrollColonyAreaTP.java:63`), qui fait tomber au sol les quinze parchemins restants
d'une pile de seize quand l'usage échoue.

**Donné** : `Host::entity_spawn_at_location(entity_type, pos)`
(`host/entities.rs:869`) puis `Host::item_entity_set_stack(...)`
(`host/item_entities.rs:67`) permettent de **composer** la chute ; il n'y a pas d'appel
`drop(stack)` unique.

**Payé** : [`super::area_tp::drops_the_rest`] décide *si* le reste tombe (pile > 1) ; la
chute elle-même est composée par l'appelant à partir des deux appels ci-dessus. La règle
est testée, la composition ne l'est pas ici.

## 7. Ce qui n'est **pas** un manque, et qui a été vérifié

Ces quatre points ont été cherchés dans le SDK avant d'écrire quoi que ce soit, parce
qu'une primitive existante vaut mieux qu'un refus :

| Ce dont j'avais besoin | Ce qui existe | Où |
| --- | --- | --- |
| la boîte d'une entité, pour `inflate(10, 2, 10)` | `entity_bounding_box` → `Option<[[f64; 3]; 2]>`, exactement le type `Box3` | `host/entities.rs:262` |
| où une téléportation atterrit | `colony_teleport_target` (= `TeleportHelper.colonyTeleport`) | `crate::util::teleport` |
| déplacer un joueur | `teleport_to_level`, déjà utilisé par `crate::wiring` | `Player::entity()` |
| qui a le droit | `Members::may(player, Action::ManageHuts)` | `crate::colony::permissions` |
| une chaîne de panneaux | `attempt_add_node`, `attempt_connect`, `remove_node` | `crate::manager_04::connections` |
| la colonie d'un id **et** d'une dimension | `Manager::record_in(dimension, id)` | `crate::manager` |
| le contenu d'un panneau | `ColonySign::place` (= `setColonyAndAnchor`) | `crate::tile_entities::colony_sign` |
| poser un bloc | `blocks::placement` + `PlacePath::Item` | `crate::blocks` |
