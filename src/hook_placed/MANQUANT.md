# `hook_placed` — ce qui manque, et à qui le demander

Cinq points, tous mesurés dans l'arbre. Aucun n'est contourné par du code fictif : ceux qui
bloquaient une fonction sont devenus des paramètres, les autres sont nommés comme coût.

## 0. La prémisse du brief, corrigée

Le brief dit qu'`OnBlockPlacedByEvent` n'existe pas dans cette version du SDK et que le hook du
moteur n'a pas la forme que `wire_founding` attend. **C'est faux, et voici les lignes :**

| Fait | Où |
| --- | --- |
| `OnBlockPlacedByEvent<'a>` existe, six champs (`stack`, `placer`, `pos`, `state`, `face`, `click`) | `crates/horizon-mod-vocab/generated/mod_api_generated.rs:16214-16220` |
| `ItemPart::on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>)` existe | `generated/mod_api_generated.rs:9211` |
| `wire_founding::hook::Placed` implémente **déjà** cette signature | `src/wire_founding/hook.rs:52-62` |
| le hook **libre** `Hooks::on_block_placed_by` est une seconde porte, à arguments plats | `crates/horizon-mod-vocab/src/hooks/on_block_placed_by.rs:25-42` |

Donc : le désaccord n'existe pas pour la forme `ItemPart` ; il existe pour la forme libre, et c'est
elle que `src/hook_placed/adapter.rs` adapte.

**Le vrai blocage de `wire_founding` est un enregistrement, pas une signature.** Voir §2.

## 1. `src/wire_founding/hook.rs` est privé en entier

`mod hook;` dans `src/wire_founding/mod.rs:77` puis `pub use hook::{on_block_placed,
on_block_placed_with, Placed};` (`:82`) : **trois noms sortent, tout le reste est invisible.**

| Type / fonction | Ligne | Ce que ça coûte à cette couche |
| --- | --- | --- |
| `store_at` | `hook.rs:191-213` | la lecture du compound de manager depuis la mairie. `StoreFacts` est donc **un paramètre** de `on_block_placed_by`, pas une lecture |
| `LevelGround` | `hook.rs:216-237` | 9 lignes réécrites à l'identique dans `mod.rs` (`struct LevelGround`), faute de pouvoir emprunter le type |
| `HostWrites` | `hook.rs:240-277` | les cinq écritures. `commit` prend donc le `Writes` de l'appelant ; en pratique le sien, une fois public |
| `heard` | `hook.rs:113-128` | l'ordre des lectures est reproduit, documenté, pas réutilisé |

Demande : rendre publics `store_at`, `LevelGround` et `HostWrites` (ou les déplacer dans
`wire_founding::world`, qui est déjà la frontière « ce qu'on lit / ce qu'on écrit »). Tant que ce
n'est pas fait, `hook_placed` est le seul consommateur possible et il doit demander le magasin.

## 2. Les deux lignes d'enregistrement qui manquent — c'est le vrai blocage

`src/lib.rs::register` (`:229-301`) déclare le type de block entity de `hut::BLOCK_ID` et sa Part,
puis rien pour la mairie. Il manque, exactement :

```rust
// le type de block entity, pour que la mairie posée en ait une : `founding::found`
// refuse `NoTownHall` sur une cellule sans block entity (`CreateColonyMessage.java:118-126`)
let kind = registrar.block_entity_type(hut::TYPE_ID)
    .blocks(&[hut::BLOCK_ID, wire_founding::TOWN_HALL_BLOCK])
    .build();   // ← le `.blocks(&[hut::BLOCK_ID])` actuel, ligne 294, doit gagner la mairie

// l'item de la mairie, qui porte la Part d'écoute. `Registrar::item_key` ne rend
// pas un `Option` : un id que le registre refuse produit un emplacement invalide et
// une déclaration refusée (`horizon-mod-api/src/parts/items.rs:1890-1902`), donc
// pas de `.expect()` ici.
let item = registrar.item_key(wire_founding::TOWN_HALL_BLOCK);
registrar.item_part(item, wire_founding::Placed);   // `Registrar::item_part`, parts/items.rs:105
```

