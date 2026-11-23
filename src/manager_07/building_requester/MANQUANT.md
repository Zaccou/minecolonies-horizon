# MANQUANT — ce que le détenteur « un bâtiment » réclame et que le port n'a pas

Chaque entrée dit **ce qui manque, d'où ça vient, ce que ça coûte, et la sortie** qui la fermerait.
Aucun code de `requester.rs` ni de `save.rs` n'appelle l'hôte : tout est données et règles, testable
sans monde.

---

## 1. `BlockPos.asLong` / `BlockPos.of` n'ont pas de maison dans le port

**Ce qui manque.** `StaticLocation.Factory.serialize` écrit la position d'un lieu comme **un seul
`long`** (`StaticLocation.java:156`) et la relit par `BlockPos.of` (`:172`). C'est une méthode
**vanilla**, donc absente de `minecolonies-src`, et le port n'en a aucune copie complète :
`crate::base::coords` sait empaqueter un **chunk** (`ChunkPos::pack`, `coords.rs:60-66`) et une
**section** (`SectionPos::pack`, `:111-123`), pas un bloc.

**Ce qui existe quand même, à moitié.** `ui_window_17::reactivate::as_long`
(`src/ui_window_17/reactivate.rs:182-193`) écrit l'empaquetage exact (x sur 26 bits en haut, z sur 26
au milieu, y sur 12 en bas) — mais c'est la graine d'un tirage de fenêtre, sans contrepartie de
lecture.

**Ce que fait le port.** `save::pack` et `save::unpack` (`save.rs:76-91`) reproduisent les deux sens,
avec un test de rond-point sur sept positions dont quatre négatives. **C'est une duplication assumée
de cinq lignes** : importer `reactivate::as_long` depuis un gestionnaire ferait dépendre
`manager_07` d'une fenêtre, dans le mauvais sens, et ne donnerait toujours pas la lecture inverse.

**Ce que ça coûte.** Deux implémentations de la même disposition peuvent diverger sans que rien ne le
signale.

**La sortie.** `base::coords::pack_block([i32; 3]) -> i64` et `unpack_block(i64) -> [i32; 3]`, et
les deux appelants (ce fichier et `reactivate.rs`) qui s'y raccordent.

---

## 2. Les deux méthodes de paquet n'ont pas de tampon

**Ce qui manque.** `serialize(controller, FriendlyByteBuf)` (`BuildingBasedRequester.java:59-63`) et
`deserialize(controller, FriendlyByteBuf)` (`:65-70`) écrivent un lieu puis un jeton sur le fil — le
lieu en position + dimension (`StaticLocation.java:232-236`), le jeton en deux `long` dans l'ordre
`LSB` puis `MSB` (`AbstractTokenFactory.java:68-72`).

**D'où ça vient.** Ce crate n'a aucun tampon d'octets : `crate::network` construit des **formulaires**
de message, il n'écrit pas de flux, et `colony_requests` n'envoie rien du tout (son `MANQUANT.md` §3
dit pourquoi : pas de liste d'abonnés).

**Ce que ça coûte.** Un détenteur ne peut pas être envoyé à un client. Ce n'est pas grave ici : ce
qu'un client a besoin de savoir d'une requête, c'est **son propriétaire**, et c'est exactement
`requests::Requester` (nature + position), déjà porté et déjà sur le fil.

**La sortie.** Un écrivain de flux dans `crate::network`, et alors deux fonctions de six lignes ici.

---

## 3. Les trois callbacks n'ont personne à qui parler

**Ce qui manque.** `onRequestedRequestComplete` (`:86-89`), `onRequestedRequestCancelled` (`:92-95`)
et `getRequesterDisplayName` (`:97-102`) commencent tous les trois par `getBuilding(manager, id)`,
puis `ifPresent(requester -> requester.…)` : ils **délèguent au bâtiment**, qui est lui-même un
`IRequester` avec ses propres callbacks (`requester/IRequester.java:28-56` : `getLocation`, les deux
notifications, le nom).

**D'où ça vient.** Le port n'a pas de trait `IRequester` : `crate::requests::Request` porte un
`Requester` en **valeur** (nature + position), sans méthode et sans écouteur, et
`crate::colony_requests` n'a aucune surface de callbacks non plus (`transition.rs` décide qui a le
droit de bouger, pas qui est prévenu).

