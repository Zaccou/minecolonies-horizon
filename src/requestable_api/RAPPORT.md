# Objets demandables — état du port

Source Java : `api/colony/requestsystem/requestable/` — 13 fichiers, 2 215 lignes
(`Burnable` 185, `Food` 265, `IConcreteDeliverable` 17, `IDeliverable` 64,
`INonExhaustiveDeliverable` 13, `IRequestable` 17, `IRetryable` 8,
`IStackBasedTask` 28, `MinimumStack` 166, `RequestTag` 269, `Stack` 416,
`StackList` 489, `Tool` 278). Les sous-dossiers `crafting/` et `deliveryman/` ne
sont pas dans ce périmètre.

## Le contrôle du 23/11 : un rouge, et c'était l'attente qui était inversée

**Rouge** : `the_family_of_a_kind_is_the_supertype_table_of_chain`, panique à
`mod.rs:585` (`family.accepts(Type::Deliverable)`). Les sortes qui échouent sont
**`Tool` et `Food`** (`every_kind()` les place en 5ᵉ et 6ᵉ position, donc le
message nommait `Tool` en premier) : ce sont les deux seules dont
[`Kind::family`] ne rend pas `Type::Deliverable`.

**Tranché dans le Java, pas dans le test.** La chaîne exacte :

- la question « qui prend cette requête ? » se joue sur l'ensemble des supertypes
  **du demandé** : `RequestHandler.java:132` lit `request.getSuperClasses()`,
  `AbstractRequest.java:541` rend `requested.getSuperClasses()`, et
  `ReflectionUtils.java:36-55` y met `Tool` **et** ses interfaces ;
- `RequestHandler.java:151` garde un résolveur si `requestTypes` contient le type
  qu'il déclare : `requestTypes.contains(resolver.getRequestType())` ;
- pour une requête `Tool`, cet ensemble vaut
  `{Tool, IDeliverable, IRetryable, IRequestable}` (`Tool.java:22-30`, même calcul
  pour `Food.java:25-30`) : un résolveur qui déclare `IDeliverable` la prend donc,
  et un résolveur qui déclarerait `Tool` ne prendrait **pas** une requête nue
  `IDeliverable` (son ensemble ne contient pas `Tool.class`).

Donc `Kind::family()` est juste — `Tool` → `Type::Tool`, `Food` → `Type::Food`,
les cinq autres → `Type::Deliverable` — et c'est **l'appel qui était retourné** :
`family.accepts(Deliverable)` demande « un résolveur qui déclare `Tool` accepterait
un livrable nu ? » (faux en Java aussi), alors que la phrase du test, « is not asked
as a deliverable », demande « un résolveur qui déclare `IDeliverable` est-il
candidat ? », soit `Type::Deliverable.accepts(family)`.

Correction : `mod.rs:606` passe à `Type::Deliverable.accepts(family)`, l'attente
d'origine est conservée mot pour mot, et deux assertions figent le sens inverse
(`!Type::Tool.accepts(Type::Deliverable)`, `!Type::Food.accepts(Type::Deliverable)`)
pour que la confusion ne revienne pas. Aucun test n'a été affaibli : la boucle
prouve toujours que les sept passent par la table `chain::Type::supertypes`. Le
module voisin écrivait déjà ce sens-là (`chain.rs:537`,
`Type::Deliverable.accepts(Type::Tool)` avec le commentaire « Tool implements
IDeliverable ») : l'inversion était locale à ce test, pas dans la table.

**Une seconde chose était fausse, dans la documentation de `family()`** : elle
justifiait les lignes `Tool`/`Food` par « trois résolveurs les nomment
(`AbstractCraftingRequestResolver.java:330`) ». C'est faux — `:330` est du calcul
de lots de recettes, et la méthode `getRequestType` de ce résolveur rend
`TypeToken.of(IDeliverable.class)` (`:80-83`). Vérifié sur les huit
implémentations de `getRequestType` du dépôt : **aucune ne déclare `Tool` ni
`Food`**.
Ce qui existe vraiment : `TypeConstants.TOOL` (`TypeConstants.java:73`), utilisé
comme filtre sur les requêtes ouvertes d'un citoyen
(`AbstractEntityAIBasic.java:1056`), et `TypeToken.of(Food.class)` comme type
d'entrée de la fabrique (`StandardRequestFactories.java:780`). Le commentaire de
`family()` est réécrit avec ces lignes-là.

