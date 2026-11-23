# `wire_founding` — ce qui manque, et ce que l'orchestrateur doit déclarer

Aucune API n'est inventée dans ce dossier : tout ce qui n'existe pas dans
`.horizon/sdk/api/crates/` est listé ici, avec ce que j'ai voulu faire à la place.

## 1. Aucun magasin de colonies au niveau du monde (la vraie limite)

**Ce que je voulais faire** : lire *toutes* les colonies du monde avant de fonder,
pour que `TooCloseToColony`, `GroundClaimed` et `AlreadyOwns` mordent vraiment en jeu.

**Ce qui existe** : en Java, le manager vit dans un fichier
(`minecolonies/colonies.dat`, `ColonyManagerConstants.java:25-37`) et les claims
sur la capability du chunk (`IColonyTagCapability`). Dans le SDK, un mod wasm n'a
ni `std::fs`, ni NBT de chunk, ni attachement de niveau :
`crates/horizon-mod-vocab/src/host/levels.rs:13-17` ne donne aucun endroit où
poser les données d'un chunk, et `mod_state` n'expose que des attachements
d'entités (`host/mod_state.rs:1-30`).

**Ce que fait le port, en attendant** : `hook::store_at` lit le compound
`colonyStore` (`manager::persist::write`) sur le block entity de la mairie
elle-même. Conséquences, mesurées et assumées :

- une mairie fraîchement posée ne voit aucune colonie : le premier fondateur
  réussit toujours, où qu'il soit ;
- les règles de distance ne mordent que contre les colonies enregistrées sur
  *cette* mairie ;
- `AlreadyOwns` ne peut pas voir un joueur qui possède déjà une colonie ailleurs.

**Ce qu'il faudrait** : un `Host` qui donne un compound par monde (ou des
attachements de niveau). Le jour où il existe, **seul `hook::store_at` change** :
`place`, `apply` et `Writes` sont déjà écrits contre `Store`/`manager::Manager`.

## 2. La déclaration de l'item part et du block entity sont hors de mon dossier

`src/lib.rs::register` doit déclarer, et moi je n'y touche pas :

```rust
let kind = registrar
    .block_entity_type(hut::TYPE_ID)
    .blocks(&[hut::BLOCK_ID, wire_founding::TOWN_HALL_BLOCK])
    .build();
let item = registrar
    .item_key(wire_founding::TOWN_HALL_BLOCK)
    .expect("the town hall's own block item");
registrar.item_part(item, wire_founding::Placed);
```

Sans le premier, `minecolonies:blockhuttownhall` n'a **aucun** block entity :
`founding::found` refuse alors en `NoTownHall`
(`CreateColonyMessage.java:118-126`) et la mairie est cassée à chaque pose.
Sans le second, `on_block_placed_by` n'est jamais appelé : le hook est une
`ItemPart`, et seules les Parts attachées à l'item du stack l'entendent
(`hooks/on_block_placed_by.rs:5-13`).

## 3. Le joueur n'est pas nommable partout

`PlayersHost::player_name` (`host/players.rs:167`) répond `None` pour un joueur
inconnu. Le port refuse alors en `Refusal::NoPlayerName` plutôt que de nommer la
colonie `"'s Colony"`. Rien à ajouter côté SDK : c'est un refus nommé.

## 4. `hut` garde son état à lui, la mairie écrit à côté

La mairie reçoit trois écritures dans **le même** compound de block entity :

| clé | écrite par | lue par |
| --- | --- | --- |
| `colonyRecord` | `wiring::write_colony` | `menu` (clic) et `/colony` |
| `colony` + `main` | `hut::with_colony` | `hire`, `menu`, `wiring` |
| `colonyStore` | `apply` (`manager::persist::write`) | `hook::store_at` |

Deux copies de la colonie cohabitent donc dans un même block entity. Ce n'est
pas un choix esthétique : le record est ce que lisent les lecteurs existants, et
le store est ce qui rend le manager relisible. Quand le point 1 est résolu, le
`colonyStore` disparaît de la mairie.

