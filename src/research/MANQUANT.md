# Ce que `src/research/` ne peut pas faire, et ce qu'il faudrait

L'arbre de recherche de l'université est porté : **327 fichiers JSON** lus, **4**
branches, **106** catégories d'effet et **217** recherches dans le tableau, les
coûts, les exigences, les refus nommés et la persistance des enregistrements
(`src/research/`, 8 fichiers). Ce fichier dit **ce qui manque autour**, avec la
ligne de Java ou du SDK qui le dit. Chaque point est un choix, pas un oubli.

---

## 1. Aucun point d'entrée : `src/lib.rs` n'est pas à cet agent

Les règles sont pures et rendent un `Result<_, Refusal>`. Personne ne les appelle
encore : l'université n'a ni bloc, ni menu, ni `[[native.mixin]]` dans cette
tranche, et `src/lib.rs`, `src/menu.rs`, `src/hut.rs` appartiennent à d'autres
agents. Ce qui est prêt à être branché :

| Règle | Ce qu'il faudrait | Contrat |
| --- | --- | --- |
| ouvrir l'arbre | un menu d'université | `Registrar::menu` (`src/menu.rs`) |
| lister les recherches affichables | l'écran | `gate::visible`, `gate::can_display` |
| cliquer « commencer » | une commande ou un bouton | `Progress::begin` |
| le temps qui passe | un tick d'entité | `Progress::advance`, appelé par le métier de chercheur |

Le dernier point est le seul qui demande une décision : **quel** chercheur
avance **quelle** recherche. Java tire au hasard parmi celles en cours
(`core/entity/ai/workers/education/EntityAIWorkResearcher.java:86`) ; un mod wasm
n'a pas de RNG à bord (`mod_api` n'en expose pas), donc `advance` prend l'id et
le choix reste à l'appelant. C'est une différence assumée, pas un trou : une
recherche qui avance parce qu'un agent a décidé est testable, une recherche qui
avance au hasard ne l'est pas.

## 2. La liste des bâtiments d'une colonie n'est pas lisible

`Requirement::met` a besoin des bâtiments qui existent : la lecture `building`
**somme** les niveaux de tous ceux du même type
(`api/colony/managers/interfaces/ICommonRegisteredStructureManager.java:207-232`),
la lecture `single-building` prend le maximum. `crate::colony::Colony` garde ses
bâtiments dans un `Vec<Building>` et n'expose que `building_at(at)`, qui le
parcourt (`src/colony/colonie.rs:283-285`) : il n'y a pas d'itérateur public,
donc pas moyen de calculer une somme sans sortir du module.

D'où `cost::Buildings`, la vue que l'appelant remplit. La bonne correction est
une ligne dans `colony` (`pub fn buildings(&self) -> impl Iterator<Item = &Building>`),
dans un module que cet agent n'écrit pas.

## 3. `nbt` est la troisième copie des mêmes quatre fonctions

`src/colony/nbt.rs` et `src/building/nbt.rs` en portent déjà une, chacune
`mod nbt;` donc invisible d'ici (`src/building/nbt.rs:9-13` le dit pour la
sienne). `src/research/nbt.rs` est la troisième : `int`, `text`, `compounds`,
`compound_list`. Rien de neuf, rien de faux — mais trois copies d'un lecteur NBT,
c'est deux de trop. Il suffit de `pub(crate) mod nbt;` dans `lib.rs`, ou d'un
`src/nbt.rs` commun, pour en supprimer deux.

## 4. Le filtre d'inventaire côté joueur n'est pas reproductible

`IGlobalResearch.isPlayerResearchMatch` refuse une pile **enchantée ou
renommée** (`api/research/IGlobalResearch.java:205-217`) : un livre
`Sharpness I` ne paie pas une recherche, un livre normal si. Côté bâtiment, le
même test ne filtre rien (`:225-233`).

`inventory::Stack` porte un nom et un compte, **pas de composants**
(`src/inventory/stack.rs:70-78`) : le filtre du bâtiment est exact, celui du
joueur ne peut pas l'être. Le port compte donc les deux de la même façon, et un
livre enchanté dans l'inventaire du joueur paie — c'est plus permissif que Java,
dans un sens qui ne dupe personne.