**Ce n'est pas à cette couche de les écrire** (`src/lib.rs` est hors de son dossier) : c'est écrit ici
pour que l'orchestrateur n'ait pas à relire `wire_founding`.

La forme libre, elle, se branche sans enregistrement d'item : `impl Hooks for Mod` gagne une méthode
qui appelle `hook_placed::on_block_placed_by(host, store, stack, placer, pos, state)` puis
`hook_placed::commit(...)` — le corps est dans la doc de `adapter.rs`.

## 3. Le `Host` n'a pas de `item_key(&str)`

`host/keys.rs:22-75` nomme `biome_key`, `game_event_key`, `block_key`, `effect_key`, `block_keys`,
`item_keys`, `entity_type_keys`, `menu_keys`, `enchantment_keys` — **aucun `item_key(&str)`**. Seul
`Registrar::item_key` existe, à l'enregistrement (`parts/items.rs`).

Conséquence mesurée : reconnaître une pose **par sa pile** demanderait de balayer `item_keys()` et de
comparer `item_key_id` sur chacune, à chaque pose du monde. `hook_placed` reconnaît donc par l'état du
bloc (`PlacedFacts::state`), ce que le hook garantit être l'état final
(`hooks/on_block_placed_by.rs:5-13`), et `PlacedFacts::stack` est portée sans être lue.

Demande : `KeysHost::item_key(&self, id: &str) -> Option<ItemKey>`, symétrique de `block_key`.

## 4. Le faux hôte de `src/harness` ne couvre pas le chemin complet

`FakeHost` implémente `block_key`, `block_entity`, `player_level`, `level_block`,
`player_action_bar`, … et laisse les autres méthodes au défaut paniquant du SDK
(`src/harness/host.rs:373-379`). Trois lectures du pont n'y sont pas :

| Lecture | Déclaration | Effet sur les tests |
| --- | --- | --- |
| `player_name` | `host/players.rs:167` | un `PlacedFacts` se fabrique à la main, donc 16 tests n'en ont pas besoin |
| `level_respawn_data` | `host/levels.rs:645` | idem |
| `DimensionKey::id` → `dimension_key_id` | `host/levels.rs:175`, `mod_api_generated_host.rs:273-277` | idem |
| `level_remove_block` | `host/levels.rs:912` | `commit` est testé avec un `Writes` de test, pas le vrai |

Ce qui **est** couvert sur le faux hôte : les trois chemins du pont qui rendent avant ces lectures
(pas de joueur, pas notre bloc, pas de niveau) — trois tests, et ils tiennent aussi le compte des
appels d'hôte. Le chemin complet (nom + spawn + dimension) est couvert par les tests de
`wire_founding`, qui tournent sur le même hôte en attendant.

Demande : ajouter ces quatre méthodes au `FakeHost`, alors le pont entier se teste ici.

## 5. Un fait qu'on n'a pas su lire ne se dit à personne

`wire_founding::messages::line` (`messages.rs`) rend une ligne pour chacun de **ses** refus. Ce
module en a deux qui ne sont pas des refus mais des décisions qui n'ont pas pu courir :

- `Ignore::NoDimension` — la dimension du niveau n'a pas de nom (`Colony.java:917` en exige un) ;
- `Ignore::NoLevel` — la poignée du joueur est périmée.

Ils rendent `Keep` : **le bloc reste, et personne n'est prévenu.** C'est le choix assumé — casser le
bloc d'un joueur sur un fait qu'on n'a pas su lire serait pire — mais c'est un coût réel : une mairie
peut rester debout sans colonie jusqu'à ce que le joueur la casse. Le test
`a_level_whose_dimension_cannot_be_named_is_ignored_and_says_which_fact_was_missing` le tient.

Si l'orchestrateur veut un message, il faut soit un `Refusal` de plus dans `wire_founding`
(`NoDimension`) avec sa ligne dans `messages`, soit que `messages::line` accepte une raison qui ne
vient pas de son enum. Les deux touchent `src/wire_founding/`, donc hors de ce dossier.