## 5. Ce que la pose ne fait pas (et qui n'est pas de mon dossier)

- **pas d'ouverture d'écran** : Java envoie `OpenBuildingUIMessage`
  (`CreateColonyMessage.java:194`) ; le port n'a pas de vue, et son menu s'ouvre
  par le clic (`src/menu.rs`).
- **pas d'événement de colonie créée** : `ColonyCreatedModEvent` (`:192`) n'a pas
  de bus dans le port.
- **pas de paquet de confirmation** : `MESSAGE_COLONY_FOUNDED` part sur l'action
  bar (`PlayerRef::action_bar`), seul canal texte d'un part de pose.

## 6. Clés de langue absentes du contenu

`assets/minecolonies/lang/en_us.json` (217 clés) ne contient aucune des clés de
fondation : `wire_founding/messages.rs` les porte avec la chaîne anglaise de
`manual_en_us.json` en `fallback`, exactement comme `commands::reply`. Les huit
clés Java et les huit clés du port (préfixe `com.minecolonies.port.`) sont
listées dans ce fichier, avec leur ligne de source.

## 7. Les lectures de joueur et de niveau passent par les *handles*, pas par l'hôte

Deux méthodes que j'ai d'abord cherchées sur `ServerHost` n'y sont pas : ce sont
des méthodes de **backend**, atteintes par le handle, et c'est la liste
`.horizon/sdk/surface.json` qui fait foi (`handles`), pas la mémoire de l'API
Forge.

| Ce que je voulais | Ce qui existe |
| --- | --- |
| le nom du joueur | `player.name(&dyn Host) -> Option<String>` (`surface.json`, `handle:PlayerRef::name`) |
| le spawn du monde | `level.respawn_data(&dyn Host) -> Option<RespawnData>` (`handle:LevelRef::respawn_data`) |

Règle de lecture pour la suite : `host.<méthode>` est une méthode du **host area**
(`Host`/`ServerHost`, listées dans `generated/mod_api_generated_host.rs:8-14`) ;
tout ce qui se lit sur un objet (joueur, niveau, entité, block entity) est un
handle et prend `host` en argument. Et dans un test qui parle à un `FakeHost`
concret, le trait de service doit être importé :
`use mod_api::prelude::ServicesServerHost;` (c'est `prelude`, pas la racine, pour
`players()`, `levels()`, `commands()`).

## 8. `manager::persist::read` contrôle dans l'ordre inverse de Java

**Ce que fait Java** (`core/colony/IColonyManagerCapability.java:157-175`) :

1. `:166-170` — la **liste des colonies** d'abord : pas de clé `colonies` → backup
   du manager et `return` ;
2. `:172-175` — la **partie du manager** ensuite, et son absence n'est pas fatale :
   Java charge le backup et **continue** le chargement.

**Ce que fait le port** (`src/manager/persist.rs`, `read`) : la partie du manager
d'abord, et son absence est un refus fatal (`LoadRefusal::NoManagerPart`) ; la
liste ensuite (`NoColoniesKey`, `ColoniesNotList`).

Conséquence mesurée : un compound qui n'a **ni** partie manager **ni** liste
valide répond `NoManagerPart` là où Java répond « pas de liste ». Le refus reste
nommé, donc rien n'est écrasé — mais l'ordre est celui du port, pas celui de Java.

**Ce que je n'ai pas fait** : réordonner `read`. Il est dans
`src/manager/persist.rs`, hors de mon dossier (règle 1). Le test de
`hook.rs` (`a_store_the_port_cannot_read_is_a_named_refusal`) construit donc un
fixture qui **porte** la partie manager — ce que `persist::write` écrit toujours —
pour atteindre le contrôle dont il parle, et il ne fixe pas l'ordre du port.

**Correction attendue** : dans `read`, tester `TAG_COLONIES` avant
`TAG_COLONY_MANAGER`, et rendre l'absence de la partie manager non fatale, comme
`:172-175`.
