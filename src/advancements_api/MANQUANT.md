# MANQUANT — ce que les advancements de l'API réclament et que le port n'a pas

Écrit à la main pour ce module, comme `src/manager_07/MANQUANT.md`. Chaque entrée dit **ce qui
manque, d'où ça vient, ce que ça coûte**, et — quand elle existe — la sortie exacte. Aucun code des
quatre fichiers n'appelle l'hôte : tout est données et règles, testable sans monde.

---

## 1. Aucun moyen d'enregistrer un critère auprès du jeu

**Ce qui manque.** Les 16 triggers sont des `CriterionTrigger` que Java enregistre dans
`CriteriaTriggers` (`AdvancementTriggers.java:47-65`). C'est cet enregistrement qui permet à un
fichier d'advancement de nommer `"trigger": "minecolonies:complete_build_request"` et d'être lu par
le jeu.

**D'où ça vient.** Aucune primitive `Host` ne déclare de trigger de critère
(`.horizon/sdk/api/crates/horizon-mod-vocab/src/host/` n'en expose aucun), et le vocabulaire de
contenu ne connaît pas la clé `criteria`.

**Ce que ça coûte.** Une donnée d'advancement écrite pour MineColonies ne peut pas être chargée
telle quelle : le jeu refuserait un trigger inconnu. Le port doit donc évaluer les lignes lui-même —
c'est ce que font `criterion::Instance` et `unlock::Progress` — mais **le livre n'est plus celui du
jeu** : pas de toast, pas de panneau, pas de progression visible par le joueur.

**La sortie.** Soit une primitive de déclaration (`Host::declare_criterion_trigger(id)` + un
événement d'évaluation), soit du support de contenu pour `criteria`. Le second est plus simple et
suffirait à 60 des 62 advancements.

---

## 2. `PlayerAdvancements` n'existe pas : le « une seule fois » du jeu est hors d'atteinte

**Ce qui manque.** Java écrit l'avancement dans le fichier du **joueur** (`PlayerAdvancements`), et
`AbstractCriterionTrigger.removePlayerListener` (`:62-74`) retire l'écouteur quand le critère est
acquis. C'est ce mécanisme, et lui seul, qui rend inoffensifs les 4 triggers qui se re-déclenchent.

**D'où ça vient.** Un mod wasm n'a pas de joueur et pas de livre ; le port n'a qu'un état de
colonie (`ColonyState`) et un ensemble d'ids acquis (`Progress`, sauvé sous `advancements`).

**Ce que ça coûte.** L'ensemble est **par colonie**, pas par joueur : deux gestionnaires d'une même
colonie partagent la progression, ce que Java ne fait pas. Et un advancement accordé ne peut pas
être retiré à un joueur en particulier.

**La sortie.** Un magasin de progression par joueur côté hôte, ou l'acceptation explicite de la
différence (c'est le choix actuel, écrit dans le doc de `unlock.rs`).

---

## 3. `ItemPredicate` réduit à une liste d'ids

**Ce qui manque.** `CitizenEatFoodCriterionInstance` et `BuildingAddRecipeCriterionInstance`
comparent des `ItemPredicate` (`:62-68`, `:57-80`) : compteur, dégâts, composants NBT, tags
(`#minecraft:logs`), enchantements. `Field::Texts` ne garde que des **ids d'objets**.

**D'où ça vient.** `crate::inventory` et `crafting_api` portent des piles et des recettes, mais
aucun prédicat d'objet n'est exposé à ce niveau, et le contenu du port n'a pas de syntaxe de tag.

**Ce que ça coûte.** Une ligne qui accepte `#minecraft:doors` accepterait, dans le port, soit rien
(tag inconnu), soit une liste d'ids écrite à la main. Deux critères de `building_add_recipe_door`
(acacia, bouleau) sont des ids simples, donc la perte est nulle sur le contenu actuel et réelle sur
du contenu futur.

**La sortie.** Un `Field::Tag(&str)` + un résolveur de tags fourni par le contenu.

---

## 4. La pile d'objets n'est pas l'objet

**Ce qui manque.** `test(ItemStack)` (`CitizenEatFoodCriterionInstance.java:39`) et
`test(IRecipeStorage)` (`BuildingAddRecipeCriterionInstance.java:57`) reçoivent des structures
complètes : une pile avec son compte et ses composants, une recette avec sa grille et sa sortie
primaire.

**D'où ça vient.** Aucune de ces deux structures n'est passée par l'hôte à un listener de ce
genre ; le port n'a que des ids.

**Ce que fait le port.** `Fired::Item(&'static str)` et
`Fired::Recipe { output, grid }` : les deux valeurs que le critère **lit réellement**
(`getPrimaryOutput()`, `getGridSize()`). Le reste de la pile et de la recette n'est pas lu par le
critère, donc rien n'est perdu sur ces deux triggers.

**Ce que ça coûte.** Un futur critère qui lirait le compte de la pile demanderait un changement de
`Fired`, pas un contournement.

---

## 5. Le monde physique des gardes : profondeur de la mine

**Ce qui manque.** `deep_mine` se déclenche sur
`getLastLadder(...) < world.getMinBuildHeight() + SHAFT_BASE_DEPTH` (`:415`, `:111`) : une lecture
de bloc dans le monde, à une position de hutte.

**D'où ça vient.** `below_depth` prend les deux nombres en paramètre ; il n'y a aucune primitive
« lis ce bloc / donne-moi le plancher du monde » dans le vocabulaire, et le port n'a pas de monde.

**Ce que fait le port.** `site::below_depth(ladder_bottom, min_build_height, depth)` : la règle
seule, avec le `-64` de l'overworld et le `0` du Nether testés. L'appelant fournit les nombres.

**Ce que ça coûte.** Rien pour la règle, tout pour l'appel : sans accès au monde, personne ne peut
fournir `ladder_bottom`.

---

## 6. `getTotemResurrectChance()` n'est pas appelable une fois par résurrection

**Ce qui manque.** `undertaker_totem` est déclenché depuis `getTotemResurrectChance()`
(`EntityAIWorkUndertaker.java:418`), donc à chaque tentative tant que le totem est porté — y compris
quand aucun totem n'est consommé. C'est une **évaluation**, pas un événement.

**D'où ça vient.** Le port a la règle (`site::totem_carried(strength, totems)`) mais aucun point
d'appel : il faudrait que l'IA de l'undertaker appelle le module à chaque tentative, et cette IA est
hors de ce lot.

**Ce que ça coûte.** `undertaker_totem` ne sera débloqué par personne tant que l'appel n'existe pas.
Ce n'est pas faux, c'est absent — et c'est écrit ici plutôt que masqué par un déclenchement
artificiel à la résurrection réussie.

---

## 7. Les 14 sites « gestionnaires de colonie » demandent une liste de joueurs

**Ce qui manque.** `AdvancementUtils.TriggerAdvancementPlayersForColony` parcourt
`colony.getPermissions().getFilteredPlayers(Rank::isColonyManager)` (`:18-19`) et n'atteint que les
gestionnaires **connectés**.

**D'où ça vient.** Le port n'a ni `Rank`, ni liste de joueurs connectés ; c'est `crate::colony` et
l'hôte qui les ont.

**Ce que fait le port.** `site::Audience` nomme les trois cas (`colony_managers`, `placer`,
`sender_of_message`) et dit lequel s'applique à chacun des 18 sites. C'est l'appelant qui choisit à
qui remettre.

**Ce que ça coûte.** Une erreur d'audience est possible à l'appel (donner l'avancement à un simple
colon), elle n'est pas empêchée par un type.

---

## 8. Les deux messages réseau sont une confiance accordée au client

**Ce qui manque.** `ClickGuiButtonTriggerMessage` et `OpenGuiWindowTriggerMessage` sont exécutés
côté serveur (`LogicalSide.SERVER`, `:52-55` et `:47-50`) et déclenchent le critère pour
l'**expéditeur**, avec des valeurs lues dans le paquet (`:57-58`).

**D'où ça vient.** C'est le protocole de MineColonies : le client dit « j'ai cliqué sur ce bouton de
cette fenêtre ». Le serveur le croit, car la seule chose qu'un mensonge achète est un advancement.

**Ce que fait le port.** Rien : `Audience::SenderOfMessage` documente le cas et
`criterion::Instance` ne vérifie que le nom du bouton et la ressource de fenêtre, exactement comme
Java. Un futur durcissement devrait être décidé côté protocole, pas ici.

---

## 9. `minecraft:placed_block` (2 critères) est hors table

**Ce qui manque.** `production/post_and_stash` attend un `blockpostbox` **et** un `blockstash` via
`minecraft:placed_block` (`"condition": "minecraft:block_state_property"`). Ce trigger est vanilla,
pas un des 16.

**Ce que fait le port.** `advancements::state::Event::BlockPlaced { block }` existe (le moteur le
compare déjà), et `Trigger::of_event` répond `None` en le nommant. `mod.rs` compte ces 2 critères
sous `VANILLA_CRITERIA` pour que le total reste 73.

**Ce que ça coûte.** Une ligne qui utiliserait `placed_block` doit être évaluée par l'appelant, hors
de cette table : il n'y a pas de `Decl` pour elle, donc pas de `Site`, donc personne ne la déclenche
dans le port.

---

## 10. L'affichage n'est pas du ressort de ce module

**Ce qui manque.** `display.icon`, `title`, `description`, `background`, `show_toast`,
`announce_to_chat`, `sends_telemetry_event` : tout ce qui fait qu'un advancement se **voit**.

**D'où ça vient.** Le module moteur ne garde que `parent`, `frame` et la condition
(`tree.rs`, en-tête), et le contenu du port n'a pas encore de fichiers d'advancement.

**Ce que ça coûte.** 62 advancements invisibles : le port sait les accorder, il ne sait pas les
montrer. C'est du contenu (`data/`) et du rendu, pas de la règle — et ce lot n'écrit ni dans `data/`
ni dans `assets/`.
