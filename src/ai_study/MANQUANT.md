# MANQUANT — ce que `ai_study` ne peut pas faire faute d'API

Aucune de ces entrées n'est un appel fictif : le code de ce module ne les utilise pas.
Il rend des **ordres** (`Effect`) que l'appelant exécutera, ou il reçoit le résultat en
**fait** (`StudyFacts`, `WorldFacts`). La liste dit ce qu'il faudrait pour qu'une IA
branchée sur le jeu puisse exécuter ces ordres.

Mesure faite sur `.horizon/sdk/api/crates/` (les cinq crates du SDK) et sur `src/` du
port.

## 1. Aucune navigation de citoyen

**Ce que je voulais faire.** Les trois marches de `EntityAIStudy` :
`walkToBuilding()` (`:198`, via `AbstractEntityAIBasic.java:757-766`),
`walkToSafePos(studyPos)` (`:117`, via `AbstractEntityAIBasic.java:830-832`, portée 4,
destination « sûre ») et `worker.getNavigation().isDone()` implicite.

**Ce qui manque.** Le SDK expose l'état d'une navigation de monstre
(`mob_is_done`, `mob_navigation_speed` dans
`.horizon/sdk/api/crates/horizon-mod-vocab/src/host/mobs.rs:56-71`) mais **aucune
primitive pour la lancer** : `grep -rn "walk_to\|follow_path" .horizon/sdk/api/crates`
ne rend rien. Rien ne nomme un citoyen.

**Ce que fait le port.** `StudyFacts::at_book_shelf` est la réponse de
`walkToSafePos`, et [`crate::ai_study::at_hut`] refait le test `dist <= 4` de
`walkToBuilding`. Le budget de marche (`walkDelay`, `STUDY_DELAY`) est tenu dans
`StudyMemory`.

## 2. Aucun système de requêtes

**Ce que je voulais faire.** `checkIfRequestForItemExistOrCreate(new StackList(
itemsToRequest, "Study Items", amountToRequest))` (`:158`), `needsCurrently =
new Tuple<>(predicate, 10)` (`:149`) et le retour `GATHERING_REQUIRED_MATERIALS`
(`:150`), plus la déviation `checkIfNeedsItem` de `AbstractEntityAIBasic.java:236-239`
qui sort de `STUDY` vers `NEEDS_ITEM` tant qu'une requête est ouverte.

**Ce qui manque.** Rien dans le SDK ne crée, ne lit ni n'acquitte une requête de
colonie : `grep -rn "Request\|requestable" .horizon/sdk/api/crates/horizon-mod-api/src`
ne rend que des noms de composants, pas le request system.

**Ce que fait le port.** `Effect::RequestStudyItems` et `Effect::FetchStudyItem`
portent les mêmes arguments que Java (une pile par item enregistré, le compte du
`StackList`, le prédicat et son `10`). L'exit de `NEEDS_ITEM` n'est **pas** déclaré :
`StudyState::ALL` ne le liste pas et `MANQUANT` le dit, parce qu'un pont
`NEEDS_ITEM → IDLE` inconditionnel contredirait la boucle de `waitForRequests`
(`AbstractEntityAIBasic.java:528-552`).

## 3. Aucun inventaire d'items ni registre de `study_items`

**Ce que je voulais faire.** `InventoryUtils.findFirstSlotInProviderNotEmptyWith`
(`:131`), `findFirstSlotInProviderWith(building, item)` (`:146`),
`data.getInventory().extractItem(chosenSlot, 1, false)` (`:178`), et le rechargement
des `study_items/*.json` par `StudyItemListener` (`:92-107`).

**Ce qui manque.** `parts/items.rs` enregistre des items ; il ne lit pas un
`ItemHandler`, ne cherche pas une pile dans une hutte et ne retire rien. Le contenu de
`study_items/` n'est pas porté.

**Ce que fait le port.** `StudyItem` porte le résultat des deux sondes (`slot`,
`in_building`) et `max_stack` ; `Effect::ConsumeStudyItem { slot, item }` dit quoi
retirer. La liste est un fait, dans l'ordre observé par l'appelant — un `HashMap`
Java n'a pas d'ordre garanti (`StudyItemListener.java:92-107`).

## 4. Aucune compétence, satiété ni statistique de citoyen

**Ce que je voulais faire.** `tryLevelUpIntelligence(data.getRandom(), chance, data)`
(`:161`, `:171`), `decreaseSaturationForContinuousAction()` (`:183`), et les deux
statistiques `INT_LEVELED` (`:173`) et `ITEM_USED;id` (`:179`).

**Ce qui manque.** `grep -rn "saturation\|citizen" .horizon/sdk/api/crates/horizon-mod-api/src`
ne rend rien. Le SDK ne connaît pas le porteur de compétences d'un citoyen.

**Ce que fait le port.** `Effect::Study { chance, counts_level }` porte le
`customChance` ; le gain est déjà porté dans **cet arbre** par
`crate::citizen_handlers::skill::intelligence_level_up` (`src/citizen_handlers/skill.rs:171-190`,
référence `CitizenSkillHandler.java:151-164`), que l'appelant appelle avec son propre
tirage. `Effect::DecreaseSaturation` est un ordre. Les deux statistiques restent à
l'appelant : `counts_level` dit si `INT_LEVELED` doit être incrémenté quand le tirage
répond `true`.

## 5. Aucun rendu (client)

**Ce que je voulais faire.** `updateRenderMetaData()` (`:89-102`,
`RENDER_META_BOOK` `:39`, `RENDER_META_STUDYING` `:44`, `RENDER_META_WORKING`),
`worker.queueSound(SoundEvents.BOOK_PAGE_TURN, …)` (`:185`) et le modèle du métier
(`JobStudent.getModel`, `JobStudent.java:38-41`).

**Ce qui manque.** Ce sont des écritures client, hors du périmètre d'une décision
serveur — le ticket les exclut explicitement.

**Ce que fait le port.** Rien : le livre en main existe comme `Effect::HoldItem`, le
son et les métadonnées de rendu sont laissés au client.

## 6. Le délai d'une passe appartient à la table de base

**Ce que je voulais faire.** `setDelay(STUDY_DELAY)` (`:187`), qui fait qu'une passe
dure une minute.

**Ce qui manque.** Dans ce port, `setDelay` écrit `memory.base.delay`
(`crate::ai::worker::Memory`) et c'est `waitingForSomething`
(`AbstractEntityAIBasic.java:497-517`), dans `crate::ai::worker`, qui le dépense. Une
`Machine<StudyState, StudyScene>` ne peut pas contenir la machine de base (deux types
d'état, deux types de faits).

**Ce que fait le port.** `StudyMemory::base.delay` reçoit 1200 et un test l'épingle ;
un appelant qui veut la minute réelle tick aussi `JobAi`. C'est la même couture que
`ai_work_06` (`MANQUANT.md` §1 de ce module).