## 5. Annuler une recherche ne coûte rien

`attemptResetResearch` fait payer `server.researchResetCost`
(`GlobalResearchTree.getResearchResetCosts`, `:295-343`) — une liste d'ids
d'items avec NBT, lue dans la configuration serveur — mais seulement pour une
recherche **finie** et seulement si le joueur n'est pas créatif
(`LocalResearchTree.java:250-280`). Un mod wasm n'a pas de configuration serveur
(`config.rs` de l'API expose les options du mod, pas celles d'un autre), donc
`Progress::undo` ne facture pas. Le refus nommé existe (`Immutable`,
`AutoStarts`, `ChildInTheWay`) ; seul le prix manque, et il manque **en moins**,
ce qui est le bon sens de l'erreur : personne ne perd d'items à cause d'un port.

## 6. Cinq tags seulement, et c'est dit

Sept coûts de la donnée sont des coûts de **tag** (`#minecraft:iron_ores`,
`:gold_ores`, `:diamond_ores`, `:planks`, `minecolonies:concrete`) et les cinq
sont portés avec leurs membres (`src/research/cost.rs`, `TAGS`). Un data pack
qui en ajoute un reçoit `Refusal::TagUnknown`, pas un compte de zéro : zéro
laisserait croire que la recherche est payable et l'item absent.

La résolution passe par les fichiers de tags du jeu
(`data/minecraft/tags/item/*.json`, extraits du jar client) et par
`data/minecolonies/tags/items/concrete.json` du datagen. Un vrai lecteur de tags
demanderait l'API des tags de données (`horizon-mod-vocab/src/host/tags.rs`), qui
parle des tags **du monde chargé** : elle n'existe qu'à l'exécution, pas dans un
test d'hôte.

## 7. Pas d'écran

`WindowResearchTree` fait 1 100 lignes : vue à glisser-zoomer, en-têtes de
niveau, flèches entre parent et enfant, position des icônes
(`core/client/gui/WindowResearchTree.java`). Le port garde les **décisions** de
cet écran — ce qui est visible (`:285`), ce qui ne peut pas être annulé
(`:228-243`) — et rien du dessin : `icon`, `subtitle`, `sortOrder` ne servent
qu'à l'affichage, et seuls les deux derniers sont conservés parce que le tri est
une règle de lecture et le sous-titre une donnée du fichier.

## 8. Pas de paquet, parce qu'il n'y a qu'un côté

`GlobalResearchTreeMessage` (72 lignes) envoie l'arbre entier au client à la
connexion (`core/research/GlobalResearchTreeMessage.java`). Un mod wasm tourne
d'un côté, et l'arbre est une constante de compilation : il n'y a rien à
envoyer, et le désérialiseur de `GlobalResearchFactory` (`:216-254`) n'a pas de
correspondant.

## 9. Deux chemins de code que la donnée n'emprunte pas

- `Cost::Any` (`minecolonies:item_list`, `ListItemCost` + `getAsJsonArray(json, "items")`) :
  **0** des 247 entrées de coût du jeu de données. Il est porté, lu et testé,
  parce que le type existe (`ModResearchCosts.java:18`) et qu'un pack peut s'en
  servir.
- `Requirement::Research` (`minecolonies:research`, `ResearchResearchRequirement`) :
  **0** des 186 exigences. Même raison. Son test dit explicitement qu'aucune
  ligne livrée ne le déclare (`tree::tests`), pour que le jour où une ligne en
  ajoute une, ce soit le test qui casse et pas le joueur.

## 10. Le démarrage automatique n'est pas ici — il est dans `src/manager_06/autostart.rs`

`ResearchManager.checkAutoStartResearch` (`:140-212`) et `startCostlessResearch`
(`:218-265`) sont portés, mais **pas par ce module** : ils vivent dans
`src/manager_06/autostart.rs` (étapes 1 à 6, `Outcome` et `Write` pour chaque
effet de bord). Ce module-ci n'en dépend pas et n'a pas à le faire.

Deux règles de ce chemin méritent d'être citées ici parce qu'elles croisent
`src/research/` :