**Reste à trancher par le propriétaire de `chain.rs`** (hors de mon dossier) :
`Type::Food` n'a pas de constante correspondante dans `TypeConstants` et aucun
`getRequestType` ne le rend ; seul `Type::Tool` a un usage Java (le filtre
ci-dessus). Le garder ne casse rien — la fermeture de supertypes y est juste — mais
il ne peut être déclaré par aucun résolveur du Java.

## Ce qui est porté

| Fichier | Contenu | Java |
| --- | --- | --- |
| `mod.rs` | `Kind` (les 7 classes, leur nom court, leur famille `colony_requests::Type`, `is_concrete`, `keeps_a_stock`) ; `Deliverable` (les 7 méthodes d'`IDeliverable` + `getRequestedItems` + `getLeftOver` + l'égalité nommée) ; `Facts` (les 5 questions d'hôte, en supertrait de `crafting::Facts`) ; `Refusal` à 8 variantes | `IDeliverable`, `IConcreteDeliverable`, `INonExhaustiveDeliverable`, `IRequestable`, `IRetryable` |
| `amount.rs` | `Amount` : `1 ≤ min ≤ count`, la règle de complétion (`≥ min`), `with_count` | `getCount`/`getMinimumCount` des 5 classes |
| `stack.rs` | `Stack` et `MinimumStack` (un drapeau), `matchDamage`/`matchNBT`, `canBeResolvedByBuilding`, `copyWithCount`, `equals` | `Stack.java`, `MinimumStack.java` |
| `list.rs` | `StackList` : candidats, `matchOreDic`, reliquat, description, l'égalité qui oublie 4 champs | `StackList.java` |
| `tag.rs` | `ItemTag` (identifiant validé), `RequestTag`, appartenance au tag | `RequestTag.java` |
| `tool.rs` | `EquipmentKind` (les 18 entrées du registre), `parseResourceLocation`, `verifyEquipmentLevel` + la prime d'enchantement, `enchantment_bonus`, grades | `Tool.java`, `EquipmentTypeEntry`, `ModEquipmentTypes`, `EquipmentLevelConstants` |
| `food.rs` | `Food` : `ISFOOD`, exclusion exacte, les deux clauses du cuisinable, `canBeResolvedByBuilding() = false` | `Food.java`, `ItemStackUtils.java:146-162` |
| `burnable.rs` | `Burnable` : `isFuel`, minimum 1 en dur | `Burnable.java` |
| `display.rs` | `Short` : les 7 `getShortDisplayString` + la version longue de l'outil, les 5 `Key` avec leur ligne, les 3 replis du tag, `grade` | `StandardRequests.java:73-806`, `RequestSystemTranslationConstants`, `ToolTranslationConstants` |

**Raccordé, pas dupliqué.**

- `crate::colony_requests::Type` garde la table des supertypes ; `Kind::family` la
  lit et un test vérifie que les 7 familles y passent.
- `crate::rs_factory::STANDARD` garde les 12 couples `requestable → request class` ;
  un test vérifie que les 7 noms courts de `Kind` y ont une ligne.
- `crate::crafting::{ItemId, Facts, Food}` : `ItemId` est l'identité d'objet
  (`name` + SNBT), `crafting::Facts` fournit déjà `in_tag`, et `Food::is_standard`
  est la moitié numérique d'`ISFOOD`. `super::Facts` **étend** ce trait au lieu d'en
  écrire un second.
- `crate::inventory::ItemName` valide les identifiants de tag (même jeu de
  caractères que `ResourceLocation`).

## Tests

**77 tests** : 7 `amount`, 4 `burnable`, 14 `display`, 10 `food`, 9 `list`, 6 `mod`,
8 `stack`, 7 `tag`, 12 `tool`. Chaque prémisse corrigée ci-dessous a le sien.

Il n'y a **pas** de test d'intégration contre une colonie : le module ne touche ni
requête ni inventaire.

## Ce qui n'est **pas** vérifié

- **Aucune compilation lancée** par moi : la mission l'interdit explicitement (deux
  gels de l'hôte par famine E/S). Le premier passage du contrôle, fait par
  l'orchestrateur, a rendu **76 verts / 1 rouge** — le rouge décrit en tête de ce
  rapport, corrigé sur la ligne Java. Le second passage reste à faire par
  l'orchestrateur ; rien ici n'est déclaré vert avant sa sortie.
- Non porté, faute d'API ou de propriétaire (détail et repli dans `MANQUANT.md`) :
  le compound NBT et réseau des demandables (M-1), la taille de pile maximale (M-2),
  les cinq implémentations réelles de `Facts` (M-3), la résolution des clés `lang`
  (M-4), le ré-export d'`EXCLUDED_FOOD` (M-5), le champ de type sur
  `requests::Request` (M-6).

## Écart avec le chiffrage de la mission

La mission visait 700 à 1 000 lignes ; le module en fait **3 422**, dont 1 126 de
code hors tests, 824 de commentaires et 1 295 dans les blocs `#[cfg(test)]`. Le
surcoût n'est pas du code mort : sept classes et six interfaces pour 2 215 lignes de
source, 18 entrées de registre d'équipement recopiées avec leur ligne, et 77 tests au
lieu des 35 demandés. Si le volume est jugé excessif, ce qui se coupe sans perte de
règle est la moitié des commentaires de fichier : aucune assertion ne tient à eux.

## Six prémisses du Java corrigées, pas copiées

1. **`Stack.copyWithCount` perd un drapeau** (`Stack.java:337-340`). Il appelle le
   constructeur à six arguments (`:138`), qui passe `true` à `canBeResolvedByBuilding`
   (`:146`) : une pile que le bâtiment ne peut pas résoudre **redevient** résoluble
   une fois copiée pour un autre compte. Le port repasse le drapeau
   (`Stack::copy_with_count`), et un test le fige.
2. **Le minimum au-dessus du total** : `Stack.java:177` le ramène en silence,
   `StackList.java:180` et `RequestTag.java:95` ne le bornent pas du tout — et la
   complétion se juge sur le minimum (`BuildingRequestResolver.java:93`, `:125`), donc
   un `StackList` à `min > count` attend un objet que personne ne demandera jamais.
   `Amount::new` refuse, une règle pour les sept.
3. **`Tool.copyWithCount` ignore son argument** (`Tool.java:220-223`) : demander la
   moitié d'un outil rend le même outil, sans un mot. Le port refuse
   (`Refusal::FixedQuantity`).
4. **Un type d'équipement inconnu devient un outil qui ne matche rien** :
   `Tool.java:127` lit le registre et peut rendre `null`, `:183-187` attrape
   l'exception et rend `false`. Le port refuse à la construction
   (`EquipmentKind::parse` → `Refusal::UnknownEquipment`).
5. **Un tag inconnu fabrique une liste vide immortelle** : `StackList.tagToStacks`
   rend `List.of()` (`:472-475`), `matches` rend `false` pour tout objet (`:322`).
   `StackList::new` refuse une liste vide.
6. **L'égalité n'est pas l'égalité** : `StackList.equals` (`:369-410`) oublie
   `count`, `minCount`, `leftOver` et `description` ; `Stack.equals` (`:349-381`)
   oublie `count` ; `Food.equals` (`:226-244`) oublie les exclusions et le plancher.
   Deux demandes de 8 et de 64 sont donc le même demandable. Le port garde `==`
   (structurel, donc exact) et nomme la relation de Java en `same_request_as`, avec
   un test d'égalité par classe qui dit lequel des quatre champs elle oublie.

Et une septième, plus petite, corrigée dans le sens du Java : sa relation d'égalité
est **asymétrique** entre `Stack` et `MinimumStack` (`Stack.java:356` accepte un
`MinimumStack`, `MinimumStack.java:154` non). Le port la rend symétrique et le dit,
parce qu'une clé de carte introuvable coûte plus cher que deux demandes fusionnées.

## Deux choses mesurées dans la source qui surprennent

- **Une demande de nourriture passe le plancher de nutrition sans le passer** :
  `Food.java:186` est `ISCOOKABLE(pile) || nutrition ≥ minNutrition`, et
  `ISCOOKABLE` veut dire « ce que ça donne au four est un aliment ». Du bœuf cru (3
  demi-drumsticks) satisfait donc `minNutrition = 20`. Le port le fige et le
  documente au lieu de le « corriger » : le cuisinier le cuira, mais ce n'est pas ce
  que la demande dit.
- **Une demande d'outil à `TOOL_LEVEL_HAND` accepte une brique** :
  `ModEquipmentTypes.java:56-57` donne au type `none` un prédicat toujours vrai et un
  niveau `-1`, et `verifyEquipmentLevel` (`ItemStackUtils.java:264-271`) compare
  `-1 ≥ -1`. Un test le fige.
