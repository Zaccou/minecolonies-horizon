# Ce que cette tranche ne fait pas

Chaque entrée dit **ce que je voulais faire**, la ligne Java qui le fait, et le coût de
l'absence. Rien ici n'est simulé dans le code : ce qui n'existe pas est nommé.

## 1. Aucun dessin de liste, donc aucune des quatre actions de l'écran

`src/workorders_view` porte les **données** d'une ligne et les règles qui les ordonnent,
pas les panes. Java peint chaque ligne dans un `ScrollingList`
(`WorkOrderModuleWindow.java:80-94`, `:176-232`) avec six panes nommés par
`WindowConstants` : `workOrderBox` (le contour vert), `WORK_ORDER_NAME`,
`WORK_ORDER_POS` (la distance), `WORK_ORDER_SELECT` (le bouton), et deux boîtes de
couleur `setColor(0, 170, 0)` / `setColor(0, 0, 0)` (`:183`, `:187`).

Le SDK n'a **aucun widget de liste** : `crates/horizon-mod-vocab/src/client/widgets.rs`
expose un groupe `Widgets` avec `add_button` et `add_text_field`, et rien d'autre.
`src/ui/MANQUANT.md` le dit déjà pour les treize écrans de `src/ui` ; ici c'est le même
manque, sur **une** liste. Ce que j'aurais écrit : un `Row` -> un pane de texte pour
`name`, un pour `distance`, un bouton dont le libellé est `label` et l'état `disabled`.

La ligne de la **page de l'hôtel de ville** a deux panes de plus que celle de la cabane :
le nom du builder qui réclame l'ordre (`WindowInfoPage.java:281-290`, lu dans
`getClaimedBy()` et le `AbstractBuildingBuilderView`), et deux flèches dont la visibilité
dépend de la position de la ligne (`:265-278`). `Row` ne les porte pas : les flèches sont
une décision de l'écran (`order::reprioritised` dit seulement quelle priorité envoyer) et
le nom du builder demanderait la colonie, que `Row` n'a pas.

Conséquence concrète : le panneau de commande de la cabane du builder
(`WorkOrderModuleWindow`) n'est **pas** un écran de `src/ui` — il est ouvert par le module
`workorderlist` (`BuildingModules.java:442-443`, `WorkOrderListModuleView.java:41-44`),
qui ne figure pas dans `ui::table::MODULE_SCREENS`. Je ne l'y ai pas ajouté : `src/ui`
n'est pas mon dossier.

## 2. Le blueprint de l'ordre

`AbstractWorkOrderView` porte `blueprint`, `future`, `colony` et
`loadBlueprint(world, afterLoad)` (`:151-165`, `:209-229`), qui charge le `.blueprint` du
pack par `ColonyUtils.queueBlueprintLoad` et applique rotation et miroir
(`blueprint.setRotationMirror(RotationMirror.of(...), world)`, `:157`).

Le port a un parseur de blueprint (`src/blueprint`, crate `port-blueprint`), mais **pas
d'aperçu client** : `View` garde donc `rotation`, `mirrored` et `bounds`, et rien qui
charge quoi que ce soit. Ce que j'aurais fait : `View::blueprint()` appelant le parseur
sur `structure_pack()` + `file_name()`. Coût : une ligne de la liste ne peut pas encore
afficher l'empreinte du bâtiment.

## 3. La colonie derrière la vue

Java attache une `IColony` à la vue (`getColony` / `setColony`, `:180-190`) et c'est par
elle que la fenêtre lit `getWorkOrders()` (`WorkOrderModuleWindow.java:133`). Ici les vues
arrivent en `&[View]` : la liste est une fonction pure de ses entrées, donc testable sans
colonie. Ce que j'aurais fait : `View::colony()`. Coût : l'appelant assemble la liste.

## 4. Le décodage du paquet

L'ordre des champs est porté (`View`, champ par champ, avec la source) et le premier
octet est le **nom de mapping** (`AbstractWorkOrder.java:750-752`), qui choisit la classe
(`createWorkOrderView`, `:290-312`). Je n'ai **pas** écrit de codec : `FriendlyByteBuf`
n'est pas dans l'arbre, et inventer un codage de `BlockPos` (un `long` compacté) ou de
`readUtf` (VarInt + UTF-8) serait de l'API fictive.

Ce que j'aurais fait : `View::decode(&[u8]) -> Result<View, DecodeRefusal>` lisant, dans
l'ordre, `mapping_name`, `id`, `priority`, `claimedBy` (position), `packName`,
`structurePath`, `translationKey`, `workOrderType`, `location` (position), `rotation`,
`isMirrored`, `currentLevel`, `targetLevel`, `stage`, puis six `double` pour la boîte
(`AbstractWorkOrder.java:752-771` contre `AbstractWorkOrderView.java:285-301` — les deux
listes concordent, je les ai comparées).

Le refus est déjà nommé : `stage_from_ordinal` rend `None` hors des dix valeurs, et
`createWorkOrderView` **jette l'ordre** dans ce cas (`:315-324`) — pas d'exception qui
remonte, un ordre de moins à l'écran.

Un piège noté au passage : le writer écrit `stage == null ? 0 : stage.ordinal()`
(`:765`, et `:729` pour la sauvegarde), donc un ordre sans étape revient en `CLEAR` et le lecteur ne peut plus
distinguer les deux.

## 5. Un seul `WorkOrderType` en Java, trois en Rust

Le port tient l'énumération de `WorkOrderType.java:8-13` sous trois formes, écrites par
d'autres tranches : `colony::ordre::WorkType` (sauvegardée), `ai::OrderKind` (celle du
builder) et `network::work::WorkOrderType` (celle du fil). `view::work_type_of` fait le
pont `OrderKind` -> `WorkType` dont cette tranche a besoin ; je n'ai **pas** ajouté de
quatrième énumération, et je n'ai pas fusionné les trois (ce serait toucher à trois
dossiers qui ne sont pas le mien).

## 6. Deux choses que Java fait et que le port refuse par un nom

- **La dernière ligne vers le bas.** `WindowInfoPage.updatePriority` garde le bouton bas
  par `i <= workOrders.size()` puis lit `workOrders.get(i + 1)` (`:206-208`) : sur la
  dernière ligne, c'est hors bornes et ça lève. Ce qui protège le joueur n'est **pas** la
  garde mais le bouton, masqué sur la dernière ligne (`:270-273`) : le lancer n'est
  atteignable que par une liste dessinée avant que la liste grandisse.
  `MoveRefusal::Last` refuse dans les deux cas.
- **Un stage hors bornes.** `values()[buf.readInt()]` lève
  (`AbstractWorkOrderView.java:299`) et `createWorkOrderView` attrape pour rendre `null`.
  `stage_from_ordinal` rend `None`.

## 7. Ce qui n'est pas un manque

- `setID` est une méthode **vide** en Java (`:123-127`) : `View::set_id` ne fait rien,
  volontairement.
- `WorkOrderMinerView.shouldShowIn` rend **toujours** `false` (`:17-21`), donc un ordre de
  mine n'apparaît dans aucune des deux listes. Ce n'est pas une lacune du port : c'est le
  Java, et c'est reproduit.
- `WorkOrderPlantationFieldView` n'a **pas** de branche `UPGRADE` (`:22-28`), là où
  `WorkOrderDecorationView` en a une (`:20-35`). Un champ amélioré affiche son nom nu.
- `getDistance2D` est une distance de Manhattan (`|dx| + |dz|`,
  `BlockPosUtil.java:423-429`), malgré son nom. Reproduit tel quel.