- une branche `UNLOCKABLES` saute le contrôle de niveau d'université
  (`ResearchManager.java:154-173`) — appliqué dans `manager_06::autostart`
  (`autostart.rs:356-369`), **pas** dans `research::gate` : `GlobalResearch.canResearch`
  (`:156-166`) n'exempte personne, donc le clic manuel reste contrôlé ;
- `startCostlessResearch` applique les effets tout de suite quand la recherche
  est `instant` **ou** quand un joueur de la colonie est en créatif et que
  `researchCreativeCompletion` est vrai (`:218-253`).

Ce qui manque encore à l'ensemble, et qui n'est pas dans cette tranche : le
déclencheur. Java appelle `checkAutoStartResearch` à quatre endroits
(`Colony.java:791` au chargement, `AbstractBuilding.java:969` sur une
amélioration, `BuildingUniversity.java:176`, et l'interface), et rien dans le
port ne l'appelle depuis un tick ou un événement.

## 11. Une règle d'affichage du GUI n'est pas portée

`WindowResearchTree.java:289-296` cache `WORKING_IN_RAIN` quand la config serveur
`workersAlwaysWorkInRain` est déjà active et que la colonie ne l'a pas encore :
la recherche ne servirait à rien et bloquerait les autres du même palier. C'est
uniquement une règle d'affichage, et elle dépend d'une config serveur, donc elle
est hors de portée d'un mod wasm pour la même raison que le §5.

## 12. Un coût déclaré dans `requirements` est refusé, pas facturé

`parseResearchRequirements` (`ResearchListener.java:312-360`) lit le tableau
`requirements` et accepte **deux** registres : une entrée dont le `type` est une
exigence devient une exigence (`:330-338`), une entrée dont le `type` est un
**coût** devient un coût (`:341-349`) — c'est le format ancien, où tout était
mélangé. (`parseResearchCosts`, `:367-390`, reçoit ce même tableau en second
argument et ne l'utilise pas : le paramètre est mort.)

`Tree::load` n'a qu'un encodage par champ : un coût dans `requirements` est
refusé en `BadRequirement`. **0** des 186 exigences livrées n'est un coût, donc
rien ne casse aujourd'hui ; c'est un refus nommé au lieu d'un coût silencieusement
ignoré, ce qui est le bon sens de l'erreur.

## 13. Un data-pack tiers n'est pas lu : la table est compilée

`TABLE` est une constante de compilation, une ligne par recherche
(`src/research/tree.rs:410`, `Tree::load` `:281-285`) : `Tree::load` ne lit pas les `researches/*.json`
d'un pack tiers et n'a donc aucun chemin pour un `type` de coût ou d'exigence
absent de `CostKind`/`RequirementKind` (`research_api/registry.rs:85-108`,
`:149-159`). Java le lit par les deux lecteurs que
`ModResearchCostInitializer.java:40-43` et
`ModResearchRequirementInitializer.java:42-47` attachent à chaque entrée ; ces
lecteurs sont portés depuis T-0018 : `datapack::cost_from_json`/`cost_from_nbt`
pour les 3 types de coût et `datapack::requirement_from_json`/
`requirement_from_nbt` pour les 4 types d'exigence (`src/research/datapack.rs`),
construits sur les champs et clés déjà déclarés (`research_api/registry.rs:114-134`,
`:196-232`) et les deux règles de quantité (`:275-297`).

Ce qui manque encore : `Tree::load` n'appelle pas ces lecteurs, donc un pack
tiers qui ajoute une recherche n'entre toujours pas dans l'arbre ; et l'API
Horizon (`declare_datapack_registry`/`level_datapack_read`, T-0009 D24) décode un
enregistrement plat, pas les tableaux imbriqués et polymorphes que sont `costs`
et `requirements`. Refus nommé : `datapack::ReadError` (type inconnu, champ
absent, genre faux, id invalide, quantité NBT ≤ 0). Le défaut Java est reproduit :
un `single-building` relu depuis NBT redevient `building`, parce que
`BuildingResearchRequirement.java:71` lit `requirement-type` dans le payload que
`:147-151` n'écrit jamais.
