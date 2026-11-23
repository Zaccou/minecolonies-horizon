# Ce qui manque pour finir l'adresse d'un objet demandable

Chaque entrée : ce que je voulais faire, ce qui n'existe pas, et le repli tenu
dans le code. Rien de fictif n'a été écrit à la place.

## M-1 — Une seule maison pour les lectures de tag et pour le `BlockPos` packé

Deux choses reviennent dans chaque module de ce port et n'ont pas de maison
publique : **les lectures de tag** (`getLong` avec ses largeurs, `getString`) et
**le `BlockPos.asLong` / `BlockPos.of`**.

- Les lectures existent déjà **quatre fois**, toutes privées : `requests/nbt.rs:38-41`,
  `colony/nbt.rs`, `persistence/nbt.rs`, `manager_07/nbt.rs:38-47` (`mod nbt;`,
  donc inatteignable depuis un module voisin). `base/` n'en a aucune.
- Le packé existe déjà dans `manager_07/building_requester/save.rs:76-91`
  (`pack`/`unpack`, publics) et une seconde fois, partielle, dans
  `ui_window_17/reactivate.rs:182-193` ; `base/coords.rs` porte `ChunkPos::pack`
  mais pas de `BlockPos`.
- **Ce que je voulais** : `base::nbt::{long, text}` et `base::coords::{pack, unpack}`
  publics, et ce module les appelant.
- **Repli tenu** : `pack`/`unpack` sont **importés** de `manager_07` — c'est le
  seul exemplaire du dépôt, et `save.rs:68-75` réclame déjà cette unique maison —
  et `long`/`text` sont réécrits ici en 20 lignes. **C'est la cinquième copie et
  la dernière** : un sixième module doit faire le déménagement, pas une sixième
  copie.
- **Ce que ça coûte** : une dépendance de `requestsystem_location` vers
  `manager_07`, dans le mauvais sens (une adresse n'est pas un gestionnaire).
  Rien ne casse aujourd'hui, mais un `manager_07` remanié casse ce module.

## M-2 — L'adresse d'un citoyen : `UUID.nameUUIDFromBytes`, donc MD5

`EntityCitizen.getLocation()` (`:956-970`) construit une `EntityLocation` à partir
de `CitizenData.getUUID()`, qui est
`UUID.nameUUIDFromBytes((id + ":" + colonyId + ":" + dimension).getBytes())`
(`core/colony/CitizenData.java:2100-2106`) — un UUID **version 3**, donc MD5 sur
ces octets.

- **Ce que je voulais** : `Locatable for (&Colony, &Citizen)` rendre la même
  adresse qu'un serveur Java, pour qu'un citoyen soit demandable et que la même
  ville rechargée retrouve ses adresses.
- **Ce qui n'existe pas** : aucun hachage dans `mod_api` (ni `md5`, ni `sha*`), et
  ce crate n'a qu'une dépendance (`.horizon/sdk`). Écrire MD5 à la main pour
  trois champs est possible (~60 lignes) mais c'est du `citizens`, pas de
  l'adresse, et un MD5 maison qui se trompe d'un octet produit des adresses qui
  ne correspondent à aucun serveur — pire qu'un refus.
- **Repli tenu** : `Refusal::NotLocatable { what: "citizen" }`, testé. Le jour où
  MD5 arrive (dans `citizens`), l'implémentation est de trois lignes ici :
  `UUID v3` sur `id:colony:dimension`, puis `Location::tracked`.
- **Ce que ça coûte** : un citoyen ne peut pas être la cible d'une requête dans ce
  port. Aujourd'hui rien ne le demande (`BuildingBasedRequester` ne vise qu'un
  bâtiment), donc la perte est théorique — mais elle est nommée, pas silencieuse.

## M-3 — Les deux usines d'adresse ne sont pas enregistrées dans `rs_factory`

`StandardFactoryControllerInitializer.java:40-41` enregistre les deux usines
d'adresse dans le contrôleur d'usines, et Java les retrouve ensuite par leur
identifiant court (`StandardFactoryController.java:215-218`).