**Ce que fait le port.** La partie décidable est portée telle quelle : la **recherche** et le
**repli de nom** (`requester::BuildingRequester::display_name`, `<UNKNOWN>` de `:101`). La
délégation, elle, se réduit à « si la recherche rend un bâtiment, l'appelant lui parle ; sinon il ne
se passe rien » — c'est-à-dire au silence de `ifPresent`, et c'est testé comme tel.

**Ce que ça coûte.** Un bâtiment n'est jamais **informé** qu'une de ses requêtes est servie ou
annulée : l'état le dit dans la file, personne ne le lui pousse. Un module qui compte ses requêtes
ouvertes devra les relire au lieu de les décrémenter sur appel.

**La sortie.** Un trait `IRequester` (jumeau de `BuildingBased`) et deux écouteurs dans
`crate::requests`, ou un `enum Callback { Completed, Cancelled }` que `requester` rendrait après la
recherche — un refus nommé pour le cas « bâtiment disparu », qui est aujourd'hui un silence.

---

## 4. `EntityLocation` n'est pas un lieu de détenteur

**Ce qui manque.** `ILocation` a deux implémentations (`StaticLocation.java:20-34`,
`locations/EntityLocation.java:72-75`) : l'une fixe, l'autre qui suit une entité.

**Ce que fait le port.** Un détenteur est **toujours** un bâtiment, et un bâtiment ne bouge pas : le
port porte `base::ident::Site` (le fixe) et pas la variante entité. Aucun des cinq implémenteurs de
`IBuildingBasedRequester` ne construit de lieu d'entité — tous passent par
`getRequesterBuildingForPosition(getLocation().getInDimensionLocation())`
(`resolvers/BuildingRequestResolver.java:186`, `core/AbstractCraftingRequestResolver.java:90`,
`AbstractCraftingProductionResolver.java:74`, `PublicWorkerCraftingRequestResolver.java:82`,
`PublicWorkerCraftingProductionResolver.java:140`), donc le choix ne coûte rien aujourd'hui.

**Ce que ça coûte.** Le jour où un résolveur voudra suivre une entité, il lui faudra un second type
de lieu et la règle `isReachableFromLocation` d'`EntityLocation.java:113-118` — déjà notée comme
absente dans `src/base/ident.rs:22-25`.

---

## 5. Un nom d'affichage est une clé de langue, et le port rend un identifiant

**Ce qui manque.** `getRequesterDisplayName` rend un `MutableComponent` traduisible
(`BuildingBasedRequester.java:99-102`), et `IBuilding.getBuildingDisplayName` est la clé
`com.minecolonies.coremod.gui.…` que le client traduit.

**Ce que fait le port.** `display_name` rend `Building::kind` — le nom d'enregistrement du bâtiment —
ou le littéral `<UNKNOWN>`. C'est le même compromis que `ui_window_13::select_request::requester_name`
(`src/ui_window_13/select_request.rs:183-187`), qui le dit déjà pour une requête.

**Ce que ça coûte.** Aucun écran ne peut afficher « Cabane du bûcheron » : il affichera
`minecolonies:blockhutbuilder`. Les clés de langue vivent dans `assets/minecolonies/lang/`, hors de ce
dossier.

---

## 6. La colonie n'est pas dans le détenteur, donc l'appelant doit la fournir

**Ce qui manque.** Java ne stocke **aucune** colonie dans `BuildingBasedRequester` (`:29-33`) : il
prend celle du gestionnaire au moment de l'appel (`manager.getColony()`, `:107`).

**Ce que fait le port.** Le détenteur **garde** l'id de colonie que la fabrique connaissait
(`BuildingBasedRequesterFactory.java:42` lisait `building.getColony()`) et refuse une recherche faite
dans une autre colonie (`Refusal::OtherColony`) ; le `&Colony` lui-même reste un **paramètre**, comme
dans le Java.

**Ce que ça coûte.** Un appelant qui tient un détenteur et un id de colonie doit retrouver la colonie
lui-même : `crate::manager` a le registre, ce module ne le duplique pas. Et un fichier relu doit
fournir la colonie (`save::read(data, colony)`), puisque le compound de Java ne la contient pas.