- **Ce que je voulais** : `impl rs_factory::Factory for StaticLocationFactory` /
  `EntityLocationFactory`, un `Controller::register` dans un test, et
  `factory_for_serialization_id(3)` / `(4)` qui répondent.
- **Ce qui bloque** : `rs_factory::Factory` rend `Result<Tag, rs_factory::Refusal>`
  et `rs_factory::Refusal` n'a **aucune variante** pour : une coordonnée hors
  grille, une entité disparue, une charge utile ambiguë, une usine interrogée sur
  l'autre sorte, une dimension absente, un contexte invalide. Les y forcer
  (`MissingValue`, `NotACompound`) effacerait la cause que tout ce module existe
  pour nommer, et deux variantes (`UnknownEntity`, `OutsideTheGrid`) n'ont même
  pas de voisin plausible.
- **Repli tenu** : l'enveloppe est écrite ici, avec **les clés du contrôleur**
  (`rs_factory::{NEW_TYPE, DATA}`), et un test la fixe octet pour octet sur
  `StandardFactoryController.java:267-268`. `OWNED` déclare les deux lignes de la
  table d'enregistrement, et un test vérifie qu'elles sont bien dans
  `rs_factory::DECLARED` avec les identifiants de `rs_factory::VERIFIED_IDS`.
- **Ce qu'il faudrait** : soit `rs_factory::Refusal` gagne les variantes
  ci-dessus (édition hors de mon dossier), soit `rs_factory::Factory` gagne une
  méthode `fn refusal(&self, mine: …)` de traduction explicite. La première est
  plus honnête : deux refus qui veulent dire la même chose doivent avoir le même
  nom.
- **Conséquence mesurable** : `rs_factory::Report::absent` continuera de lister
  `StaticLocation.Factory` et `EntityLocation.Factory` comme absentes.

## M-4 — Le codec réseau (`FriendlyByteBuf`) des deux adresses

`StaticLocation.serialize(FriendlyByteBuf, …)` (`:232-236`) écrit un `BlockPos`
et un `writeUtf(32767)` ; `EntityLocation.serialize` (`:238-241`) écrit un
`writeUUID`. Aucun pendant : `mod_api` n'a pas de `FriendlyByteBuf` ni de curseur
d'octets — le même trou que `rs_factory/MANQUANT.md` §1 et
`requestable_api/MANQUANT.md` M-1.

Repli : rien n'est écrit sur le réseau par ce module. Ce qui circule aujourd'hui
porte la charge utile nue — `network::items::RemoveFromRallyingList` transporte un
`Compound` d'adresse sans le décoder. Avec ce module il peut appeler
`address_in` (charge utile) ou `read` (enveloppe), et c'est la seule chose qui
change.

## M-5 — `EntityLocation.getPlayerEntity()`

`EntityLocation.java:120-130` rend le `Player` suivi, ou `null` si l'entité n'en
est pas un. Le port n'a **aucun type d'entité** : `Entities` (`address.rs:112-115`)
répond un `Site`, c'est-à-dire une position et une dimension, jamais un objet. Un
`Option<Player>` demanderait une poignée d'entité que le guest n'a pas.

Repli : la question n'est pas posée. Un appelant qui a besoin de savoir *qui* il
suit le sait déjà — c'est lui qui a fourni l'identifiant. Rien n'est inventé à la
place.

## M-6 — `Level.OVERWORLD` n'existe pas comme constante

Java écrit `Level.OVERWORLD` à deux endroits que ce module refuse
(`StaticLocation.java:204`, `EntityLocation.java:99`). Le port n'a pas de classe
`Level`, seulement des noms de dimension (`base::Dimension`) ; la chaîne
`"minecraft:overworld"` est donc une valeur d'appelant, jamais une constante que
ce module supposerait. C'est ce qui rend `Refusal::NoDimension` possible : il n'y
a pas de défaut à prendre.
